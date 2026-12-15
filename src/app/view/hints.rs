use super::*;
impl Session {
    pub(in crate::app) fn draw_hints(&mut self, frame: &Frame, show_moves: bool) {
        if self.advanced_hints && show_moves && !self.enemy_turn {
            self.draw_plan_hints(frame);
            return;
        }
        let hints_rect = move_hints_rect();
        let hint_actor = if self.enemy_turn {
            self.enemy_id
        } else {
            self.hero_id
        };
        let hints_playable = show_moves && !self.enemy_turn;
        let (hint_health, hint_mana) = if self.enemy_turn {
            (self.enemy, self.enemy_mp)
        } else {
            (self.hp, self.mp)
        };
        // Hints are derived only from the settled board; drawing never changes
        // selection, RNG, turn state, resources or the action log.
        // Best total reward first; numbers on the board follow the same order.
        let ranked = show_moves.then(|| self.ranked_hints(self.enemy_turn));
        let (legal_hints, move_previews): (Vec<Move>, Vec<_>) = ranked
            .as_deref()
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .map(|(m, preview)| (*m, preview.as_ref()))
            .unzip();
        let pages = legal_hints.len().div_ceil(7).max(1);
        let previous_page_rect = Rect::new(sidebar_x(true, 798.), 590., 52., 24.);
        let next_page_rect = Rect::new(sidebar_x(true, 950.), 590., 52., 24.);
        if show_moves {
            let wheel = mouse_wheel().1;
            if wheel < 0.
                || frame.key(KeyCode::Right)
                || (frame.clicked(MouseButton::Left) && next_page_rect.contains(frame.pointer))
            {
                self.move_hint_page = (self.move_hint_page + 1).min(pages - 1);
            }
            if wheel > 0.
                || frame.key(KeyCode::Left)
                || (frame.clicked(MouseButton::Left) && previous_page_rect.contains(frame.pointer))
            {
                self.move_hint_page = self.move_hint_page.saturating_sub(1);
            }
            self.move_hint_page = self.move_hint_page.min(pages - 1);
        } else {
            self.move_hint_page = 0;
        }
        let row_focus = show_moves
            .then(|| hint_row_at(frame.pointer, self.move_hint_page, legal_hints.len()))
            .flatten();
        let arrow_focus = show_moves
            .then(|| hint_badge_at(frame.pointer, &legal_hints))
            .flatten();
        let focused_hint = row_focus.or(arrow_focus);
        if let Some(i) = arrow_focus {
            self.move_hint_page = i / 7;
        }
        if show_moves {
            for (i, &(a, c)) in legal_hints.iter().enumerate() {
                presentation::draw_move_hint(
                    a,
                    c,
                    content::movement_profile(hint_actor).columns && !self.armed && a.1 == c.1,
                    i + 1,
                    focused_hint == Some(i),
                );
            }
            if let Some(p) = focused_hint.and_then(|i| move_previews[i].as_ref()) {
                for &(x, y) in &p.cells {
                    outline(
                        259. + x as f32 * 64.,
                        113. + y as f32 * 64.,
                        58.,
                        58.,
                        3.,
                        GREEN,
                    );
                }
            }
            if !legal_hints.is_empty() {
                // The roguelike action bar occupies 672..716, so the legend
                // moves into the gap above it in campaign battles.
                let (y, size) = if self.rogue.is_some() {
                    (665., 15.)
                } else {
                    (674., 17.)
                };
                label(
                    if hints_playable {
                        tr_key(
                            self.zh,
                            "ui.hints.draw_hints.blue_tiles_gold_columns_hold_h_cli",
                        )
                    } else {
                        tr_key(self.zh, "ui.hints.draw_hints.blue_tiles_gold_whole_columns")
                    },
                    256.,
                    y,
                    size,
                    GOLD,
                );
            }
        }

        if show_moves {
            flush_labels();
            draw_rectangle(
                sidebar_x(true, 790.),
                208.,
                220.,
                454.,
                Color::new(0.04, 0.07, 0.12, 0.98),
            );
            outline(sidebar_x(true, 790.), 208., 220., 454., 2., SKYBLUE);
            label(
                tr_key(self.zh, "ui.hints.draw_hints.move_rewards"),
                sidebar_x(true, 800.),
                232.,
                20.,
                GOLD,
            );
            label(
                if self.zh {
                    HEROES[hint_actor].zh
                } else {
                    HEROES[hint_actor].en
                },
                sidebar_x(true, 800.),
                252.,
                15.,
                WHITE,
            );
            label(
                tr_key(self.zh, "ui.hints.draw_hints.first_clear_no_refill_chains"),
                sidebar_x(true, 800.),
                270.,
                13.,
                GRAY,
            );
            for i in self.move_hint_page * 7..((self.move_hint_page + 1) * 7).min(legal_hints.len())
            {
                let row_y = 278. + (i % 7) as f32 * 44.;
                if focused_hint == Some(i) {
                    draw_rectangle(
                        sidebar_x(true, 798.),
                        row_y,
                        204.,
                        43.,
                        Color::new(0.16, 0.25, 0.30, 1.),
                    );
                    if hints_playable {
                        outline(sidebar_x(true, 798.), row_y, 204., 43., 1., GOLD);
                        label(
                            tr_key(self.zh, "ui.hints.draw_hints.click"),
                            sidebar_x(true, 950.),
                            row_y + 35.,
                            12.,
                            GOLD,
                        );
                    }
                }
                let (a, c) = legal_hints[i];
                let column = hint_actor == 0 && !self.armed && a.1 == c.1;
                label(
                    &format!("#{} {}", i + 1, turns::swap_text(self.zh, a, c, column)),
                    sidebar_x(true, 800.),
                    row_y + 16.,
                    13.,
                    if column { GOLD } else { SKYBLUE },
                );
                if let Some(p) = &move_previews[i] {
                    label(
                        &format!(
                            "{}{}  {}{}  {}{}",
                            tr_key(self.zh, "ui.hints.draw_hints.dmg"),
                            p.damage,
                            tr_key(self.zh, "ui.hints.draw_hints.hp"),
                            p.heal,
                            tr_key(self.zh, "ui.hints.draw_hints.mp"),
                            p.mana_gain
                        ),
                        sidebar_x(true, 800.),
                        row_y + 35.,
                        14.,
                        WHITE,
                    );
                }
            }
            if legal_hints.is_empty() {
                label(
                    tr_key(self.zh, "ui.hints.draw_hints.no_legal_exchanges"),
                    sidebar_x(true, 800.),
                    305.,
                    17.,
                    GOLD,
                );
            }
            for (rect, enabled, text) in [
                (
                    previous_page_rect,
                    self.move_hint_page > 0,
                    tr_key(self.zh, "ui.shared.prev"),
                ),
                (
                    next_page_rect,
                    self.move_hint_page + 1 < pages,
                    tr_key(self.zh, "ui.shared.next"),
                ),
            ] {
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    Color::new(0.13, 0.20, 0.28, 1.),
                );
                outline(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    1.,
                    if enabled { SKYBLUE } else { GRAY },
                );
                label(
                    text,
                    rect.x + 5.,
                    rect.y + 17.,
                    13.,
                    if enabled { WHITE } else { GRAY },
                );
            }
            label(
                &format!("{} / {}", self.move_hint_page + 1, pages),
                sidebar_x(true, 867.),
                607.,
                14.,
                GOLD,
            );
            let focused_preview = focused_hint.and_then(|i| move_previews[i].as_ref());
            let footer = focused_preview
                .map(|p| {
                    format!(
                        "{} {hint_health}→{}  {} {hint_mana}→{}",
                        tr_key(self.zh, "ui.shared.hp"),
                        p.health_after,
                        tr_key(self.zh, "ui.shared.mp"),
                        p.mana_after
                    )
                })
                .unwrap_or_else(|| {
                    if hints_playable {
                        tr_key(self.zh, "ui.hints.draw_hints.click_a_row_to_play_pages")
                    } else {
                        tr_key(self.zh, "ui.hints.draw_hints.enemy_moves_view_only")
                    }
                    .to_string()
                });
            label(&footer, sidebar_x(true, 800.), 628., 13., LIGHTGRAY);
            if let Some(p) = focused_preview {
                let health = p.enemy_health_after.to_string();
                let awakening = if p.awakens_enemy {
                    crate::tr_key(self.zh, "battle.enemy_hp_awakening_suffix")
                } else {
                    ""
                };
                let text =
                    crate::format_text(self.zh, "battle.enemy_hp_preview", &[&health, awakening]);
                label(&text, sidebar_x(true, 800.), 644., 12., GOLD);
            }
        }
        // Draw the entry button after the overlay so an open hint panel never
        // clips its title; the click target is this same rectangle.
        if self.targeting.is_none() {
            draw_rectangle(
                hints_rect.x,
                hints_rect.y,
                hints_rect.w,
                hints_rect.h,
                UI_SURFACE,
            );
            outline(
                hints_rect.x,
                hints_rect.y,
                hints_rect.w,
                hints_rect.h,
                1.,
                if show_moves { UI_FOCUS } else { UI_EDGE },
            );
            let heading = tr_key(self.zh, "ui.hints.draw_hints.moves_hold_h");
            label(
                heading,
                hints_rect.x + 8.,
                hints_rect.y + if show_moves { 19. } else { 29. },
                fit_size(heading, 16., hints_rect.w - 16.),
                if self.hints_ready(frame) {
                    UI_FOCUS
                } else {
                    UI_SECONDARY
                },
            );
            if show_moves {
                let name = if self.zh {
                    HEROES[hint_actor].zh
                } else {
                    HEROES[hint_actor].en
                };
                let text = format_text(
                    self.zh,
                    "ui.hints.summary",
                    &[name, &legal_hints.len().to_string()],
                );
                label(
                    &text,
                    hints_rect.x + 8.,
                    hints_rect.y + 36.,
                    fit_size(&text, 13., hints_rect.w - 16.),
                    UI_SECONDARY,
                );
            }
        }
    }
}

impl Session {
    fn draw_plan_hints(&mut self, frame: &Frame) {
        use crate::app::hints::{
            plan_close_rect, plan_cost, plan_pages, PLAN_DOCK, PLAN_STEP_GAP, PLAN_STEP_Y,
        };
        const INK: Color = Color::from_rgba(12, 20, 32, 255);
        const ROW: Color = Color::from_rgba(24, 41, 55, 255);
        const HOVER: Color = Color::from_rgba(37, 57, 72, 255);
        const EDGE: Color = Color::from_rgba(63, 85, 106, 255);
        const MUTED: Color = Color::from_rgba(174, 194, 213, 255);

        let ranked = self.ranked_ai_plans(false);
        let pages = plan_pages(&ranked);
        let multiple_pages = pages.len() > 1;
        let prev = Rect::new(PLAN_DOCK.x + 10., 652., 64., 38.);
        let next = Rect::new(PLAN_DOCK.x + PLAN_DOCK.w - 74., 652., 64., 38.);
        let wheel = if PLAN_DOCK.contains(frame.pointer) && !frame.block_input {
            mouse_wheel().1
        } else {
            0.
        };
        self.move_hint_page = self.move_hint_page.min(pages.len() - 1);
        if multiple_pages {
            let click = frame.clicked(MouseButton::Left);
            if frame.key(KeyCode::Right) || wheel < 0. || (click && next.contains(frame.pointer)) {
                self.move_hint_page = (self.move_hint_page + 1).min(pages.len() - 1);
            } else if frame.key(KeyCode::Left)
                || wheel > 0.
                || (click && prev.contains(frame.pointer))
            {
                self.move_hint_page = self.move_hint_page.saturating_sub(1);
            }
        }
        let rows = &pages[self.move_hint_page];
        let mut panel = PLAN_DOCK;
        if !multiple_pages {
            panel.h = rows.last().map_or(299., |(_, r)| r.y + r.h + 10.) - panel.y;
        }
        flush_labels();
        draw_rectangle(panel.x, panel.y, panel.w, panel.h, INK);
        outline(panel.x, panel.y, panel.w, panel.h, 1., EDGE);
        let line = |text: &str, x: f32, y: f32, size: f32, color: Color| {
            label(
                text,
                x,
                y,
                fit_size(text, size, panel.x + panel.w - 14. - x),
                color,
            );
        };
        line(
            tr_key(self.zh, "ui.hints.plans.title"),
            panel.x + 12.,
            panel.y + 22.,
            18.,
            WHITE,
        );
        line(
            tr_key(self.zh, "ui.hints.plans.description"),
            panel.x + 12.,
            panel.y + 42.,
            13.,
            MUTED,
        );
        let close = plan_close_rect();
        let hovered = close.contains(frame.pointer);
        if hovered {
            draw_rectangle(close.x, close.y, close.w, close.h, HOVER);
        }
        let c = close.center();
        let cross = if hovered { WHITE } else { MUTED };
        draw_line(c.x - 5., c.y - 5., c.x + 5., c.y + 5., 2., cross);
        draw_line(c.x + 5., c.y - 5., c.x - 5., c.y + 5., 2., cross);
        let cost = |mana: i32, hp: i32| {
            let mana = mana.to_string();
            let hp = hp.to_string();
            format_text(self.zh, "ui.hints.plans.cost", &[&mana, &hp])
        };
        let resources = |key, step: &crate::app::planning::PlanStep| {
            format_text(
                self.zh,
                key,
                &[
                    &step.hp.to_string(),
                    &step.mp.to_string(),
                    &step.enemy_hp.to_string(),
                    &step.enemy_mp.to_string(),
                ],
            )
        };
        for &(i, rect) in rows {
            let plan = &ranked[i];
            let focused = rect.contains(frame.pointer);
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if focused { HOVER } else { ROW },
            );
            outline(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                1.,
                if focused { SKYBLUE } else { EDGE },
            );
            let end = plan.steps.last().unwrap();
            for (row, (team, hp, mp)) in [
                ("ui.shared.you", (self.hp, end.hp), (self.mp, end.mp)),
                (
                    "ui.shared.enemy",
                    (self.enemy, end.enemy_hp),
                    (self.enemy_mp, end.enemy_mp),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let y = rect.y + 20. + row as f32 * 22.;
                label(tr_key(self.zh, team), rect.x + 8., y, 14., WHITE);
                let awakens = !self.awakened[row]
                    && plan
                        .end_state
                        .as_ref()
                        .is_some_and(|state| state.awakened[row]);
                for (offset, tile, (before, after), awakens) in
                    [(57., 1, hp, awakens), (162., 3, mp, false)]
                {
                    let x = rect.x + offset;
                    draw_texture_ex(
                        &self.tiles()[tile],
                        x,
                        y - 14.,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(17., 17.)),
                            ..Default::default()
                        },
                    );
                    if awakens {
                        let change = format_text(
                            self.zh,
                            "ui.hints.plans.awakening_result",
                            &[&after.to_string()],
                        );
                        label(&change, x + 21., y, fit_size(&change, 14., 82.), GOLD);
                        continue;
                    }
                    let delta = after - before;
                    let change = if delta == 0 {
                        delta.to_string()
                    } else {
                        format!("{delta:+}")
                    };
                    let color = if delta == 0 {
                        MUTED
                    } else if (row == 0) == (delta > 0) {
                        GREEN
                    } else {
                        ORANGE
                    };
                    label(&change, x + 21., y, fit_size(&change, 15., 37.), color);
                    let result = format_text(
                        self.zh,
                        "ui.hints.plans.result_value",
                        &[&after.to_string()],
                    );
                    label(&result, x + 60., y, fit_size(&result, 12., 46.), MUTED);
                }
            }
            draw_line(
                rect.x + 8.,
                rect.y + 49.,
                rect.x + rect.w - 8.,
                rect.y + 49.,
                1.,
                EDGE,
            );
            let x = rect.x + 8.;
            let multi_step = plan.steps.len() > 1;
            let title = format_text(
                self.zh,
                "ui.hints.plans.summary",
                &[&format!("{:.1}", plan.score), &plan.damage.to_string()],
            );
            line(&title, x, rect.y + 63., 13., GOLD);
            for (n, step) in plan.steps.iter().enumerate() {
                let action = match step.action {
                    crate::app::planning::PlanAction::Shoot(_, aim) => format_text(
                        self.zh,
                        "projectile.plan_shot",
                        &[
                            &step.name,
                            &format!("{:.1}", aim.angle_mdeg as f64 / 1000.),
                            &format!("{:.0}", aim.power_permille as f64 / 10.),
                        ],
                    ),
                    crate::app::planning::PlanAction::Swap((a, b)) => turns::swap_text(
                        self.zh,
                        a,
                        b,
                        content::movement_profile(self.hero_id).columns && a.1 == b.1,
                    ),
                    crate::app::planning::PlanAction::Cast(_, target, anchor) => {
                        if let Some(a) = anchor {
                            format_text(
                                self.zh,
                                "ui.hints.plans.paired_target",
                                &[
                                    &step.name,
                                    &(a.0 + 1).to_string(),
                                    &(a.1 + 1).to_string(),
                                    &(target.0 + 1).to_string(),
                                    &(target.1 + 1).to_string(),
                                ],
                            )
                        } else {
                            format_text(
                                self.zh,
                                "ui.hints.plans.target",
                                &[
                                    &step.name,
                                    &(target.0 + 1).to_string(),
                                    &(target.1 + 1).to_string(),
                                ],
                            )
                        }
                    }
                };
                let y = rect.y + PLAN_STEP_Y + n as f32 * PLAN_STEP_GAP;
                line(
                    &if plan.steps.len() == 1 {
                        action
                    } else {
                        format_text(
                            self.zh,
                            "ui.hints.plans.step",
                            &[&(n + 1).to_string(), &action],
                        )
                    },
                    rect.x + 7.,
                    y,
                    15.,
                    SKYBLUE,
                );
                if multi_step {
                    if step.mana_cost != 0 || step.blood_cost != 0 {
                        line(
                            &cost(step.mana_cost, step.blood_cost),
                            x + 10.,
                            y + 14.,
                            12.,
                            MUTED,
                        );
                    }
                    if n + 1 < plan.steps.len() {
                        line(
                            &resources("ui.hints.plans.step_resources", step),
                            x + 10.,
                            y + 29.,
                            12.,
                            MUTED,
                        );
                    }
                }
            }
            let (mana, hp) = plan_cost(plan);
            let end_y = rect.y + rect.h - 12.;
            let total = if multi_step {
                format_text(
                    self.zh,
                    "ui.hints.plans.total_cost",
                    &[&mana.to_string(), &hp.to_string()],
                )
            } else {
                cost(mana, hp)
            };
            line(&total, x, end_y, 13., MUTED);
        }
        if rows.is_empty() {
            line(
                tr_key(self.zh, "ui.hints.plans.none"),
                panel.x + 12.,
                276.,
                15.,
                MUTED,
            );
        }
        if multiple_pages {
            let footer = format_text(
                self.zh,
                "ui.hints.plans.pages",
                &[
                    &(self.move_hint_page + 1).to_string(),
                    &pages.len().to_string(),
                ],
            );
            label_centered(&footer, panel.x + panel.w / 2., prev.y + 24., 13., MUTED);
            for (r, key, enabled) in [
                (prev, "ui.shared.prev", self.move_hint_page > 0),
                (
                    next,
                    "ui.shared.next",
                    self.move_hint_page + 1 < pages.len(),
                ),
            ] {
                let hovered = enabled && r.contains(frame.pointer);
                draw_rectangle(
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    if hovered {
                        HOVER
                    } else if enabled {
                        ROW
                    } else {
                        INK
                    },
                );
                outline(r.x, r.y, r.w, r.h, 1., if hovered { SKYBLUE } else { EDGE });
                label_centered(
                    tr_key(self.zh, key),
                    r.x + r.w / 2.,
                    r.y + 24.,
                    13.,
                    if enabled { WHITE } else { GRAY },
                );
            }
        }
    }
}
