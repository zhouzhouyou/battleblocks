use super::planning::PlanAction;
use super::*;
use content::roguelike::{
    Bounty, BountyKind, BountyModifier, Contract, EventOutcome, Evolution, Group, Kind, Offer,
    Perk, PerkStrength, Phase, RouteChoice, Run, Tree, CHAPTER_SIZE, EVOLUTION_REQUIREMENT,
    HEAL_POTION_AMOUNT, KEY_BLAST, KEY_HEALING, KEY_MANA, KEY_SOLID, LAYERS, MANA_POTION_AMOUNT,
    SHOP_PERK_PRICE, SHOP_POTION_PRICE,
};
fn daily_seed() -> u64 {
    (macroquad::miniquad::date::now() as u64 / 86_400).max(1)
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}
const INK: Color = UI_CANVAS;
const PANEL: Color = UI_SURFACE;
const EDGE: Color = UI_EDGE;
const MUTED: Color = Color::from_rgba(170, 188, 207, 255);
const BRASS: Color = Color::from_rgba(247, 208, 124, 255);
const BUILD_GROUPS: [Group; 6] = [
    Group::Solid,
    Group::Blast,
    Group::Healing,
    Group::Mana,
    Group::Neutral,
    Group::Cross(0),
];
const DIALOG_PANEL: Rect = Rect::new(252., 236., 520., 242.);
const DANGER: Color = Color::from_rgba(255, 153, 142, 255);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RunStart {
    Random,
    Daily,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DialogAction {
    Leave,
    Replace(RunStart),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RogueDialog {
    action: DialogAction,
    confirm_focused: bool,
}
impl RogueDialog {
    fn new(action: DialogAction) -> Self {
        Self {
            action,
            confirm_focused: false,
        }
    }

    fn button(confirm: bool) -> Rect {
        let offset = if confirm { 266. } else { 26. };
        rect(
            DIALOG_PANEL.x + offset,
            DIALOG_PANEL.bottom() - 70.,
            228.,
            46.,
        )
    }
}

fn build_tab(i: usize) -> Rect {
    rect(64. + i as f32 * 152., 215., 148., 48.)
}

fn group_key(group: Group) -> &'static str {
    match group {
        Group::Solid => "rogue.group.solid",
        Group::Blast => "rogue.group.blast",
        Group::Healing => "rogue.group.healing",
        Group::Mana => "rogue.group.mana",
        Group::Neutral => "rogue.group.neutral",
        Group::Cross(_) => "rogue.group.cross",
    }
}

fn build_perks(run: &Run, group: Group) -> impl Iterator<Item = Perk> + '_ {
    Kind::ALL.into_iter().filter_map(move |kind| {
        let kind_group = kind.group();
        let belongs = kind_group == group
            || matches!((kind_group, group), (Group::Cross(_), Group::Cross(_)));
        let tier = run.rank(kind);
        (belongs && tier > 0).then_some(Perk { kind, tier })
    })
}

pub(super) struct UpgradeReveal {
    offer: Offer,
    origin: Vec2,
    age: f32,
    reduced_motion: bool,
}
impl UpgradeReveal {
    fn duration(&self) -> f32 {
        match self.offer {
            Offer::Perk(_) => 0.52,
            Offer::Evolution(_) => 0.92,
        }
    }
}
fn tint(color: Color, alpha: f32) -> Color {
    Color {
        a: alpha.clamp(0., 1.),
        ..color
    }
}
fn center(r: Rect) -> Vec2 {
    vec2(r.x + r.w / 2., r.y + r.h / 2.)
}

fn fill(r: Rect, color: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, color);
}

fn blend(base: Color, accent: Color, amount: f32) -> Color {
    Color::new(
        base.r + (accent.r - base.r) * amount,
        base.g + (accent.g - base.g) * amount,
        base.b + (accent.b - base.b) * amount,
        base.a,
    )
}

fn action(i: usize) -> Rect {
    rect(64. + i as f32 * 232., 654., 214., 44.)
}
fn card(i: usize) -> Rect {
    rect(64. + i as f32 * 310., 205., 290., 330.)
}
fn route_card(column: usize) -> Rect {
    rect(64. + column as f32 * 310., 205., 290., 300.)
}
fn draw_route_card(r: Rect, hovered: bool) {
    surface(r, BRASS, hovered, false);
    fill(
        rect(r.x + 1., r.y + 1., r.w - 2., 79.),
        blend(PANEL, MUTED, 0.08),
    );
    fill(rect(r.x + 16., r.y + 80., r.w - 32., 1.), EDGE);
}

fn draw_route_action(r: Rect, text: &str, hovered: bool) {
    let footer = rect(r.x + 1., r.bottom() - 45., r.w - 2., 44.);
    fill(
        footer,
        blend(PANEL, BRASS, if hovered { 0.22 } else { 0.09 }),
    );
    fill(
        rect(footer.x, footer.y, footer.w, 1.),
        if hovered { BRASS } else { EDGE },
    );
    label_centered(
        text,
        footer.center().x,
        footer.y + 29.,
        fit_size(text, 18., footer.w - 24.),
        BRASS,
    );
}

fn event_option(i: usize) -> Rect {
    rect(64. + i as f32 * 464., 288., 446., 140.)
}
fn build_button() -> Rect {
    rect(64., 654., 214., 44.)
}
const ROGUE_ENTRY: Rect = Rect::new(548., 16., 324., 84.);

fn rogue_entry_button(i: usize, has_save: bool) -> Rect {
    let count = if has_save { 3. } else { 2. };
    let width = (ROGUE_ENTRY.w - 16. - (count - 1.) * 6.) / count;
    rect(
        ROGUE_ENTRY.x + 8. + i as f32 * (width + 6.),
        ROGUE_ENTRY.y + 32.,
        width,
        44.,
    )
}

fn potion_rect(i: usize) -> Rect {
    rect(256. + i as f32 * 65., 672., 59., 44.)
}
fn combat(i: usize) -> Rect {
    [
        rect(451., 672., 105., 44.),
        rect(700., 672., 68., 44.),
        rect(562., 672., 132., 44.),
    ][i]
}
fn shop_offer(i: usize) -> Rect {
    rect(512., 247. + i as f32 * 80., 444., 74.)
}
fn shop_reroll() -> Rect {
    rect(744., 493., 212., 38.)
}
fn shop_potion(i: usize) -> Rect {
    rect(512. + i as f32 * 150., 551., 144., 48.)
}

fn entry_health(run: &Run, hero: usize) -> (i32, i32) {
    let cap = content::health_cap_in(
        hero,
        content::Rules {
            construction: run.construction(),
            ..Default::default()
        },
    );
    let hp = (i64::from(run.hp) * i64::from(cap) / i64::from(run.hp_cap.max(1)))
        .clamp(1, i64::from(cap));
    (hp as i32, cap)
}

fn enemy_intel(bounty: Bounty, construction: content::roguelike::Construction) -> (i32, i32, i32) {
    let rules = content::Rules {
        construction,
        ..Default::default()
    };
    let hp = content::health_cap_in(bounty.hero, rules);
    let cap = content::mana_cap_in(bounty.hero, rules);
    let starting_mana = if construction.keys() & KEY_MANA != 0 {
        80
    } else if bounty.modifier == BountyModifier::EnemyMana {
        40
    } else {
        0
    };
    (hp, cap, starting_mana.min(cap))
}

fn surface(r: Rect, accent: Color, hovered: bool, selected: bool) {
    fill(
        r,
        blend(
            PANEL,
            accent,
            if hovered || selected { 0.14 } else { 0.035 },
        ),
    );
    outline(
        r.x,
        r.y,
        r.w,
        r.h,
        if selected { 2. } else { 1. },
        if hovered || selected { accent } else { EDGE },
    );
}

fn control(r: Rect, text: &str, p: Vec2, enabled: bool, accent: Color, primary: bool) {
    let hovered = enabled && r.contains(p);
    let c = if enabled { accent } else { MUTED };
    if primary && enabled {
        fill(
            r,
            if hovered {
                blend(accent, WHITE, 0.21)
            } else {
                accent
            },
        );
    } else if enabled {
        surface(r, c, hovered, false);
    } else {
        fill(r, blend(INK, PANEL, 0.55));
        outline(r.x, r.y, r.w, r.h, 1., blend(INK, EDGE, 0.65));
    }
    label_centered(
        text,
        r.x + r.w / 2.,
        r.y + r.h / 2. + 6.,
        fit_size(text, 18., r.w - 16.),
        if primary && enabled {
            INK
        } else if enabled {
            c
        } else {
            blend(INK, MUTED, 0.66)
        },
    );
}

fn button(r: Rect, text: &str, p: Vec2, enabled: bool) {
    control(r, text, p, enabled, WHITE, false);
}

#[derive(Clone, Copy)]
enum Badge {
    Heal,
    Mana,
    Cooldown,
    Gold,
    Hourglass,
}

const POTION_BADGES: [Badge; 3] = [Badge::Heal, Badge::Mana, Badge::Cooldown];
const POTION_INFO: [&str; 3] = [
    "rogue.potion.detail.hp",
    "rogue.potion.detail.mp",
    "rogue.potion.detail.cooldown",
];

impl Badge {
    fn draw(self, at: Vec2, pixel: f32, enabled: bool) {
        let (rows, accent): ([&str; 11], Color) = match self {
            Self::Heal => (
                [
                    "...###.....",
                    "...#o#.....",
                    "...###.....",
                    "..#xxx#....",
                    ".#xxxxx#...",
                    ".#xx+xx#...",
                    ".#x+++x#...",
                    ".#xx+xx#...",
                    ".#xxxxx#...",
                    "..#####....",
                    "...........",
                ],
                GREEN,
            ),
            Self::Mana => (
                [
                    "....###....",
                    "....#o#....",
                    "....###....",
                    "...#xxx#...",
                    "...#x+x#...",
                    "...#+++##..",
                    "..#x+++x#..",
                    "..#xx+xx#..",
                    "...#xxx#...",
                    "....###....",
                    "...........",
                ],
                SKYBLUE,
            ),
            Self::Cooldown => (
                [
                    "....####...",
                    "....#oo#...",
                    "....####...",
                    "..##xxxx##.",
                    ".#x+++xxxx#",
                    ".#xx++x+xx#",
                    ".#x+xxx+xx#",
                    ".#xx+++xxx#",
                    "..#xxxxxx#.",
                    "...######..",
                    "...........",
                ],
                PURPLE,
            ),
            Self::Gold => (
                [
                    "...........",
                    "...#####...",
                    "..#+++++#..",
                    ".#+xxxxx+#.",
                    ".#+x+++xx#.",
                    ".#+xx+xxx#.",
                    ".#+x+++xx#.",
                    ".#xxxxxxx#.",
                    "..#xxxxx#..",
                    "...#####...",
                    "...........",
                ],
                GOLD,
            ),
            Self::Hourglass => (
                [
                    ".#########.",
                    ".#+++++++#.",
                    "..#xxxx+#..",
                    "...#xx+#...",
                    "....#+#....",
                    "....#x#....",
                    "...#x+x#...",
                    "..#x+++x#..",
                    ".#+++++++#.",
                    ".#########.",
                    "...........",
                ],
                GOLD,
            ),
        };
        let origin = (at - vec2(5.5, 5.5) * pixel).round();
        for (y, row) in rows.iter().enumerate() {
            for (x, mark) in row.bytes().enumerate() {
                let color = match mark {
                    b'#' => blend(INK, accent, 0.32),
                    b'o' => BRASS,
                    b'x' => blend(PANEL, accent, 0.65),
                    b'+' => blend(accent, WHITE, 0.62),
                    _ => continue,
                };
                fill(
                    rect(
                        origin.x + x as f32 * pixel,
                        origin.y + y as f32 * pixel,
                        pixel,
                        pixel,
                    ),
                    if enabled {
                        color
                    } else {
                        blend(PANEL, color, 0.55)
                    },
                );
            }
        }
    }
}

fn potion_detail(zh: bool, i: usize) -> String {
    let amount = [HEAL_POTION_AMOUNT, MANA_POTION_AMOUNT, 0][i].to_string();
    format_text(zh, POTION_INFO[i], &[&amount])
}

fn detail_panel(r: Rect, detail: &str, reason: Option<&str>) {
    flush_labels();
    surface(r, BRASS, false, false);
    label(
        detail,
        r.x + 10.,
        r.y + 20.,
        fit_size(detail, 16., r.w - 20.),
        WHITE,
    );
    if let Some(reason) = reason {
        label(
            reason,
            r.x + 10.,
            r.y + 38.,
            fit_size(reason, 14., r.w - 20.),
            ORANGE,
        );
    }
}

fn primary(r: Rect, text: &str, p: Vec2) {
    control(r, text, p, true, BRASS, true);
}
fn color(tree: Tree) -> Color {
    match tree {
        Tree::Solid => GOLD,
        Tree::Blast => ORANGE,
        Tree::Healing => GREEN,
        Tree::Mana => SKYBLUE,
    }
}
fn group_color(group: Group) -> Color {
    match group {
        Group::Solid => GOLD,
        Group::Blast => ORANGE,
        Group::Healing => GREEN,
        Group::Mana => SKYBLUE,
        Group::Neutral => WHITE,
        Group::Cross(_) => Color::from_rgba(205, 145, 255, 255),
    }
}
fn perk_name(p: Perk, zh: bool) -> String {
    crate::format_text(
        zh,
        "rogue.perk",
        &[tr_key(zh, p.kind.key()), &p.tier.to_string()],
    )
}
fn paragraph(text: &str, x: f32, y: f32, w: f32, size: f32, c: Color) {
    for (i, line) in text.split('|').enumerate() {
        label(line, x, y + i as f32 * 27., fit_size(line, size, w), c);
    }
}
fn flow_text(text: &str, x: f32, mut y: f32, width: f32, size: f32, color: Color) -> f32 {
    for part in text.split('|') {
        for line in wrap_label_text(part, size, width) {
            label(&line, x, y, size, color);
            y += size + 4.;
        }
    }
    y
}

fn effect_values(kind: Kind, strength: PerkStrength) -> [String; 12] {
    let n = strength.total;
    [
        n.to_string(),
        (n * 3).to_string(),
        if kind == Kind::Pierce {
            format!("+{}%", n * 12)
        } else {
            (n * 12).to_string()
        },
        format!("+{}%", n * 10),
        format!("+{}%", n * 8),
        (n * 2).to_string(),
        (n * 15).to_string(),
        format!("{:.2}", n as f64 * 0.12),
        format!("+{:.1}%", n as f64 * 3.5),
        (n * 25).to_string(),
        format!("{:.2}", n as f64 * 0.08),
        strength.mixed.to_string(),
    ]
}
fn perk_effect_text(
    kind: Kind,
    current: Option<PerkStrength>,
    after: PerkStrength,
    zh: bool,
) -> String {
    let mut values = effect_values(kind, after);
    if let Some(before) = current {
        for (new, old) in values.iter_mut().zip(effect_values(kind, before)) {
            if *new != old {
                *new = format_text(zh, "rogue.effect.change", &[&old, new]);
            }
        }
    }
    format_text(
        zh,
        kind.description(),
        &values.each_ref().map(String::as_str),
    )
}
fn description(p: Perk, zh: bool) -> String {
    let n = p.power();
    perk_effect_text(
        p.kind,
        None,
        PerkStrength {
            total: n,
            mixed: if p.tier >= 2 { n } else { 0 },
        },
        zh,
    )
}
fn offered_perk_title(run: &Run, perk: Perk, zh: bool) -> String {
    let rank = run.rank(perk.kind);
    if rank == 0 {
        return perk_name(perk, zh);
    }
    format_text(
        zh,
        "rogue.perk.upgrade",
        &[
            tr_key(zh, perk.kind.key()),
            &rank.to_string(),
            &perk.tier.to_string(),
        ],
    )
}
fn offered_perk_effect(run: &Run, perk: Perk, zh: bool) -> String {
    let current = (run.rank(perk.kind) > 0).then(|| run.perk_strength(perk.kind));
    perk_effect_text(perk.kind, current, run.preview_perk(perk), zh)
}
fn offered_perk_lines(run: &Run, perk: Perk, zh: bool) -> (String, String) {
    let effect = offered_perk_effect(run, perk, zh);
    let (first, rest) = effect.split_once('|').unwrap_or((&effect, ""));
    if perk.kind == Kind::Radius {
        let radius = |construction| {
            content::skill_profile(
                content::Skill::HeavySlingshot,
                content::Rules {
                    construction,
                    ..Default::default()
                },
            )
            .projectile?
            .explosion
            .map(|blast| format!("{:.2}", blast.radius))
        };
        if let Some(after) = radius(run.preview_construction(perk)) {
            let summary = if let Some(before) = radius(run.construction()) {
                format_text(zh, "rogue.radius.change", &[&before, &after])
            } else {
                format_text(zh, "rogue.radius.total", &[&after])
            };
            return (
                summary,
                if radius(run.construction()).is_none() {
                    first.into()
                } else {
                    String::new()
                },
            );
        }
    }
    if perk.kind == Kind::BlastYield && !rest.is_empty() {
        return (rest.into(), first.into());
    }
    (first.into(), rest.into())
}
fn build_stats(run: &Run, group: Group, zh: bool) -> Option<String> {
    let rules = content::Rules {
        construction: run.construction(),
        ..Default::default()
    };
    match group {
        Group::Solid => {
            let profile =
                content::skill_profile(content::Skill::LightSlingshot, rules).projectile?;
            let [_, damage, mana] = profile.direct_reward.percent;
            Some(format_text(
                zh,
                "rogue.build.stats.solid",
                &[&damage.to_string(), &mana.to_string()],
            ))
        }
        Group::Blast => {
            let profile =
                content::skill_profile(content::Skill::HeavySlingshot, rules).projectile?;
            Some(if let Some(blast) = profile.explosion {
                let [hp, damage, mana] = blast.reward.percent;
                format_text(
                    zh,
                    "rogue.build.stats.blast",
                    &[
                        &format!("{:.2}", blast.radius),
                        &damage.to_string(),
                        &hp.to_string(),
                        &mana.to_string(),
                    ],
                )
            } else {
                tr_key(zh, "rogue.build.stats.blast_locked").into()
            })
        }
        Group::Healing | Group::Mana => {
            let (healing, _, mana) =
                content::turn_end_rewards(content::SLINGSHOT_USER, run.hp, 0, rules).totals();
            let (key, amount, cap) = if group == Group::Healing {
                (
                    "rogue.build.stats.healing",
                    healing,
                    content::health_cap_in(content::SLINGSHOT_USER, rules),
                )
            } else {
                (
                    "rogue.build.stats.mana",
                    mana,
                    content::mana_cap_in(content::SLINGSHOT_USER, rules),
                )
            };
            Some(format_text(
                zh,
                key,
                &[&amount.to_string(), &cap.to_string()],
            ))
        }
        _ => None,
    }
}
fn bounty_label(b: &content::roguelike::Bounty) -> Option<&'static str> {
    if b.is_final_boss() {
        Some("rogue.boss")
    } else if b.kind == BountyKind::Boss {
        Some("rogue.chapter_boss")
    } else if b.kind == BountyKind::Elite {
        Some("rogue.elite")
    } else {
        None
    }
}
fn draw_build_icon(group: Group, at: Vec2, size: f32, tiles: &[Texture2D; 7]) {
    let area = rect(at.x - size / 2., at.y - size / 2., size, size);
    match group {
        Group::Solid => {
            crate::slingshot_art::draw(content::Skill::LightSlingshot, area, Vec2::ZERO)
        }
        Group::Blast => {
            crate::slingshot_art::draw(content::Skill::HeavySlingshot, area, Vec2::ZERO)
        }
        _ => {
            let tile = match group {
                Group::Healing => 1,
                Group::Mana => 3,
                Group::Cross(_) => 6,
                _ => 0,
            };
            draw_texture_ex(
                &tiles[tile],
                area.x,
                area.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(size, size)),
                    ..Default::default()
                },
            );
        }
    }
}

fn draw_evolution_diagram(evolution: Evolution, origin: Vec2, accent: Color) {
    const STEP: f32 = 27.;
    let path = [(0_i32, 3_i32), (1, 2), (2, 2), (3, 1), (4, 0), (5, 0)];
    let blast = (3_i32, 2_i32);
    let position = |x: i32, y: i32| origin + vec2(x as f32 * STEP, y as f32 * STEP);
    for y in 0..4 {
        for x in 0..6 {
            let at = position(x, y);
            let distance = (x - blast.0).pow(2) + (y - blast.1).pow(2);
            let (core, affected) = match evolution {
                Evolution::Solid => (
                    path.contains(&(x, y)),
                    path.iter()
                        .any(|&(hx, hy)| (x - hx).abs() + (y - hy).abs() == 1),
                ),
                Evolution::Blast => (distance <= 1, distance <= 5),
            };
            fill(
                rect(at.x, at.y, STEP - 3., STEP - 3.),
                if core {
                    blend(PANEL, accent, 0.60)
                } else if affected {
                    blend(PANEL, accent, 0.21)
                } else {
                    PANEL
                },
            );
        }
    }
    match evolution {
        Evolution::Solid => {
            for edge in path.windows(2) {
                let offset = vec2((STEP - 3.) / 2., (STEP - 3.) / 2.);
                let from = position(edge[0].0, edge[0].1) + offset;
                let to = position(edge[1].0, edge[1].1) + offset;
                draw_line(from.x, from.y, to.x, to.y, 2., accent);
            }
        }
        Evolution::Blast => {
            let at = position(blast.0, blast.1) + vec2(12., 12.);
            draw_circle_lines(at.x, at.y, 26., 1., tint(accent, 0.8));
            draw_circle_lines(at.x, at.y, 48., 2., accent);
            crate::slingshot_art::draw_ammo(at, 8., true);
        }
    }
}

const EVOLUTION_STEP: f32 = 26.;
const BUILD_OVERVIEW: Rect = Rect::new(64., 284., 324., 345.);

#[derive(Clone, Copy)]
struct EvolutionTrack {
    evolution: Evolution,
    start: Vec2,
}

impl EvolutionTrack {
    fn reward(run: &Run, offer: Offer, card: Rect) -> Option<Self> {
        let evolution = Evolution::ALL.into_iter().find(|evolution| {
            Group::from(evolution.tree()) == offer.group() && !run.evolved(*evolution)
        })?;
        Some(Self {
            evolution,
            start: vec2(card.x + 24., card.y + 265.),
        })
    }

    fn goal(self) -> Vec2 {
        vec2(
            self.start.x + f32::from(EVOLUTION_REQUIREMENT) * EVOLUTION_STEP,
            self.start.y,
        )
    }

    fn goal_hit(self, pointer: Vec2) -> bool {
        let goal = self.goal();
        rect(goal.x - 17., goal.y - 16., 34., 32.).contains(pointer)
    }

    fn draw(self, run: &Run, previews_gain: bool, pointer: Vec2) {
        let start = self.start;
        let evolution = self.evolution;
        let accent = group_color(evolution.tree().into());
        let active = run.evolved(evolution);
        let progress = if active {
            EVOLUTION_REQUIREMENT
        } else {
            run.evolution_progress(evolution)
        };
        let ready = progress >= EVOLUTION_REQUIREMENT;
        let goal = self.goal();
        let rail = blend(EDGE, MUTED, 0.22);
        fill(rect(start.x, start.y - 1., goal.x - start.x, 2.), rail);
        let reached = if ready {
            goal.x
        } else {
            start.x + f32::from(progress.saturating_sub(1)) * EVOLUTION_STEP
        };
        if reached > start.x {
            fill(rect(start.x, start.y - 1., reached - start.x, 2.), accent);
        }

        for i in 0..EVOLUTION_REQUIREMENT {
            let x = start.x + f32::from(i) * EVOLUTION_STEP - 6.;
            let y = start.y - 6.;
            let earned = i < progress;
            let preview = previews_gain && i == progress;
            fill(rect(x, y, 12., 12.), if earned { accent } else { INK });
            if !earned {
                outline(
                    x,
                    y,
                    12.,
                    12.,
                    if preview { 2. } else { 1. },
                    if preview { accent } else { rail },
                );
            }
        }

        let hovered = self.goal_hit(pointer);
        let ink = if active || ready || hovered {
            accent
        } else {
            blend(rail, accent, 0.52)
        };
        draw_poly(
            goal.x,
            goal.y,
            8,
            14.,
            22.5,
            blend(INK, accent, if active { 0.25 } else { 0.08 }),
        );
        draw_poly_lines(
            goal.x,
            goal.y,
            8,
            14.,
            22.5,
            if hovered { 2. } else { 1. },
            if ready || hovered { accent } else { rail },
        );
        draw_evolution_glyph(evolution, goal.round(), ink);
        if active {
            let badge = (goal + vec2(11., -10.)).round();
            fill(rect(badge.x - 4., badge.y - 4., 9., 9.), accent);
            draw_line(badge.x - 2., badge.y, badge.x, badge.y + 2., 1.5, INK);
            draw_line(badge.x, badge.y + 2., badge.x + 3., badge.y - 2., 1.5, INK);
        }
    }
}

fn draw_evolution_glyph(evolution: Evolution, at: Vec2, ink: Color) {
    match evolution {
        Evolution::Solid => {
            for direction in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                let tile = at + direction * 6.;
                fill(rect(tile.x - 1.5, tile.y - 1.5, 3., 3.), ink);
            }
            fill(rect(at.x - 2., at.y - 2., 4., 4.), ink);
        }
        Evolution::Blast => {
            draw_poly_lines(at.x, at.y, 8, 8., 22.5, 1.5, ink);
            draw_poly(at.x, at.y, 4, 3.5, 0., ink);
        }
    }
}

fn evolution_shop_card(index: usize) -> Rect {
    rect(64., 247. + index as f32 * 132., 405., 112.)
}

fn shop_evolution_track(evolution: Evolution, area: Rect) -> EvolutionTrack {
    EvolutionTrack {
        evolution,
        start: vec2(area.x + 20., area.y + 45.),
    }
}

fn build_evolution_track(evolution: Evolution) -> EvolutionTrack {
    EvolutionTrack {
        evolution,
        start: vec2(BUILD_OVERVIEW.x + 24., BUILD_OVERVIEW.y + 245.),
    }
}

fn draw_upgrade_mark(evolution: Evolution, at: Vec2, radius: f32, accent: Color) {
    draw_poly(at.x, at.y, 8, radius, 22.5, tint(INK, accent.a));
    draw_poly_lines(at.x, at.y, 8, radius, 22.5, 2., accent);
    let skill = match evolution {
        Evolution::Solid => content::Skill::LightSlingshot,
        Evolution::Blast => content::Skill::HeavySlingshot,
    };
    let size = radius * 1.63;
    crate::slingshot_art::draw(
        skill,
        rect(at.x - size / 2., at.y - size / 2., size, size),
        Vec2::ZERO,
    );
}
fn offer_title(offer: Offer, zh: bool) -> String {
    match offer {
        Offer::Perk(perk) => perk_name(perk, zh),
        Offer::Evolution(Evolution::Solid) => tr_key(zh, "rogue.evolution.solid").into(),
        Offer::Evolution(Evolution::Blast) => tr_key(zh, "rogue.evolution.blast").into(),
    }
}
fn offer_description(offer: Offer, zh: bool) -> String {
    match offer {
        Offer::Perk(perk) => description(perk, zh),
        Offer::Evolution(Evolution::Solid) => tr_key(zh, "rogue.evolution.solid.effect").into(),
        Offer::Evolution(Evolution::Blast) => tr_key(zh, "rogue.evolution.blast.effect").into(),
    }
}
fn keystone_labels(
    build: content::roguelike::Construction,
    zh: bool,
) -> impl Iterator<Item = &'static str> {
    let bits = build.keys();
    [
        (
            KEY_SOLID,
            if build.evolutions & KEY_SOLID != 0 {
                "rogue.evolution.solid"
            } else {
                "rogue.keystone.solid"
            },
        ),
        (
            KEY_BLAST,
            if build.evolutions & KEY_BLAST != 0 {
                "rogue.evolution.blast"
            } else {
                "rogue.keystone.blast"
            },
        ),
        (KEY_HEALING, "rogue.keystone.healing"),
        (KEY_MANA, "rogue.keystone.mana"),
    ]
    .into_iter()
    .filter_map(move |(bit, key)| (bits & bit != 0).then(|| tr_key(zh, key)))
}
fn keystone_summary(build: content::roguelike::Construction, zh: bool) -> String {
    keystone_labels(build, zh).collect::<Vec<_>>().join(" · ")
}
impl Session {
    pub(super) fn start_roguelike(&mut self) {
        self.start_roguelike_seed(rng::gen_range(1, u64::MAX));
    }
    pub(super) fn start_roguelike_seed(&mut self, seed: u64) {
        self.saved_rogue = None;
        self.rogue_save_text = None;
        self.rogue_save_failed = false;
        self.hero_id = content::SLINGSHOT_USER;
        self.rogue_upgrade = None;
        self.rogue_dialog = None;
        self.rogue_build_tab = 0;
        self.rogue = Some(Run::with_heat(
            seed,
            HEROES[self.hero_id].hp,
            self.rogue_heat,
        ));
        self.choosing = false;
        self.interface.panel = None;
        self.interface.opponent_step = false;
        self.paused = false;
        if let Some(audio) = &self.audio {
            audio.playing(false);
        }
        self.save_rogue_if_needed();
    }
    pub(super) fn continue_roguelike(&mut self) {
        let saved = self
            .saved_rogue
            .take()
            .or_else(|| super::rogue_save::read().and_then(|text| Run::from_save(&text)));
        let Some(run) = saved else {
            return;
        };
        self.hero_id = content::SLINGSHOT_USER;
        self.rogue_heat = run.heat;
        self.rogue_upgrade = None;
        self.rogue_dialog = None;
        self.rogue_build_tab = usize::from(run.firepower_focus() == Tree::Blast);
        self.rogue = Some(run);
        self.choosing = false;
        self.interface.panel = None;
        self.interface.opponent_step = false;
        self.paused = false;
        self.rogue_save_text = None;
    }
    pub(super) fn save_rogue_if_needed(&mut self) {
        if !self.rendering {
            return;
        }
        let Some(phase) = self.rogue.as_ref().map(|run| run.phase) else {
            return;
        };
        if phase == Phase::Battle {
            return;
        }
        if matches!(phase, Phase::Victory | Phase::Defeat) {
            return;
        }
        let text = self.rogue.as_ref().unwrap().to_save();
        if self.rogue_save_text.as_deref() == Some(text.as_str()) {
            return;
        }
        self.rogue_save_failed = !super::rogue_save::write(&text);
        self.rogue_save_text = Some(text);
        self.saved_rogue = self.rogue.clone();
    }
    fn clear_rogue_save(&mut self) {
        self.saved_rogue = None;
        self.rogue_save_text = None;
        self.rogue_save_failed = false;
        if self.rendering {
            super::rogue_save::clear();
        }
    }
    fn rogue_start_battle(&mut self, index: usize) {
        self.rogue_upgrade = None;
        let before = self.snapshot();
        let (bounty, build, enemy_build, hp, seed) = {
            let run = self.rogue.as_mut().unwrap();
            if run.phase != Phase::Route {
                return;
            }
            let Some(&bounty) = run.bounties.get(index) else {
                return;
            };
            run.bounty = Some(bounty);
            run.phase = Phase::Battle;
            (
                bounty,
                run.construction(),
                run.enemy_construction(bounty),
                entry_health(run, self.hero_id).0,
                run.battle_seed(),
            )
        };
        self.interface.opponent = Some(bounty.hero);
        self.difficulty = 1;
        rng::srand(seed);
        self.reset_battle();
        self.new_role_states[0].construction = build;
        self.new_role_states[1].construction = enemy_build;
        self.hp = hp;
        let (enemy_hp, _, enemy_mp) = enemy_intel(bounty, enemy_build);
        self.enemy = enemy_hp;
        let player_start = if build.keys() & KEY_MANA != 0 { 80 } else { 40 };
        self.mp = player_start.min(content::mana_cap_in(self.hero_id, self.rules(false)));
        self.enemy_mp = enemy_mp;
        self.note = "rogue.battle_note";
        self.console.event(
            "battle_start",
            "Selected hero and opponent",
            &before,
            &self.snapshot(),
        );
    }
    fn rogue_potion_block(&self, i: usize) -> Option<&'static str> {
        let Some(run) = self.rogue.as_ref().filter(|r| r.phase == Phase::Battle) else {
            return Some("rogue.potion.wait");
        };
        if run.potions.get(i).is_none_or(|&count| count == 0) {
            return Some("rogue.potion.empty");
        }
        if self.enemy_turn {
            return Some("rogue.potion.enemy_turn");
        }
        if self.paused
            || self.console.open
            || self.interface.panel.is_some()
            || self.hp <= 0
            || self.enemy <= 0
            || !self.pending.is_empty()
            || self.presentation.busy()
            || self.charge_damage.is_some()
        {
            return Some("rogue.potion.wait");
        }
        match i {
            0 => (self.hp >= content::health_cap_in(self.hero_id, self.rules(false)))
                .then_some("rogue.potion.hp_full"),
            1 => (self.mp >= content::mana_cap_in(self.hero_id, self.rules(false)))
                .then_some("rogue.potion.mp_full"),
            _ => (!content::skills(self.hero_id, self.awakened[0])
                .iter()
                .any(|s| self.cooldowns.remaining(0, *s) > 0))
            .then_some("rogue.potion.no_cooldown"),
        }
    }
    fn manual_potion_block(&self, i: usize) -> Option<&'static str> {
        self.rogue_potion_block(i)
            .or_else(|| self.hints_shown.then_some("rogue.potion.hints"))
    }

    fn apply_rogue_potion(&mut self, i: usize) {
        match i {
            0 | 1 => {
                let gains = if i == 0 {
                    (HEAL_POTION_AMOUNT, 0, 0)
                } else {
                    (0, 0, MANA_POTION_AMOUNT)
                };
                self.apply_batch_rewards_for(
                    content::RewardBatch::gains(gains, 0, content::EventSource::Unspecified),
                    false,
                );
            }
            _ => self.cooldowns.0[0].fill(0),
        }
    }

    fn rogue_potion(&mut self, i: usize) -> bool {
        if self.rogue_potion_block(i).is_some() {
            return false;
        }
        let before = self.snapshot();
        self.console.checkpoint(before.clone());
        self.apply_rogue_potion(i);
        self.rogue.as_mut().unwrap().potions[i] -= 1;
        self.console
            .event("rogue_potion", &i.to_string(), &before, &self.snapshot());
        self.plan_cache = None;
        self.hint_cache = None;
        self.projectile_preview = None;
        true
    }
    pub(super) fn request_selection(&mut self) {
        if self.rogue.is_some() {
            self.open_rogue_dialog(DialogAction::Leave);
        } else {
            self.enter_selection();
            self.paused = false;
        }
    }

    pub(super) fn request_rogue_start(&mut self, start: RunStart) {
        let has_progress = match &self.rogue {
            Some(run) => !matches!(run.phase, Phase::Victory | Phase::Defeat),
            None => self.saved_rogue.is_some(),
        };
        if has_progress {
            self.open_rogue_dialog(DialogAction::Replace(start));
        } else {
            self.begin_run(start);
        }
    }

    fn begin_run(&mut self, start: RunStart) {
        match start {
            RunStart::Random => self.start_roguelike(),
            RunStart::Daily => self.start_roguelike_seed(daily_seed()),
        }
    }

    fn open_rogue_dialog(&mut self, action: DialogAction) {
        self.rogue_dialog = Some(RogueDialog::new(action));
        if let Some(audio) = &self.audio {
            audio.stop_speech();
        }
    }

    fn finish_rogue_dialog(&mut self, confirm: bool) {
        let Some(dialog) = self.rogue_dialog.take() else {
            return;
        };
        if confirm {
            match dialog.action {
                DialogAction::Leave => {
                    self.save_rogue_if_needed();
                    self.enter_selection();
                    self.paused = false;
                }
                DialogAction::Replace(start) => self.begin_run(start),
            }
        }
    }

    pub(super) fn rogue_dialog_input(&mut self, frame: &mut Frame) -> bool {
        let Some(dialog) = &mut self.rogue_dialog else {
            return false;
        };
        if frame.key(KeyCode::Escape) || frame.clicked(MouseButton::Right) {
            self.finish_rogue_dialog(false);
        } else if frame.clicked(MouseButton::Left) {
            if let Some(confirm) = [false, true]
                .into_iter()
                .find(|&confirm| RogueDialog::button(confirm).contains(frame.pointer))
            {
                self.finish_rogue_dialog(confirm);
            }
        } else if frame.key(KeyCode::Tab) {
            dialog.confirm_focused = !dialog.confirm_focused;
        } else if frame.key(KeyCode::Left) {
            dialog.confirm_focused = false;
        } else if frame.key(KeyCode::Right) {
            dialog.confirm_focused = true;
        } else if frame.key(KeyCode::Enter) || frame.key(KeyCode::KpEnter) {
            let confirm = dialog.confirm_focused;
            self.finish_rogue_dialog(confirm);
        }
        frame.ui_consumed = true;
        frame.block_input = true;
        true
    }

    pub(super) fn draw_rogue_dialog(&self, pointer: Vec2) {
        let Some(dialog) = self.rogue_dialog else {
            return;
        };
        let (title, message, cancel, confirm) = match dialog.action {
            DialogAction::Leave => {
                let message = match (
                    self.rogue.as_ref().map(|run| run.phase),
                    self.rogue_save_failed,
                ) {
                    (Some(Phase::Victory | Phase::Defeat), _) => "rogue.exit.finished",
                    (Some(Phase::Battle), true) => "rogue.exit.battle_unsaved",
                    (_, true) => "rogue.exit.unsaved",
                    (Some(Phase::Battle), false) => "rogue.exit.battle",
                    (_, false) => "rogue.exit.saved",
                };
                ("rogue.exit.title", message, "rogue.exit.stay", "build.exit")
            }
            DialogAction::Replace(start) => (
                "rogue.replace.title",
                "rogue.replace.message",
                "rogue.replace.keep",
                match start {
                    RunStart::Random => "rogue.replace.new",
                    RunStart::Daily => "rogue.replace.daily",
                },
            ),
        };
        flush_labels();
        fill(ui::CANVAS, Color::new(0., 0., 0., 0.77));
        fill(DIALOG_PANEL, PANEL);
        outline(
            DIALOG_PANEL.x,
            DIALOG_PANEL.y,
            DIALOG_PANEL.w,
            DIALOG_PANEL.h,
            1.,
            EDGE,
        );
        let x = DIALOG_PANEL.x + 26.;
        label(tr_key(self.zh, title), x, DIALOG_PANEL.y + 45., 28., WHITE);
        flow_text(
            tr_key(self.zh, message),
            x,
            DIALOG_PANEL.y + 81.,
            DIALOG_PANEL.w - 52.,
            19.,
            MUTED,
        );
        primary(RogueDialog::button(false), tr_key(self.zh, cancel), pointer);
        control(
            RogueDialog::button(true),
            tr_key(self.zh, confirm),
            pointer,
            true,
            DANGER,
            false,
        );
        let focus = RogueDialog::button(dialog.confirm_focused);
        outline(
            focus.x - 3.,
            focus.y - 3.,
            focus.w + 6.,
            focus.h + 6.,
            1.,
            if dialog.confirm_focused {
                DANGER
            } else {
                BRASS
            },
        );
    }

    fn rogue_escape(&mut self) {
        if self.rogue_upgrade.take().is_some() {
            return;
        }
        if let Some(run) = &mut self.rogue {
            match run.phase {
                Phase::Build => run.next_route(),
                Phase::Shop => {
                    run.leave_shop();
                }
                _ => {}
            }
        }
    }

    pub(super) fn roguelike_frame(&mut self, frame: &mut Frame) -> bool {
        if self.rogue.is_none() {
            return false;
        }
        if self.choosing {
            self.rogue = None;
            return false;
        }
        if self.rogue.as_ref().unwrap().phase == Phase::Battle {
            if self.rogue_dialog.is_some() {
                return false;
            }
            if self.hp == 0 || self.enemy == 0 {
                let cap = content::health_cap_in(self.hero_id, self.rules(false));
                let run = self.rogue.as_mut().unwrap();
                if self.hp > 0 {
                    run.win(self.hp, cap, self.round);
                } else {
                    run.phase = Phase::Defeat;
                }
                if self
                    .rogue
                    .as_ref()
                    .is_some_and(|run| run.phase == Phase::Victory)
                {
                    let heat = self.rogue.as_ref().unwrap().heat;
                    self.rogue_heat = (heat + 1).min(5);
                    if self.rendering {
                        super::rogue_save::write_heat(self.rogue_heat);
                    }
                }
                if matches!(
                    self.rogue.as_ref().unwrap().phase,
                    Phase::Victory | Phase::Defeat
                ) {
                    self.clear_rogue_save();
                }
                if let Some(audio) = &self.audio {
                    audio.playing(false);
                }
                self.console.reset_history();
                frame.block_input = true;
            } else {
                if !self.paused
                    && !self.console.open
                    && self.interface.panel.is_none()
                    && frame.clicked(MouseButton::Left)
                {
                    if combat(0).contains(frame.pointer) {
                        self.rogue.as_mut().unwrap().auto ^= true;
                        frame.block_input = true;
                    }
                    if combat(1).contains(frame.pointer) {
                        self.interface.battle_speed = (self.interface.battle_speed + 1) % 3;
                        frame.block_input = true;
                    }
                    if combat(2).contains(frame.pointer) && self.rogue.as_ref().unwrap().auto {
                        self.rogue.as_mut().unwrap().auto_potions ^= true;
                        frame.block_input = true;
                    }
                    for i in 0..3 {
                        if potion_rect(i).contains(frame.pointer) {
                            if self.manual_potion_block(i).is_none() {
                                self.rogue_potion(i);
                            }
                            frame.block_input = true;
                        }
                    }
                }
                return false;
            }
        }
        if let Some(reveal) = &mut self.rogue_upgrade {
            reveal.age += frame.dt as f32;
            if reveal.age >= reveal.duration() {
                self.rogue_upgrade = None;
            }
        }
        if !frame.block_input && !self.console.open && self.interface.panel.is_none() {
            if frame.key(KeyCode::Escape) {
                self.rogue_escape();
            } else if self
                .rogue
                .as_ref()
                .is_some_and(|run| run.phase == Phase::Build)
                && (frame.key(KeyCode::Left) || frame.key(KeyCode::Right))
            {
                let step = if frame.key(KeyCode::Right) {
                    1
                } else {
                    BUILD_GROUPS.len() - 1
                };
                self.rogue_build_tab = (self.rogue_build_tab + step) % BUILD_GROUPS.len();
            } else if let Some(i) = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
                .into_iter()
                .position(|key| frame.key(key))
            {
                let run = self.rogue.as_ref().unwrap();
                if run.phase == Phase::Reward {
                    self.rogue_click(center(card(i)));
                    frame.block_input = true;
                }
            } else if frame.clicked(MouseButton::Left) {
                self.rogue_click(frame.pointer);
                // A contract click belongs to the interlude, even when it starts combat.
                frame.block_input = true;
            }
        }
        if self
            .rogue
            .as_ref()
            .is_some_and(|r| r.phase != Phase::Battle)
        {
            if self.rendering {
                self.draw_roguelike(frame);
            }
            return true;
        }
        false
    }
    fn reveal_upgrade(&mut self, offer: Offer, origin: Vec2) {
        self.rogue_upgrade = Some(UpgradeReveal {
            offer,
            origin,
            age: 0.,
            reduced_motion: super::rogue_save::reduced_motion(),
        });
        if let Some(audio) = &self.audio {
            if matches!(offer, Offer::Evolution(_)) {
                audio.portal();
            } else {
                audio.crush();
            }
        }
    }

    fn rogue_click(&mut self, p: Vec2) {
        if self.console.open || self.interface.panel.is_some() || self.rogue_dialog.is_some() {
            return;
        }
        if action(3).contains(p) {
            self.request_selection();
            return;
        }
        if self.rogue_upgrade.as_ref().is_some_and(|reveal| {
            matches!(reveal.offer, Offer::Evolution(_))
                && !reveal.reduced_motion
                && reveal.age < 0.76
        }) {
            // A follow-up click can dismiss the reveal without accepting an obscured bounty.
            self.rogue_upgrade = None;
            return;
        }
        let phase = self.rogue.as_ref().unwrap().phase;
        let run = self.rogue.as_mut().unwrap();
        match phase {
            Phase::Victory | Phase::Defeat => {
                if action(2).contains(p) {
                    self.start_roguelike();
                }
            }
            Phase::Reward => {
                if let Some(i) = (0..run.rewards.len()).find(|&i| card(i).contains(p)) {
                    if EvolutionTrack::reward(run, run.rewards[i], card(i))
                        .is_some_and(|track| track.goal_hit(p))
                    {
                        return;
                    }
                    if let Some(offer) = run.choose_reward(i) {
                        self.reveal_upgrade(offer, center(card(i)));
                    }
                } else if action(2).contains(p) {
                    run.skip_reward();
                }
            }
            Phase::Route => {
                let choice = run
                    .route_choices()
                    .into_iter()
                    .enumerate()
                    .find_map(|(column, choice)| choice.filter(|_| route_card(column).contains(p)));
                match choice {
                    Some(RouteChoice::Bounty(index)) => self.rogue_start_battle(index),
                    Some(RouteChoice::Shop) => {
                        run.open_shop();
                    }
                    Some(RouteChoice::Event) => {
                        run.open_event();
                    }
                    None if build_button().contains(p) => {
                        self.rogue_build_tab = usize::from(run.firepower_focus() == Tree::Blast);
                        run.phase = Phase::Build;
                    }
                    None => {}
                }
            }
            Phase::Event => {
                if let Some(i) = (0..2).find(|&i| event_option(i).contains(p)) {
                    if let Some(Some(perk)) = run.event_choice(i) {
                        self.reveal_upgrade(Offer::Perk(perk), center(event_option(i)));
                    }
                }
            }
            Phase::Shop => {
                if let Some(i) = (0..3).find(|&i| shop_offer(i).contains(p)) {
                    if let Some(perk) = run.buy(i) {
                        self.reveal_upgrade(Offer::Perk(perk), center(shop_offer(i)));
                    }
                } else if shop_reroll().contains(p) {
                    run.reroll_shop();
                } else if let Some(i) = (0..3).find(|&i| shop_potion(i).contains(p)) {
                    run.buy_potion(i);
                } else if action(2).contains(p) {
                    run.leave_shop();
                }
            }
            Phase::Build => {
                if action(2).contains(p) {
                    run.next_route();
                } else if let Some(i) = (0..BUILD_GROUPS.len()).find(|&i| build_tab(i).contains(p))
                {
                    self.rogue_build_tab = i;
                }
            }
            Phase::Battle => {}
        }
    }
    fn draw_roguelike(&self, frame: &Frame) {
        let Some(run) = &self.rogue else {
            return;
        };
        clear_background(INK);
        set_camera(&frame.cam);
        self.draw_rogue_header(run);
        fill(rect(64., 646., 910., 1.), EDGE);
        control(
            action(3),
            tr_key(self.zh, "build.exit"),
            frame.pointer,
            true,
            MUTED,
            false,
        );
        match run.phase {
            Phase::Reward => {
                label(tr_key(self.zh, "rogue.reward.title"), 64., 192., 24., GOLD);
                for (i, &offer) in run.rewards.iter().enumerate() {
                    self.draw_reward_card(run, offer, card(i), frame.pointer);
                }
                if let Some((contract, met)) = run.contract_result {
                    let text = crate::format_text(
                        self.zh,
                        if met {
                            "rogue.contract.done"
                        } else {
                            "rogue.contract.failed"
                        },
                        &[&contract.gold().to_string()],
                    );
                    label(&text, 64., 620., 18., if met { GOLD } else { LIGHTGRAY });
                }
                if let Some(rating) = run.rating {
                    label(
                        &crate::format_text(
                            self.zh,
                            "rogue.rating",
                            &[tr_key(self.zh, rating.key())],
                        ),
                        500.,
                        620.,
                        18.,
                        GOLD,
                    );
                }
                button(
                    action(2),
                    tr_key(self.zh, "rogue.reward.skip"),
                    frame.pointer,
                    true,
                );
            }
            Phase::Route => {
                label(tr_key(self.zh, "rogue.route"), 64., 192., 23., WHITE);
                for (column, choice) in run.route_choices().into_iter().enumerate() {
                    let r = route_card(column);
                    match choice {
                        Some(RouteChoice::Bounty(index)) => {
                            self.draw_bounty_card(run, &run.bounties[index], r, frame.pointer);
                        }
                        Some(RouteChoice::Shop) => self.draw_room_card(true, r, frame.pointer),
                        Some(RouteChoice::Event) => self.draw_room_card(false, r, frame.pointer),
                        None => {}
                    }
                }
                button(
                    build_button(),
                    tr_key(self.zh, "rogue.build.inspect"),
                    frame.pointer,
                    true,
                );
            }
            Phase::Event => {
                let Some(kind) = run.event else {
                    return;
                };
                label(tr_key(self.zh, kind.title()), 64., 200., 30., GOLD);
                flow_text(
                    tr_key(self.zh, "rogue.event.help"),
                    64.,
                    235.,
                    910.,
                    17.,
                    MUTED,
                );
                for i in 0..2 {
                    let r = event_option(i);
                    if let Some((outcome, enabled)) = run.event_outcome(i) {
                        self.draw_event_option(run, r, outcome, enabled, frame.pointer);
                    }
                }
            }
            Phase::Build => {
                self.draw_rogue_build(run, frame.pointer);
                primary(action(2), tr_key(self.zh, "rogue.back"), frame.pointer);
            }
            Phase::Shop => {
                self.draw_rogue_shop(run, frame.pointer);
                primary(
                    action(2),
                    tr_key(self.zh, "rogue.shop.leave"),
                    frame.pointer,
                );
            }
            Phase::Victory | Phase::Defeat => {
                label(
                    tr_key(
                        self.zh,
                        if run.phase == Phase::Victory {
                            "rogue.victory"
                        } else {
                            "rogue.defeat"
                        },
                    ),
                    64.,
                    285.,
                    38.,
                    GOLD,
                );
                paragraph(
                    tr_key(self.zh, "rogue.end.help"),
                    64.,
                    355.,
                    850.,
                    22.,
                    LIGHTGRAY,
                );
                if let Some(rating) = run.rating {
                    label(
                        &crate::format_text(
                            self.zh,
                            "rogue.rating",
                            &[tr_key(self.zh, rating.key())],
                        ),
                        64.,
                        420.,
                        24.,
                        GOLD,
                    );
                }
                label(
                    &crate::format_text(
                        self.zh,
                        "rogue.final_stats",
                        &[&run.seed.to_string(), &run.heat.to_string()],
                    ),
                    64.,
                    455.,
                    18.,
                    LIGHTGRAY,
                );
                let keys = keystone_summary(run.construction(), self.zh);
                if !keys.is_empty() {
                    label(
                        &crate::format_text(self.zh, "rogue.keystones", &[&keys]),
                        64.,
                        485.,
                        16.,
                        GOLD,
                    );
                }
                primary(action(2), tr_key(self.zh, "build.new"), frame.pointer);
            }
            Phase::Battle => {}
        }
        if self.rogue_upgrade.is_none()
            && self.rogue_dialog.is_none()
            && self.interface.panel.is_none()
            && !self.console.open
        {
            if let Some(track) = self.hovered_evolution_track(run, frame.pointer) {
                flush_labels();
                self.draw_evolution_hint(track);
                flush_labels();
            }
        }
        if let Some(reveal) = &self.rogue_upgrade {
            flush_labels();
            self.draw_upgrade_reveal(reveal);
            flush_labels();
        }
        self.interface
            .draw_top(true, self.muted, self.paused, frame.pointer, self.zh);
        self.interface
            .draw_panel(self.zh, self.muted, self.tiles(), frame.pointer);
        self.draw_rogue_dialog(frame.pointer);
        self.console.draw();
        flush_labels();
        set_default_camera();
    }
    fn draw_rogue_header(&self, run: &Run) {
        label(tr_key(self.zh, "rogue.title"), 64., 61., 32., WHITE);
        let hp = format_text(
            self.zh,
            "rogue.hp",
            &[&run.hp.to_string(), &run.hp_cap.to_string()],
        );
        label(&hp, 64., 98., 17., WHITE);
        let bar = rect(64., 105., 164., 5.);
        fill(bar, EDGE);
        let ratio = (run.hp as f32 / run.hp_cap.max(1) as f32).clamp(0., 1.);
        fill(
            rect(bar.x, bar.y, bar.w * ratio, bar.h),
            if ratio < 0.3 { ORANGE } else { GREEN },
        );
        label(
            &format_text(self.zh, "rogue.gold", &[&run.gold.to_string()]),
            251.,
            98.,
            17.,
            BRASS,
        );
        if run.phase == Phase::Route {
            let (hp, cap) = entry_health(run, self.hero_id);
            if (hp, cap) != (run.hp, run.hp_cap) {
                let text = format_text(
                    self.zh,
                    "rogue.entry_hp",
                    &[&hp.to_string(), &cap.to_string()],
                );
                Badge::Heal.draw(vec2(389., 92.), 1.5, true);
                label(&text, 405., 98., fit_size(&text, 15., 225.), GREEN);
            }
        }
        let chapter = (run.stage / CHAPTER_SIZE).min(LAYERS / CHAPTER_SIZE - 1);
        let detail = format_text(
            self.zh,
            "rogue.run_detail",
            &[&run.heat.to_string(), &run.seed.to_string()],
        );
        let detail_size = fit_size(&detail, 15., 320.);
        label(
            &detail,
            960. - label_width(&detail, detail_size),
            98.,
            detail_size,
            MUTED,
        );
        let chapter_label = format_text(self.zh, "rogue.chapter", &[&(chapter + 1).to_string()]);
        label(&chapter_label, 64., 146., 17., WHITE);
        for i in 0..CHAPTER_SIZE {
            let stage = chapter * CHAPTER_SIZE + i;
            let r = rect(186. + i as f32 * 132., 124., 126., 34.);
            let done = stage < run.stage;
            let current = stage == run.stage;
            let accent = if done {
                Color::from_rgba(147, 207, 163, 255)
            } else {
                BRASS
            };
            fill(
                r,
                blend(PANEL, accent, if current || done { 0.13 } else { 0. }),
            );
            if current {
                outline(r.x, r.y, r.w, r.h, 1., accent);
            } else if done {
                let x = r.x + 12.;
                let y = r.center().y;
                draw_line(x - 4., y, x - 1., y + 3., 2., accent);
                draw_line(x - 1., y + 3., x + 5., y - 4., 2., accent);
            }
            let key = if stage == LAYERS - 1 {
                "rogue.boss"
            } else if i == CHAPTER_SIZE - 1 {
                "rogue.chapter_boss"
            } else if i == 2 {
                "rogue.elite"
            } else {
                "rogue.encounter"
            };
            let name = format_text(self.zh, key, &[&(stage + 1).to_string()]);
            label_centered(
                &name,
                r.center().x + if done { 8. } else { 0. },
                r.y + 23.,
                fit_size(&name, 16., r.w - if done { 30. } else { 12. }),
                if current || done { accent } else { MUTED },
            );
        }
    }

    fn draw_event_option(
        &self,
        run: &Run,
        r: Rect,
        outcome: EventOutcome,
        enabled: bool,
        pointer: Vec2,
    ) {
        let (badge, key, detail) = match outcome {
            EventOutcome::Rest { hp, cap } => (
                Badge::Heal,
                if cap == run.hp_cap {
                    "rogue.event.action.heal"
                } else {
                    "rogue.event.action.cap"
                },
                format_text(
                    self.zh,
                    "rogue.event.preview.hp",
                    &[
                        &run.hp.to_string(),
                        &run.hp_cap.to_string(),
                        &hp.to_string(),
                        &cap.to_string(),
                    ],
                ),
            ),
            EventOutcome::Shrine { cost } => (
                Badge::Heal,
                "rogue.event.action.shrine",
                format_text(self.zh, "rogue.event.preview.shrine", &[&cost.to_string()]),
            ),
            EventOutcome::Gamble { cost, chance } => (
                Badge::Gold,
                "rogue.event.action.gamble",
                format_text(
                    self.zh,
                    "rogue.event.preview.gamble",
                    &[&cost.to_string(), &chance.to_string()],
                ),
            ),
            EventOutcome::Leave => {
                button(
                    r,
                    tr_key(self.zh, "rogue.event.action.leave"),
                    pointer,
                    true,
                );
                return;
            }
        };
        let detail = if matches!(
            outcome,
            EventOutcome::Shrine { .. } | EventOutcome::Gamble { .. }
        ) && !run.event_perks_available()
        {
            tr_key(self.zh, "rogue.event.no_upgrades")
        } else {
            &detail
        };
        surface(r, BRASS, enabled && r.contains(pointer), false);
        badge.draw(vec2(r.x + 43., r.y + 68.), 4., enabled);
        let title = tr_key(self.zh, key);
        let x = r.x + 81.;
        let width = r.w - 99.;
        label(
            title,
            x,
            r.y + 57.,
            fit_size(title, 22., width),
            if enabled { WHITE } else { MUTED },
        );
        label(
            detail,
            x,
            r.y + 91.,
            fit_size(detail, 18., width),
            if enabled { GOLD } else { MUTED },
        );
    }

    fn draw_bounty_card(&self, run: &Run, b: &Bounty, r: Rect, pointer: Vec2) {
        let hovered = r.contains(pointer);
        draw_route_card(r, hovered);
        hero_thumbnail(
            self.thumbs(),
            b.hero,
            rect(r.x + 13., r.y + 8., 54., 65.),
            WHITE,
        );
        let final_boss = b.is_final_boss();
        let hero = if final_boss {
            tr_key(self.zh, "rogue.renegade")
        } else if self.zh {
            HEROES[b.hero].zh
        } else {
            HEROES[b.hero].en
        };
        let (hp, cap, starting_mana) = enemy_intel(*b, run.enemy_construction(*b));
        let title_y = r.y + if bounty_label(b).is_some() { 35. } else { 48. };
        label(
            hero,
            r.x + 76.,
            title_y,
            fit_size(hero, 24., r.w - 92.),
            WHITE,
        );
        if let Some(key) = bounty_label(b) {
            label(tr_key(self.zh, key), r.x + 76., r.y + 60., 15., BRASS);
        }

        let x = r.x + 16.;
        let w = r.w - 32.;
        let intel = if b.hidden && !final_boss {
            tr_key(self.zh, "rogue.hidden").to_owned()
        } else {
            format_text(
                self.zh,
                "rogue.intel.final",
                &[&hp.to_string(), &cap.to_string()],
            )
        };
        label(&intel, x, r.y + 114., fit_size(&intel, 17., w), LIGHTGRAY);
        let gold = format_text(self.zh, "rogue.bounty", &[&b.gold.to_string()]);
        Badge::Gold.draw(vec2(x + 8., r.y + 139.), 1.5, true);
        label(
            &gold,
            x + 24.,
            r.y + 145.,
            fit_size(&gold, 16., w - 24.),
            BRASS,
        );

        let mut detail_y = r.y + 174.;
        if starting_mana > 0 {
            let mana = format_text(
                self.zh,
                "rogue.modifier.enemy_mana",
                &[&starting_mana.to_string()],
            );
            Badge::Mana.draw(vec2(x + 8., detail_y - 6.), 1.5, true);
            label(
                &mana,
                x + 24.,
                detail_y,
                fit_size(&mana, 16., w - 24.),
                SKYBLUE,
            );
            detail_y += 27.;
        }
        if let Some(contract) = b.contract {
            let (icon, threshold) = match contract {
                Contract::Swift => (Badge::Hourglass, Contract::SWIFT_ROUNDS.to_string()),
                Contract::Unscathed => (Badge::Heal, Contract::UNSCATHED_PERCENT.to_string()),
            };
            let text = format_text(
                self.zh,
                contract.description(),
                &[&contract.gold().to_string(), &threshold],
            );
            icon.draw(vec2(x + 8., detail_y - 6.), 1.5, true);
            flow_text(&text, x + 24., detail_y, w - 24., 15., LIGHTGRAY);
        }

        let reward = tr_key(
            self.zh,
            match b.tree {
                Tree::Solid => "rogue.tree.solid",
                Tree::Blast => "rogue.tree.blast",
                Tree::Healing => "rogue.tree.healing",
                Tree::Mana => "rogue.tree.mana",
            },
        );
        let accent = match b.tree {
            Tree::Solid => BRASS,
            Tree::Healing => Color::from_rgba(147, 207, 163, 255),
            tree => color(tree),
        };
        label(reward, x, r.y + 242., fit_size(reward, 16., w), accent);
        draw_route_action(r, tr_key(self.zh, "rogue.fight"), hovered);
    }

    fn draw_room_card(&self, is_shop: bool, r: Rect, pointer: Vec2) {
        let (title, help, action, accent) = if is_shop {
            ("rogue.shop.title", "rogue.room.shop", "rogue.shop", BRASS)
        } else {
            (
                "rogue.room.event_title",
                "rogue.room.event",
                "rogue.event",
                SKYBLUE,
            )
        };
        let hovered = r.contains(pointer);
        draw_route_card(r, hovered);
        let icon = vec2(r.x + 39., r.y + 40.);
        if is_shop {
            Badge::Gold.draw(icon, 3.5, true);
        } else {
            draw_poly_lines(icon.x, icon.y, 4, 18., 0., 2.5, accent);
            draw_poly(icon.x, icon.y, 4, 7., 0., accent);
        }
        let title = tr_key(self.zh, title);
        label(
            title,
            r.x + 76.,
            r.y + 48.,
            fit_size(title, 24., r.w - 92.),
            WHITE,
        );
        flow_text(
            tr_key(self.zh, help),
            r.x + 16.,
            r.y + 114.,
            r.w - 32.,
            17.,
            LIGHTGRAY,
        );
        draw_route_action(r, tr_key(self.zh, action), hovered);
    }

    fn hovered_evolution_track(&self, run: &Run, pointer: Vec2) -> Option<EvolutionTrack> {
        match run.phase {
            Phase::Reward => run
                .rewards
                .iter()
                .enumerate()
                .filter_map(|(i, &offer)| EvolutionTrack::reward(run, offer, card(i)))
                .find(|track| track.goal_hit(pointer)),
            Phase::Shop => Evolution::ALL
                .into_iter()
                .enumerate()
                .map(|(i, evolution)| shop_evolution_track(evolution, evolution_shop_card(i)))
                .find(|track| track.goal_hit(pointer)),
            Phase::Build => Evolution::ALL
                .into_iter()
                .find(|evolution| {
                    Group::from(evolution.tree()) == BUILD_GROUPS[self.rogue_build_tab]
                })
                .map(build_evolution_track)
                .filter(|track| track.goal_hit(pointer)),
            _ => None,
        }
    }

    fn draw_evolution_hint(&self, track: EvolutionTrack) {
        let goal = track.goal();
        let w = 332.;
        let x = (goal.x - w / 2.).clamp(64., 974. - w);
        let offer = Offer::Evolution(track.evolution);
        let accent = group_color(offer.group());
        let title = offer_title(offer, self.zh);
        let description = offer_description(offer, self.zh);
        let lines = wrap_label_text(&description, 17., w - 32.);
        let h = 52. + lines.len() as f32 * 21.;
        let panel = rect(x, goal.y - h - 24., w, h);
        let at = vec2(goal.x.clamp(x + 12., x + w - 12.), panel.bottom() - 1.);
        draw_triangle(
            at + vec2(-7., 0.),
            at + vec2(7., 0.),
            at + vec2(0., 8.),
            accent,
        );
        fill(panel, PANEL);
        outline(panel.x, panel.y, panel.w, panel.h, 1., accent);
        label(&title, x + 16., panel.y + 28., 21., accent);
        for (i, line) in lines.iter().enumerate() {
            label(line, x + 16., panel.y + 53. + i as f32 * 21., 17., WHITE);
        }
    }

    fn draw_reward_card(&self, run: &Run, offer: Offer, r: Rect, pointer: Vec2) {
        let group = offer.group();
        let accent = group_color(group);
        let evolution = Evolution::ALL
            .into_iter()
            .find(|e| Group::from(e.tree()) == group);
        let advanced = matches!(offer, Offer::Evolution(_));
        surface(r, accent, r.contains(pointer), advanced);
        let icon = vec2(center(r).x, r.y + 71.);
        if let Some(evolution) = evolution {
            draw_upgrade_mark(evolution, icon, if advanced { 55. } else { 46. }, accent);
        } else {
            let tiles = self.tiles();
            let tile = match group {
                Group::Healing => 1,
                Group::Mana => 3,
                Group::Cross(_) => 6,
                _ => 0,
            };
            draw_texture_ex(
                &tiles[tile],
                icon.x - 32.,
                icon.y - 32.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(64., 64.)),
                    ..Default::default()
                },
            );
        }
        let (title, summary, details) = match offer {
            Offer::Perk(perk) => {
                let (summary, details) = offered_perk_lines(run, perk, self.zh);
                (offered_perk_title(run, perk, self.zh), summary, details)
            }
            Offer::Evolution(_) => (
                offer_title(offer, self.zh),
                offer_description(offer, self.zh),
                String::new(),
            ),
        };
        label(
            &title,
            r.x + 18.,
            r.y + 150.,
            fit_size(&title, 25., r.w - 36.),
            WHITE,
        );
        let next_y = flow_text(&summary, r.x + 18., r.y + 181., r.w - 36., 17., WHITE);
        if !details.is_empty() {
            flow_text(&details, r.x + 18., next_y, r.w - 36., 16., MUTED);
        }
        if let Some(track) = EvolutionTrack::reward(run, offer, r) {
            track.draw(run, !advanced, pointer);
        }
        control(
            rect(r.x + 1., r.y + r.h - 46., r.w - 2., 45.),
            tr_key(
                self.zh,
                if advanced {
                    "rogue.evolution.take"
                } else {
                    "rogue.reward.take"
                },
            ),
            pointer,
            true,
            accent,
            true,
        );
    }

    fn draw_evolution_status(&self, run: &Run, evolution: Evolution, r: Rect, pointer: Vec2) {
        let offer = Offer::Evolution(evolution);
        let accent = group_color(offer.group());
        surface(r, accent, false, run.evolved(evolution));
        let title = offer_title(offer, self.zh);
        label(&title, r.x + 14., r.y + 23., 18., accent);
        shop_evolution_track(evolution, r).draw(run, false, pointer);
        flow_text(
            &offer_description(offer, self.zh),
            r.x + 14.,
            r.y + 67.,
            r.w - 28.,
            15.,
            MUTED,
        );
    }

    fn draw_rogue_build(&self, run: &Run, pointer: Vec2) {
        label(tr_key(self.zh, "rogue.build.title"), 64., 193., 26., WHITE);
        let group = BUILD_GROUPS[self.rogue_build_tab];
        for (i, &category) in BUILD_GROUPS.iter().enumerate() {
            let tab = build_tab(i);
            let accent = group_color(category);
            let active = i == self.rogue_build_tab;
            surface(tab, accent, tab.contains(pointer), active);
            draw_build_icon(
                category,
                vec2(tab.x + 21., center(tab).y),
                28.,
                self.tiles(),
            );
            let name = tr_key(self.zh, group_key(category));
            label(
                name,
                tab.x + 42.,
                tab.y + 30.,
                fit_size(name, 17., tab.w - 70.),
                if active { accent } else { WHITE },
            );
            let count = build_perks(run, category).count().to_string();
            label_centered(&count, tab.right() - 17., tab.y + 30., 15., MUTED);
        }

        self.draw_build_overview(run, group, BUILD_OVERVIEW, pointer);
        let list = rect(414., 284., 558., 345.);
        label(
            tr_key(self.zh, "rogue.build.owned"),
            list.x,
            list.y + 23.,
            22.,
            WHITE,
        );
        let stats = build_stats(run, group, self.zh);
        let header_height = if let Some(stats) = stats {
            let y = list.y + 42.;
            label(&stats, list.x, y, fit_size(&stats, 16., list.w), WHITE);
            54.
        } else {
            39.
        };
        let mut entries = build_perks(run, group).peekable();
        if entries.peek().is_none() {
            fill(rect(list.x, list.y + header_height, list.w, 1.), EDGE);
            label(
                tr_key(self.zh, "rogue.build.empty"),
                list.x,
                list.y + header_height + 29.,
                18.,
                MUTED,
            );
        }
        for (i, perk) in entries.enumerate() {
            let x = list.x;
            let y = list.y + header_height + i as f32 * 71.;
            fill(rect(x, y, list.w, 1.), EDGE);
            let origin = match perk.kind.group() {
                Group::Cross(0) => Some("rogue.build.cross.solid_blast"),
                Group::Cross(1) => Some("rogue.build.cross.blast_healing"),
                Group::Cross(2) => Some("rogue.build.cross.solid_mana"),
                Group::Cross(3) => Some("rogue.build.cross.healing_mana"),
                _ => None,
            };
            let title_width = if let Some(key) = origin {
                let text = tr_key(self.zh, key);
                label_centered(
                    text,
                    list.right() - 90.,
                    y + 24.,
                    fit_size(text, 15., 180.),
                    MUTED,
                );
                list.w - 196.
            } else {
                list.w
            };
            let name = perk_name(perk, self.zh);
            label(
                &name,
                x,
                y + 24.,
                fit_size(&name, 19., title_width),
                group_color(group),
            );
            let desc = perk_effect_text(perk.kind, None, run.perk_strength(perk.kind), self.zh);
            flow_text(&desc, x, y + 45., list.w, 16., MUTED);
        }
    }

    fn draw_build_overview(&self, run: &Run, group: Group, r: Rect, pointer: Vec2) {
        let accent = group_color(group);
        surface(r, accent, false, false);
        let x = r.x + 18.;
        let width = r.w - 36.;
        let illustration = rect(x, r.y + 16., width, 169.);
        fill(illustration, INK);
        let evolution = Evolution::ALL
            .into_iter()
            .find(|item| Group::from(item.tree()) == group);
        if let Some(evolution) = evolution {
            draw_build_icon(group, vec2(x + 48., r.y + 94.), 100., self.tiles());
            draw_evolution_diagram(evolution, vec2(x + 111., r.y + 42.), accent);
            let legend = tr_key(
                self.zh,
                match evolution {
                    Evolution::Solid => "rogue.build.solid_legend",
                    Evolution::Blast => "rogue.build.blast_legend",
                },
            );
            label_centered(
                legend,
                center(illustration).x,
                illustration.bottom() - 12.,
                fit_size(legend, 14., width - 16.),
                MUTED,
            );
            let title = offer_title(Offer::Evolution(evolution), self.zh);
            label(&title, x, r.y + 219., 26., accent);
            build_evolution_track(evolution).draw(run, false, pointer);
            flow_text(
                &offer_description(Offer::Evolution(evolution), self.zh),
                x,
                r.y + 275.,
                width,
                16.,
                MUTED,
            );
        } else {
            draw_build_icon(group, center(illustration), 112., self.tiles());
            label(
                tr_key(self.zh, group_key(group)),
                x,
                r.y + 219.,
                26.,
                accent,
            );
            let detail = tr_key(
                self.zh,
                match group {
                    Group::Healing => "rogue.build.healing",
                    Group::Mana => "rogue.build.mana",
                    Group::Neutral => "rogue.build.neutral",
                    _ => "rogue.build.cross",
                },
            );
            flow_text(detail, x, r.y + 251., width, 17., MUTED);
        }
    }

    fn draw_upgrade_reveal(&self, reveal: &UpgradeReveal) {
        let accent = group_color(reveal.offer.group());
        let t = reveal.age / reveal.duration();
        let fade = ((1. - t) * 3.5).clamp(0., 1.);
        let title = offer_title(reveal.offer, self.zh);
        if reveal.reduced_motion || matches!(reveal.offer, Offer::Perk(_)) {
            let banner = rect(565., 34., 317., 46.);
            fill(banner, tint(PANEL, fade));
            fill(
                rect(banner.x, banner.y + banner.h - 2., banner.w, 2.),
                tint(accent, fade),
            );
            let text = format_text(self.zh, "rogue.upgrade.acquired", &[&title]);
            label_centered(
                &text,
                center(banner).x,
                banner.y + 28.,
                fit_size(&text, 19., banner.w - 24.),
                tint(WHITE, fade),
            );
            if !reveal.reduced_motion {
                let origin = reveal.origin - vec2(0., 32.);
                for i in 0..14 {
                    let angle = i as f32 * 2.399_963;
                    let direction = Vec2::from_angle(angle);
                    let at =
                        (origin + direction * (24. + t * (78. + (i % 4) as f32 * 17.))).round();
                    fill(
                        rect(at.x, at.y, 3. + (i % 3) as f32, 3.),
                        tint(accent, fade * (1. - t)),
                    );
                }
            }
            return;
        }
        let Offer::Evolution(evolution) = reveal.offer else {
            return;
        };
        let focus = vec2(519., 332.);
        let arrive = (t / 0.25).clamp(0., 1.);
        let mark = (reveal.origin.lerp(focus, 1. - (1. - arrive).powi(3))).round();
        let burst = ((t - 0.18) / 0.82).clamp(0., 1.);
        fill(ui::CANVAS, tint(INK, fade * 0.88 * (t * 12.).min(1.)));
        if burst > 0. {
            for i in 0..38 {
                let angle = i as f32 * 2.399_963;
                let direction = Vec2::from_angle(angle);
                let velocity = 105. + ((i * 73) % 155) as f32;
                let distance = 18. + velocity * (1. - (1. - burst).powi(2));
                let at = (focus + direction * distance).round();
                let tail = at - direction * (7. + velocity * 0.12) * (1. - burst);
                let color = if i % 4 == 0 { WHITE } else { accent };
                draw_line(
                    tail.x,
                    tail.y,
                    at.x,
                    at.y,
                    2.,
                    tint(color, fade * (1. - burst)),
                );
                fill(rect(at.x, at.y, 3., 3.), tint(color, fade * (1. - burst)));
            }
            for i in 0..2 {
                let wave = (burst * 1.7 - i as f32 * 0.23).clamp(0., 1.);
                if wave > 0. && wave < 1. {
                    draw_poly_lines(
                        focus.x,
                        focus.y,
                        8,
                        37. + wave * 176.,
                        22.5,
                        2.,
                        tint(accent, (1. - wave) * fade * 0.7),
                    );
                }
            }
        }
        draw_upgrade_mark(
            evolution,
            mark,
            54. + (1. - burst) * 12.,
            tint(accent, fade),
        );
        if arrive > 0.65 {
            let alpha = ((arrive - 0.65) / 0.35) * fade;
            label_centered(&title, focus.x, 466., 37., tint(WHITE, alpha));
            let effect = offer_description(reveal.offer, self.zh);
            label_centered(
                &effect,
                focus.x,
                500.,
                fit_size(&effect, 18., 660.),
                tint(accent, alpha),
            );
        }
    }

    fn draw_perk_offer(&self, run: &Run, r: Rect, perk: Perk, pointer: Vec2) {
        let enabled = run.gold >= SHOP_PERK_PRICE;
        let title = format_text(
            self.zh,
            "rogue.price",
            &[
                &offered_perk_title(run, perk, self.zh),
                &SHOP_PERK_PRICE.to_string(),
            ],
        );
        let accent = group_color(perk.kind.group());
        surface(r, accent, enabled && r.contains(pointer), false);
        label(
            &title,
            r.x + 12.,
            r.y + 24.,
            fit_size(&title, 18., r.w - 24.),
            if enabled { accent } else { MUTED },
        );
        let (summary, details) = offered_perk_lines(run, perk, self.zh);
        for (i, line) in std::iter::once(summary.as_str())
            .chain(details.split('|').filter(|line| !line.is_empty()))
            .enumerate()
        {
            label(
                line,
                r.x + 12.,
                r.y + 46. + i as f32 * 19.,
                fit_size(line, 15., r.w - 24.),
                if enabled && i == 0 { WHITE } else { MUTED },
            );
        }
    }

    fn draw_rogue_shop(&self, run: &Run, pointer: Vec2) {
        for (i, evolution) in Evolution::ALL.into_iter().enumerate() {
            self.draw_evolution_status(run, evolution, evolution_shop_card(i), pointer);
        }
        label(tr_key(self.zh, "rogue.shop.title"), 512., 234., 23., WHITE);
        for i in 0..3 {
            let r = shop_offer(i);
            if let Some(perk) = run.shop.get(i).copied().flatten() {
                self.draw_perk_offer(run, r, perk, pointer);
            } else {
                button(r, tr_key(self.zh, "rogue.sold"), pointer, false);
            }
        }
        button(
            shop_reroll(),
            tr_key(self.zh, "rogue.shop.reroll"),
            pointer,
            run.can_reroll_shop(),
        );
        label(
            tr_key(self.zh, "rogue.shop.potions"),
            512.,
            521.,
            18.,
            WHITE,
        );
        let mut hover_detail = None;
        for (i, badge) in POTION_BADGES.into_iter().enumerate() {
            let r = shop_potion(i);
            let enabled = run.can_buy_potion(i);
            surface(r, BRASS, enabled && r.contains(pointer), false);
            badge.draw(vec2(r.x + 22., r.y + 25.), 3., enabled);
            Badge::Gold.draw(vec2(r.x + 53., r.y + 17.), 2., enabled);
            label(
                &SHOP_POTION_PRICE.to_string(),
                r.x + 67.,
                r.y + 22.,
                17.,
                if enabled { GOLD } else { MUTED },
            );
            let stock = format_text(
                self.zh,
                "rogue.potion.count",
                &[&run.potions[i].to_string()],
            );
            label(&stock, r.x + 47., r.y + 41., 14., MUTED);
            if r.contains(pointer) {
                hover_detail = Some((
                    potion_detail(self.zh, i),
                    if run.potions[i] == u8::MAX {
                        Some(tr_key(self.zh, "rogue.potion.stock_full"))
                    } else if !enabled {
                        Some(tr_key(self.zh, "rogue.shop.insufficient_gold"))
                    } else {
                        None
                    },
                ));
            }
        }
        if let Some((detail, reason)) = hover_detail {
            detail_panel(rect(512., 602., 444., 42.), &detail, reason);
        }
    }

    pub(super) fn draw_roguelike_battle(&self, frame: &Frame) {
        let Some(run) = &self.rogue else {
            return;
        };
        if run.phase != Phase::Battle {
            return;
        }
        button(
            combat(0),
            tr_key(
                self.zh,
                if run.auto && self.advanced_hints {
                    "rogue.auto.hints"
                } else if run.auto {
                    "rogue.auto.on"
                } else {
                    "rogue.auto.off"
                },
            ),
            frame.pointer,
            true,
        );
        button(
            combat(1),
            tr_key(
                self.zh,
                ["build.speed1", "build.speed4", "build.speed12"][self.interface.battle_speed],
            ),
            frame.pointer,
            true,
        );
        button(
            combat(2),
            tr_key(
                self.zh,
                if run.auto_potions {
                    "rogue.auto.potions.on"
                } else {
                    "rogue.auto.potions.off"
                },
            ),
            frame.pointer,
            run.auto && !self.paused && self.interface.panel.is_none(),
        );
        let progress = format_text(
            self.zh,
            "rogue.battle.progress",
            &[&(run.stage + 1).to_string(), &LAYERS.to_string()],
        );
        let size = 13.;
        label(
            &progress,
            ui::top(3).right() - label_width(&progress, size),
            79.,
            size,
            MUTED,
        );
        let build = self.rules(false).construction;
        if build.keys() != 0 {
            let panel = side_panel_rect(false);
            let x = panel.x + 12.;
            label(
                tr_key(self.zh, "rogue.keystones.title"),
                x,
                panel.y + panel.h - 78.,
                15.,
                BRASS,
            );
            for (i, text) in keystone_labels(build, self.zh).enumerate() {
                label(
                    text,
                    x,
                    panel.y + panel.h - 59. + i as f32 * 16.,
                    fit_size(text, 14., panel.w - 24.),
                    MUTED,
                );
            }
        }
        for (i, badge) in POTION_BADGES.into_iter().enumerate() {
            let r = potion_rect(i);
            let reason = self.manual_potion_block(i);
            let hovered = r.contains(frame.pointer);
            surface(r, BRASS, reason.is_none() && hovered, false);
            badge.draw(vec2(r.x + 20., r.y + 23.), 3., reason.is_none());
            let count = run.potions[i].to_string();
            label_centered(
                &count,
                r.x + 44.,
                r.y + 28.,
                fit_size(&count, 15., 22.),
                if reason.is_none() { WHITE } else { MUTED },
            );
            if hovered && self.interface.panel.is_none() && !self.console.open {
                detail_panel(
                    rect(256., 625., 512., 42.),
                    &potion_detail(self.zh, i),
                    reason.map(|key| tr_key(self.zh, key)),
                );
            }
        }
    }
}
impl Session {
    pub(super) fn roguelike_between_battles(&self) -> bool {
        self.rogue
            .as_ref()
            .is_some_and(|r| r.phase != Phase::Battle || self.hp == 0 || self.enemy == 0)
    }
    pub(super) fn roguelike_auto(&mut self, frame: &mut Frame) {
        if self
            .rogue
            .as_ref()
            .is_some_and(|r| r.phase == Phase::Battle && r.auto && !self.advanced_hints)
        {
            frame.block_input = true;
            if self.auto_command_ready() && self.rogue.as_ref().unwrap().auto_potions {
                let cap = content::health_cap_in(self.hero_id, self.rules(false));
                if self.hp * 100 < cap * 35 && self.rogue_potion(0) {
                    self.headless_auto_command(frame);
                    return;
                }
                if let Some((potion, action)) = self.rogue_potion_plan() {
                    if self.rogue_potion(potion) {
                        self.targeting = None;
                        action.inject(self, frame);
                        return;
                    }
                }
            }
            self.headless_auto_command(frame);
        }
    }

    fn rogue_potion_plan(&mut self) -> Option<(usize, PlanAction)> {
        let candidates = [1, 2]
            .into_iter()
            .filter(|&i| self.rogue_potion_block(i).is_none());
        let initial = self.snapshot();
        let rules = self.rules(false);
        let ready = |skill| {
            self.cooldowns.remaining(0, skill) == 0
                && content::payment_in(self.hero_id, self.hp, self.mp, skill, rules).is_some()
        };
        let mut best = None;
        for potion in candidates {
            if !content::skills(self.hero_id, self.awakened[0])
                .iter()
                .any(|&skill| {
                    if potion == 1 {
                        self.cooldowns.remaining(0, skill) == 0 && !ready(skill)
                    } else {
                        self.cooldowns.remaining(0, skill) > 0
                            && content::payment_in(self.hero_id, self.hp, self.mp, skill, rules)
                                .is_some()
                    }
                })
            {
                continue;
            }
            let mut model = Session::new_simulation();
            model.prepare_headless_batch();
            model.restore(initial.clone());
            model.apply_rogue_potion(potion);
            if content::skills(model.hero_id, model.awakened[0])
                .iter()
                .any(|&skill| {
                    !ready(skill)
                        && model.cooldowns.remaining(0, skill) == 0
                        && content::payment_in(
                            model.hero_id,
                            model.hp,
                            model.mp,
                            skill,
                            model.rules(false),
                        )
                        .is_some()
                })
            {
                if let Some(plan) = model.ranked_ai_plans(false).first() {
                    if let Some(step) = plan.steps.first() {
                        match step.action {
                            PlanAction::Cast(skill, _, _) | PlanAction::Shoot(skill, _)
                                if !ready(skill)
                                    && best.is_none_or(|(_, _, score)| plan.score > score) =>
                            {
                                best = Some((potion, step.action, plan.score));
                            }
                            _ => {}
                        }
                    }
                }
            }
            rng::restore(initial.rng_state);
        }
        let (potion, action, score) = best?;
        let plans = self.ranked_ai_plans(false);
        if plans.first().is_some_and(|plan| {
            score <= plan.score || plan.steps.last().is_some_and(|step| step.enemy_hp == 0)
        }) {
            return None;
        }
        Some((potion, action))
    }
    pub(super) fn battle_dt(&self, dt: f64) -> f64 {
        dt * ui::BATTLE_SPEEDS[self.interface.battle_speed]
    }
    pub(super) fn draw_roguelike_entry(&self, frame: &Frame) {
        let has_save = self.saved_rogue.is_some();
        fill(ROGUE_ENTRY, PANEL);
        outline(
            ROGUE_ENTRY.x,
            ROGUE_ENTRY.y,
            ROGUE_ENTRY.w,
            ROGUE_ENTRY.h,
            1.,
            EDGE,
        );
        label(
            tr_key(self.zh, "rogue.entry.title"),
            ROGUE_ENTRY.x + 12.,
            40.,
            22.,
            BRASS,
        );
        let layers = LAYERS.to_string();
        let detail = if let Some(run) = &self.saved_rogue {
            format_text(
                self.zh,
                "rogue.entry.saved",
                &[
                    &(run.stage.saturating_add(1).min(LAYERS)).to_string(),
                    &layers,
                ],
            )
        } else {
            format_text(self.zh, "rogue.entry.summary", &[&layers])
        };
        let detail_size = fit_size(&detail, 14., 148.);
        label(
            &detail,
            ROGUE_ENTRY.right() - 12. - label_width(&detail, detail_size),
            39.,
            detail_size,
            MUTED,
        );
        if has_save {
            primary(
                rogue_entry_button(0, true),
                tr_key(self.zh, "rogue.continue"),
                frame.pointer,
            );
        }
        control(
            rogue_entry_button(usize::from(has_save), has_save),
            tr_key(self.zh, "rogue.new"),
            frame.pointer,
            true,
            BRASS,
            false,
        );
        button(
            rogue_entry_button(usize::from(has_save) + 1, has_save),
            tr_key(self.zh, "rogue.daily"),
            frame.pointer,
            true,
        );
    }

    pub(super) fn rogue_entry_input(&mut self, frame: &Frame) -> bool {
        if self.interface.opponent_step {
            return false;
        }
        let has_save = self.saved_rogue.is_some();
        let new = usize::from(has_save);
        let clicked = |i| {
            frame.clicked(MouseButton::Left)
                && rogue_entry_button(i, has_save).contains(frame.pointer)
        };
        if has_save && (clicked(0) || frame.key(KeyCode::C)) {
            self.continue_roguelike();
        } else if clicked(new) || frame.key(KeyCode::B) {
            self.request_rogue_start(RunStart::Random);
        } else if clicked(new + 1) {
            self.request_rogue_start(RunStart::Daily);
        } else {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use content::roguelike::{Kind, Perk};
    fn setup() -> Session {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        let r = s.rogue.as_mut().unwrap();

        r.perks[0] = Some(Perk {
            kind: Kind::Radius,
            tier: 2,
        });
        r.next_route();
        s.rogue_start_battle(0);
        s
    }
    #[test]
    fn plan_hints_cancel_aim_and_suspend_auto_before_it_can_block_input() {
        let mut s = setup();
        s.rogue.as_mut().unwrap().auto = true;
        s.new_role_states[0].turn_start_done = true;
        s.targeting = Some(content::Skill::HeavySlingshot);
        s.projectile_aim = Some(Default::default());
        let before = s.snapshot().json();
        s.set_plan_hints(true);
        let mut frame = Frame::headless(0.01);
        s.roguelike_auto(&mut frame);
        assert!(!frame.block_input);
        assert!(frame.command_move.is_none() && frame.command_skill.is_none());
        assert!(s.targeting.is_none() && s.projectile_aim.is_none());
        assert!(s.hints_ready(&frame));
        assert_eq!(s.snapshot().json(), before);
        assert!(s.rogue.as_ref().unwrap().auto);
        s.set_plan_hints(false);
        s.roguelike_auto(&mut frame);
        assert!(frame.block_input);
        assert!(frame.command_move.is_some() || frame.command_skill.is_some());
    }
    #[test]
    fn perk_descriptions_resolve_every_placeholder_in_both_languages() {
        for kind in Kind::ALL {
            for tier in 1..=3 {
                for zh in [true, false] {
                    let text = description(Perk { kind, tier }, zh);
                    assert!(!text.contains('{'), "unresolved template: {text}");
                }
            }
        }
    }
    #[test]
    fn clicked_campaign_plan_replays_real_actions_with_potion_inventory() {
        for mana in [0, 160] {
            let mut s = setup();
            s.mp = mana;
            s.enemy = 500;
            s.new_role_states[0].turn_start_done = true;
            s.set_plan_hints(true);
            let saved = s.snapshot().json();
            let potions = s.rogue.as_ref().unwrap().potions;
            let ranked = s.ranked_ai_plans(false);
            let plan = ranked[0].clone();
            assert!(!plan.steps.is_empty());
            assert_eq!(s.snapshot().json(), saved);
            let rows = hints::plan_pages(&ranked);
            let card = rows[0][0].1;
            assert!(!s.queue_hint_plan_at(vec2(card.x - 10., card.y - 10.)));
            assert!(s.queue_hint_plan_at(vec2(card.x + 20., card.y + 20.)));
            let mut executed = 0;
            for _ in 0..4000 {
                let mut frame = Frame::headless(1. / 60.);
                s.tick(&mut frame);
                if frame.command_skill.is_some() || frame.command_move.is_some() {
                    executed += 1;
                }
                if s.hint_queue.is_empty()
                    && s.pending.is_empty()
                    && !s.presentation.busy()
                    && s.charge_damage.is_none()
                {
                    break;
                }
            }
            assert_eq!(
                executed,
                plan.steps.len(),
                "campaign rejected plan: {}",
                s.feedback
            );
            let last = plan.steps.last().unwrap();
            assert_eq!((s.hp, s.mp, s.enemy), (last.hp, last.mp, last.enemy_hp));
            assert_eq!(s.rogue.as_ref().unwrap().potions, potions);
        }
    }
    #[test]
    fn potion_effects_still_invalidate_queued_campaign_plans() {
        let mut s = setup();
        s.hp = 500;
        s.new_role_states[0].turn_start_done = true;
        let plan = s.ranked_ai_plans(false)[0].clone();
        assert!(s.rogue_potion(0));
        s.hint_queue = plan.steps.into();
        let before = s.snapshot().json();
        let mut frame = Frame::headless(0.01);
        s.drive_hint_queue(&mut frame);
        assert!(s.hint_queue.is_empty());
        assert!(frame.command_move.is_none() && frame.command_skill.is_none());
        assert_eq!(s.snapshot().json(), before);
    }
    #[test]
    fn normal_battle_does_not_enter_campaign_flow() {
        let mut s = Session::new_simulation();
        s.choosing = false;
        assert!(!s.roguelike_frame(&mut Frame::headless(0.)));
    }
    #[test]
    fn potions_respect_caps_turns_pending_effects_and_rollback() {
        let mut s = setup();
        s.hp = 600;
        s.mp = 150;
        let before = s.snapshot();
        assert!(s.rogue_potion(0));
        assert_eq!(s.hp, 650);
        assert_eq!(s.rogue.as_ref().unwrap().potions[0], 1);
        assert!(!s.rogue_potion(0));
        s.restore(before);
        assert_eq!(s.hp, 600);
        assert_eq!(s.rogue.as_ref().unwrap().potions[0], 2);
        assert!(s.rogue_potion(1));
        assert_eq!(s.mp, 160);
        s.enemy_turn = true;
        assert!(!s.rogue_potion(0));
        s.enemy_turn = false;
        s.pending = vec![(0, 0)];
        assert!(!s.rogue_potion(0));
        s.pending.clear();
        s.cooldowns.cast(1, content::Skill::HeavySlingshot);
        s.cooldowns.cast(0, content::Skill::HeavySlingshot);
        let enemy = s.cooldowns.0[1];
        assert!(s.rogue_potion(2));
        assert_eq!(s.cooldowns.0[1], enemy);
        assert_eq!(s.cooldowns.remaining(0, content::Skill::HeavySlingshot), 0);
    }
    #[test]
    fn auto_heals_only_when_enabled_and_potions_are_legal() {
        let mut s = setup();
        let run = s.rogue.as_mut().unwrap();
        run.auto = true;
        run.auto_potions = false;
        run.potions = [2, 0, 0];
        s.hp = 100;
        s.new_role_states[0].turn_start_done = true;
        let before = s.snapshot();
        s.roguelike_auto(&mut Frame::headless(0.));
        assert_eq!(s.hp, 100);
        s.rogue.as_mut().unwrap().auto_potions = true;
        s.enemy_turn = true;
        s.roguelike_auto(&mut Frame::headless(0.));
        assert_eq!(s.rogue.as_ref().unwrap().potions[0], 2);
        s.enemy_turn = false;
        let mut frame = Frame::headless(0.);
        s.roguelike_auto(&mut frame);
        assert_eq!(s.hp, 250);
        assert_eq!(s.rogue.as_ref().unwrap().potions[0], 1);
        assert!(frame.command_move.is_some() || frame.command_skill.is_some());
        s.restore(before);
        assert_eq!(s.hp, 100);
        assert_eq!(s.rogue.as_ref().unwrap().potions[0], 2);
    }

    #[test]
    fn auto_potion_preview_spends_only_for_the_skill_executed() {
        for potion in [1, 2] {
            let mut s = setup();
            s.start_roguelike_seed(42);
            let run = s.rogue.as_mut().unwrap();
            run.perks[0] = Some(Perk {
                kind: Kind::Radius,
                tier: 2,
            });
            run.bounties[0].modifier = BountyModifier::None;
            run.bounties[0].health = 180;
            run.auto = true;
            run.potions = if potion == 1 { [0, 1, 0] } else { [0, 0, 1] };
            s.rogue_start_battle(0);
            s.new_role_states[0].turn_start_done = true;
            if potion == 1 {
                s.mp = 0;
            } else {
                s.mp = content::mana_cap_in(s.hero_id, s.rules(false));
                for &skill in content::skills(s.hero_id, s.awakened[0]) {
                    s.cooldowns.0[0][skill.index()] = 2;
                }
            }
            let before = s.snapshot();
            let proposal = s.rogue_potion_plan();
            assert_eq!(before.json(), s.snapshot().json());
            assert_eq!(rng::state(), before.rng_state);
            let (chosen, action) = proposal.expect("potion should enable the preferred shot");
            assert_eq!(chosen, potion);
            let PlanAction::Shoot(skill, aim) = action else {
                panic!("expected an aimed shot");
            };
            let mut frame = Frame::headless(0.);
            s.roguelike_auto(&mut frame);
            assert_eq!(frame.command_skill, Some(skill));
            assert_eq!(frame.command_aim, Some(aim));
            assert_eq!(s.rogue.as_ref().unwrap().potions[potion], 0);
            assert!(s.cast_skill(&frame, Some(skill), false));
            assert!(
                s.mp < if potion == 1 {
                    MANA_POTION_AMOUNT
                } else {
                    before.mp
                }
            );
            s.restore(before);
            assert_eq!(s.rogue.as_ref().unwrap().potions[potion], 1);
        }
    }

    #[test]
    fn campaign_transition_uses_live_health_and_keeps_build_in_snapshot_ai_and_flight() {
        let mut s = setup();
        let initial = s.snapshot();
        let mirrored = s.ai_snapshot(true);
        assert_eq!(
            mirrored.new_role_states[1].construction,
            initial.new_role_states[0].construction
        );
        s.new_role_states[0].construction = Default::default();
        s.restore(initial);
        assert_eq!(s.rules(false).construction.perks[0].unwrap().tier, 2);
        for stage in 0..LAYERS {
            assert_eq!(s.rogue.as_ref().unwrap().wins, stage);
            s.hp = 321;
            s.enemy = 0;
            let mut frame = Frame::headless(0.);
            s.roguelike_frame(&mut frame);
            let run = s.rogue.as_mut().unwrap();
            let expected = if (stage + 1) % CHAPTER_SIZE == 0 && stage + 1 < LAYERS {
                580
            } else {
                418
            };
            assert_eq!(run.hp, expected);
            if stage < LAYERS - 1 {
                assert_eq!(run.phase, Phase::Reward);
                assert!(run.skip_reward());
                assert_eq!(run.phase, Phase::Route);
                s.rogue_start_battle(0);
                assert_eq!(s.hp, expected);
                assert_eq!(s.mp, 40);
            }
        }
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Victory);
    }
    #[test]
    fn continue_restores_a_saved_interlude_without_touching_battle_state() {
        let mut s = Session::new_simulation();
        let mut run = Run::new(91, 650);
        run.phase = Phase::Route;
        run.stage = 5;
        run.wins = 4;
        s.saved_rogue = Some(run);
        s.continue_roguelike();
        let restored = s.rogue.as_ref().unwrap();
        assert_eq!(restored.phase, Phase::Route);
        assert_eq!(restored.wins, 4);
        assert_eq!(restored.stage, 5);
        assert_eq!(s.hero_id, content::SLINGSHOT_USER);
    }
    #[test]
    fn elite_and_boss_contracts_carry_enemy_perks_and_modifiers() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();

            run.stage = 2;
            run.bounties.clear();
            run.next_route();
        }
        let elite = s.rogue.as_ref().unwrap().bounties[0];
        assert_eq!(elite.kind, BountyKind::Elite);
        s.rogue_start_battle(0);
        assert_eq!(s.enemy_id, elite.hero);
        let mut expected = [None; content::roguelike::PERK_CAPACITY];
        expected[..3].copy_from_slice(&elite.enemy_perks);
        assert_eq!(s.new_role_states[1].construction.perks, expected);
        assert_eq!(s.enemy_mp, 40);

        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();

            run.stage = 5;
            run.bounties.clear();
            run.next_route();
        }
        let boss = s.rogue.as_ref().unwrap().bounties[0];
        assert_eq!(boss.kind, BountyKind::Boss);
        assert_eq!(boss.modifier, BountyModifier::EnemyMana);
        s.rogue_start_battle(0);
        assert_eq!(s.enemy_id, boss.hero);
        assert_eq!(s.enemy_mp, 40);
        assert!(s.rogue_potion_block(0).is_some()); // Full health at the opening.
    }
    #[test]
    fn boss_route_click_uses_the_centered_card_hit_box() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();

            run.stage = 2;
            run.bounties.clear();
            run.next_route();
        }
        s.rogue_click(vec2(467., 225.));
        let run = s.rogue.as_ref().unwrap();
        assert_eq!(run.phase, Phase::Battle);
        assert_eq!(run.bounty.unwrap().kind, BountyKind::Elite);
    }
    #[test]
    fn debug_win_enters_the_normal_campaign_reward_screen() {
        let mut s = setup();
        s.pending.push((0, 0));
        s.action_done = true;
        s.paused = true;
        s.queue_headless_command("win".into());
        s.headless_step_command();
        assert_eq!(s.enemy, 0);
        assert!(s.pending.is_empty());
        assert!(s.game_over_logged);

        let mut frame = Frame::headless(0.);
        assert!(s.roguelike_frame(&mut frame));
        let run = s.rogue.as_ref().unwrap();
        assert_eq!(run.phase, Phase::Reward);
        assert_eq!(run.wins, 1);
        assert!(!run.rewards.is_empty());
    }

    #[test]
    fn rest_health_bonus_survives_saving_and_is_used_by_battle_and_debug_caps() {
        use content::roguelike::EventKind;
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike_seed(71);
        let run = s.rogue.as_mut().unwrap();
        let original_cap = run.hp_cap;
        run.phase = Phase::Event;
        run.event = Some(EventKind::Rest);
        assert!(run.event_choice(1).is_some());
        let mut previous_save: Vec<_> = run.to_save().lines().map(str::to_owned).collect();
        previous_save[0] = "v8".into();
        previous_save[3] = "0|0|0".into();
        let legacy = Run::from_save(&previous_save.join("\n")).unwrap();
        assert_eq!(legacy.construction().health, 0);

        s.rogue = Run::from_save(&run.to_save());
        s.rogue_start_battle(0);
        assert_eq!(s.hp, original_cap + 10);
        for (side, side_name, hero) in [(false, "player", s.hero_id), (true, "enemy", s.enemy_id)] {
            let rules = s.rules(side);
            let health_cap = content::health_cap_in(hero, rules);
            let mana_cap = content::mana_cap_in(hero, rules);
            for command in [
                format!("hp {side_name} 9999"),
                format!("mp {side_name} 9999"),
            ] {
                s.queue_headless_command(command);
                s.headless_step_command();
            }
            let (hp, mp) = if side {
                (s.enemy, s.enemy_mp)
            } else {
                (s.hp, s.mp)
            };
            assert_eq!((hp, mp), (health_cap, mana_cap));
        }
        assert_eq!(
            s.rogue
                .as_ref()
                .unwrap()
                .preview_construction(Perk {
                    kind: Kind::Vitality,
                    tier: 1
                })
                .health,
            10 + 25
        );
    }

    #[test]
    fn route_cards_commit_one_layer_and_hide_rooms_at_bosses() {
        let mut s = Session::new_simulation();
        s.start_roguelike_seed(71);
        s.rogue_click(center(route_card(0)));
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Shop);
        s.rogue_click(center(action(2)));
        assert_eq!(s.rogue.as_ref().unwrap().stage, 1);

        s.rogue_click(center(route_card(2)));
        let run = s.rogue.as_mut().unwrap();
        assert_eq!(run.phase, Phase::Event);
        run.event = Some(content::roguelike::EventKind::Rest);
        s.rogue_click(center(event_option(0)));
        assert_eq!(s.rogue.as_ref().unwrap().stage, 2);

        s.rogue_click(center(route_card(0)));
        s.rogue_escape();
        let run = s.rogue.as_mut().unwrap();
        assert_eq!((run.stage, run.wins, run.phase), (3, 0, Phase::Route));
        run.stage = CHAPTER_SIZE - 1;
        run.bounties.clear();
        run.next_route();
        s.rogue_click(center(route_card(0)));
        s.rogue_click(center(route_card(2)));
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Route);
        s.rogue_click(center(route_card(1)));
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Battle);
        let before = s.rogue.as_ref().unwrap().potions;
        s.enemy = 0;
        s.roguelike_frame(&mut Frame::headless(0.));
        let run = s.rogue.as_mut().unwrap();
        assert_eq!(
            (run.stage, run.wins, run.phase),
            (CHAPTER_SIZE, 1, Phase::Reward)
        );
        assert_eq!(run.potions, before);
        assert!(run.skip_reward());
        assert_eq!(run.phase, Phase::Route);
    }

    #[test]
    fn fallback_route_cards_start_the_bounty_shown_in_each_column() {
        for (seed, columns) in [(9, &[0, 1, 2][..]), (71, &[1, 2][..]), (123, &[0, 1][..])] {
            for &column in columns {
                let mut s = Session::new_simulation();
                s.start_roguelike_seed(seed);
                let run = s.rogue.as_ref().unwrap();
                let Some(RouteChoice::Bounty(index)) = run.route_choices()[column] else {
                    panic!("expected a bounty in column {column} for seed {seed}");
                };
                let expected = run.bounties[index];
                s.rogue_click(center(route_card(column)));
                let run = s.rogue.as_ref().unwrap();
                assert_eq!(run.phase, Phase::Battle);
                assert_eq!(run.bounty, Some(expected));
                assert_eq!(s.enemy_id, expected.hero);
            }
        }
    }

    #[test]
    fn campaign_exit_asks_first_and_escape_only_closes_the_build_view() {
        let mut s = Session::new_simulation();
        s.start_roguelike_seed(32);
        s.rogue.as_mut().unwrap().perks[0] = Some(Perk {
            kind: Kind::Radius,
            tier: 1,
        });
        s.rogue_escape();
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Route);
        assert!(!s.choosing);
        assert_eq!(s.rogue_dialog, None);

        s.rogue_click(center(build_button()));
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Build);
        assert_eq!(s.rogue_build_tab, 1);
        s.rogue_click(center(build_tab(2)));
        assert_eq!(s.rogue_build_tab, 2);
        s.rogue_escape();
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Route);

        s.rogue_click(center(action(3)));
        assert_eq!(s.rogue_dialog, Some(RogueDialog::new(DialogAction::Leave)));
        s.rogue_click(center(card(0)));
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Route);
        let mut frame = Frame::headless(0.);
        assert!(s.rogue_dialog_input(&mut frame));
        assert!(frame.block_input);
        s.finish_rogue_dialog(false);
        assert!(!s.choosing);
        s.request_selection();
        s.finish_rogue_dialog(true);
        assert!(s.choosing);
        assert!(s.rogue.is_none());
    }

    #[test]
    fn new_and_daily_runs_leave_the_checkpoint_alone_until_confirmed() {
        let mut s = Session::new_simulation();
        let mut saved = Run::new(32, HEROES[content::SLINGSHOT_USER].hp);
        saved.stage = 4;
        s.saved_rogue = Some(saved.clone());
        for start in [RunStart::Random, RunStart::Daily] {
            s.request_rogue_start(start);
            assert_eq!(
                s.rogue_dialog,
                Some(RogueDialog::new(DialogAction::Replace(start)))
            );
            assert!(s.rogue.is_none());
            assert_eq!(s.saved_rogue.as_ref(), Some(&saved));
            s.finish_rogue_dialog(false);
            assert_eq!(s.saved_rogue.as_ref(), Some(&saved));
        }

        s.request_rogue_start(RunStart::Daily);
        s.finish_rogue_dialog(true);
        let run = s.rogue.as_ref().unwrap();
        assert_eq!(run.seed, daily_seed());
        assert_eq!(run.stage, 0);
        assert!(s.saved_rogue.is_none());
    }

    #[test]
    fn restarting_an_active_run_requires_confirmation() {
        let mut s = Session::new_simulation();
        s.request_rogue_start(RunStart::Random);
        assert!(s.rogue_dialog.is_none());
        let before = s.rogue.clone();
        s.request_rogue_start(RunStart::Random);
        assert_eq!(s.rogue, before);
        assert_eq!(
            s.rogue_dialog,
            Some(RogueDialog::new(DialogAction::Replace(RunStart::Random)))
        );
        s.finish_rogue_dialog(false);
        assert_eq!(s.rogue, before);
    }

    #[test]
    fn reward_card_applies_immediately_and_evolution_reaches_the_next_battle() {
        let mut s = setup();
        for _ in 0..EVOLUTION_REQUIREMENT {
            s.enemy = 0;
            s.roguelike_frame(&mut Frame::headless(0.));
            let Offer::Perk(perk) = s.rogue.as_ref().unwrap().rewards[0] else {
                panic!("expected a perk")
            };
            s.rogue_click(center(card(0)));
            let run = s.rogue.as_ref().unwrap();
            assert_eq!(run.phase, Phase::Route);
            assert_eq!(run.rank(perk.kind), perk.tier);
            assert_eq!(s.rogue_upgrade.as_ref().unwrap().offer, Offer::Perk(perk));
            s.rogue_start_battle(0);
        }
        s.enemy = 0;
        s.roguelike_frame(&mut Frame::headless(0.));
        s.rogue_click(center(card(0)));
        assert_eq!(
            s.rogue_upgrade.as_ref().unwrap().offer,
            Offer::Evolution(Evolution::Blast)
        );
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Route);
        // An incidental second click dismisses the presentation and leaves the route intact.
        let target = center(route_card(1));
        s.rogue_click(target);
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Route);
        s.rogue_click(target);
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Battle);
        assert_ne!(s.rules(false).construction.evolutions & KEY_BLAST, 0);
        assert_ne!(
            s.ai_snapshot(true).new_role_states[1]
                .construction
                .evolutions
                & KEY_BLAST,
            0
        );
    }

    fn autoplay_rogue(seed: u64, route: Tree, max_battle_steps: usize) -> (bool, usize, i32) {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike_seed(seed);
        {
            let run = s.rogue.as_mut().unwrap();

            run.auto = true;
        }
        for _ in 0..400 {
            let phase = s.rogue.as_ref().unwrap().phase;
            match phase {
                Phase::Victory => return (true, s.rogue.as_ref().unwrap().stage, s.hp),
                Phase::Defeat => return (false, s.rogue.as_ref().unwrap().stage, 0),
                Phase::Reward => {
                    let run = s.rogue.as_mut().unwrap();
                    let choice = run
                        .rewards
                        .iter()
                        .position(|offer| offer.group() == Group::from(route))
                        .unwrap_or(0);
                    if run.choose_reward(choice).is_none() {
                        run.skip_reward();
                    }
                }
                Phase::Build => s.rogue.as_mut().unwrap().next_route(),
                Phase::Shop => {
                    let run = s.rogue.as_mut().unwrap();
                    let preferred = run.shop.iter().position(|perk| {
                        perk.is_some_and(|perk| perk.kind.group() == Group::from(route))
                    });
                    if let Some(i) = preferred {
                        run.buy(i);
                    }
                    for i in 0..3 {
                        run.buy(i);
                    }
                    while run.potions[0] < 2 && run.buy_potion(0) {}
                    run.leave_shop();
                }
                Phase::Route => {
                    let run = s.rogue.as_mut().unwrap();
                    if run.hp * 100 < run.hp_cap * 55 && run.open_event() {
                        continue;
                    }
                    if run.gold >= SHOP_PERK_PRICE && run.open_shop() {
                        continue;
                    }
                    s.rogue_start_battle(0);
                }
                Phase::Event => {
                    let run = s.rogue.as_mut().unwrap();
                    let option =
                        usize::from(run.event != Some(content::roguelike::EventKind::Rest));
                    run.event_choice(option);
                }
                Phase::Battle => {
                    let mut steps = 0;
                    while s
                        .rogue
                        .as_ref()
                        .is_some_and(|run| run.phase == Phase::Battle)
                    {
                        let mut frame = Frame::headless(1. / 60.);
                        if s.roguelike_frame(&mut frame) {
                            break;
                        }
                        s.tick(&mut frame);
                        steps += 1;
                        if steps > max_battle_steps {
                            panic!("battle did not finish for seed {seed}");
                        }
                    }
                }
            }
        }
        panic!("autoplay did not finish for seed {seed}");
    }
    #[test]
    #[ignore]
    fn rogue_autoplay_samples_clear_rate() {
        const SAMPLES: usize = 24;
        let first_seed = std::env::var("BATTLEBLOCKS_ROGUE_FIRST_SEED")
            .map(|value| value.parse::<u64>().expect("campaign seed"))
            .unwrap_or(23_001);
        const SAMPLES_PER_WORKER: usize = 6;
        for (route, wins) in std::thread::scope(|scope| {
            let mut workers = Vec::new();
            for route in [Tree::Solid, Tree::Blast] {
                for offset in (0..SAMPLES).step_by(SAMPLES_PER_WORKER) {
                    workers.push((route, scope.spawn(move || {
                        let first = first_seed + offset as u64;
                        (first..first + SAMPLES_PER_WORKER as u64)
                            .filter(|&seed| {
                                let (won, stage, hp) = autoplay_rogue(seed, route, 30_000);
                                println!(
                                    "ROGUE_AUTOPLAY route={route:?} seed={seed} won={won} stage={stage}/18 hp={hp}"
                                );
                                won
                            })
                            .count()
                    })));
                }
            }
            let mut wins = [0, 0];
            for (route, worker) in workers {
                wins[usize::from(route == Tree::Blast)] += worker.join().unwrap();
            }
            [Tree::Solid, Tree::Blast].into_iter().zip(wins)
        }) {
            println!("ROGUE_AUTOPLAY_CLEAR_RATE route={route:?} {wins}/{SAMPLES}");
            assert!(
                (SAMPLES * 30..=SAMPLES * 60).contains(&(wins * 100)),
                "{route:?} cleared {wins}/{SAMPLES}, expected 30%–60%"
            );
        }
    }
    #[test]
    fn campaign_opening_replays_after_loading_a_save() {
        fn opening(run: Run, prior_rng: u64) -> (board::Board, u64) {
            let mut s = Session::new_simulation();
            s.prepare_headless_batch();
            s.start_roguelike_seed(run.seed);
            s.rogue = Some(run);
            rng::srand(prior_rng);
            s.rogue_start_battle(0);
            (s.b, rng::state())
        }

        let mut run = Run::new(42, HEROES[content::SLINGSHOT_USER].hp);

        run.next_route();
        let expected = opening(run.clone(), 1);
        assert_eq!(
            opening(Run::from_save(&run.to_save()).unwrap(), 2),
            expected
        );

        let mut different_seed = run.clone();
        different_seed.seed += 1;
        assert_ne!(opening(different_seed, 1).0, expected.0);

        run.stage += 1;
        run.bounties.clear();
        run.next_route();
        assert_ne!(opening(run, 1).0, expected.0);
    }
    #[test]
    fn mana_keystone_starts_the_battle_with_eighty_mana() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();

            run.perks[0] = Some(Perk {
                kind: Kind::Reservoir,
                tier: 3,
            });
            run.next_route();
        }
        s.rogue_start_battle(0);
        assert_eq!(s.mp, 80);
    }
    #[test]
    fn final_boss_uses_the_seeded_enemy_build_and_slingshot() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();

            run.perks[0] = Some(Perk {
                kind: Kind::Radius,
                tier: 2,
            });
            run.stage = LAYERS - 1;
            run.bounties.clear();
            run.next_route();
        }
        let final_boss = s.rogue.as_ref().unwrap().bounties[0];
        assert_eq!(final_boss.hero, content::SLINGSHOT_USER);
        assert_eq!(final_boss.kind, BountyKind::Boss);
        let expected = s.rogue.as_ref().unwrap().enemy_construction(final_boss);
        s.rogue_start_battle(0);
        assert_eq!(s.enemy_id, content::SLINGSHOT_USER);
        assert_eq!(s.new_role_states[1].construction, expected);
        assert_eq!(
            s.ai_snapshot(true).new_role_states[0].construction,
            expected
        );
        assert_ne!(expected.perks, s.new_role_states[0].construction.perks);
        assert!(s.enemy > 0);
    }
    #[test]
    fn real_projectile_uses_equipped_perks_and_restores_payment_and_flight() {
        let mut s = setup();
        s.mp = 160;
        s.new_role_states[0].turn_start_done = true;
        let before = s.snapshot();
        let mut frame = Frame::headless(0.01);
        frame.command_skill = Some(content::Skill::HeavySlingshot);
        frame.command_aim = Some(content::projectile::Aim {
            angle_mdeg: 35000,
            power_permille: 1000,
            ammo: content::projectile::Ammo::Explosive,
        });
        s.tick(&mut frame);
        assert!(s.mp < 160);
        assert!(s.charge_damage.is_some());
        assert!(s.charge_damage.as_ref().unwrap().projectile.is_some());
        s.restore(before.clone());
        assert_eq!(s.mp, 160);
        assert_eq!(s.snapshot().json(), before.json());
    }
}
