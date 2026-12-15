use super::*;

/// A falling-block glyph: a 2x2 cluster with motion lines and an arrow pointing
/// where tiles settle. It reads without any aviation or level-training knowledge.
fn draw_gravity_glyph(center: Vec2, gravity: board::Gravity, accent: Color) {
    let (dx, dy) = gravity.vector();
    let d = vec2(dx as f32, dy as f32);
    let n = vec2(-d.y, d.x);
    let block = center - d * 3.;
    for (side, along, color) in [
        (-1., -1., Color::from_rgba(86, 148, 208, 255)),
        (1., -1., Color::from_rgba(101, 180, 108, 255)),
        (-1., 1., Color::from_rgba(206, 123, 72, 255)),
        (1., 1., Color::from_rgba(158, 118, 197, 255)),
    ] {
        let cell = block + n * (side * 3.) + d * (along * 3.);
        draw_rectangle(cell.x - 2.5, cell.y - 2.5, 5., 5., color);
    }
    let tail = block + d * 6.;
    let tip = center + d * 12.;
    draw_line(tail.x, tail.y, tip.x, tip.y, 2., accent);
    draw_triangle(tip, tip - d * 5. + n * 3.5, tip - d * 5. - n * 3.5, accent);
}
impl Session {
    pub(in crate::app) fn draw_actors(&mut self, frame: &Frame) {
        clear_background(UI_CANVAS);
        set_camera(&frame.cam);
        procedural_board();
        for enemy_side in [false, true] {
            let panel = side_panel_rect(enemy_side);
            let active_side = enemy_side == self.enemy_turn && self.hp > 0 && self.enemy > 0;
            let accent = if enemy_side { UI_ENEMY } else { UI_FOCUS };
            let surface = if enemy_side {
                Color::from_rgba(41, 37, 44, 255)
            } else if active_side {
                Color::from_rgba(28, 48, 57, 255)
            } else {
                UI_SURFACE
            };
            draw_rectangle(panel.x, panel.y, panel.w, panel.h, surface);
            outline(panel.x, panel.y, panel.w, panel.h, 1., UI_EDGE);
            if active_side {
                draw_rectangle(panel.x + 1., panel.y + 1., panel.w - 2., 3., accent);
            }
            let (id, health, mana) = if enemy_side {
                (self.enemy_id, self.enemy, self.enemy_mp)
            } else {
                (self.hero_id, self.hp, self.mp)
            };
            let x = panel.x + 12.;
            let name = if self.zh {
                HEROES[id].zh
            } else {
                HEROES[id].en
            };
            let show_awake = self.awakened[enemy_side as usize]
                && self.presentation.awakened_visible(enemy_side);
            let mut name_width = panel.w - 24.;
            if show_awake {
                let stage = tr_key(self.zh, "ui.resource.awakened");
                let size = 13.;
                let width = label_width(stage, size);
                label(stage, x + name_width - width, 116., size, GOLD);
                name_width -= width + 10.;
            }
            label(name, x, 116., fit_size(name, 24., name_width), WHITE);

            let rules = self.rules(enemy_side);
            let health_cap = content::health_cap_in(id, rules);
            let (shown_hp, shown_hp_cap, extent) =
                self.presentation.health_bar(enemy_side, health, health_cap);
            let mut health_bar = battle_resource_bar(enemy_side, false);
            health_bar.w *= extent;
            let health_color = if enemy_side {
                ENEMY_HEALTH_METER
            } else {
                HEALTH_METER
            };
            draw_resource_value(
                battle_resource_bar(enemy_side, false),
                tr_key(self.zh, "ui.shared.hp"),
                shown_hp.round() as i32,
                Some(shown_hp_cap.round() as i32),
                health_color,
                self.zh,
            );
            draw_resource_track(
                health_bar,
                shown_hp / shown_hp_cap.max(1.),
                1.,
                health_color,
            );
            if !self.awakened[enemy_side as usize] {
                let threshold = health_cap * content::AWAKENING_LINES[id] / 100;
                draw_awakening_marker(health_bar, threshold as f32 / health_cap as f32);
            }

            let mana_bar = battle_resource_bar(enemy_side, true);
            let mana_before_awake = content::mana_cap_in(
                id,
                content::Rules {
                    awake: false,
                    ..rules
                },
            );
            let mana_after_awake = content::mana_cap_in(
                id,
                content::Rules {
                    awake: true,
                    ..rules
                },
            );
            let mana_cap = content::mana_cap_in(id, rules);
            let (shown_mp, shown_mp_cap, _) =
                self.presentation
                    .mana_bar(enemy_side, mana, mana_before_awake, mana_cap);
            let visual_max = mana_before_awake.max(mana_after_awake) as f32;
            draw_resource_value(
                mana_bar,
                tr_key(self.zh, "ui.shared.mp"),
                shown_mp.round() as i32,
                Some(shown_mp_cap.round() as i32),
                MANA_METER,
                self.zh,
            );
            draw_resource_track(
                mana_bar,
                shown_mp / visual_max,
                shown_mp_cap / visual_max,
                MANA_METER,
            );
            if mana_before_awake < mana_after_awake {
                let boundary = mana_bar.x + mana_bar.w * mana_before_awake as f32 / visual_max;
                let lock_x = (boundary + mana_bar.right()) / 2. - 5.5;
                if !self.awakened[enemy_side as usize] {
                    draw_lock(lock_x, mana_bar.y - 2., MANA_METER);
                } else if let Some(t) = self.presentation.awakening_progress(enemy_side) {
                    draw_breaking_lock(lock_x, mana_bar.y - 2., t, MANA_METER);
                }
            }
            let show_shadow = sprites::shadow_form(
                id,
                show_awake,
                self.new_role_states[enemy_side as usize].statuses,
            );
            let sprite = if show_shadow {
                &sprites::AWAKENED[id]
            } else {
                &sprites::SPRITES[id]
            };
            let mut cast_elapsed = presentation::CAST_TIME - self.cast_time;
            let mut cast_clip = sprites::cast_clip(id, show_shadow, self.last_cast);
            let mut casting = cast_clip.is_some()
                && self.last_cast.is_some()
                && self.last_cast_enemy == enemy_side
                && self.cast_time > 0.;
            let synchronized =
                sprite.legacy_awake() || cast_clip.is_some_and(|clip| clip.impact.is_some());
            if let Some((clip, moment)) = cast_clip.filter(|clip| clip.impact.is_some()).zip(
                self.skill_effects.as_ref().and_then(|effects| {
                    effects.actor_moment(enemy_side, self.hp <= 0 || self.enemy <= 0)
                }),
            ) {
                cast_elapsed = clip.aligned_time(moment);
                casting = cast_elapsed < clip.duration();
            }
            if sprite.legacy_awake() {
                let sample = self.skill_effects.as_ref().and_then(|effects| {
                    effects.actor_sample(
                        enemy_side,
                        self.console.gameplay_action(),
                        self.hp <= 0 || self.enemy <= 0,
                    )
                });
                casting = sample.is_some();
                if let Some((clip, elapsed)) = sample {
                    cast_clip = Some(clip);
                    cast_elapsed = elapsed;
                }
            }
            let idle_elapsed = if synchronized {
                self.skill_effects
                    .as_mut()
                    .map(|effects| effects.idle_elapsed(enemy_side, casting, show_shadow))
                    .unwrap_or(0.)
            } else {
                get_time()
            };
            let role_state = &self.new_role_states[enemy_side as usize];
            let sleeping = effects::sleeping(
                role_state.statuses.contains(content::StatusId::Sleep),
                role_state.sleep_pending,
                (self.cast_time > 0. && self.last_cast_enemy == enemy_side)
                    || self
                        .skill_effects
                        .as_ref()
                        .is_some_and(|effects| effects.holds_board()),
            );
            let sleep_clip = sprite.sleep.filter(|_| sleeping);
            let sleep_elapsed = self
                .skill_effects
                .as_mut()
                .map(|effects| effects.sleep_elapsed(enemy_side, sleeping))
                .unwrap_or(0.);
            let (clip, elapsed) = if casting {
                (cast_clip.unwrap(), cast_elapsed)
            } else if let Some(clip) = sleep_clip {
                (clip, sleep_elapsed)
            } else {
                (sprite.idle(), idle_elapsed)
            };
            let mut area = sprite_rect(enemy_side);
            if content::ability_capabilities(id, self.rules(enemy_side)).reach_visual {
                let target = if show_awake {
                    [80, 60, 40]
                        .iter()
                        .filter(|&&v| health * 100 <= health_cap * v)
                        .count() as f32
                } else {
                    0.
                };
                let cover = self.book_cover().clone();
                let pages = self.book_pages().clone();
                let bottom = self.book_bottom().clone();
                let shown = &mut self.book_levels[enemy_side as usize];
                *shown += (target - *shown).clamp(-(frame.dt as f32) * 5., (frame.dt as f32) * 5.);
                if *shown > 0.01 {
                    let scale = role_scale(area) * 0.5;
                    let foot_y = area.y + area.h;
                    let height = 8. + 3. * (*shown);
                    let x = area.x + area.w / 2. - 44.;
                    for (tex, y, h) in [
                        (&cover, foot_y - height * scale, 6. * scale),
                        (
                            &pages,
                            foot_y - (height - 6.) * scale,
                            3. * (*shown) * scale,
                        ),
                        (&bottom, foot_y - 2. * scale, 2. * scale),
                    ] {
                        draw_texture_ex(
                            tex,
                            x,
                            y,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(88., h)),
                                ..Default::default()
                            },
                        );
                    }
                    area.h -= height * scale;
                }
            }
            let foot = vec2(area.x + area.w / 2., area.y + area.h);
            let jump = self
                .skill_effects
                .as_ref()
                .and_then(|effects| effects.jump_elapsed(enemy_side));
            if let Some(elapsed) = jump {
                area.y -= effects::jump_lift(elapsed);
                if let Some(effects) = &self.skill_effects {
                    effects.draw_landing(foot, elapsed, false, enemy_side);
                }
            }
            if let Some(effects) = &self.skill_effects {
                effects.draw_heal(foot, false, enemy_side);
            }
            // TODO: Revisit hand/aim synchronization after the character proportions pass visual review.
            if self.battle_sprite_ready(enemy_side, show_shadow) {
                actor(
                    if show_shadow {
                        self.awake_texture(enemy_side)
                    } else if enemy_side {
                        self.enemy_texture()
                    } else {
                        self.player_texture()
                    },
                    sprite,
                    area,
                    elapsed,
                    clip,
                );
            } else {
                // The web build is still fetching this atlas; summon the actor
                // instead of freezing the battle on a loading page.
                crate::loading_portal(area, self.thumbs(), id, get_time());
            }
            if let Some(elapsed) = jump {
                if let Some(effects) = &self.skill_effects {
                    effects.draw_landing(foot, elapsed, true, enemy_side);
                }
            }
            if let Some(effects) = &self.skill_effects {
                effects.draw_heal(foot, true, enemy_side);
            }
            if sleeping {
                if let Some(effects) = &self.skill_effects {
                    effects.draw_sleep(area, foot, sleep_clip.is_some(), enemy_side);
                }
            }
        }
    }
    pub(in crate::app) fn draw_turns(&mut self, frame: &Frame) {
        self.draw_battle_status();
        self.interface
            .draw_top(false, self.muted, self.paused, frame.pointer, self.zh);
        // Two-row turn indicator above the board. The current turn, next to the board,
        // stands out: who acts, what was done so far, its running result and the cascade
        // depth. The previous turn sits above it in muted colors.
        let current = current_turn_rect();
        let over = self.hp == 0 || self.enemy == 0;
        let turn_color = if over {
            GOLD
        } else if self.enemy_turn {
            UI_ENEMY
        } else {
            UI_FOCUS
        };
        draw_rectangle(current.x, current.y, current.w, current.h, UI_POPOVER);
        outline(current.x, current.y, current.w, current.h, 1., turn_color);
        let chip = Rect::new(current.x + 5., current.y + 5., 104., current.h - 10.);
        draw_rectangle(
            chip.x,
            chip.y,
            chip.w,
            chip.h,
            Color::new(
                turn_color.r * 0.3,
                turn_color.g * 0.3,
                turn_color.b * 0.3,
                1.,
            ),
        );
        label_centered(
            if self.enemy == 0 {
                tr_key(self.zh, "battle.outcome.victory")
            } else if self.hp == 0 {
                tr_key(self.zh, "ui.hud.draw_turns.defeat")
            } else if self.enemy_turn {
                tr_key(self.zh, "ui.hud.draw_turns.enemy_turn")
            } else {
                tr_key(self.zh, "ui.hud.draw_turns.your_turn")
            },
            chip.x + chip.w / 2.,
            chip.y + 23.,
            18.,
            turn_color,
        );
        let choosing = !over
            && !self.enemy_turn
            && !self.action_done
            && self.pending.is_empty()
            && !self.presentation.busy()
            && (self.targeting.is_some() || self.selected.is_some());
        let mut chain_x = current.right();
        if self.chain > 0 && !choosing {
            let chain = format_text(
                self.zh,
                "ui.hud.draw_turns.chain",
                &[&self.chain.to_string()],
            );
            chain_x -= 14. + label_width(&chain, 18.);
            label(
                &chain,
                chain_x,
                current.y + 28.,
                18.,
                if self.chain > 1 { GOLD } else { WHITE },
            );
        }
        let mut text_x = chip.x + chip.w + 12.;
        if !choosing {
            if let Some(skill) = self.turn_log.current.last_skill() {
                icons::draw(skill, text_x, current.y + 10., 22.);
                text_x += 30.;
            }
        }
        let phase = if over {
            tr_key(self.zh, "ui.hud.draw_turns.battle_over").to_string()
        } else if self
            .charge_damage
            .as_ref()
            .is_some_and(|p| p.projectile.is_some())
        {
            tr_key(self.zh, "projectile.flying").to_string()
        } else if self.presentation.charging() {
            tr_key(self.zh, "ui.hud.draw_turns.charging").to_string()
        } else if let Some(swap) = self.presentation.swapping() {
            if swap {
                tr_key(self.zh, "ui.hud.draw_turns.swapping")
            } else {
                tr_key(self.zh, "ui.hud.draw_turns.tiles_falling")
            }
            .to_string()
        } else if !self.pending.is_empty() {
            tr_key(self.zh, "ui.hud.draw_turns.clearing_matches").to_string()
        } else if self.action_done {
            tr_key(self.zh, "ui.hud.draw_turns.action_resolved").to_string()
        } else if self.enemy_turn {
            tr_key(self.zh, "ui.hud.draw_turns.enemy_is_choosing").to_string()
        } else if let Some(skill) = self.targeting {
            let rules = self.rules(false);
            let profile = content::skill_profile(skill, rules);
            let rejected_target = matches!(self.note, "note.invalid_target" | "note.portal_edge")
                && !board_cell_at(frame.pointer).is_some_and(|cell| {
                    if profile.paired_target && self.target_anchor.is_none() {
                        board::PortalEdge::at(cell, self.board_mechanics.gravity())
                            .cells()
                            .is_some()
                    } else {
                        content::legal_target(self.hero_id, self.hp, skill, &self.b, cell, rules)
                    }
                });
            if self.note == "note.force_swap_rejected" || rejected_target {
                localized_note(self.zh, self.note).to_owned()
            } else if profile.force_move {
                content::role_text("Skill.force_prompt", self.zh).to_owned()
            } else if profile.paired_target {
                let vertical = self.board_mechanics.gravity().vector().0 == 0;
                let key = match (self.target_anchor.is_some(), vertical) {
                    (false, true) => "ui.portal.first_bottom",
                    (false, false) => "ui.portal.first_right",
                    (true, true) => "ui.portal.second_column",
                    (true, false) => "ui.portal.second_row",
                };
                tr_key(self.zh, key).to_owned()
            } else {
                let instruction = tr_key(
                    self.zh,
                    if profile.projectile.is_some() {
                        "projectile.controls"
                    } else {
                        "ui.hud.draw_turns.click_a_target"
                    },
                );
                format_text(
                    self.zh,
                    "ui.hud.targeting",
                    &[&content::skill_name_in(skill, rules, self.zh), instruction],
                )
            }
        } else {
            localized_note(self.zh, self.note).to_string()
        };
        // Give input instructions the full row until the player commits an action.
        let mut segments = Vec::new();
        if !choosing {
            let actions = self.turn_log.current.actions_text(self.zh);
            if !actions.is_empty() {
                segments.push((actions, WHITE));
                segments.push((" · ".to_string(), GRAY));
            }
        }
        segments.push(
            match self
                .turn_log
                .current
                .results_text(self.zh)
                .filter(|_| !choosing)
            {
                Some(results) => (results, GOLD),
                None => (phase, WHITE),
            },
        );
        label_segments(
            &segments,
            text_x,
            current.y + 28.,
            19.,
            chain_x - 12. - text_x,
        );
        if let Some(turn) = &self.turn_log.previous {
            let previous = previous_turn_rect();
            draw_rectangle(previous.x, previous.y, previous.w, previous.h, UI_CANVAS);
            label_centered(
                tr_key(self.zh, "ui.hud.draw_turns.last_turn"),
                chip.center().x,
                previous.y + 21.,
                14.,
                UI_SECONDARY,
            );
            let (side, color) = if turn.enemy {
                (tr_key(self.zh, "ui.shared.enemy"), UI_ENEMY)
            } else {
                (tr_key(self.zh, "ui.shared.you"), UI_FOCUS)
            };
            let mut segments = vec![
                (side.to_owned(), color),
                (
                    tr_key(self.zh, "ui.hud.draw_turns.text").to_owned(),
                    UI_SECONDARY,
                ),
            ];
            let actions = turn.actions_text(self.zh);
            if !actions.is_empty() {
                segments.push((actions, UI_SECONDARY));
            }
            if let Some(result) = turn.results_text(self.zh) {
                if segments.len() > 2 {
                    segments.push((" · ".to_owned(), UI_SECONDARY));
                }
                segments.push((result, UI_SECONDARY));
            }
            if turn.chain > 1 {
                segments.push((
                    format_text(
                        self.zh,
                        "ui.hud.draw_turns.previous_chain",
                        &[&turn.chain.to_string()],
                    ),
                    UI_SECONDARY,
                ));
            }
            let x = chip.right() + 12.;
            label_segments(
                &segments,
                x,
                previous.y + 21.,
                15.,
                previous.right() - 14. - x,
            );
        }
        // Below the board frame; the hint legend uses this line while hints are shown.
        if self.new_role_states[self.enemy_turn as usize].force_armed && !self.hints_shown {
            label(
                content::role_text("Skill.force_prompt", self.zh),
                262.,
                670.,
                17.,
                GOLD,
            );
        } else if self.rogue.is_none()
            && self.feedback_time > 0.
            && self.targeting.is_none()
            && !self.hints_shown
            && !self.reroll_visible()
        {
            let y = if self
                .skill_effects
                .as_ref()
                .is_some_and(|fx| fx.healing_active(false) || fx.healing_active(true))
            {
                690.
            } else {
                670.
            };
            label(&self.feedback, 262., y, 17., GOLD);
        }
    }
    /// The old title area now carries round, gravity and global modifiers.
    /// The gravity row is absent when neither side can ever change gravity.
    fn gravity_change_available(&self) -> bool {
        let available = |id: usize| {
            content::skills(id, false)
                .iter()
                .chain(content::skills(id, true))
                .any(|&skill| {
                    content::skill_profile(skill, content::Rules::default()).gravity_change
                })
        };
        available(self.hero_id)
            || available(self.enemy_id)
            || self.board_mechanics.gravity_effect.is_some()
    }
    fn draw_battle_status(&self) {
        let gravity_visible = self.gravity_change_available();
        let ramp_visible = self.round >= content::FATIGUE_START_ROUND;
        let x = sidebar_x(false, 12.);
        let w = 224.;
        let y = if gravity_visible { 6. } else { 20. };
        let extra = if gravity_visible { 28. } else { 0. } + if ramp_visible { 23. } else { 0. };
        let height = 26. + extra;
        draw_rectangle(x, y, w, height, UI_SURFACE);
        outline(x, y, w, height, 1., UI_EDGE);
        let round = format_text(self.zh, "ui.hud.status.round", &[&self.round.to_string()]);
        label(&round, x + 10., y + 18., 15., WHITE);
        let mut row = y + 26.;
        if gravity_visible {
            draw_line(x + 8., row, x + w - 8., row, 1., UI_EDGE);
            self.draw_gravity_row(x, row);
            row += 28.;
        }
        if ramp_visible {
            let warning = self.round == content::FATIGUE_START_ROUND;
            let heading = tr_key(
                self.zh,
                if warning {
                    "ui.hud.status.next_round"
                } else {
                    "ui.hud.status.global"
                },
            );
            let color = if warning { GOLD } else { UI_ENEMY };
            label(
                heading,
                x + w - 10. - label_width(heading, 13.),
                y + 18.,
                13.,
                color,
            );
            draw_line(x + 8., row, x + w - 8., row, 1., UI_EDGE);
            self.draw_global_row(x, row, w, color);
        }
    }
    fn draw_gravity_row(&self, x: f32, y: f32) {
        let gravity = self.board_mechanics.gravity();
        let active = self.board_mechanics.gravity_effect;
        let accent = match active {
            Some(effect) if effect.owner => UI_ENEMY,
            Some(_) => UI_FOCUS,
            None => GRAY,
        };
        draw_gravity_glyph(vec2(x + 20., y + 14.), gravity, accent);
        let name = match gravity {
            board::Gravity::Up => tr_key(self.zh, "ui.gravity.up"),
            board::Gravity::Down => tr_key(self.zh, "ui.gravity.down"),
            board::Gravity::Left => tr_key(self.zh, "ui.gravity.left"),
            board::Gravity::Right => tr_key(self.zh, "ui.gravity.right"),
        };
        let title = crate::format_text(self.zh, "ui.gravity.label", &[name]);
        label(
            &title,
            x + 38.,
            y + if active.is_some() { 13. } else { 19. },
            14.,
            if active.is_some() {
                accent
            } else {
                UI_SECONDARY
            },
        );
        if let Some(effect) = active {
            let state = tr_key(
                self.zh,
                if effect.owner {
                    "ui.gravity.until_enemy"
                } else {
                    "ui.gravity.until_yours"
                },
            );
            label(state, x + 38., y + 25., 11., UI_SECONDARY);
        }
    }
    fn draw_global_row(&self, x: f32, y: f32, w: f32, color: Color) {
        let displayed_round = if self.round == content::FATIGUE_START_ROUND {
            self.round + 1
        } else {
            self.round
        };
        let (damage_scale, healing_scale) = content::fatigue_scales(displayed_round);
        let damage = (damage_scale - 100).to_string();
        let healing = (100 - healing_scale).to_string();
        let segments = [
            (
                crate::format_text(self.zh, "ui.hud.status.damage", &[&damage]),
                color,
            ),
            ("   ".to_string(), GRAY),
            (
                crate::format_text(self.zh, "ui.hud.status.healing", &[&healing]),
                color,
            ),
        ];
        label_segments(&segments, x + 10., y + 18., 13., w - 20.);
    }
}
