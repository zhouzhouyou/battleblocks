use crate::{
    board::TileFall, fit_size, format_text, label, label_width, outline, side_panel_rect, tr_key,
    Board, HEALTH_METER, N, UI_ENEMY, UI_POPOVER, UI_SECONDARY,
};
use macroquad::prelude::*;
/// Duration of the one-shot cast window: the hero's cast animation spans all of it.
pub const CAST_TIME: f64 = 1.4;
pub const CHARGE_TIME: f64 = 0.95;
pub const SWAP_TIME: f64 = 0.35;
pub const CLEAR_TIME: f64 = 0.4;
pub const FALL_TIME: f64 = 0.4;
pub const TURN_HOLD: f64 = 0.85;
/// Single-frame skins breathe and gently shift their weight around planted feet.
/// Multi-frame original sprites retain their authored animation unchanged.
pub fn idle_pose(size: Vec2, time: f64, single_frame: bool) -> (Vec2, f32) {
    if !single_frame {
        return (size, 0.);
    }
    let phase = (time * std::f64::consts::TAU / 2.4) as f32;
    let breath = phase.sin();
    (
        vec2(
            size.x * (1. - 0.008 * breath),
            size.y * (0.982 + 0.018 * breath),
        ),
        0.009 * (phase * 0.5).sin(),
    )
}
struct Motion {
    from: Vec2,
    to: Vec2,
    kind: u8,
    portals: Vec<(Vec2, Vec2)>,
}
struct Popup {
    enemy: bool,
    before: i32,
    after: i32,
    time: f32,
    source: String,
}
struct Awakening {
    enemy: bool,
    before: i32,
    hit: i32,
    old_max: i32,
    new_max: i32,
    time: f64,
}
const AWAKEN_TIME: f64 = 1.1;
#[derive(Default)]
pub struct Presentation {
    hold: f64,
    motion_delay: f64,
    awakenings: Vec<Awakening>,
    motions: Vec<Motion>,
    time: f64,
    duration: f64,
    popups: Vec<Popup>,
    actor_enemy: bool,
    swapping: bool,
    charge_column: Option<usize>,
}
fn pos(x: isize, y: isize) -> Vec2 {
    vec2(256. + x as f32 * 64., 110. + y as f32 * 64.)
}
impl Presentation {
    pub fn stop_motion(&mut self) {
        self.motions.clear();
        self.time = 0.;
        self.motion_delay = 0.;
        self.hold = 0.;
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn tick(&mut self, dt: f64) -> bool {
        self.hold = (self.hold - dt).max(0.);
        let motion_dt = (dt - self.motion_delay).max(0.);
        self.motion_delay = (self.motion_delay - dt).max(0.);
        let before = 1. - self.time / self.duration.max(f64::EPSILON);
        self.time = (self.time - motion_dt).max(0.);
        let after = 1. - self.time / self.duration.max(f64::EPSILON);
        let ease = |t: f64| t * t * (3. - 2. * t);
        let crossed = self.motions.iter().any(|m| {
            (1..=m.portals.len()).any(|i| {
                let boundary = i as f64 / (m.portals.len() + 1) as f64;
                ease(before) < boundary && ease(after) >= boundary
            })
        });
        if self.time == 0. {
            self.charge_column = None;
            self.motions.clear();
        }
        for a in &mut self.awakenings {
            a.time -= dt;
        }
        self.awakenings.retain(|a| a.time > 0.);
        for p in &mut self.popups {
            p.time -= dt as f32;
        }
        self.popups.retain(|p| p.time > 0.);
        crossed
    }
    pub fn charge(&mut self, column: usize, remaining: f64) {
        self.motion_delay = 0.;
        self.motions.clear();
        self.charge_column = Some(column.min(N - 2));
        self.time = remaining;
        self.duration = CHARGE_TIME;
        self.swapping = false;
    }
    pub fn charging(&self) -> bool {
        self.charge_column.is_some() && self.busy()
    }
    pub fn remaining(&self) -> f64 {
        self.time.max(self.hold)
    }
    pub fn charge_remaining(&self) -> f64 {
        if self.charging() {
            self.time
        } else {
            0.
        }
    }
    pub fn destruction(&self, x: usize, y: usize) -> Option<f32> {
        let column = self.charge_column?;
        if x < column || x > column + 1 {
            return None;
        }
        let head = -0.8 + (1. - self.time / CHARGE_TIME) as f32 * (N as f32 + 1.6);
        Some(((head - y as f32) * 2.).clamp(0., 1.))
    }
    pub fn draw_charge(&self, texture: &Texture2D, w: f32, h: f32, indices: &[usize]) {
        self.draw_charge_frame(texture, w, h, indices, None);
    }
    pub fn draw_charge_frame(
        &self,
        texture: &Texture2D,
        w: f32,
        h: f32,
        indices: &[usize],
        cast_frame: Option<usize>,
    ) {
        let Some(column) = self.charge_column else {
            return;
        };
        let t = (1. - self.time / CHARGE_TIME) as f32;
        let center = 256. + (column as f32 + 1.) * 64.;
        let y = 62. + t * (N as f32 * 64. + 100.);
        let width = w / h * 72.;
        for i in 1..=4 {
            let length = 20. + i as f32 * 12.;
            draw_line(
                center - 28. + i as f32 * 10.,
                (y - length).clamp(110., 622.),
                center - 28. + i as f32 * 10.,
                (y - 8.).clamp(110., 622.),
                3.,
                Color::new(1., 0.8, 0.2, 0.35),
            );
        }
        let index = cast_frame.unwrap_or_else(|| indices[((t * 12.) as usize) % indices.len()]);
        let top = (110. - (y - 50.)).max(0.);
        let bottom = (y + 22. - 622.).max(0.);
        let visible = 72. - top - bottom;
        if visible > 0. {
            draw_texture_ex(
                texture,
                center - width / 2.,
                y - 50. + top,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(width, visible)),
                    source: Some(Rect::new(
                        (index % (texture.width() / w) as usize) as f32 * w,
                        (index / (texture.width() / w) as usize) as f32 * h + top / 72. * h,
                        w,
                        visible / 72. * h,
                    )),
                    ..Default::default()
                },
            );
        }
        if (110.0..=622.0).contains(&(y + 20.)) {
            draw_line(center - 55., y + 20., center + 55., y + 20., 4., GOLD);
        }
    }
    pub fn swapping(&self) -> Option<bool> {
        self.busy().then_some(self.swapping)
    }
    pub fn busy(&self) -> bool {
        self.time > 0. || self.hold > 0. || !self.awakenings.is_empty()
    }
    pub fn awakening(
        &mut self,
        enemy: bool,
        before: i32,
        old_max: i32,
        new_max: i32,
        restored: i32,
    ) {
        self.awakenings.retain(|a| a.enemy != enemy);
        self.awakenings.push(Awakening {
            enemy,
            before,
            hit: new_max - restored,
            old_max,
            new_max,
            time: AWAKEN_TIME,
        });
    }
    pub fn awakened_visible(&self, enemy: bool) -> bool {
        self.awakenings
            .iter()
            .find(|a| a.enemy == enemy)
            .is_none_or(|a| a.time < AWAKEN_TIME - 0.45)
    }
    pub fn health_bar(&self, enemy: bool, hp: i32, max: i32) -> (f32, f32, f32) {
        let Some(a) = self.awakenings.iter().find(|a| a.enemy == enemy) else {
            return (hp as f32, max as f32, 1.);
        };
        let t = (AWAKEN_TIME - a.time) as f32;
        let lerp = |x: f32, y: f32, t: f32| x + (y - x) * t.clamp(0., 1.);
        let cap = lerp(a.old_max as f32, a.new_max as f32, (t - 0.15) / 0.3);
        let value = if t < 0.15 {
            lerp(a.before as f32, a.hit as f32, t / 0.15)
        } else {
            lerp(a.hit as f32, a.new_max as f32, (t - 0.45) / 0.35)
        };
        let extent = if t < 0.8 {
            cap / a.old_max as f32
        } else {
            lerp(a.new_max as f32 / a.old_max as f32, 1., (t - 0.8) / 0.3)
        };
        (value, cap, extent)
    }
    pub fn awakening_progress(&self, enemy: bool) -> Option<f32> {
        self.awakenings
            .iter()
            .find(|a| a.enemy == enemy)
            .map(|a| (AWAKEN_TIME - a.time) as f32)
    }
    pub fn mana_bar(&self, enemy: bool, mp: i32, old_max: i32, max: i32) -> (f32, f32, f32) {
        let progress = self
            .awakenings
            .iter()
            .find(|a| a.enemy == enemy)
            .map_or(1., |a| {
                (((AWAKEN_TIME - a.time) as f32 - 0.15) / 0.65).clamp(0., 1.)
            });
        (
            mp as f32,
            old_max as f32 + (max - old_max) as f32 * progress,
            1.,
        )
    }
    pub fn draw_awakening(&self, zh: bool) {
        for a in &self.awakenings {
            let panel = crate::side_panel_rect(a.enemy);
            let t = (AWAKEN_TIME - a.time) as f32;
            let alpha = if t < 0.2 {
                t / 0.2
            } else {
                ((1.1 - t) / 0.35).clamp(0., 1.)
            };
            let x = panel.x + panel.w / 2.;
            let top = 232. - t * 9.;
            let height = if t > 0.45 { 58. } else { 32. };
            let mut fill = UI_POPOVER;
            fill.a = alpha * 0.95;
            draw_rectangle(x - 78., top, 156., height, fill);
            crate::label_centered(
                crate::tr_key(zh, "combat.awakening_banner"),
                x,
                top + 23.,
                24.,
                Color::new(1., 0.8, 0.4, alpha),
            );
            if t > 0.45 {
                let text = crate::format_text(
                    zh,
                    "combat.health_gain",
                    &[&(a.new_max - a.hit).to_string()],
                );
                crate::label_centered(
                    &text,
                    x,
                    top + 50.,
                    18.,
                    Color::new(0.6, 1., 0.7, alpha),
                );
            }
        }
    }
    pub fn hides(&self, x: usize, y: usize) -> bool {
        self.busy()
            && self
                .motions
                .iter()
                .any(|m| m.to == pos(x as isize, y as isize))
    }
    pub fn swap(
        &mut self,
        before: &Board,
        a: (usize, usize),
        b: (usize, usize),
        parallel: bool,
        actor_enemy: bool,
        hero: usize,
    ) {
        self.actor_enemy = actor_enemy;
        self.swapping = true;
        let mut pairs = vec![(a, b)];
        if parallel {
            for delta in [-1isize, 1] {
                let (p, q) = if a.0 == b.0 {
                    (
                        (a.0 as isize + delta, a.1 as isize),
                        (b.0 as isize + delta, b.1 as isize),
                    )
                } else {
                    (
                        (a.0 as isize, a.1 as isize + delta),
                        (b.0 as isize, b.1 as isize + delta),
                    )
                };
                if [p.0, p.1, q.0, q.1]
                    .iter()
                    .all(|&v| v >= 0 && v < N as isize)
                {
                    pairs.push(((p.0 as usize, p.1 as usize), (q.0 as usize, q.1 as usize)));
                }
            }
        }
        if crate::content::movement_profile(hero).columns && a.1 == b.1 && !parallel {
            pairs = (0..N).map(|y| ((a.0, y), (b.0, y))).collect();
        }
        self.motions.clear();
        for (a, b) in pairs {
            for (from, to) in [(a, b), (b, a)] {
                self.motions.push(Motion {
                    from: pos(from.0 as isize, from.1 as isize),
                    to: pos(to.0 as isize, to.1 as isize),
                    kind: before[from.1][from.0],
                    portals: Vec::new(),
                });
            }
        }
        self.time = SWAP_TIME;
        self.motion_delay = 0.;
        self.duration = SWAP_TIME;
    }
    pub fn fall(&mut self, falls: Vec<TileFall>) {
        self.motion_delay = 0.;
        self.swapping = false;
        self.motions = falls
            .into_iter()
            .map(|f| Motion {
                from: pos(f.from.0, f.from.1),
                to: pos(f.to.0 as isize, f.to.1 as isize),
                kind: f.kind,
                portals: f
                    .portals
                    .into_iter()
                    .map(|(a, b)| {
                        (
                            pos(a.0 as isize, a.1 as isize),
                            pos(b.0 as isize, b.1 as isize),
                        )
                    })
                    .collect(),
            })
            .collect();
        self.time = FALL_TIME;
        self.duration = FALL_TIME;
    }
    /// GUI pacing only: postpone resolution while a cast winds up.
    pub fn hold(&mut self, seconds: f64) {
        self.hold = self.hold.max(seconds);
    }
    /// Keep survivor tiles at their original positions until a removal wave has passed.
    pub fn delay_fall(&mut self, seconds: f64) {
        self.motion_delay = seconds.max(0.);
    }
    /// Health snapshots are player-first. Sources and awakening recovery are actor-first.
    pub fn health_sources(
        &mut self,
        before: [i32; 2],
        after: [i32; 2],
        actor_enemy: bool,
        sources: [&str; 2],
        awakening_recovery: [i32; 2],
    ) {
        for i in 0..2 {
            let source_index = i ^ usize::from(actor_enemy);
            // The awakening animation already shows the restoration separately.
            let after_impact = after[i] - awakening_recovery[source_index];
            if before[i] != after_impact {
                self.popups.push(Popup {
                    enemy: i == 1,
                    before: before[i],
                    after: after_impact,
                    time: 2.4,
                    source: sources[source_index].to_string(),
                });
            }
        }
    }
    pub fn draw_tiles(&self, tiles: &[Texture2D; 7]) {
        if self.time <= 0. {
            return;
        }
        let t = 1. - (self.time / self.duration) as f32;
        let eased = t * t * (3. - 2. * t);
        for m in &self.motions {
            // Fade out at each entrance and appear at the exit: never fly across
            // unrelated board cells along a diagonal teleport segment.
            let (p, alpha) = if m.portals.is_empty() {
                (m.from.lerp(m.to, eased), 1.)
            } else {
                let steps = m.portals.len() + 1;
                let phase = (eased * steps as f32).min(steps as f32 - 0.00001);
                let i = phase.floor() as usize;
                let t = phase.fract();
                let from = if i == 0 { m.from } else { m.portals[i - 1].1 };
                let to = if i == m.portals.len() {
                    m.to
                } else {
                    m.portals[i].0
                };
                let fade = if i > 0 { (t * 4.).min(1.) } else { 1. }
                    * if i < m.portals.len() {
                        ((1. - t) * 4.).min(1.)
                    } else {
                        1.
                    };
                (from.lerp(to, t), fade)
            };
            let left = (256. - p.x).clamp(0., 64.);
            let top = (110. - p.y).clamp(0., 64.);
            let right = (p.x + 64. - 768.).clamp(0., 64.);
            let bottom = (p.y + 64. - 622.).clamp(0., 64.);
            let (w, h) = (64. - left - right, 64. - top - bottom);
            if w <= 0. || h <= 0. {
                continue;
            }
            let texture = &tiles[m.kind as usize];
            draw_texture_ex(
                texture,
                p.x + left,
                p.y + top,
                Color::new(1., 1., 1., alpha),
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    source: Some(Rect::new(
                        left / 64. * texture.width(),
                        top / 64. * texture.height(),
                        w / 64. * texture.width(),
                        h / 64. * texture.height(),
                    )),
                    ..Default::default()
                },
            );
            if self.swapping {
                outline(
                    p.x + 2.,
                    p.y + 2.,
                    60.,
                    60.,
                    3.,
                    if self.actor_enemy { ORANGE } else { SKYBLUE },
                );
            }
        }
    }
    pub fn draw_health(&self, zh: bool, compact: [bool; 2]) {
        for side in [false, true] {
            let panel = side_panel_rect(side);
            let compact = compact[usize::from(side)];
            for (i, p) in self
                .popups
                .iter()
                .filter(|p| p.enemy == side)
                .rev()
                .take(2)
                .enumerate()
            {
                let delta = p.after - p.before;
                let color = if delta < 0 { UI_ENEMY } else { HEALTH_METER };
                let amount = format_text(
                    zh,
                    if delta < 0 {
                        "combat.popup_damage"
                    } else {
                        "combat.popup_heal"
                    },
                    &[&delta.abs().to_string()],
                );
                // Keep spell overlays and status rows readable; use the strip below the board.
                if compact {
                    let owner = tr_key(
                        zh,
                        if side {
                            "ui.shared.enemy"
                        } else {
                            "ui.shared.you"
                        },
                    );
                    let impact =
                        format_text(zh, "combat.popup_compact", &[owner, &amount, &p.source]);
                    label(
                        &impact,
                        if side { 520. } else { 262. },
                        651. + i as f32 * 16.,
                        fit_size(&impact, 13., 240.),
                        color,
                    );
                    continue;
                }
                let x = panel.x + 12.;
                let max_width = panel.w - 24.;
                let amount_width = label_width(&amount, 18.);
                let source_x = 10. + amount_width + 12.;
                let source_size = fit_size(&p.source, 14., max_width - source_x - 10.);
                let width = source_x + label_width(&p.source, source_size) + 10.;
                // Reserve the upper half of the portrait for the awakening banner.
                let y = 328. + i as f32 * 36. - (2.4 - p.time) * 8.;
                draw_rectangle(x, y - 21., width, 29., UI_POPOVER);
                draw_rectangle(x, y - 21., 2., 29., color);
                label(&amount, x + 10., y, 18., color);
                label(&p.source, x + source_x, y, source_size, UI_SECONDARY);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refill_animation_accepts_horizontal_and_off_board_origins() {
        let mut p = Presentation::default();
        p.fall(vec![TileFall {
            portals: Vec::new(),
            from: (-2, 3),
            to: (1, 3),
            kind: 2,
        }]);
        assert_eq!(p.motions[0].from, vec2(128., 302.));
        assert_eq!(p.motions[0].to, vec2(320., 302.));
        assert!(p.hides(1, 3));
        assert!(!p.hides(1, 4));
        p.tick(FALL_TIME + 0.01);
        assert!(!p.busy());
    }
    #[test]
    fn charge_sweep_clears_only_selected_columns_in_order() {
        let mut p = Presentation::default();
        p.charge(2, CHARGE_TIME);
        assert_eq!(p.destruction(2, 0), Some(0.));
        assert_eq!(p.destruction(4, 0), None);
        p.tick(CHARGE_TIME * 0.5);
        assert_eq!(p.destruction(2, 0), Some(1.));
        assert_eq!(p.destruction(2, N - 1), Some(0.));
        assert!(p.charge_remaining() > 0.);
        p.tick(CHARGE_TIME);
        assert!(!p.charging());
    }
    #[test]
    fn motion_finishes_without_resetting_health_feedback() {
        let b = [[2; N]; N];
        let mut p = Presentation::default();
        p.swap(&b, (0, 0), (1, 0), false, true, 2);
        p.health_sources([700, 500], [700, 350], false, ["charge", "charge"], [0, 0]);
        assert!(p.hides(0, 0));
        assert!(p.actor_enemy);
        p.tick(SWAP_TIME + 0.01);
        assert!(!p.busy());
        assert_eq!(p.popups.len(), 1);
        assert_eq!(p.popups[0].before - p.popups[0].after, 150);
        p.tick(3.);
        assert!(p.popups.is_empty());
    }
    #[test]
    fn health_popups_keep_the_current_source_for_each_side() {
        let mut p = Presentation::default();
        p.health_sources(
            [700, 400],
            [650, 350],
            false,
            ["auto recovery", "madness"],
            [0, 0],
        );
        assert_eq!(p.popups.len(), 2);
        assert_eq!(p.popups[0].source, "auto recovery");
        assert_eq!(p.popups[1].source, "madness");
    }

    #[test]
    fn enemy_attack_popup_excludes_awakening_recovery_and_uses_the_target_source() {
        let mut p = Presentation::default();
        p.health_sources(
            [225, 400],
            [275, 420],
            true,
            ["recovery", "attack"],
            [0, 119],
        );
        assert_eq!(p.popups.len(), 2);
        assert_eq!(p.popups[0].after - p.popups[0].before, -69);
        assert_eq!(p.popups[0].source, "attack");
        assert_eq!(p.popups[1].after - p.popups[1].before, 20);
        assert_eq!(p.popups[1].source, "recovery");
    }

    #[test]
    fn animation_covers_every_parallel_pair_and_rollback_clears_it() {
        let mut p = Presentation::default();
        p.swap(&[[2; N]; N], (3, 3), (4, 3), true, false, 2);
        assert_eq!(p.motions.len(), 6);
        p.clear();
        assert!(!p.busy());
        assert!(!p.hides(3, 3));
    }
}

/// A two-headed arrow identifies the two exchange endpoints. Knight horizontal
/// inputs outline the entire columns, rather than implying a single tile swap.
pub fn draw_move_hint(
    a: (usize, usize),
    b: (usize, usize),
    columns: bool,
    number: usize,
    focused: bool,
) {
    let center = |p: (usize, usize)| vec2(288. + p.0 as f32 * 64., 142. + p.1 as f32 * 64.);
    let (from, to) = (center(a), center(b));
    let color = if focused {
        WHITE
    } else if columns {
        GOLD
    } else {
        SKYBLUE
    };
    if columns {
        for x in [a.0, b.0] {
            outline(256. + x as f32 * 64. + 5., 115., 54., 502., 2., GOLD);
        }
    }
    let dir = (to - from).normalize();
    let normal = vec2(-dir.y, dir.x);
    let start = from + dir * 13.;
    let end = to - dir * 13.;
    draw_line(
        start.x,
        start.y,
        end.x,
        end.y,
        7.,
        Color::new(0.02, 0.04, 0.08, 0.95),
    );
    draw_line(start.x, start.y, end.x, end.y, 3., color);
    for (tip, inward) in [(start, dir), (end, -dir)] {
        for side in [-1., 1.] {
            let wing = tip + inward * 9. + normal * side * 6.;
            draw_line(
                tip.x,
                tip.y,
                wing.x,
                wing.y,
                5.,
                Color::new(0.02, 0.04, 0.08, 0.95),
            );
            draw_line(tip.x, tip.y, wing.x, wing.y, 2., color);
        }
    }
    let badge = move_hint_anchor(a, b);
    draw_rectangle(
        badge.x - 10.,
        badge.y - 8.,
        22.,
        17.,
        Color::new(0.03, 0.05, 0.09, 0.95),
    );
    label(&number.to_string(), badge.x - 8., badge.y + 5., 12., color);
}

pub fn move_hint_anchor(a: (usize, usize), b: (usize, usize)) -> Vec2 {
    let center = |p: (usize, usize)| vec2(288. + p.0 as f32 * 64., 142. + p.1 as f32 * 64.);
    let (from, to) = (center(a), center(b));
    let dir = (to - from).normalize();
    (from + to) * 0.5 + vec2(-dir.y, dir.x) * 12.
}

#[cfg(test)]
mod awakening_animation_tests {
    use super::*;
    #[test]
    fn visual_windup_and_removal_wave_delay_only_the_motion_clock() {
        let mut p = Presentation::default();
        p.hold(0.5);
        p.tick(0.3);
        assert!(p.busy());
        p.tick(0.21);
        assert!(!p.busy());
        p.fall(Vec::new());
        p.delay_fall(1.25);
        p.tick(1.);
        assert_eq!(p.time, FALL_TIME);
        assert!(p.busy());
        p.tick(0.45);
        assert!((p.time - 0.2).abs() < 0.001);
        p.tick(0.21);
        assert!(!p.busy());
        p.hold(1.);
        p.clear();
        assert!(!p.busy());
        assert_eq!(p.motion_delay, 0.);
    }
    #[test]
    fn wizard_unlock_animation_keeps_mana_and_other_side_independent() {
        let mut p = Presentation::default();
        p.awakening(false, 230, 550, 275, 275);
        assert_eq!(p.mana_bar(false, 250, 250, 400), (250., 250., 1.));
        assert_eq!(p.mana_bar(true, 200, 250, 400), (200., 400., 1.));
        p.tick(0.45);
        let (mp, cap, _) = p.mana_bar(false, 250, 250, 400);
        assert_eq!(mp, 250.);
        assert!(cap > 250. && cap < 400.);
        assert!(p.awakening_progress(false).is_some());
        p.tick(0.7);
        assert_eq!(p.mana_bar(false, 250, 250, 400), (250., 400., 1.));
        assert!(p.awakening_progress(false).is_none());
    }
    #[test]
    fn awakening_shrinks_refills_normalizes_and_blocks_resolution() {
        let mut p = Presentation::default();
        p.awakening(false, 330, 700, 385, 385);
        assert!(p.busy());
        assert!(!p.awakened_visible(false));
        assert_eq!(p.health_bar(false, 385, 385), (330., 700., 1.));
        p.tick(0.3);
        let (hp, cap, width) = p.health_bar(false, 385, 385);
        assert_eq!(hp, 0.);
        assert!(cap > 385. && cap < 700.);
        assert!(width < 1.);
        p.tick(0.35);
        let (hp, cap, width) = p.health_bar(false, 385, 385);
        assert!(hp > 0. && hp < 385.);
        assert_eq!(cap, 385.);
        assert!(width < 1.);
        assert!(p.awakened_visible(false));
        p.tick(0.46);
        assert!(!p.busy());
        assert_eq!(p.health_bar(false, 385, 385), (385., 385., 1.));
        p.awakening(true, 20, 700, 385, 385);
        p.clear();
        assert!(!p.busy());
    }
}

#[cfg(test)]
mod portal_audio_tests {
    use super::*;
    #[test]
    fn transit_cues_follow_delays_crossing_boundaries_and_large_steps() {
        let motion = || TileFall {
            from: (0, 0),
            to: (5, 7),
            kind: 1,
            portals: vec![((0, 3), (5, 4))],
        };
        let mut p = Presentation::default();
        p.fall(vec![motion(), motion()]);
        p.delay_fall(0.3);
        assert!(!p.tick(0.3));
        assert!(!p.tick(FALL_TIME * 0.4));
        assert!(p.tick(FALL_TIME * 0.2)); // both tiles coalesce into one cue
        assert!(!p.tick(FALL_TIME));
        p.fall(vec![motion()]);
        assert!(p.tick(10.)); // a slow frame must not swallow a crossing
        assert!(!p.tick(10.));
        p.fall(vec![TileFall {
            portals: Vec::new(),
            ..motion()
        }]);
        assert!(!p.tick(10.));
        p.fall(vec![motion()]);
        p.stop_motion();
        assert!(!p.tick(10.));
    }
}
