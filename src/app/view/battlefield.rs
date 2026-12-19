use super::*;

fn draw_rejected_cell((x, y): board::Cell) {
    let cx = 288. + x as f32 * 64.;
    let cy = 142. + y as f32 * 64.;
    draw_rectangle(
        cx - 9.,
        cy - 9.,
        18.,
        18.,
        Color::from_rgba(31, 29, 38, 255),
    );
    draw_line(cx - 4., cy - 4., cx + 4., cy + 4., 2., PINK);
    draw_line(cx - 4., cy + 4., cx + 4., cy - 4., 2., PINK);
}

impl Session {
    fn draw_board_mechanics(&self, frame: &Frame) {
        let draw_edge = |edge: board::PortalEdge, color: Color| {
            if edge.cells().is_none() {
                return;
            }
            let (x, y) = edge.cell;
            let px = 256. + x as f32 * 64.;
            let py = 110. + y as f32 * 64.;
            let (left, top, w, h) = if edge.horizontal {
                (px + 4., py + 60., 56., 8.)
            } else {
                (px + 60., py + 4., 8., 56.)
            };
            draw_rectangle(
                left - 2.,
                top - 2.,
                w + 4.,
                h + 4.,
                Color::from_rgba(22, 24, 32, 255),
            );
            draw_rectangle(left, top, w, h, color);
            draw_rectangle(left + 2., top + 2., w - 4., h - 4., WHITE);
        };
        for pair in self.board_mechanics.portals.iter().flatten() {
            draw_edge(pair.a, SKYBLUE);
            draw_edge(pair.b, ORANGE);
        }
        if let Some(anchor) = self.target_anchor {
            draw_edge(
                board::PortalEdge::at(anchor, self.board_mechanics.gravity()),
                GOLD,
            );
        }
        if let Some(skill) = self.targeting {
            if content::skill_profile(skill, self.rules(false)).gravity_change {
                for (key, x, y) in [
                    ("ui.gravity.up", 384., 230.),
                    ("ui.gravity.right", 640., 230.),
                    ("ui.gravity.left", 384., 486.),
                    ("ui.gravity.down", 640., 486.),
                ] {
                    label_centered(tr_key(self.zh, key), x, y, 24., GOLD);
                }
                draw_line(512., 110., 512., 622., 2., GOLD);
                draw_line(256., 366., 768., 366., 2., GOLD);
            }
            if let Some(target) = board_cell_at(frame.pointer)
                .filter(|_| content::skill_profile(skill, self.rules(false)).paired_target)
            {
                let edge = board::PortalEdge::at(target, self.board_mechanics.gravity());
                let allowed = if self.target_anchor.is_none() {
                    edge.cells().is_some()
                } else {
                    content::legal_target(
                        self.hero_id,
                        self.hp,
                        skill,
                        &self.b,
                        target,
                        self.rules(false),
                    )
                };
                if edge.cells().is_some() {
                    draw_edge(edge, if allowed { SKYBLUE } else { RED });
                }
                if !allowed {
                    draw_rejected_cell(target);
                }
                if self.target_anchor.is_some() && allowed {
                    let mut copy = self.b;
                    let effect = content::effect_at_in(
                        skill,
                        &mut copy,
                        target,
                        self.hero_id,
                        self.hp,
                        self.mp,
                        self.rules(false),
                    );
                    let mut mechanics = self.board_mechanics;
                    if effect
                        .board_change
                        .is_some_and(|change| change.apply(&mut mechanics, false).is_ok())
                    {
                        // Directional links identify the two remote neighbors of each gate.
                        for (source, dest) in mechanics.topology().unwrap().portal_links {
                            let from =
                                vec2(288. + source.0 as f32 * 64., 142. + source.1 as f32 * 64.);
                            let to = vec2(288. + dest.0 as f32 * 64., 142. + dest.1 as f32 * 64.);
                            let direction = (to - from).normalize();
                            let start = from + direction * 20.;
                            let end = to - direction * 20.;
                            let normal = vec2(-direction.y, direction.x);
                            draw_line(start.x, start.y, end.x, end.y, 2., SKYBLUE);
                            for sign in [-1., 1.] {
                                let wing = end - direction * 10. + normal * sign * 5.;
                                draw_line(end.x, end.y, wing.x, wing.y, 2., SKYBLUE);
                            }
                        }
                    }
                }
            }
        }
    }
    /// Shade the settling side the actor cannot reach; the axis follows gravity.
    fn draw_reach_mask(&self) {
        let depth = content::reachable_depth(self.hero_id, self.hp, self.rules(false));
        if depth >= N || self.enemy_turn || !self.pending.is_empty() || self.action_done {
            return;
        }
        let excluded = (N - depth) as f32 * 64.;
        let grain = Color::new(0., 0., 0., 0.35);
        match self.board_mechanics.gravity() {
            board::Gravity::Down => {
                draw_rectangle(256., 110., 512., excluded, grain);
                draw_line(256., 110. + excluded, 768., 110. + excluded, 2., GOLD);
            }
            board::Gravity::Up => {
                draw_rectangle(256., 622. - excluded, 512., excluded, grain);
                draw_line(256., 622. - excluded, 768., 622. - excluded, 2., GOLD);
            }
            board::Gravity::Left => {
                draw_rectangle(768. - excluded, 110., excluded, 512., grain);
                draw_line(768. - excluded, 110., 768. - excluded, 622., 2., GOLD);
            }
            board::Gravity::Right => {
                draw_rectangle(256., 110., excluded, 512., grain);
                draw_line(256. + excluded, 110., 256. + excluded, 622., 2., GOLD);
            }
        }
    }

    pub(in crate::app) fn hints_ready(&self, frame: &Frame) -> bool {
        !self.enemy_turn
            && self.targeting.is_none()
            && self.new_role_states[self.enemy_turn as usize].turn_start_done
            && !self.action_done
            && self.pending.is_empty()
            && !self.presentation.busy()
            && !frame.block_input
            && !self.paused
            && self.interface.panel.is_none()
            && self.hp > 0
            && self.enemy > 0
    }

    pub(in crate::app) fn hover_context(
        &mut self,
        frame: &Frame,
    ) -> (
        bool,
        Option<(content::Skill, bool)>,
        Option<(content::Skill, bool)>,
    ) {
        let hints_ready = self.hints_ready(frame) && self.hint_queue.is_empty();
        let hints_rect = move_hints_rect();
        // The continuous hover region bridges the entry button and its panel,
        // so a mouse/trackpad can reach rows and pagination without holding H.
        let hints_region = if self.advanced_hints {
            crate::app::hints::PLAN_DOCK
        } else {
            Rect::new(sidebar_x(true, 790.), 208., 220., 484.)
        };
        self.hints_hover_open = hints_ready
            && !frame.key(KeyCode::Escape)
            && (hints_rect.contains(frame.pointer)
                || ((self.hints_hover_open || is_key_down(KeyCode::H))
                    && hints_region.contains(frame.pointer)));
        let show_moves = hints_ready
            && !frame.key(KeyCode::Escape)
            && (is_key_down(KeyCode::H) || self.hints_hover_open || self.advanced_hints);
        self.hints_shown = show_moves;
        // Hints can be played only on the player's own turn; the enemy's are view-only.
        let player_hover = if !show_moves
            && !self.enemy_turn
            && !self.action_done
            && self.pending.is_empty()
            && self.hp > 0
            && self.enemy > 0
            && !self.paused
            && !self.console.open
        {
            content::skills(self.hero_id, self.awakened[0])
                .iter()
                .enumerate()
                .find(|(i, _)| player_skill_rect(*i).contains(frame.pointer))
                .map(|(_, s)| (*s, false))
        } else {
            None
        };
        let enemy_hover = if !show_moves && !self.console.open {
            content::skills(self.enemy_id, self.awakened[1])
                .iter()
                .enumerate()
                .find(|(i, _)| enemy_skill_rect(*i).contains(frame.pointer))
                .map(|(_, s)| (*s, true))
        } else {
            None
        };
        let hover_context = player_hover.or(enemy_hover);

        (show_moves, player_hover, hover_context)
    }
    pub(in crate::app) fn draw_board(
        &mut self,
        frame: &Frame,
        show_moves: bool,
        hover_context: Option<(content::Skill, bool)>,
    ) {
        let legacy_batches = diagnostic("legacy_batches");
        if !legacy_batches {
            for y in 0..N {
                for x in 0..N {
                    let pos = vec2(256. + x as f32 * 64., 110. + y as f32 * 64.);
                    procedural_cell(pos.x, pos.y, (x + y) % 2 == 1);
                }
            }
        }
        let cursor = board_cell_at(frame.pointer);
        let active_skill = self.targeting.map(|skill| (skill, false)).or_else(|| {
            hover_context.filter(|&(skill, side)| !content::targeted_in(skill, self.rules(side)))
        });
        let mut rejected = None;
        let mut preview_cells = active_skill.map_or_else(Vec::new, |(skill, side)| {
            let rules = self.rules(side);
            let profile = content::skill_profile(skill, rules);
            if profile.force_move || (profile.paired_target && self.target_anchor.is_none()) {
                return Vec::new();
            }
            let target = if content::targeted_in(skill, rules) {
                let Some(cell) = cursor else {
                    return Vec::new();
                };
                cell
            } else {
                (
                    ((frame.pointer.x - 256.) / 64.).clamp(0., 7.) as usize,
                    ((frame.pointer.y - 110.) / 64.).clamp(0., 7.) as usize,
                )
            };
            let (hero, hp, mp) = if side {
                (self.enemy_id, self.enemy, self.enemy_mp)
            } else {
                (self.hero_id, self.hp, self.mp)
            };
            if !content::legal_target(hero, hp, skill, &self.b, target, rules) {
                if self.targeting.is_some() && !profile.paired_target {
                    rejected = cursor;
                }
                return Vec::new();
            }
            content::target_cells_in(skill, &self.b, target, hero, hp, mp, rules)
        });
        let mut swap_targets = Vec::new();
        let mut column_preview = None;
        if !show_moves
            && (self.targeting.is_none() || self.force_swap_target().is_some())
            && !self.enemy_turn
            && !self.action_done
            && !self.paused
            && !frame.block_input
            && !self.presentation.busy()
            && self.pending.is_empty()
        {
            if let Some((x, y)) = self.selected {
                let from = (x, y);
                let forced =
                    self.force_swap_target().is_some() || self.new_role_states[0].force_armed;
                for cy in y.saturating_sub(1)..=(y + 1).min(N - 1) {
                    for cx in x.saturating_sub(1)..=(x + 1).min(N - 1) {
                        let to = (cx, cy);
                        if let Some((board, prepared)) =
                            self.player_exchange_board(from, to, forced)
                        {
                            swap_targets.push(to);
                            if cursor == Some(to) {
                                preview_cells = self.board_mechanics.matches(&board);
                                if !prepared
                                    && y == cy
                                    && content::movement_profile(self.hero_id).columns
                                {
                                    column_preview = Some((x.min(cx), x.max(cx)));
                                }
                            }
                        }
                    }
                }
            }
        }
        if self.targeting.is_some() {
            let cancel = cancel_skill_rect();
            draw_rectangle(
                cancel.x,
                cancel.y,
                cancel.w,
                cancel.h,
                Color::new(0.24, 0.16, 0.18, 1.),
            );
            outline(cancel.x, cancel.y, cancel.w, cancel.h, 1., GOLD);
            let text = tr_key(self.zh, "ui.battlefield.draw_board.cancel_esc_right_click");
            label(
                text,
                cancel.x + 8.,
                665.,
                fit_size(text, 18., cancel.w - 16.),
                GOLD,
            );
        }
        for kind in 0..if !legacy_batches { 7 } else { 1 } {
            for y in 0..N {
                for x in 0..N {
                    if !legacy_batches && self.b[y][x] != kind {
                        continue;
                    }
                    let pos = vec2(256. + x as f32 * 64., 110. + y as f32 * 64.);
                    let charge_progress = self.presentation.destruction(x, y);
                    let clearing = self.pending.contains(&(x, y))
                        && (!self.presentation.busy() || charge_progress.is_some_and(|p| p > 0.));
                    let hold_until_impact = effects::holds_tiles(
                        self.last_cast,
                        (presentation::CAST_TIME - self.cast_time) as f32,
                    ) && self.skill_flash.contains(&(x, y))
                        || self.skill_effects.as_ref().is_some_and(|effects| {
                            effects.holds_board() || effects.holds_cell(x, y)
                        });
                    let clear_progress = if hold_until_impact {
                        0.
                    } else if let Some(progress) = charge_progress {
                        progress
                    } else if clearing {
                        (1. - self.deadline as f32 / CLEAR_TIME as f32).clamp(0., 1.)
                    } else {
                        0.
                    };
                    let color = Color::new(1., 1., 1., 1. - clear_progress);
                    let tile_size = 64. * (1. - clear_progress * 0.65);
                    if legacy_batches {
                        procedural_cell(pos.x, pos.y, (x + y) % 2 == 1);
                    }
                    if !self.presentation.hides(x, y) {
                        draw_texture_ex(
                            &self.tiles()[self.b[y][x] as usize],
                            pos.x + (64. - tile_size) / 2.,
                            pos.y + (64. - tile_size) / 2.,
                            color,
                            DrawTextureParams {
                                dest_size: Some(vec2(tile_size, tile_size)),
                                ..Default::default()
                            },
                        );
                    }
                    if preview_cells.contains(&(x, y)) {
                        outline(pos.x + 3., pos.y + 3., 58., 58., 3., SKYBLUE);
                    }
                    if clearing && !hold_until_impact {
                        let pulse = (get_time() as f32 * 14.).sin().abs();
                        draw_rectangle(
                            pos.x,
                            pos.y,
                            64.,
                            64.,
                            Color::new(1., 0.7, 0.2, 0.15 + pulse * 0.35),
                        );
                        draw_circle_lines(pos.x + 32., pos.y + 32., 15. + pulse * 15., 2., GOLD);
                    }
                    if !self.pending.is_empty()
                        && self
                            .move_flash
                            .is_some_and(|(a, c)| a == (x, y) || c == (x, y))
                    {
                        outline(
                            pos.x + 2.,
                            pos.y + 2.,
                            60.,
                            60.,
                            4.,
                            if self.enemy_turn { ORANGE } else { SKYBLUE },
                        );
                    }
                    if self.selected == Some((x, y)) {
                        outline(pos.x, pos.y, 62., 62., 3., GOLD);
                    }
                }
            }
        }
        self.presentation.draw_tiles(self.tiles());
        self.draw_board_mechanics(frame);
        self.draw_reach_mask();
        if let Some((left, right)) = column_preview {
            for column in [left, right] {
                outline(257. + column as f32 * 64., 111., 62., 510., 2., GOLD);
            }
        }
        for (x, y) in swap_targets {
            let px = 256. + x as f32 * 64.;
            let py = 110. + y as f32 * 64.;
            if cursor == Some((x, y)) {
                outline(px + 1., py + 1., 62., 62., 3., SKYBLUE);
            } else {
                draw_rectangle(px + 4., py + 4., 13., 2., SKYBLUE);
                draw_rectangle(px + 4., py + 4., 2., 13., SKYBLUE);
                draw_rectangle(px + 47., py + 58., 13., 2., SKYBLUE);
                draw_rectangle(px + 58., py + 47., 2., 13., SKYBLUE);
            }
        }
        if let Some(cell) = rejected {
            draw_rejected_cell(cell);
        }
        if content::reachable_depth(self.hero_id, self.hp, self.rules(false)) < N
            && self.feedback_time > 0.
            && self.feedback == self.rejection_message(false)
        {
            draw_rectangle(
                sidebar_x(false, 22.),
                202.,
                204.,
                30.,
                Color::from_rgba(20, 27, 38, 245),
            );
            outline(sidebar_x(false, 22.), 202., 204., 30., 1., GOLD);
            label_centered(&self.feedback, sidebar_x(false, 124.), 223., 16., WHITE);
        }
        for (side, reaction) in self.reactions.iter().enumerate() {
            if let Some((text, _)) = reaction {
                let x = sidebar_x(side != 0, if side == 0 { 22. } else { 798. });
                draw_rectangle(x, 202., 204., 30., Color::from_rgba(20, 27, 38, 245));
                outline(x, 202., 204., 30., 1., GOLD);
                label_centered(text, x + 102., 223., 16., WHITE);
            }
        }
    }
}
