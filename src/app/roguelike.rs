use super::*;
use content::roguelike::{
    keystones, BountyKind, BountyModifier, Group, Perk, Phase, Run, Tree, CELLS, CHAPTER_SIZE,
    ENCOUNTERS, KEY_BLAST, KEY_HEALING, KEY_MANA, KEY_SOLID,
};
fn daily_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| (elapsed.as_secs() / 86_400).max(1))
        .unwrap_or(1)
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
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
    rect(64. + i as f32 * 238., 654., 224., 40.)
}
fn card(i: usize) -> Rect {
    rect(64. + i as f32 * 310., 205., 290., 330.)
}
fn bounty_card(i: usize, count: usize) -> Rect {
    if count == 1 {
        rect(447., 205., 290., 330.)
    } else {
        card(i)
    }
}
fn event_option(i: usize) -> Rect {
    rect(64. + i as f32 * 556., 280., 500., 180.)
}
fn disc_button() -> Rect {
    rect(64., 616., 180., 24.)
}
fn potion_rect(i: usize) -> Rect {
    rect(265. + i as f32 * 165., 648., 155., 28.)
}
fn combat(i: usize) -> Rect {
    rect(265. + i as f32 * 145., 683., 138., 30.)
}
fn button(r: Rect, text: &str, p: Vec2, enabled: bool) {
    let color = if enabled { SKYBLUE } else { GRAY };
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        if enabled && r.contains(p) {
            Color::from_rgba(45, 65, 85, 255)
        } else {
            Color::from_rgba(27, 36, 50, 255)
        },
    );
    outline(r.x, r.y, r.w, r.h, 1., color);
    label_centered(
        text,
        r.x + r.w / 2.,
        r.y + r.h / 2. + 6.,
        fit_size(text, 18., r.w - 16.),
        color,
    );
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
fn keystone_summary(bits: u8, zh: bool) -> String {
    let mut names = vec![];
    for (bit, key) in [
        (KEY_SOLID, "rogue.keystone.solid"),
        (KEY_BLAST, "rogue.keystone.blast"),
        (KEY_HEALING, "rogue.keystone.healing"),
        (KEY_MANA, "rogue.keystone.mana"),
    ] {
        if bits & bit != 0 {
            names.push(tr_key(zh, key));
        }
    }
    names.join(" · ")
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
    fn rogue_potion(&mut self, i: usize) -> bool {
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
        let useful = match i {
            0 => self.hp < content::health_cap_in(self.hero_id, self.rules(false)),
            1 => self.mp < content::mana_cap_in(self.hero_id, self.rules(false)),
            _ => content::skills(self.hero_id, self.awakened[0])
                .iter()
                .any(|s| self.cooldowns.remaining(0, *s) > 0),
        };
        if !useful {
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
            } else {
                if frame.clicked(MouseButton::Left) {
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
        if frame.key(KeyCode::Escape) {
            self.enter_selection();
            return true;
        }
        if frame.clicked(MouseButton::Left) {
            self.rogue_click(frame.pointer);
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
                    for i in 0..CELLS {
                        if cell(i).contains(p) {
                            run.place_fusion(i);
                            return;
                        }
                    }
                    return;
                }
                if run.fusion.is_some() {
                    for i in 0..3 {
                        if rect(500., 250. + i as f32 * 80., 458., 64.).contains(p) {
                            run.fuse(i);
                            if let Some(audio) = &self.audio {
                                audio.crush();
                            }
                            return;
                        }
                    }
                    if action(0).contains(p) {
                        run.reroll();
                    }
                    return;
                }
                for i in 0..CELLS {
                    if cell(i).contains(p) {
                        if !run.tray.is_empty() {
                            if run.board[i].is_none() {
                                run.place(i);
                            } else {
                                run.selected = Some(i);
                            }
                        } else if let Some(a) = run.selected {
                            if a == i {
                                run.selected = None;
                            } else if !run.swap(a, i) {
                                run.selected = Some(i);
                            }
                        } else {
                            run.selected = Some(i);
                        }
                        return;
                    }
                }
                if !run.tray.is_empty() {
                    if rect(500., 455., 220., 38.).contains(p) {
                        let first = run.tray.remove(0);
                        run.tray.push(first);
                    } else if rect(736., 455., 220., 38.).contains(p) {
                        run.tray.remove(0);
                    } else if action(0).contains(p) {
                        if let Some(i) = run.selected {
                            run.replace(i);
                            run.selected = None;
                        }
                    }
                    return;
                }
                if phase == Phase::Shop {
                    for i in 0..3 {
                        if rect(500., 210. + i as f32 * 64., 458., 52.).contains(p) {
                            run.buy(i);
                            return;
                        }
                    }
                    if rect(500., 492., 458., 30.).contains(p) {
                        run.reroll_shop();
                        return;
                    }
                    for i in 0..3 {
                        if rect(500. + i as f32 * 155., 540., 145., 40.).contains(p)
                            && run.buy_potion(i)
                        {
                            return;
                        }
                    }
                }
                if action(0).contains(p) {
                    run.discard();
                }
                if action(2).contains(p) {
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
        clear_background(Color::from_rgba(15, 21, 31, 255));
        set_camera(&frame.cam);
        label(tr_key(self.zh, "rogue.title"), 64., 62., 32., WHITE);
        let stats = crate::format_text(
            self.zh,
            "rogue.stats",
            &[
                &run.hp.to_string(),
                &run.hp_cap.to_string(),
                &run.gold.to_string(),
                &run.tray.len().to_string(),
                &run.heat.to_string(),
            ],
        );
        label(&stats, 64., 105., fit_size(&stats, 19., 925.), GOLD);
        label(
            &crate::format_text(self.zh, "rogue.seed", &[&run.seed.to_string()]),
            810.,
            82.,
            13.,
            LIGHTGRAY,
        );
        let chapter = (run.wins / CHAPTER_SIZE).min(ENCOUNTERS / CHAPTER_SIZE - 1);
        label(
            &crate::format_text(self.zh, "rogue.chapter", &[&(chapter + 1).to_string()]),
            810.,
            104.,
            18.,
            SKYBLUE,
        );
        for i in 0..CHAPTER_SIZE {
            let stage = chapter * CHAPTER_SIZE + i;
            let r = rect(64. + i as f32 * 155., 130., 140., 34.);
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                if stage < run.wins {
                    Color::from_rgba(35, 72, 57, 255)
                } else {
                    Color::from_rgba(28, 38, 52, 255)
                },
            );
            outline(
                r.x,
                r.y,
                r.w,
                r.h,
                1.,
                if stage == run.wins { GOLD } else { GRAY },
            );
            let key = if stage == ENCOUNTERS - 1 {
                "rogue.boss"
            } else if i == CHAPTER_SIZE - 1 {
                "rogue.chapter_boss"
            } else if i == 2 {
                "rogue.elite"
            } else {
                "rogue.encounter"
            };
            label_centered(
                &crate::format_text(self.zh, key, &[&(stage + 1).to_string()]),
                r.x + r.w / 2.,
                r.y + 23.,
                16.,
                WHITE,
            );
        }
        button(
            action(3),
            tr_key(self.zh, "build.exit"),
            frame.pointer,
            true,
        );
        match run.phase {
            Phase::Seed => {
                for (i, key) in ["rogue.seed.solid", "rogue.seed.blast"].iter().enumerate() {
                    let r = card(i);
                    button(r, "", frame.pointer, true);
                    paragraph(
                        tr_key(self.zh, key),
                        r.x + 18.,
                        r.y + 45.,
                        r.w - 36.,
                        22.,
                        if i == 0 { GOLD } else { ORANGE },
                    );
                }
                paragraph(
                    tr_key(self.zh, "rogue.seed.help"),
                    710.,
                    245.,
                    270.,
                    18.,
                    LIGHTGRAY,
                );
                button(
                    action(2),
                    tr_key(self.zh, "rogue.daily"),
                    frame.pointer,
                    true,
                );
            }
            Phase::Reward => {
                label(tr_key(self.zh, "rogue.reward.title"), 64., 192., 24., GOLD);
                if let Some(offers) = run.rewards {
                    for (i, p) in offers.iter().enumerate() {
                        let r = card(i);
                        button(r, "", frame.pointer, true);
                        let name = tr_key(self.zh, p.kind.key());
                        label(
                            name,
                            r.x + 18.,
                            r.y + 42.,
                            fit_size(name, 24., r.w - 36.),
                            group_color(p.kind.group()),
                        );
                        label(
                            &crate::format_text(self.zh, "rogue.tier", &[&p.tier.to_string()]),
                            r.x + 18.,
                            r.y + 72.,
                            18.,
                            if p.tier > 1 { GOLD } else { LIGHTGRAY },
                        );
                        paragraph(
                            &description(*p, self.zh),
                            r.x + 18.,
                            r.y + 112.,
                            r.w - 36.,
                            17.,
                            LIGHTGRAY,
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
                let count = run.bounties.len();
                for (i, b) in run.bounties.iter().enumerate() {
                    let r = bounty_card(i, count);
                    button(r, "", frame.pointer, true);
                    let mut y = r.y + 22.;
                    if let Some(key) = bounty_label(b) {
                        label_centered(tr_key(self.zh, key), r.x + r.w / 2., y, 16., ORANGE);
                        y += 26.;
                    }
                    let hero = if b.hero == content::SLINGSHOT_USER && b.kind == BountyKind::Boss {
                        tr_key(self.zh, "rogue.mirror")
                    } else if self.zh {
                        HEROES[b.hero].zh
                    } else {
                        HEROES[b.hero].en
                    };
                    label(hero, r.x + 18., y, 24., WHITE);
                    y += 36.;
                    let hp = (HEROES[b.hero].hp * b.health as i32 / 100).max(1);
                    let intel = if b.hidden {
                        tr_key(self.zh, "rogue.hidden").into()
                    } else {
                        crate::format_text(
                            self.zh,
                            "rogue.intel",
                            &[
                                &hp.to_string(),
                                &(HEROES[b.hero].mp * b.mana as i32 / 100).to_string(),
                            ],
                        )
                    };
                    paragraph(&intel, r.x + 18., y, 250., 16., LIGHTGRAY);
                    y += 50.;
                    if b.hero == content::SLINGSHOT_USER && b.kind == BountyKind::Boss {
                        label(
                            tr_key(self.zh, "rogue.enemy.mirror"),
                            r.x + 18.,
                            y,
                            15.,
                            SKYBLUE,
                        );
                        y += 34.;
                    } else {
                        let build = enemy_build_text(b.enemy_perks, self.zh);
                        if !build.is_empty() {
                            let text = crate::format_text(self.zh, "rogue.enemy.build", &[&build]);
                            paragraph(&text, r.x + 18., y, 250., 15., SKYBLUE);
                            y += 52.;
                        }
                    }
                    if let Some(key) = b.modifier.description() {
                        paragraph(tr_key(self.zh, key), r.x + 18., y, 250., 15., ORANGE);
                        y += 48.;
                    }
                    if let Some(contract) = b.contract {
                        paragraph(
                            tr_key(self.zh, contract.description()),
                            r.x + 18.,
                            y,
                            250.,
                            14.,
                            ORANGE,
                        );
                        y += 46.;
                    }
                    label(
                        &crate::format_text(self.zh, "rogue.bounty", &[&b.gold.to_string()]),
                        r.x + 18.,
                        y,
                        19.,
                        GOLD,
                    );
                    y += 26.;
                    label(
                        tr_key(
                            self.zh,
                            match b.tree {
                                Tree::Solid => "rogue.tree.solid",
                                Tree::Blast => "rogue.tree.blast",
                                Tree::Healing => "rogue.tree.healing",
                                Tree::Mana => "rogue.tree.mana",
                            },
                        ),
                        r.x + 18.,
                        y,
                        17.,
                        color(b.tree),
                    );
                }
                paragraph(
                    tr_key(
                        self.zh,
                        if count == 1 {
                            "rogue.route.boss_help"
                        } else {
                            "rogue.route.help"
                        },
                    ),
                    64.,
                    578.,
                    920.,
                    18.,
                    LIGHTGRAY,
                );
                button(
                    action(0),
                    tr_key(self.zh, "rogue.shop"),
                    frame.pointer,
                    !run.room_used,
                );
                button(
                    action(1),
                    tr_key(self.zh, "rogue.forge"),
                    frame.pointer,
                    !run.room_used,
                );
                button(
                    action(2),
                    tr_key(self.zh, "rogue.event"),
                    frame.pointer,
                    !run.room_used,
                );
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
                paragraph(
                    tr_key(self.zh, "rogue.event.help"),
                    64.,
                    235.,
                    1050.,
                    18.,
                    LIGHTGRAY,
                );
                for i in 0..2 {
                    let r = event_option(i);
                    button(r, "", frame.pointer, run.event_available(i));
                    paragraph(
                        tr_key(self.zh, kind.option(i)),
                        r.x + 24.,
                        r.y + 55.,
                        r.w - 48.,
                        21.,
                        WHITE,
                    );
                }
            }
            Phase::Arrange | Phase::Forge | Phase::Shop => {
                for i in 0..CELLS {
                    let r = cell(i);
                    button(r, "", frame.pointer, true);
                    if let Some(perk) = run.board[i] {
                        let c = group_color(perk.kind.group());
                        label_centered(
                            tr_key(self.zh, perk.kind.key()),
                            r.x + r.w / 2.,
                            r.y + 35.,
                            fit_size(tr_key(self.zh, perk.kind.key()), 17., r.w - 8.),
                            c,
                        );
                        label_centered(
                            &crate::format_text(self.zh, "rogue.tier", &[&perk.tier.to_string()]),
                            r.x + r.w / 2.,
                            r.y + 65.,
                            16.,
                            LIGHTGRAY,
                        );
                    }
                    if run.selected == Some(i)
                        || run.fusion.as_ref().is_some_and(|f| f.cells.contains(&i))
                    {
                        outline(r.x, r.y, r.w, r.h, 3., GOLD);
                    }
                    if run.pending_fusion.is_some() && run.board[i].is_none() {
                        outline(r.x + 4., r.y + 4., r.w - 8., r.h - 8., 2., SKYBLUE);
                    }
                }
                if let Some(perk) = run.pending_fusion {
                    label(tr_key(self.zh, "rogue.fusion.place"), 500., 220., 24., GOLD);
                    label(
                        &perk_name(perk, self.zh),
                        500.,
                        270.,
                        25.,
                        group_color(perk.kind.group()),
                    );
                    paragraph(
                        &description(perk, self.zh),
                        500.,
                        315.,
                        458.,
                        19.,
                        LIGHTGRAY,
                    );
                    paragraph(
                        tr_key(self.zh, "rogue.fusion.place.help"),
                        500.,
                        430.,
                        458.,
                        18.,
                        LIGHTGRAY,
                    );
                } else if let Some(f) = &run.fusion {
                    label(tr_key(self.zh, "rogue.fusion"), 500., 213., 24., GOLD);
                    for (i, p) in f.offers.iter().enumerate() {
                        button(
                            rect(500., 250. + i as f32 * 80., 458., 64.),
                            &perk_name(*p, self.zh),
                            frame.pointer,
                            true,
                        );
                        if rect(500., 250. + i as f32 * 80., 458., 64.).contains(frame.pointer) {
                            paragraph(&description(*p, self.zh), 500., 525., 458., 18., LIGHTGRAY);
                        }
                    }
                    paragraph(
                        &crate::format_text(
                            self.zh,
                            "rogue.fusion.help",
                            &[&f.cells.len().to_string(), &(f.cells.len() - 1).to_string()],
                        ),
                        500.,
                        615.,
                        460.,
                        17.,
                        LIGHTGRAY,
                    );
                    button(
                        action(0),
                        tr_key(self.zh, "rogue.reroll"),
                        frame.pointer,
                        f.reroll,
                    );
                } else if let Some(p) = run.tray.first() {
                    label(tr_key(self.zh, "rogue.place"), 500., 220., 24., GOLD);
                    label(
                        &perk_name(*p, self.zh),
                        500.,
                        270.,
                        25.,
                        group_color(p.kind.group()),
                    );
                    paragraph(&description(*p, self.zh), 500., 315., 458., 19., LIGHTGRAY);
                    button(
                        rect(500., 455., 220., 38.),
                        tr_key(self.zh, "rogue.rotate"),
                        frame.pointer,
                        run.tray.len() > 1,
                    );
                    button(
                        rect(736., 455., 220., 38.),
                        tr_key(self.zh, "rogue.skip"),
                        frame.pointer,
                        true,
                    );
                    paragraph(
                        tr_key(self.zh, "rogue.place.help"),
                        500.,
                        525.,
                        458.,
                        18.,
                        LIGHTGRAY,
                    );
                    button(
                        action(0),
                        tr_key(self.zh, "rogue.replace"),
                        frame.pointer,
                        run.selected.is_some(),
                    );
                } else {
                    if run.phase == Phase::Shop {
                        for i in 0..3 {
                            let text = run
                                .shop
                                .get(i)
                                .copied()
                                .flatten()
                                .map(|p| {
                                    crate::format_text(
                                        self.zh,
                                        "rogue.price",
                                        &[&perk_name(p, self.zh)],
                                    )
                                })
                                .unwrap_or_else(|| tr_key(self.zh, "rogue.sold").into());
                            button(
                                rect(500., 210. + i as f32 * 64., 458., 52.),
                                &text,
                                frame.pointer,
                                run.gold >= 25 && run.shop[i].is_some(),
                            );
                        }
                        for i in 0..3 {
                            if rect(500., 210. + i as f32 * 64., 458., 52.).contains(frame.pointer)
                            {
                                if let Some(perk) = run.shop[i] {
                                    paragraph(
                                        &description(perk, self.zh),
                                        500.,
                                        435.,
                                        458.,
                                        17.,
                                        LIGHTGRAY,
                                    );
                                }
                            }
                        }
                        button(
                            rect(500., 492., 458., 30.),
                            tr_key(self.zh, "rogue.shop.reroll"),
                            frame.pointer,
                            run.gold >= 10,
                        );
                        for i in 0..3 {
                            button(
                                rect(500. + i as f32 * 155., 540., 145., 40.),
                                tr_key(
                                    self.zh,
                                    ["rogue.buy.hp", "rogue.buy.mp", "rogue.buy.cooldown"][i],
                                ),
                                frame.pointer,
                                run.gold >= 20,
                            );
                        }
                    } else {
                        paragraph(
                            tr_key(
                                self.zh,
                                if run.phase == Phase::Forge {
                                    "rogue.forge.help"
                                } else {
                                    "rogue.disc.help"
                                },
                            ),
                            500.,
                            220.,
                            458.,
                            18.,
                            LIGHTGRAY,
                        );
                        if let Some(p) = run.selected.and_then(|i| run.board[i]) {
                            label(
                                &perk_name(p, self.zh),
                                500.,
                                388.,
                                24.,
                                group_color(p.kind.group()),
                            );
                            paragraph(&description(p, self.zh), 500., 425., 458., 19., WHITE);
                        }
                        label(
                            &crate::format_text(
                                self.zh,
                                "rogue.moves",
                                &[&run.free_moves.to_string(), &run.move_cost().to_string()],
                            ),
                            500.,
                            570.,
                            18.,
                            GOLD,
                        );
                        let keys = keystone_summary(keystones(&run.board), self.zh);
                        if !keys.is_empty() {
                            label(
                                &crate::format_text(self.zh, "rogue.keystones", &[&keys]),
                                500.,
                                600.,
                                15.,
                                GOLD,
                            );
                        }
                    }
                    button(
                        action(0),
                        tr_key(self.zh, "rogue.dismantle"),
                        frame.pointer,
                        run.pending_fusion.is_none()
                            && run.selected.is_some()
                            && (run.free_moves > 0
                                || run.phase == Phase::Forge && run.gold >= run.move_cost()),
                    );
                    button(
                        action(2),
                        tr_key(self.zh, "rogue.route"),
                        frame.pointer,
                        run.pending_fusion.is_none(),
                    );
                }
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
                button(action(2), tr_key(self.zh, "build.new"), frame.pointer, true);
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
        let keys = keystone_summary(keystones(&self.rules(false).construction.perks), self.zh);
        if !keys.is_empty() {
            label(
                &crate::format_text(self.zh, "rogue.keystones", &[&keys]),
                64.,
                704.,
                13.,
                GOLD,
            );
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
                run.potions[i] > 0 && !self.enemy_turn,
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
        button(
            rect(20., 585., 110., 28.),
            tr_key(self.zh, "rogue.new"),
            frame.pointer,
            true,
        );
        if self.saved_rogue.is_some() {
            button(
                rect(136., 585., 110., 28.),
                tr_key(self.zh, "rogue.continue"),
                frame.pointer,
                true,
            );
        }
    }
    pub(super) fn roguelike_requested(&self, frame: &Frame) -> bool {
        !self.interface.opponent_step
            && (frame.key(KeyCode::B)
                || frame.clicked(MouseButton::Left)
                    && rect(20., 585., 110., 28.).contains(frame.pointer))
    }
    pub(super) fn continue_requested(&self, frame: &Frame) -> bool {
        self.saved_rogue.is_some()
            && !self.interface.opponent_step
            && (frame.key(KeyCode::C)
                || frame.clicked(MouseButton::Left)
                    && rect(136., 585., 110., 28.).contains(frame.pointer))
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
            let rows = hints::plan_pages(&ranked[..ranked.len().min(6)]);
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
