use super::*;
use std::rc::Rc;

type RankedHints = Vec<(Move, Option<content::MovePreview>)>;

#[derive(PartialEq, Eq)]
pub(super) struct HintKey {
    board: Board,
    hero: usize,
    hp: i32,
    mp: i32,
    opponent_hp: i32,
    bonus: i32,
    armed: bool,
    rules: content::Rules,
}

pub(super) struct HintCache {
    key: HintKey,
    ranked: Rc<RankedHints>,
}

impl Session {
    /// A derived, read-only cache shared by input and drawing, never saved as game state.
    pub(in crate::app) fn ranked_hints(&mut self, side: bool) -> Rc<RankedHints> {
        let (hero, hp, mp, opponent_hp) = if side {
            (self.enemy_id, self.enemy, self.enemy_mp, self.hp)
        } else {
            (self.hero_id, self.hp, self.mp, self.enemy)
        };
        let key = HintKey {
            board: self.b,
            hero,
            hp,
            mp,
            opponent_hp,
            bonus: self.extra_bonus,
            armed: self.armed,
            rules: self.rules(side),
        };
        if let Some(cached) = self.hint_cache.as_ref().filter(|cached| cached.key == key) {
            return Rc::clone(&cached.ranked);
        }
        let ranked = Rc::new(content::ranked_moves_in(
            &key.board,
            key.hero,
            key.hp,
            key.mp,
            key.opponent_hp,
            key.bonus,
            key.armed,
            key.rules,
        ));
        self.hint_cache = Some(HintCache {
            key,
            ranked: Rc::clone(&ranked),
        });
        ranked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_reuse_only_identical_state_and_never_change_rules_or_rng() {
        let mut session = Session::new_headless();
        let before = session.snapshot();
        let first = session.ranked_hints(false);
        assert!(Rc::ptr_eq(&first, &session.ranked_hints(false)));
        assert_eq!(rng::state(), before.rng_state);
        assert_eq!(session.b, before.board);
        session.mp += 1;
        let changed = session.ranked_hints(false);
        assert!(!Rc::ptr_eq(&first, &changed));
        session
            .board_mechanics
            .set_gravity(board::Gravity::Left, false);
        let gravity = session.ranked_hints(false);
        assert!(!Rc::ptr_eq(&changed, &gravity));
        session.new_role_states[0].statuses.insert(
            content::StatusId::ExtraReach,
            content::Skill::Jump,
            content::StatusDuration::OwnerTurnEnd(1),
        );
        assert!(!Rc::ptr_eq(&gravity, &session.ranked_hints(false)));
        session.restore(before);
        assert!(session.hint_cache.is_none());
        assert!(!Rc::ptr_eq(&first, &session.ranked_hints(false)));
    }
}

use super::planning::{plan_key, AiPlan};
#[cfg(test)]
use super::planning::{PlanAction, PlanStep, SearchPolicy};

impl Session {
    pub(super) fn drive_hint_queue(&mut self, frame: &mut Frame) {
        if self.hint_queue.is_empty() {
            return;
        }
        if frame.key(KeyCode::Escape)
            || frame.clicked(MouseButton::Right)
            || frame.clicked(MouseButton::Left)
            || [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Space]
                .iter()
                .any(|&key| frame.key(key))
            || frame.command_skill.is_some()
            || frame.command_move.is_some()
            || self.enemy_turn
            || self.action_done
            || self.hp == 0
            || self.enemy == 0
        {
            self.hint_queue.clear();
            return;
        }
        if !self.pending.is_empty() || self.presentation.busy() || self.charge_damage.is_some() {
            return;
        }
        let step = self.hint_queue.pop_front().unwrap();
        if step.before.as_ref() != plan_key(self.snapshot()) {
            self.hint_queue.clear();
            self.feedback = tr_key(self.zh, "ui.hints.plans.position_changed").to_string();
            self.feedback_time = 2.5;
            return;
        }
        step.action.inject(self, frame);
    }
}

pub(super) const PLAN_START_Y: f32 = 266.;
pub(super) const PLAN_STEP_Y: f32 = 22.;
pub(super) const PLAN_STEP_GAP: f32 = 18.;

fn plan_cost(plan: &AiPlan) -> (i32, i32) {
    plan.steps.iter().fold((0, 0), |(mana, hp), step| {
        (mana + step.mana_cost, hp + step.blood_cost)
    })
}

pub(super) fn plan_resource_details(
    plan: &AiPlan,
    (current_hp, current_mp, current_enemy_hp): (i32, i32, i32),
) -> [Option<i32>; 5] {
    let last = plan.steps.last().unwrap();
    let (mana, blood) = plan_cost(plan);
    [
        (mana != 0).then_some(mana),
        (blood != 0).then_some(blood),
        (last.hp != current_hp || blood != 0).then_some(last.hp),
        (last.mp != current_mp || mana != 0).then_some(last.mp),
        (last.enemy_hp != current_enemy_hp).then_some(last.enemy_hp),
    ]
}

pub(super) fn plan_pages(plans: &[AiPlan], current: (i32, i32, i32)) -> Vec<Vec<(usize, Rect)>> {
    let mut pages = vec![Vec::new()];
    let mut y = PLAN_START_Y;
    let mut shown = 0;
    let mut winning_results = Vec::new();
    for (i, plan) in plans.iter().enumerate() {
        let Some(last) = plan.steps.last() else {
            continue;
        };
        // A won battle has no continuing board or cooldowns. Keep other plans
        // distinct because the same HP and mana may lead to different turns.
        if last.enemy_hp == 0 {
            let result = (last.hp, last.mp, plan_cost(plan));
            if winning_results.contains(&result) {
                continue;
            }
            winning_results.push(result);
        }
        let summary_height = if plan_resource_details(plan, current)
            .iter()
            .any(Option::is_some)
        {
            18.
        } else {
            0.
        };
        let height = 24. + plan.steps.len() as f32 * PLAN_STEP_GAP + summary_height;
        if y + height > 660. && !pages.last().unwrap().is_empty() {
            pages.push(Vec::new());
            y = PLAN_START_Y;
        }
        pages
            .last_mut()
            .unwrap()
            .push((i, Rect::new(sidebar_x(true, 584.), y, 416., height)));
        y += height + 6.;
        shown += 1;
        if shown == 6 {
            break;
        }
    }
    pages
}

pub(super) fn plan_row_at(
    plans: &[AiPlan],
    current: (i32, i32, i32),
    page: usize,
    point: Vec2,
) -> Option<usize> {
    let pages = plan_pages(plans, current);
    pages[page.min(pages.len() - 1)]
        .iter()
        .find(|(_, r)| r.contains(point))
        .map(|(i, _)| *i)
}

#[cfg(test)]
mod plan_tests {
    use super::*;

    fn position(hero: usize, mana: i32) -> Session {
        rng::srand(7123);
        let mut s = Session::new_headless();
        s.prepare_headless_batch();
        s.hero_id = hero;
        s.enemy_id = 1;
        s.hp = content::health_cap(hero, false);
        s.enemy = content::health_cap(1, false);
        s.mp = mana;
        s.new_role_states[0].turn_start_done = true;
        s
    }

    #[test]
    fn plans_are_ranked_cached_and_leave_live_model_and_rng_untouched() {
        let mut s = position(content::PRIEST, 100);
        s.new_role_states[0].pockets = [Some(2), Some(1)];
        let before = s.snapshot().json();
        let plans = s.ranked_ai_plans(false);
        assert!(!plans.is_empty());
        assert_eq!(s.snapshot().json(), before);
        assert!(Rc::ptr_eq(&plans, &s.ranked_ai_plans(false)));
        s.deadline += 0.25;
        s.enemy_clock += 0.25;
        assert!(Rc::ptr_eq(&plans, &s.ranked_ai_plans(false)));
        s.cooldowns.cast(0, content::Skill::Entomb);
        let cooldown_plans = s.ranked_ai_plans(false);
        assert!(!Rc::ptr_eq(&plans, &cooldown_plans));
        assert!(cooldown_plans.iter().all(|p| p
            .steps
            .iter()
            .all(|step| !matches!(step.action, PlanAction::Cast(content::Skill::Entomb, _, _)))));
        assert!(plans.windows(2).all(|p| p[0].score >= p[1].score));
        assert!(plans.iter().any(|p| p.steps.len() > 1));
        s.new_role_states[0].pockets[0] = Some(4);
        assert!(!Rc::ptr_eq(&plans, &s.ranked_ai_plans(false)));
        s.restore(s.snapshot());
        assert!(s.plan_cache.is_none());
    }

    #[test]
    fn queued_plan_runs_through_real_frames_and_matches_every_forecast() {
        let mut s = position(content::PRIEST, 100);
        s.new_role_states[0].pockets = [Some(2), Some(1)];
        let plans = s.ranked_ai_plans(false);
        let plan = plans.iter().find(|p| p.steps.len() > 1).unwrap();
        s.hint_queue = plan.steps.clone().into();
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
        assert_eq!(executed, plan.steps.len(), "{}", s.feedback);
        let last = plan.steps.last().unwrap();
        assert_eq!((s.hp, s.mp, s.enemy), (last.hp, last.mp, last.enemy_hp));
    }

    #[test]
    fn stale_queue_stops_before_spending_or_moving() {
        let mut s = position(0, 0);
        let plan = s.ranked_ai_plans(false)[0].clone();
        s.hint_queue = plan.steps.into();
        s.mp += 1;
        let before = s.snapshot().json();
        let mut frame = Frame::headless(1. / 60.);
        s.drive_hint_queue(&mut frame);
        assert!(s.hint_queue.is_empty());
        assert!(frame.command_skill.is_none() && frame.command_move.is_none());
        assert_eq!(before, s.snapshot().json());
    }

    #[test]
    fn no_mana_plans_use_swaps_and_repeat_casts_use_actual_increasing_costs() {
        let mut s = position(content::PRIEST, 0);
        assert!(s.ranked_ai_plans(false).iter().all(|p| p
            .steps
            .iter()
            .all(|s| matches!(s.action, PlanAction::Swap(_)))));
        s.mp = 200;
        s.new_role_states[0].pockets = [Some(2), Some(1)];
        let a = PlanAction::Cast(content::Skill::Resurrect, (0, 0), None);
        let first = s.simulate_plan_step(a).unwrap();
        let second = s.simulate_plan_step(a).unwrap();
        assert_eq!((first.mana_cost, second.mana_cost), (25, 40));
    }

    #[test]
    fn identical_wins_share_a_card_but_other_positions_and_costs_remain_selectable() {
        let plan = |enemy_hp, mana_cost| AiPlan {
            steps: vec![PlanStep {
                action: PlanAction::Swap(((0, 0), (1, 0))),
                before: String::new().into(),
                name: String::new(),
                mana_cost,
                blood_cost: 0,
                hp: 100,
                mp: 50,
                enemy_hp,
            }],
            score: 0.,
            damage: 0,
            end_state: None,
        };
        let mut plans = vec![plan(0, 10); 7];
        plans.extend([plan(0, 20), plan(20, 10), plan(20, 10)]);
        let current = (100, 50, 20);
        let pages = plan_pages(&plans, current);
        let rows = &pages[0];
        assert_eq!(
            plan_resource_details(&plans[0], current),
            [Some(10), None, None, Some(50), Some(0)]
        );
        assert_eq!(
            plan_resource_details(&plans[8], current),
            [Some(10), None, None, Some(50), None]
        );
        assert_eq!(
            rows.iter().map(|(i, _)| *i).collect::<Vec<_>>(),
            [0, 7, 8, 9]
        );
        for &(index, rect) in rows {
            assert_eq!(plan_row_at(&plans, current, 0, rect.center()), Some(index));
        }
    }

    #[test]
    fn every_plan_card_and_step_fits_inside_its_page_and_hits_the_drawn_card() {
        let plans: Vec<_> = (1..=SearchPolicy::hints().depth)
            .map(|n| AiPlan {
                steps: (0..n)
                    .map(|_| PlanStep {
                        action: PlanAction::Swap(((0, 0), (1, 0))),
                        before: String::new().into(),
                        name: String::new(),
                        mana_cost: 0,
                        blood_cost: 0,
                        hp: 1,
                        mp: 0,
                        enemy_hp: 1,
                    })
                    .collect(),
                score: 0.,
                damage: 0,
                end_state: None,
            })
            .collect();
        let current = (1, 0, 1);
        for (page, rows) in plan_pages(&plans, current).iter().enumerate() {
            for &(i, r) in rows {
                assert!(r.y >= 266. && r.y + r.h <= 660.);
                assert!(r.x >= sidebar_x(true, 574.) && r.x + r.w <= sidebar_x(true, 1010.));
                assert_eq!(
                    plan_row_at(&plans, current, page, vec2(r.x + 1., r.y + 1.)),
                    Some(i)
                );
                let final_detail_y =
                    r.y + PLAN_STEP_Y + (plans[i].steps.len() - 1) as f32 * PLAN_STEP_GAP;
                assert!(final_detail_y <= r.y + r.h - 10.);
            }
        }
    }
}

#[cfg(test)]
mod plan_regression_tests {
    use super::*;

    #[test]
    fn all_rosters_can_forecast_and_replay_without_changing_live_randomness() {
        for hero in 0..HEROES.len() {
            rng::srand(173 + hero as u64);
            let mut s = Session::new_simulation();
            s.prepare_headless_batch();
            s.hero_id = hero;
            s.enemy_id = 1;
            s.hp = content::health_cap(hero, false) - 80;
            s.enemy = 500;
            s.mp = 100;
            s.new_role_states[0].turn_start_done = true;
            s.new_role_states[0].pockets = [Some(2), Some(1)];
            let original = s.snapshot();
            let before = original.json();
            let plans = s.ranked_ai_plans(false);
            assert_eq!(s.snapshot().json(), before, "hero {hero}");
            assert!(!plans.is_empty(), "hero {hero}");
            for plan in plans.iter().take(6) {
                s.restore(original.clone());
                s.hint_queue = plan.steps.clone().into();
                let mut executed = 0;
                for _ in 0..4000 {
                    let mut frame = Frame::headless(1. / 60.);
                    s.tick(&mut frame);
                    if frame.command_move.is_some() || frame.command_skill.is_some() {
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
                assert_eq!(executed, plan.steps.len(), "hero {hero}: {}", s.feedback);
                let last = plan.steps.last().unwrap();
                assert_eq!(
                    (s.hp, s.mp, s.enemy),
                    (last.hp, last.mp, last.enemy_hp),
                    "hero {hero}"
                );
            }
        }
    }

    #[test]
    fn resurrection_can_precede_entomb_but_turn_ending_skills_stop_the_sequence() {
        rng::srand(7123);
        let mut s = Session::new_simulation();
        s.prepare_headless_batch();
        s.hero_id = content::PRIEST;
        s.enemy_id = 1;
        s.hp = 500;
        s.mp = 100;
        s.new_role_states[0].turn_start_done = true;
        s.new_role_states[0].pockets = [Some(2), Some(1)];
        let before = s.snapshot();
        assert!(s
            .simulate_plan_step(PlanAction::Cast(content::Skill::Resurrect, (0, 0), None))
            .is_some());
        assert!(!s.action_done);
        assert!(s
            .simulate_plan_step(PlanAction::Cast(content::Skill::Entomb, (2, 2), None))
            .is_some());
        assert!(s.action_done);
        assert!(s
            .simulate_plan_step(PlanAction::Swap(((0, 0), (1, 0))))
            .is_none());
        s.restore(before);
        assert!(s.hint_queue.is_empty());
    }
}

impl Session {
    pub(super) fn set_plan_hints(&mut self, enabled: bool) {
        self.advanced_hints = enabled;
        self.move_hint_page = 0;
        self.hint_queue.clear();
        if enabled {
            self.targeting = None;
            self.target_anchor = None;
            self.projectile_aim = None;
            self.projectile_drag = false;
            self.selected = None;
        }
    }
    pub(super) fn plan_hint_input(&mut self, frame: &Frame) {
        if frame.interactive && !frame.block_input && frame.plan_hint_toggle {
            self.set_plan_hints(!self.advanced_hints);
        } else if frame.key(KeyCode::Escape) {
            self.set_plan_hints(false);
        } else if !self.advanced_hints
            && !self.enemy_turn
            && frame.clicked(MouseButton::Left)
            && move_hints_rect().contains(frame.pointer)
            && self.hints_ready(frame)
        {
            self.set_plan_hints(true);
        }
    }
}

// macOS can report Shift only in the H event's modifiers (without a separate
// left/right modifier event). Preserve that event instead of sampling held keys.
#[derive(Default)]
struct HintShortcut {
    pressed: bool,
}
impl macroquad::miniquad::EventHandler for HintShortcut {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn key_down_event(&mut self, key: KeyCode, mods: macroquad::miniquad::KeyMods, repeat: bool) {
        self.pressed |= key == KeyCode::H && mods.shift && !repeat;
    }
}
pub(super) fn plan_hint_shortcut() -> bool {
    thread_local! { static SUBSCRIBER: std::cell::Cell<Option<usize>> = const {std::cell::Cell::new(None)}; }
    SUBSCRIBER.with(|subscriber| {
        let id = subscriber.get().unwrap_or_else(|| {
            let id = macroquad::input::utils::register_input_subscriber();
            subscriber.set(Some(id));
            id
        });
        let mut shortcut = HintShortcut::default();
        macroquad::input::utils::repeat_all_miniquad_input(&mut shortcut, id);
        shortcut.pressed
    })
}
#[cfg(test)]
mod shortcut_tests {
    use super::*;
    use macroquad::miniquad::{EventHandler, KeyMods};
    #[test]
    fn hints_shortcut_uses_event_modifiers_without_needing_held_shift() {
        let mut key = HintShortcut::default();
        key.key_down_event(KeyCode::H, KeyMods::default(), false);
        assert!(!key.pressed);
        key.key_down_event(
            KeyCode::H,
            KeyMods {
                shift: true,
                ..Default::default()
            },
            true,
        );
        assert!(!key.pressed);
        key.key_down_event(
            KeyCode::H,
            KeyMods {
                shift: true,
                ..Default::default()
            },
            false,
        );
        assert!(key.pressed);
    }
}
