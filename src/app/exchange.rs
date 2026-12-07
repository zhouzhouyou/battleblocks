use super::*;
impl Session {
    pub(super) fn queue_hint_plan_at(&mut self, point: Vec2) -> bool {
        let ranked = self.ranked_ai_plans(false);
        let Some(i) = hints::plan_row_at(&ranked, self.move_hint_page, point) else {
            return false;
        };
        self.hint_queue = ranked[i].steps.clone().into();
        self.selected = None;
        true
    }
    pub(super) fn hint_action(
        &mut self,
        frame: &mut Frame,
        cast_this_frame: bool,
    ) -> Option<usize> {
        if self.advanced_hints && self.hints_shown && !self.enemy_turn {
            if frame.clicked(MouseButton::Left)
                && !cast_this_frame
                && self.pending.is_empty()
                && !self.action_done
                && self.targeting.is_none()
                && self.hint_queue.is_empty()
            {
                if self.queue_hint_plan_at(frame.pointer) {
                    frame.block_input = true;
                }
            }
            return None;
        }
        // Clicking a listed exchange (a reward-panel row, or a numbered badge on the
        // board while H is held) plays it through the normal player swap below.
        let mut hint_number = None;
        if self.hints_shown
            && frame.command_move.is_none()
            && self.pending.is_empty()
            && !self.enemy_turn
            && !self.action_done
            && self.targeting.is_none()
            && !cast_this_frame
            && frame.clicked(MouseButton::Left)
        {
            // Same ranking as the drawn list, so row and badge numbers match.
            let hints: Vec<Move> = self.ranked_hints(false).iter().map(|(m, _)| *m).collect();
            if let Some(i) =
                hint_row_at(frame.pointer, self.move_hint_page, hints.len()).or_else(|| {
                    is_key_down(KeyCode::H)
                        .then(|| hint_badge_at(frame.pointer, &hints))
                        .flatten()
                })
            {
                frame.command_move = Some(hints[i]);
                hint_number = Some(i + 1);
            }
        }

        hint_number
    }
    pub(in crate::app) fn force_swap_target(&self) -> Option<content::Skill> {
        self.targeting
            .filter(|&skill| content::skill_profile(skill, self.rules(false)).force_move)
    }

    // The board copy is also committed by player_swap, so preview markers obey
    // the same reach, topology, preparation and matching restrictions.
    pub(in crate::app) fn player_exchange_board(
        &self,
        from: board::Cell,
        to: board::Cell,
        forced: bool,
    ) -> Option<(Board, bool)> {
        let rules = self.rules(false);
        if !content::legal_swap_region(self.hero_id, self.hp, from, to, rules)
            || !board::exchange_allowed(from, to, self.hero_id, self.armed, rules.board_mechanics)
        {
            return None;
        }
        let mut board = self.b;
        let prepared = if forced {
            if !role_state::force_swap_in(&mut board, from, to, self.hero_id, rules.board_mechanics)
            {
                return None;
            }
            false
        } else {
            board::exchange_in(
                &mut board,
                from,
                to,
                self.hero_id,
                self.armed,
                rules.board_mechanics,
            )?
        };
        Some((board, prepared))
    }

    pub(super) fn player_swap(
        &mut self,
        frame: &Frame,
        hint_number: Option<usize>,
        cast_this_frame: bool,
    ) {
        if (frame.command_move.is_some() || frame.clicked(MouseButton::Left))
            && self.hp > 0
            && !self.enemy_turn
            && !self.action_done
            && (self.targeting.is_none() || self.force_swap_target().is_some())
            && !cast_this_frame
        {
            let target = if let Some((_, target)) = frame.command_move {
                Some(target)
            } else if frame.interactive {
                board_cell_at(frame.pointer)
            } else {
                None
            };
            if let Some(c) = target {
                if let Some((a, _)) = frame.command_move {
                    self.selected = Some(a);
                }
                if content::reachable_depth(self.hero_id, self.hp, self.rules(false)) < N
                    && !content::reachable_cell(self.hero_id, self.hp, c, self.rules(false))
                {
                    if frame.command_move.is_some() {
                        self.selected = None;
                    }
                    if self.feedback_time <= 0. || self.feedback != self.rejection_message(false) {
                        self.feedback = self.rejection_message(false).to_string();
                        self.feedback_time = 1.8;
                    }
                } else if let Some(a) = self.selected {
                    let manual = frame.command_move.is_none();
                    if manual && a == c {
                        self.selected = None;
                        self.note = "note.select_adjacent_tiles";
                        return;
                    }
                    if manual && !board::adjacent(a, c, self.hero_id) {
                        self.selected = Some(c);
                        self.note = "note.choose_destination";
                        return;
                    }
                    if let Some(force_skill) = self.force_swap_target() {
                        // Check the requested exchange before charging for its skill.
                        if self.player_exchange_board(a, c, true).is_none() {
                            self.note = "note.force_swap_rejected";
                            return;
                        }
                        self.targeting = None;
                        if !self.cast_skill(frame, Some(force_skill), true) {
                            return;
                        }
                    }
                    let before = self.snapshot();
                    let forced = self.new_role_states[0].force_armed;
                    if let Some((next, prepared)) = self.player_exchange_board(a, c, forced) {
                        self.b = next;
                        if forced {
                            self.new_role_states[0].force_armed = false;
                        }
                        if prepared {
                            self.armed = false;
                            self.new_role_states[0]
                                .statuses
                                .consume(content::StatusDuration::UntilSwap);
                        }
                        self.presentation.swap(
                            &before.board,
                            a,
                            c,
                            prepared,
                            self.enemy_turn,
                            self.hero_id,
                        );
                        self.turn_log.current.actions.push(turns::Action::Swap {
                            from: a,
                            to: c,
                            columns: content::movement_profile(self.hero_id).columns
                                && !prepared
                                && a.1 == c.1,
                        });
                        self.console.checkpoint(before.clone());
                        self.new_role_states[0].record_swap(a, c);
                        self.action_done = !forced;
                        self.move_flash = Some((a, c));
                        self.pending = self.board_mechanics.matches(&self.b);
                        self.reward = true;
                        self.deadline = CLEAR_TIME;
                        self.chain = 1;
                        self.selected = None;
                        self.note = if forced {
                            "note.force_swap_done"
                        } else if self.pending.is_empty() {
                            "note.swap_done"
                        } else {
                            "note.match"
                        };
                        self.console.event(
                            "move",
                            &format!(
                                "swap [{},{}] -> [{},{}]{}",
                                a.0 + 1,
                                a.1 + 1,
                                c.0 + 1,
                                c.1 + 1,
                                hint_number
                                    .map(|n| format!(" via hint #{n}"))
                                    .unwrap_or_default()
                            ),
                            &before,
                            &self.snapshot(),
                        );
                    } else {
                        self.selected = Some(if manual { a } else { c });
                        let reachable = content::legal_swap_region(
                            self.hero_id,
                            self.hp,
                            a,
                            c,
                            self.rules(false),
                        );
                        if !reachable
                            && (self.feedback_time <= 0.
                                || self.feedback != self.rejection_message(false))
                        {
                            self.feedback = self.rejection_message(false).to_string();
                            self.feedback_time = 1.8;
                        }
                        self.note = if forced {
                            "note.force_swap_rejected"
                        } else if !board::exchange_allowed(
                            a,
                            c,
                            self.hero_id,
                            self.armed,
                            self.board_mechanics,
                        ) {
                            "note.swap_blocked"
                        } else {
                            "note.no_match"
                        };
                        self.console.event(
                            "move_rejected",
                            &format!(
                                "swap [{},{}] -> [{},{}]: no match or nonadjacent",
                                a.0 + 1,
                                a.1 + 1,
                                c.0 + 1,
                                c.1 + 1
                            ),
                            &before,
                            &self.snapshot(),
                        );
                    }
                } else {
                    self.selected = Some(c);
                    self.note = "note.choose_destination";
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exchange_session() -> Session {
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.hero_id = content::KNIGHT;
        s.hp = HEROES[s.hero_id].hp;
        s.b = std::array::from_fn(|y| std::array::from_fn(|x| ((x + 2 * y) % 7) as u8));
        s
    }

    #[test]
    fn preview_and_commit_agree_for_a_normal_prepared_and_forced_exchange() {
        let (a, b) = ((1, 3), (1, 4));
        let mut normal = exchange_session();
        let mut frame = Frame::headless(0.);
        frame.command_move = Some((a, b));

        assert!(normal.player_exchange_board(a, b, false).is_none());
        let original = normal.b;
        normal.player_swap(&frame, None, false);
        assert_eq!(normal.b, original);
        assert!(!normal.action_done);

        for (armed, forced) in [(true, false), (false, true)] {
            let mut s = exchange_session();
            s.armed = armed;
            s.new_role_states[0].force_armed = forced;
            let before = s.snapshot();
            let (shown, prepared) = s.player_exchange_board(a, b, forced).unwrap();
            assert_eq!(prepared, armed);
            assert_ne!(shown, s.b);
            assert_eq!(s.b, before.board);
            assert_eq!(s.mp, before.mp);
            assert_eq!(s.armed, before.armed);
            assert_eq!(s.new_role_states, before.new_role_states);
            assert_eq!(rng::state(), before.rng_state);

            s.player_swap(&frame, None, false);
            assert_eq!(s.b, shown);
            assert_eq!(s.pending, s.board_mechanics.matches(&shown));
            assert!(!s.armed && !s.new_role_states[0].force_armed);
            assert_eq!(s.action_done, !forced);
            assert_eq!(s.mp, before.mp);
        }

        let mut s = exchange_session();
        s.b[3][0] = 6;
        s.b[3][1] = 1;
        s.b[3][2] = 6;
        s.b[4][1] = 6;
        let (shown, prepared) = s.player_exchange_board(a, b, false).unwrap();
        assert!(!prepared);
        assert!(s.player_exchange_board(a, b, true).is_none());
        s.player_swap(&frame, None, false);
        assert_eq!(s.b, shown);
        assert!(s.action_done);
    }

    #[test]
    fn swap_preview_respects_reach_and_portal_barriers_even_when_prepared() {
        let mut s = exchange_session();
        s.armed = true;
        s.hero_id = content::DWARF;
        s.hp = HEROES[s.hero_id].hp;
        let (a, b) = ((1, 1), (1, 2));
        assert!(s.player_exchange_board(a, b, false).is_none());
        s.hero_id = content::KNIGHT;
        assert!(s.player_exchange_board(a, b, false).is_some());
        s.board_mechanics
            .place(board::PortalPair {
                a: board::PortalEdge::at((2, 1), board::Gravity::Down),
                b: board::PortalEdge::at((5, 4), board::Gravity::Down),
                owner: false,
            })
            .unwrap();
        assert!(s.player_exchange_board(a, b, false).is_none());
        assert!(s.player_exchange_board((2, 1), (2, 2), true).is_none());
    }
}
