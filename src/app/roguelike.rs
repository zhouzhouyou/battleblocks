use super::*;
use content::roguelike::{
    BountyKind, BountyModifier, Evolution, Group, Kind, Offer, Perk, PerkStrength, Phase, Run,
    Tree, CHAPTER_SIZE, ENCOUNTERS, EVOLUTION_REQUIREMENT, KEY_BLAST, KEY_HEALING, KEY_MANA,
    KEY_SOLID, SHOP_PERK_PRICE,
};
fn daily_seed() -> u64 {
    (macroquad::miniquad::date::now() as u64 / 86_400).max(1)
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}
const INK: Color = Color::from_rgba(15, 21, 31, 255);
const PANEL: Color = Color::from_rgba(23, 32, 45, 255);
const EDGE: Color = Color::from_rgba(55, 72, 92, 255);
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
const EXIT_PANEL: Rect = Rect::new(252., 236., 520., 242.);
const EXIT_DANGER: Color = Color::from_rgba(255, 153, 142, 255);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExitChoice {
    Stay,
    Leave,
}
impl ExitChoice {
    fn button(self) -> Rect {
        let x = match self {
            Self::Stay => EXIT_PANEL.x + 26.,
            Self::Leave => EXIT_PANEL.x + 266.,
        };
        rect(x, EXIT_PANEL.bottom() - 70., 228., 46.)
    }

    fn other(self) -> Self {
        match self {
            Self::Stay => Self::Leave,
            Self::Leave => Self::Stay,
        }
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
fn route_card(column: usize, row: usize) -> Rect {
    rect(
        64. + column as f32 * 310.,
        205. + row as f32 * 220.,
        290.,
        206.,
    )
}
fn route_card_action(card: Rect) -> Rect {
    rect(card.x + 1., card.bottom() - 33., card.w - 2., 32.)
}
fn bounty_card(i: usize, count: usize) -> Rect {
    route_card(if count == 1 { 1 } else { i }, 0)
}
fn room_card(is_shop: bool, bounty_count: usize) -> Rect {
    if bounty_count == 1 {
        route_card(if is_shop { 0 } else { 2 }, 0)
    } else {
        route_card(usize::from(!is_shop), 1)
    }
}
fn event_option(i: usize) -> Rect {
    rect(64. + i as f32 * 464., 288., 446., 140.)
}
fn build_button() -> Rect {
    rect(64., 654., 214., 44.)
}
const ROGUE_NEW: Rect = Rect::new(20., 580., 125., 34.);
const ROGUE_CONTINUE: Rect = Rect::new(151., 580., 95., 34.);
const ROGUE_DAILY: Rect = Rect::new(20., 540., 125., 34.);

fn potion_rect(i: usize) -> Rect {
    rect(265. + i as f32 * 165., 648., 155., 28.)
}
fn combat(i: usize) -> Rect {
    rect(265. + i as f32 * 145., 683., 138., 30.)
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
        self.clear_rogue_save();
        self.hero_id = content::SLINGSHOT_USER;
        self.rogue_upgrade = None;
        self.rogue_exit = None;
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
        self.rogue_exit = None;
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
            self.clear_rogue_save();
            return;
        }
        let text = self.rogue.as_ref().unwrap().to_save();
        if self.rogue_save_text.as_deref() == Some(text.as_str()) {
            return;
        }
        super::rogue_save::write(&text);
        self.rogue_save_text = Some(text);
        self.saved_rogue = self.rogue.clone();
    }
    fn clear_rogue_save(&mut self) {
        self.saved_rogue = None;
        self.rogue_save_text = None;
        if self.rendering {
            super::rogue_save::clear();
        }
    }
    fn rogue_start_battle(&mut self, index: usize) {
        self.rogue_upgrade = None;
        let (bounty, build, enemy_build, hp, cap, seed) = {
            let run = self.rogue.as_mut().unwrap();
            if run.phase != Phase::Route || index >= run.bounties.len() {
                return;
            }
            let bounty = run.bounties[index];
            run.bounty = Some(bounty);
            run.phase = Phase::Battle;
            (
                bounty,
                run.construction(),
                run.enemy_construction(bounty),
                run.hp,
                run.hp_cap,
                run.battle_seed(),
            )
        };
        self.interface.opponent = Some(bounty.hero);
        self.difficulty = 1;
        rng::srand(seed);
        self.reset_battle();
        self.new_role_states[0].construction = build;
        self.new_role_states[1].construction = enemy_build;
        let next_cap = content::health_cap_in(self.hero_id, self.rules(false));
        self.hp = (hp * next_cap / cap.max(1)).clamp(1, next_cap);
        self.enemy = content::health_cap_in(self.enemy_id, self.rules(true));
        let player_start = if build.keys() & KEY_MANA != 0 { 80 } else { 40 };
        self.mp = player_start.min(content::mana_cap_in(self.hero_id, self.rules(false)));
        let enemy_mana = self.new_role_states[1].construction.keys() & KEY_MANA != 0;
        self.enemy_mp = if enemy_mana {
            80.min(content::mana_cap_in(self.enemy_id, self.rules(true)))
        } else if bounty.modifier == BountyModifier::EnemyMana {
            40.min(content::mana_cap_in(self.enemy_id, self.rules(true)))
        } else {
            0
        };
        self.note = "rogue.battle_note";
    }
    fn rogue_potions_visible(&self) -> bool {
        let locked = self
            .rogue
            .as_ref()
            .and_then(|r| r.bounty)
            .is_some_and(|b| b.modifier == BountyModifier::NoPotions);
        !locked
            && !self.hints_shown
            && (self.targeting.is_some() || !board::hero_options(&self.b, self.hero_id).is_empty())
    }
    fn rogue_potion_available(&self, i: usize) -> bool {
        let run = self.rogue.as_ref().unwrap();
        if i >= 3
            || run.potions[i] == 0
            || run
                .bounty
                .is_some_and(|b| b.modifier == BountyModifier::NoPotions)
            || self.enemy_turn
            || self.hp <= 0
            || self.enemy <= 0
            || !self.pending.is_empty()
            || self.presentation.busy()
            || self.charge_damage.is_some()
        {
            return false;
        }
        match i {
            0 => self.hp < content::health_cap_in(self.hero_id, self.rules(false)),
            1 => self.mp < content::mana_cap_in(self.hero_id, self.rules(false)),
            _ => content::skills(self.hero_id, self.awakened[0])
                .iter()
                .any(|s| self.cooldowns.remaining(0, *s) > 0),
        }
    }
    fn rogue_potion(&mut self, i: usize) -> bool {
        if !self.rogue_potion_available(i) {
            return false;
        }
        let before = self.snapshot();
        self.console.checkpoint(before.clone());
        match i {
            0 | 1 => {
                self.apply_batch_rewards_for(
                    content::RewardBatch::gains(
                        if i == 0 { (150, 0, 0) } else { (0, 0, 60) },
                        0,
                        content::EventSource::Unspecified,
                    ),
                    false,
                );
            }
            _ => self.cooldowns.0[0].fill(0),
        };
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
            self.rogue_exit = Some(ExitChoice::Stay);
            if let Some(audio) = &self.audio {
                audio.stop_speech();
            }
        } else {
            self.enter_selection();
            self.paused = false;
        }
    }

    fn choose_rogue_exit(&mut self, choice: ExitChoice) {
        self.rogue_exit = None;
        if choice == ExitChoice::Leave {
            self.save_rogue_if_needed();
            self.enter_selection();
            self.paused = false;
        }
    }

    pub(super) fn rogue_exit_input(&mut self, frame: &mut Frame) -> bool {
        let Some(choice) = self.rogue_exit else {
            return false;
        };
        if frame.key(KeyCode::Escape) || frame.clicked(MouseButton::Right) {
            self.choose_rogue_exit(ExitChoice::Stay);
        } else if frame.clicked(MouseButton::Left) {
            for target in [ExitChoice::Stay, ExitChoice::Leave] {
                if target.button().contains(frame.pointer) {
                    self.choose_rogue_exit(target);
                    break;
                }
            }
        } else if frame.key(KeyCode::Tab) || frame.key(KeyCode::Left) || frame.key(KeyCode::Right) {
            self.rogue_exit = Some(choice.other());
        } else if frame.key(KeyCode::Enter) || frame.key(KeyCode::KpEnter) {
            self.choose_rogue_exit(choice);
        }
        frame.ui_consumed = true;
        frame.block_input = true;
        true
    }

    pub(super) fn draw_rogue_exit(&self, pointer: Vec2) {
        let Some(choice) = self.rogue_exit else {
            return;
        };
        let phase = self.rogue.as_ref().map(|run| run.phase);
        let message = match phase {
            Some(Phase::Battle) => "rogue.exit.battle",
            Some(Phase::Victory | Phase::Defeat) => "rogue.exit.finished",
            _ => "rogue.exit.saved",
        };
        flush_labels();
        fill(ui::CANVAS, Color::new(0., 0., 0., 0.77));
        fill(EXIT_PANEL, PANEL);
        outline(
            EXIT_PANEL.x,
            EXIT_PANEL.y,
            EXIT_PANEL.w,
            EXIT_PANEL.h,
            1.,
            EDGE,
        );
        let x = EXIT_PANEL.x + 26.;
        label(
            tr_key(self.zh, "rogue.exit.title"),
            x,
            EXIT_PANEL.y + 45.,
            28.,
            WHITE,
        );
        flow_text(
            tr_key(self.zh, message),
            x,
            EXIT_PANEL.y + 81.,
            EXIT_PANEL.w - 52.,
            19.,
            MUTED,
        );
        primary(
            ExitChoice::Stay.button(),
            tr_key(self.zh, "rogue.exit.stay"),
            pointer,
        );
        control(
            ExitChoice::Leave.button(),
            tr_key(self.zh, "build.exit"),
            pointer,
            true,
            EXIT_DANGER,
            false,
        );
        let focus = choice.button();
        outline(
            focus.x - 3.,
            focus.y - 3.,
            focus.w + 6.,
            focus.h + 6.,
            1.,
            if choice == ExitChoice::Stay {
                BRASS
            } else {
                EXIT_DANGER
            },
        );
    }

    fn rogue_escape(&mut self) {
        if self.rogue_upgrade.take().is_some() {
            return;
        }
        if let Some(run) = &mut self.rogue {
            if matches!(run.phase, Phase::Build | Phase::Shop) {
                run.next_route();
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
                self.console.reset_history();
                frame.block_input = true;
            } else {
                if !self.paused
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
                    for i in 0..3 {
                        if self.rogue_potions_visible() && potion_rect(i).contains(frame.pointer) {
                            self.rogue_potion(i);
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
        if self.console.open || self.interface.panel.is_some() || self.rogue_exit.is_some() {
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
                if let Some(i) = (0..run.bounties.len())
                    .find(|&i| bounty_card(i, run.bounties.len()).contains(p))
                {
                    self.rogue_start_battle(i);
                } else if room_card(true, run.bounties.len()).contains(p) {
                    run.open_shop();
                } else if room_card(false, run.bounties.len()).contains(p) {
                    run.open_event();
                } else if build_button().contains(p) {
                    self.rogue_build_tab = usize::from(run.firepower_focus() == Tree::Blast);
                    run.phase = Phase::Build;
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
                    run.next_route();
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
                let count = run.bounties.len();
                for (i, bounty) in run.bounties.iter().enumerate() {
                    self.draw_bounty_card(run, bounty, bounty_card(i, count), frame.pointer);
                }
                self.draw_room_card(
                    true,
                    run.can_open_shop(),
                    room_card(true, count),
                    frame.pointer,
                );
                self.draw_room_card(
                    false,
                    !run.room_used,
                    room_card(false, count),
                    frame.pointer,
                );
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
                    let text = tr_key(self.zh, kind.option(i));
                    control(
                        r,
                        text,
                        frame.pointer,
                        run.event_available(i),
                        BRASS,
                        i == 0,
                    );
                }
            }
            Phase::Build => {
                self.draw_rogue_build(run, frame.pointer);
                primary(action(2), tr_key(self.zh, "rogue.back"), frame.pointer);
            }
            Phase::Shop => {
                self.draw_rogue_shop(run, frame.pointer);
                primary(action(2), tr_key(self.zh, "rogue.back"), frame.pointer);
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
            && self.rogue_exit.is_none()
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
        self.draw_rogue_exit(frame.pointer);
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
        let chapter = (run.wins / CHAPTER_SIZE).min(ENCOUNTERS / CHAPTER_SIZE - 1);
        let detail = format_text(
            self.zh,
            "rogue.run_detail",
            &[&run.heat.to_string(), &run.seed.to_string()],
        );
        label(&detail, 423., 98., fit_size(&detail, 15., 522.), MUTED);
        let chapter_label = format_text(self.zh, "rogue.chapter", &[&(chapter + 1).to_string()]);
        label(&chapter_label, 64., 146., 17., WHITE);
        for i in 0..CHAPTER_SIZE {
            let stage = chapter * CHAPTER_SIZE + i;
            let r = rect(186. + i as f32 * 132., 124., 126., 34.);
            let (accent, done, current) = (
                if stage < run.wins { GREEN } else { BRASS },
                stage < run.wins,
                stage == run.wins,
            );
            fill(
                r,
                blend(PANEL, accent, if current || done { 0.14 } else { 0. }),
            );
            if current || done {
                fill(rect(r.x, r.y + r.h - 2., r.w, 2.), accent);
            }
            let key = if stage == ENCOUNTERS - 1 {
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
                r.x + r.w / 2.,
                r.y + 23.,
                fit_size(&name, 16., r.w - 12.),
                if current || done { accent } else { MUTED },
            );
        }
    }

    fn draw_bounty_card(&self, run: &Run, b: &content::roguelike::Bounty, r: Rect, pointer: Vec2) {
        let accent = color(b.tree);
        surface(r, accent, r.contains(pointer), false);
        fill(
            rect(r.x + 1., r.y + 1., r.w - 2., 80.),
            blend(PANEL, accent, 0.13),
        );
        hero_thumbnail(
            self.thumbs(),
            b.hero,
            rect(r.x + 13., r.y + 6., 54., 65.),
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
        let x = r.x + 75.;
        let hero_y = if let Some(key) = bounty_label(b) {
            label(tr_key(self.zh, key), x, r.y + 19., 13., accent);
            r.y + 43.
        } else {
            r.y + 34.
        };
        label(hero, x, hero_y, fit_size(hero, 23., r.w - 91.), WHITE);
        let gold = format_text(self.zh, "rogue.bounty", &[&b.gold.to_string()]);
        label(&gold, x, r.y + 66., fit_size(&gold, 16., r.w - 91.), BRASS);

        let intel = if final_boss {
            let rules = content::Rules {
                construction: run.enemy_construction(*b),
                ..Default::default()
            };
            format_text(
                self.zh,
                "rogue.intel.final",
                &[
                    &content::health_cap_in(b.hero, rules).to_string(),
                    &content::mana_cap_in(b.hero, rules).to_string(),
                ],
            )
        } else if b.hidden {
            tr_key(self.zh, "rogue.hidden").into()
        } else {
            format_text(
                self.zh,
                "rogue.intel",
                &[
                    &(HEROES[b.hero].hp * b.health as i32 / 100)
                        .max(1)
                        .to_string(),
                    &(HEROES[b.hero].mp * b.mana as i32 / 100).to_string(),
                ],
            )
        };
        let x = r.x + 16.;
        let w = r.w - 32.;
        let mut y = r.y + 103.;
        for line in intel.split('|') {
            label(line, x, y, fit_size(line, 16., w), WHITE);
            y += 16.;
        }
        for key in b
            .modifier
            .description()
            .into_iter()
            .chain(b.contract.map(|contract| contract.description()))
        {
            let text = tr_key(self.zh, key);
            label(text, x, y, fit_size(text, 15., w), ORANGE);
            y += 16.;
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
        label(reward, x, r.y + 165., fit_size(reward, 15., w), accent);
        control(
            route_card_action(r),
            tr_key(self.zh, "rogue.fight"),
            pointer,
            true,
            accent,
            true,
        );
    }

    fn draw_room_card(&self, is_shop: bool, enabled: bool, r: Rect, pointer: Vec2) {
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
        let accent = if enabled { accent } else { MUTED };
        surface(r, accent, enabled && r.contains(pointer), false);
        fill(
            rect(r.x + 1., r.y + 1., r.w - 2., 80.),
            blend(PANEL, accent, 0.13),
        );
        let icon = vec2(r.x + 40., r.y + 40.);
        if is_shop {
            draw_poly(icon.x, icon.y, 8, 18., 22.5, accent);
            draw_poly_lines(icon.x, icon.y, 8, 12., 22.5, 2., INK);
        } else {
            draw_poly_lines(icon.x, icon.y, 4, 18., 0., 2.5, accent);
            draw_poly(icon.x, icon.y, 4, 7., 0., accent);
        }
        let title = tr_key(self.zh, title);
        label(
            title,
            r.x + 75.,
            r.y + 48.,
            fit_size(title, 23., r.w - 91.),
            WHITE,
        );
        flow_text(
            tr_key(self.zh, help),
            r.x + 16.,
            r.y + 107.,
            r.w - 32.,
            16.,
            MUTED,
        );
        control(
            route_card_action(r),
            tr_key(
                self.zh,
                if enabled {
                    action
                } else {
                    "rogue.room.unavailable"
                },
            ),
            pointer,
            enabled,
            accent,
            true,
        );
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
        let (title, effect) = match offer {
            Offer::Perk(perk) => (
                offered_perk_title(run, perk, self.zh),
                offered_perk_effect(run, perk, self.zh),
            ),
            Offer::Evolution(_) => (
                offer_title(offer, self.zh),
                offer_description(offer, self.zh),
            ),
        };
        label(
            &title,
            r.x + 18.,
            r.y + 150.,
            fit_size(&title, 25., r.w - 36.),
            WHITE,
        );
        flow_text(&effect, r.x + 18., r.y + 181., r.w - 36., 17., MUTED);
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
        for (i, line) in offered_perk_effect(run, perk, self.zh)
            .split('|')
            .enumerate()
        {
            label(
                line,
                r.x + 12.,
                r.y + 46. + i as f32 * 19.,
                fit_size(line, 15., r.w - 24.),
                MUTED,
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
        for (i, key) in ["rogue.buy.hp", "rogue.buy.mp", "rogue.buy.cooldown"]
            .into_iter()
            .enumerate()
        {
            let r = shop_potion(i);
            let enabled = run.gold >= 20;
            surface(r, BRASS, enabled && r.contains(pointer), false);
            let text = tr_key(self.zh, key);
            let x = r.x + r.w / 2.;
            label_centered(
                text,
                x,
                r.y + 20.,
                fit_size(text, 16., r.w - 12.),
                if enabled { WHITE } else { MUTED },
            );
            let stock = format_text(self.zh, "rogue.shop.stock", &[&run.potions[i].to_string()]);
            label_centered(&stock, x, r.y + 39., 13., MUTED);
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
        label(
            &crate::format_text(
                self.zh,
                "rogue.battle.stage",
                &[&(run.wins + 1).to_string()],
            ),
            570.,
            704.,
            17.,
            GOLD,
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
        if self
            .rogue
            .as_ref()
            .and_then(|r| r.bounty)
            .is_some_and(|b| b.modifier == BountyModifier::NoPotions)
        {
            label(
                tr_key(self.zh, "rogue.potion.locked"),
                265.,
                660.,
                15.,
                ORANGE,
            );
        }
        if !self.rogue_potions_visible() {
            return;
        }
        for i in 0..3 {
            button(
                potion_rect(i),
                &crate::format_text(
                    self.zh,
                    [
                        "rogue.potion.hp",
                        "rogue.potion.mp",
                        "rogue.potion.cooldown",
                    ][i],
                    &[&run.potions[i].to_string()],
                ),
                frame.pointer,
                self.rogue_potion_available(i) && !self.paused && self.interface.panel.is_none(),
            );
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
            self.headless_auto_command(frame);
        }
    }
    pub(super) fn battle_dt(&self, dt: f64) -> f64 {
        dt * ui::BATTLE_SPEEDS[self.interface.battle_speed]
    }
    pub(super) fn draw_roguelike_entry(&self, frame: &Frame) {
        control(
            ROGUE_NEW,
            tr_key(self.zh, "rogue.new"),
            frame.pointer,
            true,
            BRASS,
            false,
        );
        if self.saved_rogue.is_some() {
            button(
                ROGUE_CONTINUE,
                tr_key(self.zh, "rogue.continue"),
                frame.pointer,
                true,
            );
        }
        button(
            ROGUE_DAILY,
            tr_key(self.zh, "rogue.daily"),
            frame.pointer,
            true,
        );
    }

    pub(super) fn daily_roguelike_requested(&mut self, frame: &Frame) -> bool {
        if !self.interface.opponent_step
            && frame.clicked(MouseButton::Left)
            && ROGUE_DAILY.contains(frame.pointer)
        {
            self.start_roguelike_seed(daily_seed());
            return true;
        }
        false
    }
    pub(super) fn roguelike_requested(&self, frame: &Frame) -> bool {
        !self.interface.opponent_step
            && (frame.key(KeyCode::B)
                || frame.clicked(MouseButton::Left) && ROGUE_NEW.contains(frame.pointer))
    }
    pub(super) fn continue_requested(&self, frame: &Frame) -> bool {
        self.saved_rogue.is_some()
            && !self.interface.opponent_step
            && (frame.key(KeyCode::C)
                || frame.clicked(MouseButton::Left) && ROGUE_CONTINUE.contains(frame.pointer))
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
        for stage in 0..ENCOUNTERS {
            assert_eq!(s.rogue.as_ref().unwrap().wins, stage);
            s.hp = 321;
            s.enemy = 0;
            let mut frame = Frame::headless(0.);
            s.roguelike_frame(&mut frame);
            let run = s.rogue.as_mut().unwrap();
            let expected = if (stage + 1) % CHAPTER_SIZE == 0 && stage + 1 < ENCOUNTERS {
                580
            } else {
                418
            };
            assert_eq!(run.hp, expected);
            if stage < ENCOUNTERS - 1 {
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
        run.wins = 4;
        s.saved_rogue = Some(run);
        s.continue_roguelike();
        let restored = s.rogue.as_ref().unwrap();
        assert_eq!(restored.phase, Phase::Route);
        assert_eq!(restored.wins, 4);
        assert_eq!(s.hero_id, content::SLINGSHOT_USER);
    }
    #[test]
    fn elite_and_boss_contracts_carry_enemy_perks_and_modifiers() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();

            run.wins = 2;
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

            run.wins = 5;
            run.bounties.clear();
            run.next_route();
        }
        let boss = s.rogue.as_ref().unwrap().bounties[0];
        assert_eq!(boss.kind, BountyKind::Boss);
        assert_eq!(boss.modifier, BountyModifier::EnemyMana);
        s.rogue_start_battle(0);
        assert_eq!(s.enemy_id, boss.hero);
        assert_eq!(s.enemy_mp, 40);
        assert!(s.rogue_potions_visible());
    }
    #[test]
    fn boss_route_click_uses_the_centered_card_hit_box() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();

            run.wins = 2;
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
        assert_eq!(s.rogue_exit, None);

        s.rogue_click(center(build_button()));
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Build);
        assert_eq!(s.rogue_build_tab, 1);
        s.rogue_click(center(build_tab(2)));
        assert_eq!(s.rogue_build_tab, 2);
        s.rogue_escape();
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Route);

        s.rogue_click(center(action(3)));
        assert_eq!(s.rogue_exit, Some(ExitChoice::Stay));
        s.rogue_click(center(card(0)));
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Route);
        let mut frame = Frame::headless(0.);
        assert!(s.rogue_exit_input(&mut frame));
        assert!(frame.block_input);
        s.choose_rogue_exit(ExitChoice::Stay);
        assert!(!s.choosing);
        s.request_selection();
        s.choose_rogue_exit(ExitChoice::Leave);
        assert!(s.choosing);
        assert!(s.rogue.is_none());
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
        let count = s.rogue.as_ref().unwrap().bounties.len();
        let target = center(bounty_card(0, count));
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
                Phase::Victory => return (true, s.rogue.as_ref().unwrap().wins, s.hp),
                Phase::Defeat => return (false, s.rogue.as_ref().unwrap().wins, 0),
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
                Phase::Build | Phase::Shop => {
                    s.rogue.as_mut().unwrap().next_route();
                }
                Phase::Route => {
                    let (hp, cap, gold, room_used) = {
                        let run = s.rogue.as_ref().unwrap();
                        (run.hp, run.hp_cap, run.gold, run.room_used)
                    };
                    if !room_used && hp * 100 < cap * 55 {
                        s.rogue.as_mut().unwrap().open_event();
                        let kind = s.rogue.as_ref().unwrap().event;
                        let choice = if kind == Some(content::roguelike::EventKind::Rest) {
                            0
                        } else {
                            1
                        };
                        s.rogue.as_mut().unwrap().event_choice(choice);
                    } else if !room_used && gold >= SHOP_PERK_PRICE {
                        s.rogue.as_mut().unwrap().open_shop();
                        let preferred = s.rogue.as_ref().unwrap().shop.iter().position(|perk| {
                            perk.is_some_and(|perk| perk.kind.group() == Group::from(route))
                        });
                        if let Some(i) = preferred {
                            s.rogue.as_mut().unwrap().buy(i);
                        }
                        for i in 0..3 {
                            s.rogue.as_mut().unwrap().buy(i);
                        }
                        while s.rogue.as_ref().unwrap().gold >= 20
                            && s.rogue.as_ref().unwrap().potions[0] < 2
                        {
                            s.rogue.as_mut().unwrap().buy_potion(0);
                        }
                        s.rogue.as_mut().unwrap().next_route();
                    }
                    if s.rogue.as_ref().unwrap().phase == Phase::Route {
                        s.rogue_start_battle(0);
                    }
                }
                Phase::Event => {
                    let kind = s.rogue.as_ref().unwrap().event;
                    let choice = match kind {
                        Some(content::roguelike::EventKind::Rest) => 0,
                        _ => 1,
                    };
                    s.rogue.as_mut().unwrap().event_choice(choice);
                    if s.rogue.as_ref().unwrap().phase == Phase::Route {
                        s.rogue_start_battle(0);
                    }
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
                        let cap = content::health_cap_in(s.hero_id, s.rules(false));
                        if !s.enemy_turn
                            && s.pending.is_empty()
                            && !s.presentation.busy()
                            && s.rogue.as_ref().unwrap().potions[0] > 0
                            && s.hp * 100 < cap * 35
                        {
                            s.rogue_potion(0);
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

        run.wins += 1;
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
            run.wins = ENCOUNTERS - 1;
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
