use super::*;
impl Session {
    pub(super) fn console_input(&mut self, frame: &mut Frame) -> bool {
        frame.was_console_open = self.console.open;
        self.console.sync_language(self.zh);
        self.console.input();
        self.process_console_command(frame)
    }
    /// Consume one queued debug command without reading keyboard or mouse input.
    pub(super) fn headless_console_input(&mut self, frame: &mut Frame) -> bool {
        frame.was_console_open = self.console.open;
        self.console.sync_language(self.zh);
        self.console.poll_commands();
        self.process_console_command(frame)
    }
    fn process_console_command(&mut self, frame: &mut Frame) -> bool {
        frame.command_move = None;
        frame.command_skill = None;
        frame.command_target = None;
        frame.command_aim = None;
        frame.restart_command = false;
        // Process one command per frame so multiple CLI commands retain their order.
        if let Some(line) = self.console.commands.pop_front() {
            self.console.record_command(&line);
            if !self.console.quiet() {
                self.console.say(&format!("> {line}"));
            }
            self.console
                .event("command", &line, &self.snapshot(), &self.snapshot());
            match debug::parse(&line) {
                Err(error) => self.console.say(error.message(self.console.zh)),
                Ok(command) => {
                    use debug::Command;
                    let command = match command {
                        Command::Shoot(slot, aim) => {
                            if !content::skills(self.hero_id, self.awakened[0])
                                .get(slot)
                                .is_some_and(|s| {
                                    content::skill_profile(*s, self.rules(false))
                                        .projectile
                                        .is_some()
                                })
                            {
                                self.console
                                    .say(tr_key(self.zh, "projectile.command_error"));
                                return false;
                            }
                            frame.command_aim = Some(aim);
                            Command::Cast(slot, (3, 3))
                        }
                        Command::CastPair(slot, a, b) => {
                            let paired = content::skills(self.hero_id, self.awakened[0])
                                .get(slot)
                                .is_some_and(|s| {
                                    content::skill_profile(*s, self.rules(false)).paired_target
                                });
                            if !paired {
                                self.console.say_tr(
                                    "This skill does not accept two targets",
                                    "该技能不接受两个目标",
                                );
                                return false;
                            }
                            self.target_anchor = Some(a);
                            Command::Cast(slot, b)
                        }
                        Command::Cast(slot, b) => {
                            self.target_anchor = None;
                            Command::Cast(slot, b)
                        }
                        other => other,
                    };
                    let before = self.snapshot();
                    match command {
                        Command::Help => self.console.help(),
                        Command::Status => {
                            let zh = self.console.zh;
                            let side = |enemy, id: usize, hp: i32, mp: i32| {
                                let hero = &HEROES[id];
                                let rules = self.rules(enemy);
                                format_text(
                                    zh,
                                    "debug.status.side",
                                    &[
                                        if zh { hero.zh } else { hero.en },
                                        &id.to_string(),
                                        &hp.to_string(),
                                        &content::health_cap_in(id, rules).to_string(),
                                        &mp.to_string(),
                                        &content::mana_cap_in(id, rules).to_string(),
                                    ],
                                )
                            };
                            let status = format_text(
                                zh,
                                "debug.status",
                                &[
                                    &side(false, self.hero_id, self.hp, self.mp),
                                    &side(true, self.enemy_id, self.enemy, self.enemy_mp),
                                    tr_key(
                                        zh,
                                        if self.enemy_turn {
                                            "ui.shared.enemy"
                                        } else {
                                            "ui.shared.you"
                                        },
                                    ),
                                    &self.pending.len().to_string(),
                                    &self.extra_bonus.to_string(),
                                    tr_key(
                                        zh,
                                        if self.armed {
                                            "debug.status.yes"
                                        } else {
                                            "debug.status.no"
                                        },
                                    ),
                                    tr_key(
                                        zh,
                                        [
                                            "ui.shared.beginner",
                                            "ui.shared.standard",
                                            "ui.shared.advanced",
                                        ][self.difficulty],
                                    ),
                                    tr_key(
                                        zh,
                                        if self.paused {
                                            "debug.status.yes"
                                        } else {
                                            "debug.status.no"
                                        },
                                    ),
                                ],
                            );
                            self.console.say(&status);
                        }
                        Command::Board => {
                            self.console.say_tr(
                                "Board: one row per line, tile types 0–6, top-left is 1 1",
                                "棋盘：每行 8 个方块类型（0～6），左上角为 1 1",
                            );
                            for (y, row) in self.b.iter().enumerate() {
                                self.console.say(&format!("{}: {:?}", y + 1, row));
                            }
                        }
                        Command::Export => self.console.export(),
                        Command::Undo(player) => {
                            if let Some((state, action)) = self.console.undo(player) {
                                self.restore(state);
                                self.console.event(
                                    "rollback",
                                    &format!("Restored before action {action}; command: {line}"),
                                    &before,
                                    &self.snapshot(),
                                );
                            } else {
                                self.console
                                    .say_tr("No matching action to undo", "没有可撤回的行动");
                            }
                        }
                        Command::Restart => frame.restart_command = true,
                        Command::Win => {
                            if self.choosing
                                || self.roguelike_between_battles()
                                || self.hp == 0
                                || self.enemy == 0
                            {
                                self.console
                                    .say(tr_key(self.console.zh, "debug.win.live_battle"));
                            } else {
                                self.console.checkpoint_edit(before.clone());
                                let mut won = before.clone();
                                won.enemy_hp = 0;
                                won.pending.clear();
                                won.charge_damage = None;
                                won.charge_remaining = 0.;
                                won.action_done = false;
                                won.deadline = 0.;
                                won.reward = false;
                                won.chain = 0;
                                won.paused = false;
                                self.restore(won);
                                self.console.open = false;
                                self.console
                                    .event("debug_edit", &line, &before, &self.snapshot());
                                self.finish_battle_if_decided();
                            }
                        }
                        Command::Move(a, c) => {
                            if self.choosing
                                || self.enemy_turn
                                || self.action_done
                                || self.presentation.busy()
                                || !self.pending.is_empty()
                                || self.hp == 0
                                || self.enemy == 0
                                || self.paused
                            {
                                self.console.say_tr("Move requires a live, unpaused player turn with no pending resolution","只能在玩家回合、未暂停且没有待结算时交换");
                            } else if !board::adjacent(a, c, self.hero_id) {
                                self.console.say_tr(
                                    "Move requires adjacent tiles",
                                    "交换的两个方块必须相邻",
                                );
                            } else {
                                frame.command_move = Some((a, c));
                                self.console.open = false;
                                self.targeting = None;
                            }
                        }
                        Command::Cast(slot, target) => {
                            let Some(&skill) =
                                content::skills(self.hero_id, self.awakened[0]).get(slot)
                            else {
                                self.console
                                    .say_tr("Skill slot is locked", "技能栏尚未解锁");
                                return false;
                            };
                            if self.choosing
                                || self.enemy_turn
                                || self.action_done
                                || self.presentation.busy()
                                || !self.pending.is_empty()
                                || self.hp == 0
                                || self.enemy == 0
                                || self.paused
                            {
                                self.console.say_tr("Cast requires a live, unpaused player turn with no pending resolution","只能在玩家回合、未暂停且没有待结算时施法");
                            } else if self.cooldowns.remaining(0, skill) > 0 {
                                self.console.say_tr("Skill is cooling down", "技能冷却中");
                            } else if content::payment_in(
                                self.hero_id,
                                self.hp,
                                self.mp,
                                skill,
                                self.rules(false),
                            )
                            .is_none()
                            {
                                self.console.say_tr("Not enough mana", "魔力不足");
                            } else if !content::preparation_available(
                                skill,
                                self.rules(false),
                                self.armed,
                                self.extra_bonus,
                            ) {
                                self.console.say_tr(
                                    "Preparation skill is already active",
                                    "准备类技能已经生效",
                                );
                            } else {
                                frame.command_skill = Some(skill);
                                frame.command_target = Some(target);
                                self.console.open = false;
                                self.targeting = None;
                            }
                        }
                        Command::Ai(level) => {
                            if self.choosing || !self.rendering {
                                self.difficulty = level;
                                self.console
                                    .say_tr("AI difficulty updated", "已设置 AI 难度");
                            } else {
                                self.console.say_tr("AI difficulty is locked during battle; return to the main menu to choose a new difficulty","战斗中 AI 难度已锁定，回到主菜单才能重新选择");
                            }
                        }
                        Command::Lang(choice) => self.console.set_language(choice, self.zh),
                        command => {
                            let allowed = !self.action_done
                                && self.pending.is_empty()
                                && !self.presentation.busy();
                            if !allowed
                                && !matches!(
                                    command,
                                    Command::Hp(..)
                                        | Command::Mp(..)
                                        | Command::Ai(..)
                                        | Command::Pause(..)
                                )
                            {
                                self.console.say_tr(
                                    "Wait for resolution, or undo before editing board/turn",
                                    "请等待结算完成，或先 undo，再修改棋盘或回合",
                                );
                            } else {
                                self.console.checkpoint_edit(before.clone());
                                if matches!(
                                    command,
                                    Command::Hero(..)
                                        | Command::SetTile(..)
                                        | Command::LoadBoard(..)
                                        | Command::Shuffle
                                        | Command::Turn(..)
                                        | Command::Resolve
                                ) {
                                    if let Some(effects) = &mut self.skill_effects {
                                        effects.cancel_actors();
                                    }
                                }
                                match command {
                                    Command::Hero(side, id) => {
                                        self.awakened[side as usize] = false;
                                        self.new_role_states[side as usize] = Default::default();
                                        self.cooldowns.0[side as usize] =
                                            [0; content::Skill::ALL.len()];
                                        if side {
                                            self.enemy_id = id;
                                            self.enemy = HEROES[id].hp;
                                            self.enemy_mp = 0;
                                        } else {
                                            self.hero_id = id;
                                            self.hp = HEROES[id].hp;
                                            self.mp = 0;
                                        }
                                        self.refresh_actor_textures();
                                        if !side {
                                            self.refresh_preview(0);
                                        }
                                        self.bonuses[side as usize] = 0;
                                        self.armed_sides[side as usize] = false;
                                        if self.enemy_turn == side {
                                            self.extra_bonus = 0;
                                            self.armed = false;
                                        }
                                    }
                                    Command::Bonus(side, value) => {
                                        self.bonuses[side as usize] = value;
                                        if self.enemy_turn == side {
                                            self.extra_bonus = value;
                                        }
                                    }
                                    Command::Armed(side, value) => {
                                        self.armed_sides[side as usize] = value;
                                        if self.enemy_turn == side {
                                            self.armed = value;
                                        }
                                    }
                                    Command::SetTile(x, y, kind) => self.b[y][x] = kind,
                                    Command::LoadBoard(board) => self.b = board,
                                    Command::Shuffle => self.b = fresh(),
                                    Command::Seed(seed) => rng::srand(seed),
                                    Command::Hp(side, value) => {
                                        let rules = self.rules(side);
                                        if side {
                                            self.enemy = value
                                                .min(content::health_cap_in(self.enemy_id, rules));
                                        } else {
                                            self.hp = value
                                                .min(content::health_cap_in(self.hero_id, rules));
                                        }
                                    }
                                    Command::Mp(side, value) => {
                                        let rules = self.rules(side);
                                        if side {
                                            self.enemy_mp = value
                                                .min(content::mana_cap_in(self.enemy_id, rules));
                                        } else {
                                            self.mp = value
                                                .min(content::mana_cap_in(self.hero_id, rules));
                                        }
                                    }
                                    Command::Turn(side) => {
                                        self.bonuses[self.enemy_turn as usize] = self.extra_bonus;
                                        self.armed_sides[self.enemy_turn as usize] = self.armed;
                                        self.enemy_turn = side;
                                        self.extra_bonus = self.bonuses[side as usize];
                                        self.armed = self.armed_sides[side as usize];
                                        self.enemy_clock = 0.;
                                        self.turn_log.next(side);
                                    }
                                    Command::Pause(value) => self.paused = value,
                                    Command::Resolve => {
                                        self.pending = self.board_mechanics.matches(&self.b);
                                        self.action_done = true;
                                        self.deadline = 0.28;
                                        self.reward = true;
                                        self.chain = 1;
                                        self.console.open = false;
                                    }
                                    _ => unreachable!(),
                                }
                                self.selected = None;
                                self.targeting = None;
                                self.choosing = false;
                                self.game_over_logged = false;
                                self.console
                                    .event("debug_edit", &line, &before, &self.snapshot());
                            }
                        }
                    }
                }
            }
        }

        true
    }
}
