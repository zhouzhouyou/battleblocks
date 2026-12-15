use super::*;
impl Session {
    pub(in crate::app) fn draw_skill_cards(
        &mut self,
        frame: &Frame,
        player_hover: Option<(content::Skill, bool)>,
    ) {
        let muted = Color::from_rgba(167, 181, 201, 255);
        for enemy_side in [false, true] {
            let side = usize::from(enemy_side);
            let (id, health, mana) = if enemy_side {
                (self.enemy_id, self.enemy, self.enemy_mp)
            } else {
                (self.hero_id, self.hp, self.mp)
            };
            let rules = self.rules(enemy_side);
            let blood_payment = content::ability_capabilities(id, rules).blood_payment;
            let (armed, bonus) = if enemy_side == self.enemy_turn {
                (self.armed, self.extra_bonus)
            } else {
                (self.armed_sides[side], self.bonuses[side])
            };
            for (i, &skill) in content::skills(id, self.awakened[side]).iter().enumerate() {
                let (r, name_y, detail_y, name_size) = if enemy_side {
                    (enemy_skill_rect(i), 18., 35., 17.)
                } else {
                    (player_skill_rect(i), 23., 43., 18.)
                };
                let remaining = self.cooldowns.remaining(side, skill);
                let nominal = content::skill_cost_in(id, skill, rules);
                let payment = content::payment_in(id, health, mana, skill, rules);
                let funded = payment.is_some();
                let prepared = content::preparation_available(skill, rules, armed, bonus);
                let ready = remaining == 0 && funded && prepared;
                let targeted = !enemy_side && self.targeting == Some(skill);
                let highlighted = if enemy_side {
                    r.contains(frame.pointer)
                } else {
                    player_hover.is_some_and(|(s, _)| s == skill)
                };
                let (ready_fill, ready_edge, hover) = if enemy_side {
                    (
                        Color::from_rgba(43, 41, 42, 255),
                        Color::from_rgba(102, 78, 64, 255),
                        ORANGE,
                    )
                } else {
                    (
                        Color::from_rgba(29, 47, 62, 255),
                        Color::from_rgba(65, 101, 128, 255),
                        SKYBLUE,
                    )
                };
                let fill = if ready || targeted {
                    ready_fill
                } else {
                    Color::from_rgba(24, 31, 43, 255)
                };
                let edge = if targeted {
                    GOLD
                } else if highlighted {
                    hover
                } else if ready {
                    ready_edge
                } else {
                    Color::from_rgba(49, 61, 79, 255)
                };
                draw_rectangle(r.x, r.y, r.w, r.h, fill);
                outline(r.x, r.y, r.w, r.h, if targeted { 2. } else { 1. }, edge);
                icons::draw(skill, r.x + 8., r.y + 7., 24.);

                let title = content::skill_name_in(skill, rules, self.zh);
                let left = r.x + 40.;
                let right = r.right() - 9.;
                label(
                    &title,
                    left,
                    r.y + name_y,
                    fit_size(&title, name_size, right - left),
                    if targeted {
                        GOLD
                    } else if ready {
                        WHITE
                    } else {
                        muted
                    },
                );

                let (cost_mana, blood) = payment.map(|p| (p.mana, p.blood)).unwrap_or((nominal, 0));
                let cost = cost_text(self.zh, cost_mana, blood);
                let detail_size = if enemy_side { 13. } else { 14. };
                let mut cost_right = right;
                if remaining > 0 || !funded || !prepared {
                    let (status, tint) = if remaining > 0 {
                        (
                            format_text(
                                self.zh,
                                "ui.skills.card.cooling",
                                &[&remaining.to_string()],
                            ),
                            Color::from_rgba(251, 214, 151, 255),
                        )
                    } else if !prepared {
                        (tr_key(self.zh, "ui.skills.card.prepared").to_owned(), muted)
                    } else if mana < nominal && !blood_payment {
                        (
                            tr_key(self.zh, "ui.skills.card.missing_mana").to_owned(),
                            muted,
                        )
                    } else {
                        (
                            tr_key(self.zh, "ui.skills.card.unavailable").to_owned(),
                            muted,
                        )
                    };
                    let size = fit_size(&status, detail_size, 85.);
                    let width = label_width(&status, size);
                    let x = right - width;
                    label(&status, x, r.y + detail_y, size, tint);
                    cost_right = x - 10.;
                }
                label(
                    &cost,
                    left,
                    r.y + detail_y,
                    fit_size(&cost, detail_size, cost_right - left),
                    if blood > 0 {
                        PINK
                    } else if funded {
                        MANA_METER
                    } else {
                        muted
                    },
                );

                if !enemy_side {
                    let mut cd_x = right;
                    if remaining == 0 && skill.cooldown() > 0 {
                        let cd = format_text(
                            self.zh,
                            "ui.skills.card.base_cooldown",
                            &[&skill.cooldown().to_string()],
                        );
                        let size = 12.;
                        cd_x -= label_width(&cd, size);
                        label(&cd, cd_x, r.y + 59., size, muted);
                    }
                    if !content::effective_skill(skill, rules).ends_turn() {
                        let note = content::role_text("Skill.continue", self.zh);
                        label(
                            note,
                            left,
                            r.y + 59.,
                            fit_size(note, 13., cd_x - left - 8.),
                            GOLD,
                        );
                    }
                }
            }
        }
    }

    pub(in crate::app) fn draw_skill_details(
        &mut self,
        frame: &Frame,
        hover_context: Option<(content::Skill, bool)>,
    ) {
        let healing = [false, true].map(|side| {
            self.skill_effects
                .as_ref()
                .is_some_and(|fx| fx.healing_active(side))
        });
        self.presentation.draw_health(self.zh, healing);
        let detail_context = self.targeting.map(|skill| (skill, false)).or(hover_context);
        if let Some((skill, is_enemy)) = detail_context {
            let (id, health, mana, opponent, boost) = if is_enemy {
                (
                    self.enemy_id,
                    self.enemy,
                    self.enemy_mp,
                    self.hp,
                    if self.enemy_turn {
                        self.extra_bonus
                    } else {
                        self.bonuses[1]
                    },
                )
            } else {
                (self.hero_id, self.hp, self.mp, self.enemy, self.extra_bonus)
            };
            if !is_enemy
                && self.targeting == Some(skill)
                && content::skill_profile(skill, self.rules(false))
                    .projectile
                    .is_some()
            {
                return;
            }
            let x = sidebar_x(!is_enemy, if is_enemy { 14. } else { 790. });
            let y = 208.;
            let width = 220.;
            let rules = self.rules(is_enemy);
            let profile = content::skill_profile(skill, rules);
            let name = content::skill_name_in(skill, rules, self.zh);
            let owner = tr_key(
                self.zh,
                if is_enemy {
                    "ui.shared.enemy"
                } else {
                    "ui.shared.you"
                },
            );
            let payment = content::payment_in(id, health, mana, skill, rules);
            let nominal = content::skill_cost_in(id, skill, rules);
            let (mana_cost, blood) = payment.map(|p| (p.mana, p.blood)).unwrap_or((nominal, 0));
            let cost = cost_text(self.zh, mana_cost, blood);

            let mut rows = Vec::new();
            let mut push = |text: &str, size: f32, color, gap| {
                for (i, line) in wrap_label_text(text, size, width - 24.)
                    .into_iter()
                    .enumerate()
                {
                    rows.push((line, size, color, if i == 0 { gap } else { 0. }));
                }
            };
            push(
                &format_text(self.zh, "ui.skills.detail.heading", &[owner, &name]),
                20.,
                WHITE,
                0.,
            );
            push(
                &format_text(self.zh, "ui.skills.draw_skill_details.cost", &[&cost]),
                16.,
                if blood > 0 { PINK } else { MANA_METER },
                2.,
            );
            push(
                content::skill_description_in(skill, rules, self.zh),
                15.,
                UI_SECONDARY,
                12.,
            );

            let targeted = content::targeted_in(skill, rules);
            let exact_target = if !is_enemy && self.targeting == Some(skill) && targeted {
                board_cell_at(frame.pointer)
            } else {
                None
            };
            if profile.paired_target && (is_enemy || self.target_anchor.is_none()) {
                push(
                    tr_key(self.zh, "ui.portal.choose_first_preview"),
                    15.,
                    GOLD,
                    12.,
                );
            } else if exact_target
                .is_some_and(|cell| !content::legal_target(id, health, skill, &self.b, cell, rules))
            {
                push(tr_key(self.zh, "note.invalid_target"), 15., PINK, 12.);
            } else if !profile.force_move {
                let forecast_mana = if payment.is_some() {
                    mana
                } else {
                    mana.max(nominal)
                };
                let range = (targeted || profile.random_target) && exact_target.is_none();
                let (low, high) = if range {
                    // Hovering a target-selection skill asks for a range over
                    // every legal cell. The answer only changes with the
                    // position, so reuse it across the frames of one hover.
                    let key = SkillRangeKey {
                        board: self.b,
                        skill,
                        hero: id,
                        hp: health,
                        mp: forecast_mana,
                        opponent_hp: opponent,
                        bonus: boost,
                        rules,
                    };
                    match self
                        .skill_range_cache
                        .as_ref()
                        .filter(|(cached, _)| *cached == key)
                        .map(|(_, value)| *value)
                    {
                        Some(value) => value,
                        None => {
                            let value = content::preview_range_in(
                                skill,
                                &self.b,
                                id,
                                health,
                                forecast_mana,
                                opponent,
                                boost,
                                rules,
                            );
                            self.skill_range_cache = Some((key, value));
                            value
                        }
                    }
                } else {
                    let result = content::preview_rewards_in(
                        skill,
                        &self.b,
                        exact_target.unwrap_or((3, 3)),
                        id,
                        health,
                        forecast_mana,
                        opponent,
                        boost,
                        rules,
                    );
                    (result, result)
                };

                let health_key = ["ui.skills.detail.your_hp", "ui.skills.detail.enemy_hp"];
                let health_color = [HEALTH_METER, ENEMY_HEALTH_METER];
                let side = usize::from(is_enemy);
                let changes = [
                    (
                        health,
                        low.health_after,
                        high.health_after,
                        health_key[side],
                        if low.health_after < health && low.blood_cost > 0 {
                            PINK
                        } else {
                            health_color[side]
                        },
                        true,
                    ),
                    (
                        opponent,
                        low.enemy_health_after,
                        high.enemy_health_after,
                        health_key[1 - side],
                        health_color[1 - side],
                        true,
                    ),
                    (
                        mana,
                        low.mana_after,
                        high.mana_after,
                        "ui.skills.detail.mana",
                        MANA_METER,
                        payment.is_some(),
                    ),
                ];
                let mut has_changes = false;
                for (before, min, max, key, color, visible) in changes {
                    if !visible || (before == min && before == max) {
                        continue;
                    }
                    if !has_changes {
                        let key = if payment.is_some() {
                            "ui.skills.detail.forecast"
                        } else {
                            "ui.skills.detail.forecast_funded"
                        };
                        push(tr_key(self.zh, key), 14., UI_SECONDARY, 14.);
                        has_changes = true;
                    }
                    let after = if min == max {
                        min.to_string()
                    } else {
                        format_text(
                            self.zh,
                            "ui.skills.detail.range",
                            &[&min.to_string(), &max.to_string()],
                        )
                    };
                    push(
                        &format_text(self.zh, key, &[&before.to_string(), &after]),
                        16.,
                        color,
                        2.,
                    );
                }
                let side_key = ["ui.shared.you", "ui.shared.enemy"];
                for (can_awaken, will_awaken, index) in [
                    (high.awakens_self, low.awakens_self, side),
                    (high.awakens_enemy, low.awakens_enemy, 1 - side),
                ] {
                    if can_awaken {
                        let key = if will_awaken {
                            "ui.skills.detail.awakens"
                        } else {
                            "ui.skills.detail.may_awaken"
                        };
                        push(
                            &format_text(self.zh, key, &[tr_key(self.zh, side_key[index])]),
                            14.,
                            GOLD,
                            6.,
                        );
                    }
                }
                if payment.is_none() {
                    let key = if content::ability_capabilities(id, rules).blood_payment
                        && mana < nominal
                    {
                        "ui.skills.draw_skill_details.not_enough_hp_must_leave_1"
                    } else if mana < nominal {
                        "ui.skills.card.missing_mana"
                    } else {
                        "ui.skills.card.unavailable"
                    };
                    push(tr_key(self.zh, key), 15., PINK, 9.);
                } else if exact_target.is_some() {
                    push(
                        tr_key(
                            self.zh,
                            "ui.skills.draw_skill_details.click_board_to_confirm",
                        ),
                        15.,
                        UI_FOCUS,
                        9.,
                    );
                }
                if has_changes {
                    push(
                        tr_key(
                            self.zh,
                            "ui.skills.draw_skill_details.refill_cascades_excluded",
                        ),
                        12.,
                        UI_SECONDARY,
                        8.,
                    );
                }
            }

            let height = rows
                .iter()
                .map(|(_, size, _, gap)| size + 4. + gap)
                .sum::<f32>();
            let scale = (410. / height).min(1.);
            flush_labels();
            draw_rectangle(x, y, width, height * scale + 24., UI_POPOVER);
            outline(
                x,
                y,
                width,
                height * scale + 24.,
                1.,
                if is_enemy { UI_ENEMY } else { UI_FOCUS },
            );
            let mut baseline = y + 12.;
            for (text, size, color, gap) in rows {
                baseline += (size + gap) * scale;
                label(&text, x + 12., baseline, size * scale, color);
                baseline += 4. * scale;
            }
        }
    }
}
