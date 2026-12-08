use super::*;
impl Session {
    pub(super) fn resolve_pending(&mut self, dt: f64) {
        if !self.presentation.busy() {
            self.deadline -= dt;
        }
        if self.deadline <= 0. && !self.presentation.busy() {
            let fall_delay = self
                .skill_effects
                .as_mut()
                .map(|effects| {
                    effects.board_cleared(
                        &self.pending,
                        self.enemy_turn,
                        self.console.gameplay_action(),
                    )
                })
                .unwrap_or(0.);
            if !self.muted {
                if let Some(audio) = &self.audio {
                    audio.crush();
                }
            }
            let before = self.snapshot();
            let cleared: Vec<_> = self.pending.iter().map(|&(x, y)| (x + 1, y + 1)).collect();
            let rewarded = self.reward;
            let bonus = content::reward_scale(self.chain.max(1) as usize, self.extra_bonus);
            let id = if self.enemy_turn {
                self.enemy_id
            } else {
                self.hero_id
            };
            let batch = if self.reward {
                content::clear_batch_in(
                    id,
                    if self.enemy_turn { self.enemy } else { self.hp },
                    if self.enemy_turn {
                        self.enemy_mp
                    } else {
                        self.mp
                    },
                    &self.b,
                    &self.pending,
                    self.chain.max(1) as usize,
                    self.extra_bonus,
                    content::Rules {
                        initial_loot: self.reward_skill.is_some_and(|s| {
                            content::skill_profile(s, self.rules(self.enemy_turn)).initial_loot
                        }),
                        ..self.rules(self.enemy_turn)
                    },
                )
            } else {
                content::RewardBatch::default()
            };
            let (heal, damage, mana) = batch.totals();
            if self.reward && self.chain == 1 {
                self.new_role_states[self.enemy_turn as usize]
                    .direct_tiles
                    .extend(
                        self.pending
                            .iter()
                            .filter_map(|&(x, y)| (self.b[y][x] < 7).then_some(self.b[y][x])),
                    );
            }
            self.reward_skill = None;
            if self.reward {
                self.extra_bonus = 0;
                self.new_role_states[self.enemy_turn as usize]
                    .statuses
                    .consume(content::StatusDuration::UntilClear);
            }
            for &(x, y) in &self.pending {
                self.b[y][x] = 255;
            }
            let applied = self.apply_batch_rewards(batch);
            let fallback = tr_key(self.zh, "ui.resolution.resolve_pending.clear");
            let actor_source = applied
                .actor_health_source
                .map(|source| source.name(self.zh))
                .unwrap_or(fallback);
            let opponent_source = applied
                .opponent_health_source
                .map(|source| source.name(self.zh))
                .unwrap_or(fallback);
            self.presentation.health_sources(
                [before.hp, before.enemy_hp],
                [self.hp, self.enemy],
                self.enemy_turn,
                [actor_source, opponent_source],
                [0, applied.hit.restored],
            );
            let actual_heal = if self.enemy_turn {
                self.enemy - before.enemy_hp
            } else {
                self.hp - before.hp
            };
            let actual_damage = applied.hit.damage;
            let actual_mana = if self.enemy_turn {
                self.enemy_mp - before.enemy_mp
            } else {
                self.mp - before.mp
            };
            self.turn_log
                .current
                .add(actual_heal, actual_damage, actual_mana);
            self.turn_log.current.chain = self.turn_log.current.chain.max(self.chain.max(1));
            if self.reward {
                let wave = (self.chain > 1)
                    .then(|| reward_summary(self.zh, actual_heal, actual_damage, actual_mana))
                    .flatten();
                self.feedback = wave.map_or_else(String::new, |summary| {
                    format_text(self.zh, "combat.latest_clear", &[&summary])
                });
                self.feedback_time = if self.feedback.is_empty() { 0. } else { 2. };
            }
            let falls = board::drop_board_in(&mut self.b, self.board_mechanics)
                .expect("validated board topology");
            // Freeze the complete movement list before dispatching transit rewards.
            // Each owner receives their own passive yield, including off-turn crossings.
            for side in [false, true] {
                let id = if side { self.enemy_id } else { self.hero_id };
                let (hp, mp) = if side {
                    (self.enemy, self.enemy_mp)
                } else {
                    (self.hp, self.mp)
                };
                let batch = content::portal_transit_batch(id, hp, mp, &falls, self.rules(side));
                if !batch.events.is_empty() {
                    let applied = self.apply_batch_rewards_for(batch, side);
                    if side == self.enemy_turn {
                        let (after_hp, after_mp) = if side {
                            (self.enemy, self.enemy_mp)
                        } else {
                            (self.hp, self.mp)
                        };
                        self.turn_log
                            .current
                            .add(after_hp - hp, applied.hit.damage, after_mp - mp);
                    }
                }
            }
            self.presentation.fall(falls);
            self.presentation.delay_fall(fall_delay);
            self.pending = self.board_mechanics.matches(&self.b);
            self.reward = true;
            if !self.pending.is_empty() {
                self.chain += 1;
                self.deadline = CLEAR_TIME;
            } else {
                self.deadline = TURN_HOLD;
            }
            self.console.event("resolution",&format!("cells={:?} reward={} multiplier_percent={} heal={} damage={} mana={} chain={} refreshed={} actual_heal={} actual_damage={} actual_mana={}",cleared,rewarded,bonus,heal,damage,mana,self.chain,false,actual_heal,actual_damage,actual_mana),&before,&self.snapshot());
        }
    }
}
