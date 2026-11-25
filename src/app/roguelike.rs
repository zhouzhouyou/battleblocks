use super::*;
use content::roguelike::{
    keystones, BountyKind, BountyModifier, Group, Perk, Phase, Run, Tree, CELLS, CHAPTER_SIZE,
    ENCOUNTERS, KEY_BLAST, KEY_HEALING, KEY_MANA, KEY_SOLID,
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
const TRAY_SLOTS: usize = 4;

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

fn cell(i: usize) -> Rect {
    rect(
        64. + (i % 4) as f32 * 101.,
        205. + (i / 4) as f32 * 94.,
        94.,
        86.,
    )
}
fn action(i: usize) -> Rect {
    rect(64. + i as f32 * 232., 654., 214., 44.)
}
fn card(i: usize) -> Rect {
    rect(64. + i as f32 * 310., 205., 290., 330.)
}
fn bounty_card(i: usize, count: usize) -> Rect {
    if count == 1 {
        rect(297., 205., 446., 330.)
    } else {
        card(i)
    }
}
fn event_option(i: usize) -> Rect {
    rect(64. + i as f32 * 464., 288., 446., 140.)
}
fn disc_button() -> Rect {
    rect(64., 603., 214., 38.)
}
const ROGUE_NEW: Rect = Rect::new(20., 580., 125., 34.);
const ROGUE_CONTINUE: Rect = Rect::new(151., 580., 95., 34.);

fn potion_rect(i: usize) -> Rect {
    rect(265. + i as f32 * 165., 648., 155., 28.)
}
fn combat(i: usize) -> Rect {
    rect(265. + i as f32 * 145., 683., 138., 30.)
}
fn tray_slot(i: usize) -> Rect {
    rect(512. + i as f32 * 113., 247., 106., 67.)
}
fn fusion_offer(i: usize) -> Rect {
    rect(512., 247. + i as f32 * 108., 444., 100.)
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

fn board_hit(p: Vec2) -> Option<usize> {
    (0..CELLS).find(|&i| cell(i).contains(p))
}

fn selected_perk(run: &Run) -> Option<usize> {
    run.selected
        .filter(|&i| run.board.get(i).is_some_and(Option::is_some))
}

fn can_rearrange(run: &Run) -> bool {
    run.free_moves > 0 || run.phase == Phase::Forge && run.gold >= run.move_cost()
}

fn fusion_preview(run: &Run, target: usize) -> Option<Vec<usize>> {
    if run.fusion.is_some() {
        return None;
    }
    let occupied = run.board.get(target)?.is_some();
    if (run.pending_fusion.is_some() || !run.tray.is_empty()) && occupied {
        return None;
    }
    if run.pending_fusion.is_none()
        && run.tray.is_empty()
        && (selected_perk(run).is_none_or(|source| source == target) || !can_rearrange(run))
    {
        return None;
    }
    let mut preview = run.clone();
    if preview.pending_fusion.is_some() {
        preview.place_fusion(target);
    } else if !preview.tray.is_empty() {
        preview.place(target);
    } else if let Some(source) = selected_perk(run) {
        preview.swap(source, target);
    }
    preview.fusion.map(|fusion| fusion.cells)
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

fn description(p: Perk, zh: bool) -> String {
    let n = p.power();
    crate::format_text(
        zh,
        p.kind.description(),
        &[
            &n.to_string(),
            &(n * 3).to_string(),
            &(n * 12).to_string(),
            &(n * 10).to_string(),
            &(n * 8).to_string(),
            &(n * 2).to_string(),
            &(n * 15).to_string(),
            &format!("{:.2}", n as f64 * 0.12),
            &format!("{:.1}", n as f64 * 3.5),
            &(n * 25).to_string(),
            &format!("{:.2}", n as f64 * 0.08),
        ],
    )
}
fn bounty_label(b: &content::roguelike::Bounty) -> Option<&'static str> {
    if b.kind == BountyKind::Boss && b.hero == content::SLINGSHOT_USER {
        Some("rogue.boss")
    } else if b.kind == BountyKind::Boss {
        Some("rogue.chapter_boss")
    } else if b.kind == BountyKind::Elite {
        Some("rogue.elite")
    } else {
        None
    }
}
fn keystone_labels(bits: u8, zh: bool) -> impl Iterator<Item = &'static str> {
    [
        (KEY_SOLID, "rogue.keystone.solid"),
        (KEY_BLAST, "rogue.keystone.blast"),
        (KEY_HEALING, "rogue.keystone.healing"),
        (KEY_MANA, "rogue.keystone.mana"),
    ]
    .into_iter()
    .filter_map(move |(bit, key)| (bits & bit != 0).then(|| tr_key(zh, key)))
}

fn keystone_summary(bits: u8, zh: bool) -> String {
    keystone_labels(bits, zh).collect::<Vec<_>>().join(" · ")
}
fn enemy_build_text(perks: [Option<Perk>; 3], zh: bool) -> String {
    perks
        .iter()
        .flatten()
        .map(|p| perk_name(*p, zh))
        .collect::<Vec<_>>()
        .join(" · ")
}
impl Session {
    pub(super) fn start_roguelike(&mut self) {
        self.start_roguelike_seed(rng::gen_range(1, u64::MAX));
    }
    pub(super) fn start_roguelike_seed(&mut self, seed: u64) {
        self.clear_rogue_save();
        self.hero_id = content::SLINGSHOT_USER;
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
        let (bounty, build, hp, cap, seed) = {
            let run = self.rogue.as_mut().unwrap();
            if run.phase != Phase::Route || index >= run.bounties.len() {
                return;
            }
            let bounty = run.bounties[index];
            run.bounty = Some(bounty);
            run.phase = Phase::Battle;
            run.selected = None;
            (
                bounty,
                run.construction(),
                run.hp,
                run.hp_cap,
                run.battle_seed(),
            )
        };
        let mut enemy_board = [None; CELLS];
        for (slot, perk) in enemy_board.iter_mut().zip(bounty.enemy_perks) {
            *slot = perk;
        }
        let mut enemy_build =
            content::Construction::from_perks(enemy_board, Some(bounty.health), Some(bounty.mana));
        if bounty.hero == content::SLINGSHOT_USER && bounty.kind == BountyKind::Boss {
            enemy_build = build;
            enemy_build.health_percent = Some(bounty.health);
            enemy_build.mana_percent = Some(bounty.mana);
        }
        self.interface.opponent = Some(bounty.hero);
        self.difficulty = 1;
        rng::srand(seed);
        self.reset_battle();
        self.new_role_states[0].construction = build;
        self.new_role_states[1].construction = enemy_build;
        let next_cap = content::health_cap_in(self.hero_id, self.rules(false));
        self.hp = (hp * next_cap / cap.max(1)).clamp(1, next_cap);
        self.enemy = content::health_cap_in(self.enemy_id, self.rules(true));
        let player_start = if keystones(&build.perks) & KEY_MANA != 0 {
            80
        } else {
            40
        };
        self.mp = player_start.min(content::mana_cap_in(self.hero_id, self.rules(false)));
        let enemy_mana = keystones(&self.new_role_states[1].construction.perks) & KEY_MANA != 0;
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
        if !frame.block_input && !self.console.open && self.interface.panel.is_none() {
            if frame.key(KeyCode::Escape) {
                if self.rogue.as_mut().unwrap().selected.take().is_none() {
                    self.enter_selection();
                    return true;
                }
            } else if frame.clicked(MouseButton::Right) {
                self.rogue.as_mut().unwrap().selected = None;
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
    fn rogue_click(&mut self, p: Vec2) {
        if self.console.open || self.interface.panel.is_some() {
            return;
        }
        if action(3).contains(p) {
            self.enter_selection();
            return;
        }
        let phase = self.rogue.as_ref().unwrap().phase;
        match phase {
            Phase::Seed => {
                for i in 0..2 {
                    if card(i).contains(p) {
                        self.rogue.as_mut().unwrap().seed(if i == 0 {
                            Tree::Solid
                        } else {
                            Tree::Blast
                        });
                    }
                }
                if action(2).contains(p) {
                    self.start_roguelike_seed(daily_seed());
                }
            }
            Phase::Victory | Phase::Defeat => {
                if action(2).contains(p) {
                    self.start_roguelike();
                }
            }
            Phase::Reward => {
                for i in 0..3 {
                    if card(i).contains(p) {
                        self.rogue.as_mut().unwrap().choose_reward(i);
                        return;
                    }
                }
                if action(2).contains(p) {
                    self.rogue.as_mut().unwrap().skip_reward();
                }
            }
            Phase::Route => {
                let count = self.rogue.as_ref().unwrap().bounties.len();
                for i in 0..count {
                    if bounty_card(i, count).contains(p) {
                        self.rogue_start_battle(i);
                        return;
                    }
                }
                let run = self.rogue.as_mut().unwrap();
                if action(0).contains(p) {
                    run.open_shop();
                } else if action(1).contains(p) {
                    run.open_forge();
                } else if action(2).contains(p) {
                    run.open_event();
                } else if disc_button().contains(p) {
                    run.selected = None;
                    run.phase = Phase::Arrange;
                }
            }
            Phase::Event => {
                for i in 0..2 {
                    if event_option(i).contains(p) {
                        self.rogue.as_mut().unwrap().event_choice(i);
                        return;
                    }
                }
            }
            Phase::Arrange | Phase::Forge | Phase::Shop => {
                let run = self.rogue.as_mut().unwrap();
                if run.pending_fusion.is_some() {
                    if let Some(i) = board_hit(p) {
                        run.place_fusion(i);
                    }
                    return;
                }
                if let Some(fusion) = &run.fusion {
                    if let Some(i) = (0..fusion.offers.len()).find(|&i| fusion_offer(i).contains(p))
                    {
                        run.fuse(i);
                        if let Some(audio) = &self.audio {
                            audio.crush();
                        }
                    } else if action(0).contains(p) {
                        run.reroll();
                    }
                    return;
                }
                if let Some(i) = board_hit(p) {
                    let selected = selected_perk(run);
                    if !run.tray.is_empty() && run.board[i].is_none() {
                        if run.place(i) {
                            run.selected = None;
                        }
                    } else if selected == Some(i) {
                        run.selected = None;
                    } else if let Some(source) =
                        selected.filter(|_| run.tray.is_empty() && can_rearrange(run))
                    {
                        run.swap(source, i);
                    } else {
                        run.selected = run.board[i].map(|_| i);
                    }
                    return;
                }
                if !run.tray.is_empty() {
                    if let Some(i) =
                        (0..run.tray.len().min(TRAY_SLOTS)).find(|&i| tray_slot(i).contains(p))
                    {
                        run.tray.rotate_left(i);
                    } else if run.tray.len() > TRAY_SLOTS && action(1).contains(p) {
                        run.tray.rotate_left(TRAY_SLOTS);
                    } else if action(0).contains(p) {
                        run.tray.remove(0);
                        run.selected = None;
                    } else if action(2).contains(p) {
                        if let Some(i) = selected_perk(run) {
                            run.replace(i);
                            run.selected = None;
                        }
                    }
                    return;
                }
                if phase == Phase::Shop {
                    if let Some(i) = (0..3).find(|&i| shop_offer(i).contains(p)) {
                        if run.buy(i) {
                            run.selected = None;
                        }
                        return;
                    }
                    if shop_reroll().contains(p) {
                        run.reroll_shop();
                        return;
                    }
                    if let Some(i) = (0..3).find(|&i| shop_potion(i).contains(p)) {
                        run.buy_potion(i);
                        return;
                    }
                }
                if action(0).contains(p) && can_rearrange(run) && selected_perk(run).is_some() {
                    run.discard();
                }
                if action(2).contains(p) {
                    run.selected = None;
                    run.next_route();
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
        button(
            action(3),
            tr_key(self.zh, "build.exit"),
            frame.pointer,
            true,
        );
        match run.phase {
            Phase::Seed => {
                label(tr_key(self.zh, "rogue.seed.choose"), 64., 192., 23., WHITE);
                for (i, key) in ["rogue.seed.solid", "rogue.seed.blast"]
                    .into_iter()
                    .enumerate()
                {
                    let r = card(i);
                    let accent = if i == 0 { BRASS } else { ORANGE };
                    surface(r, accent, r.contains(frame.pointer), false);
                    let (name, details) = tr_key(self.zh, key).split_once('|').unwrap_or(("", ""));
                    label(name, r.x + 20., r.y + 48., 27., accent);
                    let skill = if i == 0 {
                        content::Skill::LightSlingshot
                    } else {
                        content::Skill::HeavySlingshot
                    };
                    crate::slingshot_art::draw(
                        skill,
                        rect(r.x + 86., r.y + 64., 118., 118.),
                        Vec2::ZERO,
                    );
                    paragraph(details, r.x + 20., r.y + 211., r.w - 40., 17., MUTED);
                    control(
                        rect(r.x + 1., r.y + r.h - 42., r.w - 2., 41.),
                        tr_key(self.zh, "rogue.seed.select"),
                        frame.pointer,
                        true,
                        accent,
                        true,
                    );
                }
                flow_text(
                    tr_key(self.zh, "rogue.seed.help"),
                    698.,
                    266.,
                    272.,
                    17.,
                    MUTED,
                );
                if run.seed == daily_seed() {
                    primary(
                        action(2),
                        tr_key(self.zh, "rogue.daily.active"),
                        frame.pointer,
                    );
                } else {
                    button(
                        action(2),
                        tr_key(self.zh, "rogue.daily"),
                        frame.pointer,
                        true,
                    );
                }
            }
            Phase::Reward => {
                label(tr_key(self.zh, "rogue.reward.title"), 64., 192., 24., GOLD);
                if let Some(offers) = run.rewards {
                    for (i, p) in offers.iter().enumerate() {
                        let r = card(i);
                        let group = p.kind.group();
                        let accent = group_color(group);
                        surface(r, accent, r.contains(frame.pointer), false);
                        fill(rect(r.x + 1., r.y + 1., r.w - 2., 3.), accent);
                        label(
                            tr_key(self.zh, group_key(group)),
                            r.x + 20.,
                            r.y + 49.,
                            18.,
                            accent,
                        );
                        let name = perk_name(*p, self.zh);
                        label(
                            &name,
                            r.x + 20.,
                            r.y + 88.,
                            fit_size(&name, 26., r.w - 40.),
                            WHITE,
                        );
                        flow_text(
                            &description(*p, self.zh),
                            r.x + 20.,
                            r.y + 140.,
                            r.w - 40.,
                            18.,
                            MUTED,
                        );
                        control(
                            rect(r.x + 1., r.y + r.h - 46., r.w - 2., 45.),
                            tr_key(self.zh, "rogue.reward.take"),
                            frame.pointer,
                            true,
                            accent,
                            true,
                        );
                    }
                    paragraph(
                        tr_key(self.zh, "rogue.reward.help"),
                        64.,
                        560.,
                        920.,
                        18.,
                        LIGHTGRAY,
                    );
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
            }
            Phase::Route => {
                label(tr_key(self.zh, "rogue.route"), 64., 192., 23., WHITE);
                let count = run.bounties.len();
                for (i, bounty) in run.bounties.iter().enumerate() {
                    self.draw_bounty_card(bounty, bounty_card(i, count), frame.pointer);
                }
                let shop_open = run.can_open_shop();
                let hint = match (run.boss_ahead(), shop_open, run.room_used) {
                    (true, true, false) => "rogue.route.boss_help",
                    (true, true, true) => "rogue.route.boss_shop_available",
                    (true, false, false) => "rogue.route.boss_shop_visited",
                    (_, _, true) => "rogue.room.used",
                    _ => "rogue.route.help",
                };
                flow_text(tr_key(self.zh, hint), 64., 565., 910., 17., MUTED);
                let shop = if run.boss_ahead() {
                    "rogue.shop.boss"
                } else {
                    "rogue.shop"
                };
                button(action(0), tr_key(self.zh, shop), frame.pointer, shop_open);
                for (i, key) in ["rogue.forge", "rogue.event"].into_iter().enumerate() {
                    button(
                        action(i + 1),
                        tr_key(self.zh, key),
                        frame.pointer,
                        !run.room_used,
                    );
                }
                button(
                    disc_button(),
                    tr_key(self.zh, "rogue.disc"),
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
            Phase::Arrange | Phase::Forge | Phase::Shop => {
                self.draw_rogue_workshop(run, frame.pointer)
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
                let keys = keystone_summary(keystones(&run.board), self.zh);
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
        self.interface
            .draw_top(true, self.muted, self.paused, frame.pointer, self.zh);
        self.interface
            .draw_panel(self.zh, self.muted, self.tiles(), frame.pointer);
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

    fn draw_bounty_card(&self, b: &content::roguelike::Bounty, r: Rect, pointer: Vec2) {
        let accent = color(b.tree);
        surface(r, accent, r.contains(pointer), false);
        fill(
            rect(r.x + 1., r.y + 1., r.w - 2., 103.),
            blend(PANEL, accent, 0.13),
        );
        hero_thumbnail(
            self.thumbs(),
            b.hero,
            rect(r.x + 14., r.y + 12., 66., 79.2),
            WHITE,
        );
        let mirror = b.hero == content::SLINGSHOT_USER && b.kind == BountyKind::Boss;
        let hero = if mirror {
            tr_key(self.zh, "rogue.mirror")
        } else if self.zh {
            HEROES[b.hero].zh
        } else {
            HEROES[b.hero].en
        };
        let x = r.x + 92.;
        let hero_y = if let Some(key) = bounty_label(b) {
            label(tr_key(self.zh, key), x, r.y + 29., 15., accent);
            r.y + 58.
        } else {
            r.y + 45.
        };
        label(hero, x, hero_y, fit_size(hero, 25., r.w - 108.), WHITE);
        let gold = format_text(self.zh, "rogue.bounty", &[&b.gold.to_string()]);
        label(&gold, x, r.y + 85., fit_size(&gold, 17., r.w - 108.), BRASS);

        let intel = if b.hidden {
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
        let y = flow_text(&intel, x, r.y + 128., w, 16., WHITE) + 5.;
        let text = if mirror {
            tr_key(self.zh, "rogue.enemy.mirror").to_string()
        } else {
            let build = enemy_build_text(b.enemy_perks, self.zh);
            if build.is_empty() {
                build
            } else {
                format_text(self.zh, "rogue.enemy.build", &[&build])
            }
        };
        let mut y = flow_text(&text, x, y, w, 15., MUTED);
        if let Some(key) = b.modifier.description() {
            y = flow_text(tr_key(self.zh, key), x, y, w, 15., ORANGE);
        }
        if let Some(contract) = b.contract {
            flow_text(
                tr_key(self.zh, contract.description()),
                x,
                y,
                w,
                15.,
                ORANGE,
            );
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
        label(reward, x, r.y + r.h - 59., fit_size(reward, 17., w), accent);
        control(
            rect(r.x + 1., r.y + r.h - 43., r.w - 2., 42.),
            tr_key(self.zh, "rogue.fight"),
            pointer,
            true,
            BRASS,
            true,
        );
    }

    fn draw_rogue_workshop(&self, run: &Run, pointer: Vec2) {
        let hovered = board_hit(pointer);
        let selected = selected_perk(run);
        let forecast = hovered.and_then(|i| fusion_preview(run, i));
        let arranging = run.fusion.is_none() && run.pending_fusion.is_none();
        label(tr_key(self.zh, "rogue.disc.title"), 64., 192., 23., WHITE);
        let capacity = format_text(
            self.zh,
            "rogue.disc.capacity",
            &[
                &run.board.iter().flatten().count().to_string(),
                &CELLS.to_string(),
            ],
        );
        label(&capacity, 300., 192., fit_size(&capacity, 15., 158.), MUTED);
        for (i, perk) in run.board.iter().enumerate() {
            let r = cell(i);
            let accent = perk.map_or(SKYBLUE, |p| group_color(p.kind.group()));
            let matches = run.fusion.as_ref().is_some_and(|f| f.cells.contains(&i))
                || forecast.as_ref().is_some_and(|cells| cells.contains(&i));
            let place = perk.is_none()
                && (run.pending_fusion.is_some()
                    || arranging
                        && (!run.tray.is_empty() || selected.is_some() && can_rearrange(run)));
            let active = arranging && perk.is_some() || place;
            if perk.is_some() || place {
                surface(
                    r,
                    if matches { BRASS } else { accent },
                    active && hovered == Some(i),
                    matches || selected == Some(i),
                );
            } else {
                fill(r, INK);
                outline(r.x, r.y, r.w, r.h, 1., blend(INK, EDGE, 0.7));
            }
            if let Some(p) = perk {
                fill(rect(r.x + 8., r.y + 8., r.w - 16., 2.), accent);
                let name = tr_key(self.zh, p.kind.key());
                let lines = wrap_label_text(name, 15., r.w - 12.);
                for (j, line) in lines.iter().enumerate() {
                    label_centered(
                        line,
                        r.x + r.w / 2.,
                        r.y + if lines.len() == 1 {
                            41.
                        } else {
                            32. + j as f32 * 16.
                        },
                        15.,
                        WHITE,
                    );
                }
                let tier = format_text(self.zh, "rogue.tier", &[&p.tier.to_string()]);
                label_centered(&tier, r.x + r.w / 2., r.y + 72., 15., accent);
            } else if place {
                let c = if matches {
                    BRASS
                } else if hovered == Some(i) {
                    SKYBLUE
                } else {
                    EDGE
                };
                let x = r.x + r.w / 2.;
                let y = r.y + r.h / 2.;
                fill(rect(x - 6., y - 1., 12., 2.), c);
                fill(rect(x - 1., y - 6., 2., 12.), c);
            }
        }
        let forecast_text = if forecast.is_some() {
            "rogue.fusion.preview"
        } else {
            "rogue.disc.footer"
        };
        flow_text(
            tr_key(self.zh, forecast_text),
            64.,
            601.,
            394.,
            15.,
            if forecast.is_some() { BRASS } else { MUTED },
        );

        fill(rect(496., 205., 478., 421.), PANEL);
        if let Some(perk) = run.pending_fusion {
            label(
                tr_key(self.zh, "rogue.fusion.place"),
                512.,
                234.,
                23.,
                BRASS,
            );
            self.draw_perk_detail(perk, 512., 285.);
            flow_text(
                tr_key(self.zh, "rogue.fusion.place.help"),
                512.,
                417.,
                444.,
                17.,
                MUTED,
            );
        } else if let Some(fusion) = &run.fusion {
            label(tr_key(self.zh, "rogue.fusion"), 512., 234., 23., BRASS);
            for (i, p) in fusion.offers.iter().enumerate() {
                self.draw_perk_offer(fusion_offer(i), *p, &perk_name(*p, self.zh), pointer, true);
            }
            let summary = format_text(
                self.zh,
                "rogue.fusion.help",
                &[
                    &fusion.cells.len().to_string(),
                    &(fusion.cells.len() - 1).to_string(),
                ],
            );
            flow_text(&summary, 512., 597., 444., 16., MUTED);
            button(
                action(0),
                tr_key(self.zh, "rogue.reroll"),
                pointer,
                fusion.reroll,
            );
        } else if let Some(perk) = run.tray.first() {
            let title = format_text(
                self.zh,
                "rogue.pending.title",
                &[&run.tray.len().to_string()],
            );
            label(&title, 512., 234., 23., WHITE);
            for (i, p) in run.tray.iter().take(TRAY_SLOTS).enumerate() {
                let r = tray_slot(i);
                let accent = group_color(p.kind.group());
                surface(r, accent, r.contains(pointer), i == 0);
                let name = tr_key(self.zh, p.kind.key());
                label_centered(
                    name,
                    r.x + r.w / 2.,
                    r.y + 29.,
                    fit_size(name, 16., r.w - 10.),
                    WHITE,
                );
                let tier = format_text(self.zh, "rogue.tier", &[&p.tier.to_string()]);
                label_centered(&tier, r.x + r.w / 2., r.y + 53., 15., accent);
            }
            self.draw_perk_detail(*perk, 512., 352.);
            if let Some(target) = selected.and_then(|i| run.board[i]) {
                label(
                    tr_key(self.zh, "rogue.replace.target"),
                    512.,
                    470.,
                    16.,
                    MUTED,
                );
                self.draw_perk_detail(target, 512., 498.);
            } else {
                flow_text(
                    tr_key(self.zh, "rogue.pending.help"),
                    512.,
                    475.,
                    444.,
                    17.,
                    MUTED,
                );
            }
            button(action(0), tr_key(self.zh, "rogue.skip"), pointer, true);
            if run.tray.len() > TRAY_SLOTS {
                button(action(1), tr_key(self.zh, "rogue.rotate"), pointer, true);
            }
            control(
                action(2),
                tr_key(self.zh, "rogue.replace"),
                pointer,
                selected.is_some(),
                BRASS,
                true,
            );
        } else {
            if run.phase == Phase::Shop {
                self.draw_rogue_shop(run, pointer);
            } else {
                let forge = run.phase == Phase::Forge;
                let title = if forge {
                    "rogue.forge.title"
                } else {
                    "rogue.disc.inspect"
                };
                label(tr_key(self.zh, title), 512., 234., 23., WHITE);
                if let Some(perk) = selected.or(hovered).and_then(|i| run.board[i]) {
                    self.draw_perk_detail(perk, 512., 288.);
                } else {
                    flow_text(
                        tr_key(self.zh, "rogue.inspect.help"),
                        512.,
                        286.,
                        444.,
                        17.,
                        MUTED,
                    );
                }
                let text = if run.free_moves > 0 {
                    format_text(self.zh, "rogue.moves.free", &[&run.free_moves.to_string()])
                } else if forge {
                    format_text(self.zh, "rogue.moves.paid", &[&run.move_cost().to_string()])
                } else {
                    tr_key(self.zh, "rogue.moves.locked").into()
                };
                flow_text(
                    &text,
                    512.,
                    424.,
                    444.,
                    17.,
                    if can_rearrange(run) { BRASS } else { MUTED },
                );
                if can_rearrange(run) {
                    flow_text(
                        tr_key(self.zh, "rogue.moves.help"),
                        512.,
                        476.,
                        444.,
                        17.,
                        MUTED,
                    );
                }
                let keys = keystone_summary(keystones(&run.board), self.zh);
                if !keys.is_empty() {
                    let text = format_text(self.zh, "rogue.keystones", &[&keys]);
                    flow_text(&text, 512., 549., 444., 15., BRASS);
                }
            }
            if run.phase != Phase::Shop || run.free_moves > 0 {
                button(
                    action(0),
                    tr_key(self.zh, "rogue.dismantle"),
                    pointer,
                    selected.is_some() && can_rearrange(run),
                );
            }
            primary(action(2), tr_key(self.zh, "rogue.route"), pointer);
        }
    }

    fn draw_perk_detail(&self, perk: Perk, x: f32, y: f32) {
        let group = perk.kind.group();
        let accent = group_color(group);
        let text = perk_name(perk, self.zh);
        label(&text, x, y, fit_size(&text, 24., 444.), WHITE);
        label(tr_key(self.zh, group_key(group)), x, y + 25., 16., accent);
        flow_text(&description(perk, self.zh), x, y + 49., 444., 17., MUTED);
    }

    fn draw_perk_offer(&self, r: Rect, perk: Perk, title: &str, pointer: Vec2, enabled: bool) {
        let accent = group_color(perk.kind.group());
        surface(r, accent, enabled && r.contains(pointer), false);
        label(
            title,
            r.x + 12.,
            r.y + 24.,
            fit_size(title, 18., r.w - 24.),
            if enabled { accent } else { MUTED },
        );
        flow_text(
            &description(perk, self.zh),
            r.x + 12.,
            r.y + 46.,
            r.w - 24.,
            15.,
            MUTED,
        );
    }

    fn draw_rogue_shop(&self, run: &Run, pointer: Vec2) {
        label(tr_key(self.zh, "rogue.shop.title"), 512., 234., 23., WHITE);
        for i in 0..3 {
            let r = shop_offer(i);
            if let Some(perk) = run.shop.get(i).copied().flatten() {
                let title = format_text(self.zh, "rogue.price", &[&perk_name(perk, self.zh)]);
                self.draw_perk_offer(r, perk, &title, pointer, run.gold >= 25);
            } else {
                button(r, tr_key(self.zh, "rogue.sold"), pointer, false);
            }
        }
        button(
            shop_reroll(),
            tr_key(self.zh, "rogue.shop.reroll"),
            pointer,
            run.gold >= 10,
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
        let bits = keystones(&self.rules(false).construction.perks);
        if bits != 0 {
            let panel = side_panel_rect(false);
            let x = panel.x + 12.;
            label(
                tr_key(self.zh, "rogue.keystones.title"),
                x,
                panel.y + panel.h - 78.,
                15.,
                BRASS,
            );
            for (i, text) in keystone_labels(bits, self.zh).enumerate() {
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
        r.seed(Tree::Blast);
        r.tray.clear();
        r.board[0] = Some(Perk {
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
                assert!(run.choose_reward(0));
                assert_eq!(run.phase, Phase::Arrange);
                assert_eq!(run.tray.len(), 2);
                run.tray.clear();
                run.next_route();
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
            run.seed(Tree::Blast);
            run.tray.clear();
            run.wins = 2;
            run.bounties.clear();
            run.next_route();
        }
        let elite = s.rogue.as_ref().unwrap().bounties[0];
        assert_eq!(elite.kind, BountyKind::Elite);
        s.rogue_start_battle(0);
        assert_eq!(s.enemy_id, elite.hero);
        let mut expected = [None; CELLS];
        expected[..3].copy_from_slice(&elite.enemy_perks);
        assert_eq!(s.new_role_states[1].construction.perks, expected);
        assert_eq!(s.enemy_mp, 40);

        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();
            run.seed(Tree::Solid);
            run.tray.clear();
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
            run.seed(Tree::Solid);
            run.tray.clear();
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
        assert!(run.rewards.is_some());
    }

    #[test]
    fn reward_card_click_advances_to_arrange() {
        let mut s = setup();
        s.hp = 321;
        s.enemy = 0;
        let mut frame = Frame::headless(0.);
        s.roguelike_frame(&mut frame);
        assert_eq!(s.rogue.as_ref().unwrap().phase, Phase::Reward);
        s.rogue_click(vec2(74., 215.));
        let run = s.rogue.as_ref().unwrap();
        assert_eq!(run.phase, Phase::Arrange);
        assert_eq!(run.tray.len(), 2);
    }
    #[test]
    fn workshop_selects_a_pending_skill_and_previews_the_real_fusion() {
        let mut s = Session::new_simulation();
        s.start_roguelike_seed(123);
        let solid = Perk {
            kind: content::roguelike::Kind::Pierce,
            tier: 1,
        };
        {
            let run = s.rogue.as_mut().unwrap();
            run.seed(Tree::Solid);
            run.board[0] = Some(solid);
            run.board[1] = Some(solid);
            run.tray.swap(0, 1);
        }
        let click = |r: Rect| vec2(r.x + r.w / 2., r.y + r.h / 2.);
        s.rogue_click(click(tray_slot(1)));
        let run = s.rogue.as_ref().unwrap();
        assert_eq!(run.tray[0], solid);
        let before = run.clone();
        assert_eq!(fusion_preview(run, 2), Some(vec![0, 1, 2]));
        assert_eq!(fusion_preview(run, 0), None);
        assert_eq!(*run, before);

        s.rogue_click(click(cell(2)));
        let run = s.rogue.as_ref().unwrap();
        assert_eq!(run.board[2], Some(solid));
        assert_eq!(run.fusion.as_ref().unwrap().cells, vec![0, 1, 2]);
    }

    #[test]
    fn workshop_replace_requires_an_occupied_selected_cell() {
        let mut s = Session::new_simulation();
        s.start_roguelike_seed(123);
        s.rogue.as_mut().unwrap().seed(Tree::Solid);
        let click = |r: Rect| vec2(r.x + r.w / 2., r.y + r.h / 2.);
        s.rogue.as_mut().unwrap().selected = Some(0);
        s.rogue_click(click(action(2)));
        assert_eq!(s.rogue.as_ref().unwrap().tray.len(), 4);
        assert!(s.rogue.as_ref().unwrap().board[0].is_none());

        s.rogue_click(click(cell(0)));
        s.rogue_click(click(cell(0)));
        let replacement = s.rogue.as_ref().unwrap().tray[0];
        s.rogue_click(click(action(2)));
        let run = s.rogue.as_ref().unwrap();
        assert_eq!(run.board[0], Some(replacement));
        assert_eq!(run.tray.len(), 2);
        assert_eq!(run.selected, None);
    }

    fn best_build_cell(run: &Run, perk: Perk) -> Option<usize> {
        let group = perk.kind.group();
        let mut best = None;
        for cell in 0..CELLS {
            if run.board[cell].is_some() {
                continue;
            }
            let x = cell % 4;
            let y = cell / 4;
            let mut score = 0;
            for (nx, ny) in [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ] {
                if nx >= 4 || ny >= 4 {
                    continue;
                }
                if let Some(neighbor) = run.board[ny * 4 + nx] {
                    if neighbor.tier == perk.tier
                        && (neighbor.kind.group() == group
                            || neighbor.kind.group() == Group::Neutral
                            || group == Group::Neutral)
                    {
                        score += 2;
                    }
                }
            }
            if score > 0 && best.is_none_or(|(_, best_score)| score > best_score) {
                best = Some((cell, score));
            }
        }
        best.map(|(cell, _)| cell)
            .or_else(|| (0..CELLS).find(|cell| run.board[*cell].is_none()))
    }
    fn resolve_build(run: &mut Run) {
        for _ in 0..200 {
            if run.pending_fusion.is_some() {
                let cell = (0..CELLS)
                    .find(|cell| run.board[*cell].is_none())
                    .expect("fusion frees a cell");
                run.place_fusion(cell);
            } else if run.fusion.is_some() {
                let route_group = Group::from(run.route);
                let choice = run
                    .fusion
                    .as_ref()
                    .and_then(|fusion| {
                        fusion
                            .offers
                            .iter()
                            .position(|perk| perk.kind.group() == route_group)
                    })
                    .unwrap_or(0);
                run.fuse(choice);
            } else if let Some(&perk) = run.tray.first() {
                if let Some(cell) = best_build_cell(run, perk) {
                    run.place(cell);
                } else {
                    let cell = (0..CELLS)
                        .min_by_key(|cell| run.board[*cell].map_or(99, |p| p.tier))
                        .unwrap();
                    run.selected = Some(cell);
                    run.replace(cell);
                }
            } else if run.fusion.is_none() && run.pending_fusion.is_none() {
                break;
            }
        }
    }
    fn autoplay_rogue(seed: u64, route: Tree, max_battle_steps: usize) -> (bool, usize, i32) {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike_seed(seed);
        {
            let run = s.rogue.as_mut().unwrap();
            run.seed(route);
            run.auto = true;
            resolve_build(run);
        }
        for _ in 0..400 {
            let phase = s.rogue.as_ref().unwrap().phase;
            match phase {
                Phase::Victory => return (true, s.rogue.as_ref().unwrap().wins, s.hp),
                Phase::Defeat => return (false, s.rogue.as_ref().unwrap().wins, 0),
                Phase::Seed => {
                    let route = s.rogue.as_ref().unwrap().route;
                    s.rogue.as_mut().unwrap().seed(route);
                }
                Phase::Reward => {
                    let choice = {
                        let run = s.rogue.as_ref().unwrap();
                        let route_group = Group::from(run.route);
                        run.rewards
                            .and_then(|offers| {
                                offers
                                    .iter()
                                    .position(|perk| perk.kind.group() == route_group)
                            })
                            .unwrap_or(0)
                    };
                    s.rogue.as_mut().unwrap().choose_reward(choice);
                    resolve_build(s.rogue.as_mut().unwrap());
                }
                Phase::Arrange | Phase::Shop | Phase::Forge => {
                    resolve_build(s.rogue.as_mut().unwrap());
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
                        if s.rogue.as_ref().unwrap().phase == Phase::Arrange {
                            resolve_build(s.rogue.as_mut().unwrap());
                        }
                    } else if !room_used && gold >= 25 {
                        s.rogue.as_mut().unwrap().open_shop();
                        for i in 0..3 {
                            if s.rogue.as_mut().unwrap().buy(i) {
                                resolve_build(s.rogue.as_mut().unwrap());
                            }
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
                    if s.rogue.as_ref().unwrap().phase == Phase::Arrange {
                        resolve_build(s.rogue.as_mut().unwrap());
                    }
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
        const FIRST_SEED: u64 = 23_001;
        const SAMPLES: usize = 24;
        const SAMPLES_PER_WORKER: usize = 6;
        for (route, wins) in std::thread::scope(|scope| {
            let mut workers = Vec::new();
            for route in [Tree::Solid, Tree::Blast] {
                for offset in (0..SAMPLES).step_by(SAMPLES_PER_WORKER) {
                    workers.push((route, scope.spawn(move || {
                        let first = FIRST_SEED + offset as u64;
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
                wins * 100 >= SAMPLES * 30,
                "{route:?} cleared {wins}/{SAMPLES}"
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
        run.seed(Tree::Solid);
        resolve_build(&mut run);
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
    fn fusion_result_waits_for_the_clicked_empty_cell() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();
            run.seed(Tree::Solid);
            run.tray.clear();
            run.board[0] = Some(Perk {
                kind: Kind::Pierce,
                tier: 1,
            });
            run.board[1] = Some(Perk {
                kind: Kind::Velocity,
                tier: 1,
            });
            run.board[2] = Some(Perk {
                kind: Kind::Precision,
                tier: 1,
            });
            run.check_fusion(0);
            run.fuse(0);
            assert!(run.pending_fusion.is_some());
        }
        let target = cell(10);
        s.rogue_click(vec2(target.x + 10., target.y + 10.));
        let run = s.rogue.as_ref().unwrap();
        assert!(run.pending_fusion.is_none());
        assert_eq!(run.board[10].unwrap().tier, 2);
    }
    #[test]
    fn mana_keystone_starts_the_battle_with_eighty_mana() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();
            run.seed(Tree::Mana);
            run.tray.clear();
            run.board[0] = Some(Perk {
                kind: Kind::Reservoir,
                tier: 3,
            });
            run.next_route();
        }
        s.rogue_start_battle(0);
        assert_eq!(s.mp, 80);
    }
    #[test]
    fn final_boss_mirrors_the_player_build_and_uses_the_slingshot() {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.start_roguelike();
        {
            let run = s.rogue.as_mut().unwrap();
            run.seed(Tree::Blast);
            run.tray.clear();
            run.board[0] = Some(Perk {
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
        s.rogue_start_battle(0);
        assert_eq!(s.enemy_id, content::SLINGSHOT_USER);
        assert_eq!(
            s.new_role_states[1].construction.perks,
            s.new_role_states[0].construction.perks
        );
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
