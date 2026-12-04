//! Scrolling for the level menu's grid of levels, modelled on how macOS and
//! iOS scroll views behave (WebKit's ScrollingEffectsController and the
//! UIScrollView rubber band):
//!
//! - Past either end the content stretches. The stretch comes from the total
//!   push past the edge through the iOS rubber-band curve, so it gets stiffer
//!   the further you pull, and pushing back toward the content moves it
//!   one-for-one.
//! - It springs back when the gesture ends: a finger lifts off the screen, or
//!   a trackpad reports its fingers lifted (wheel phase Ended).
//! - A glide or trackpad momentum that runs into an end bounces straight away
//!   with the speed it had, and the rest of that momentum is ignored.
//! - A wheel that reports no gesture phases (a mouse wheel, or any wheel on
//!   the web, where browsers don't pass them on) can't tell fingers from
//!   momentum or say when it ended. So a stream of its events that reaches
//!   an end bounces off it, and the rest of the stream pushing outward is
//!   ignored.
//!
//! Bevy's own scrolling stops dead at the ends, so the content is a child of
//! a clipping box and is moved with `Node::top`.

use bevy::input::mouse::MouseScrollUnit;
use bevy::input::touch::TouchPhase;
use bevy::picking::events::{
    PointerDrag, PointerDragEnd, PointerDragStart, PointerPress, PointerScroll,
};
use bevy::prelude::*;

/// The clipping box. Wheel and drag events on anything inside it bubble up
/// to it.
#[derive(Component)]
pub struct Scroller;

/// What moves inside the `Scroller`.
#[derive(Component)]
pub struct ScrollContent;

/// The iOS rubber-band constant: how stiff the stretch is.
const RUBBER_BAND: f32 = 0.55;
/// The spring-back from older WebKit (`elasticDeltaForTimeDelta`): the
/// stretch decays as `(x0 + v t AMPLITUDE) e^(-t STIFFNESS / PERIOD)`.
const AMPLITUDE: f32 = 0.31;
const STIFFNESS: f32 = 20.0;
const PERIOD: f32 = 1.6;
/// UIScrollView's normal deceleration: speed keeps 0.998 of itself each
/// millisecond, so this is the decay rate per second.
const DECELERATION: f32 = 2.002;
/// WebKit's `scrollVelocityZeroingTimeout`: wheel events further apart than
/// this don't make a speed, and a phaseless wheel this quiet has stopped.
const WHEEL_GAP: f32 = 0.1;
/// A trackpad's momentum starts this soon after its fingers lift; a new
/// touch takes longer.
const MOMENTUM_START: f32 = 0.05;
/// The wheel's speed is measured over this much of its recent events. The
/// web sends whole-pixel steps every few milliseconds, so one pair of events
/// says little.
const SPEED_WINDOW: f32 = 0.05;
/// Log every scroll event and change of state (to the browser console on
/// the web), for tuning. Off unless you flip it here.
const LOG: bool = false;

/// Seconds on the wall clock, for the log: Bevy's frame time is the same
/// for every event that arrives in one frame.
fn wall_clock() -> f64 {
    use std::sync::OnceLock;
    static START: OnceLock<bevy::platform::time::Instant> = OnceLock::new();
    START
        .get_or_init(bevy::platform::time::Instant::now)
        .elapsed()
        .as_secs_f64()
}

/// The spring taking the content back to an end.
#[derive(Clone, Copy)]
struct Snap {
    from: f32,
    vel: f32,
    t: f32,
}

#[derive(Default)]
struct Wheel {
    /// When the last wheel event came, and how far it moved.
    last_time: f32,
    last_delta: f32,
    /// The last few events (wall-clock time, distance), for the speed.
    recent: Vec<(f32, f32)>,
    /// Speed over the last few events (pixels per second).
    vel: f32,
    /// The wheel reports gesture phases (native trackpads).
    has_phases: bool,
    /// Fingers are on the trackpad (only known when it reports phases).
    fingers: bool,
    /// When the trackpad last said its fingers lifted.
    lifted_at: Option<f32>,
    /// The events now arriving are momentum, not fingers.
    momentum: bool,
    /// Throw away momentum until it ends: it ran into an end and bounced.
    ignore_momentum: bool,
}

#[derive(Resource, Default)]
pub struct GridScroll {
    /// How far down the content is scrolled, from 0 to `max`.
    pos: f32,
    /// How far it's stretched past an end: below 0 past the top, above 0 past
    /// the bottom.
    stretch: f32,
    /// The push past the end that made `stretch` (before the rubber band).
    force: f32,
    /// The furthest it scrolls, and the height of the visible part.
    max: f32,
    view: f32,
    /// Glide speed after a flick or an arrow key (pixels per second).
    vel: f32,
    snap: Option<Snap>,
    wheel: Wheel,
    /// A finger (or mouse) is dragging it.
    dragging: bool,
    /// Finger speed while dragging, for the glide after.
    drag_vel: f32,
    last_drag: f32,
    /// The pointer has moved far enough since it went down that letting go
    /// ends a scroll rather than tapping a level.
    pub dragged: bool,
}

impl GridScroll {
    /// Back to the top, at rest.
    pub fn reset(&mut self) {
        self.pos = 0.0;
        self.vel = 0.0;
        self.set_stretch(0.0);
        self.snap = None;
    }

    /// Glide by about `distance` pixels (used by the arrow keys and d-pad).
    pub fn glide(&mut self, distance: f32) {
        self.snap = None;
        self.vel += distance * DECELERATION;
    }

    fn rubber(&self, force: f32) -> f32 {
        let d = self.view.max(1.0);
        force.signum() * (1.0 - 1.0 / (force.abs() * RUBBER_BAND / d + 1.0)) * d
    }

    /// The push it would take to stretch this far.
    fn force_for(&self, stretch: f32) -> f32 {
        let d = self.view.max(1.0);
        let b = stretch.abs().min(d - 1.0);
        stretch.signum() * d * b / (RUBBER_BAND * (d - b))
    }

    fn set_stretch(&mut self, stretch: f32) {
        self.stretch = stretch;
        self.force = self.force_for(stretch);
    }

    /// Whether moving by `d` would push it past an end.
    fn pushes_out(&self, d: f32) -> bool {
        (d > 0.0 && (self.stretch > 0.0 || self.pos >= self.max))
            || (d < 0.0 && (self.stretch < 0.0 || self.pos <= 0.0))
    }

    /// Move by `d` pixels (down is positive): scroll freely between the ends,
    /// stretch through the rubber band past them.
    fn push(&mut self, mut d: f32) {
        // Pushing back toward the content undoes the stretch one-for-one.
        if self.stretch != 0.0 && d.signum() != self.stretch.signum() {
            let back = if d.abs() >= self.stretch.abs() {
                -self.stretch
            } else {
                d
            };
            self.set_stretch(self.stretch + back);
            d -= back;
        }
        if self.stretch == 0.0 {
            let free = (self.pos + d).clamp(0.0, self.max) - self.pos;
            self.pos += free;
            d -= free;
        }
        if d != 0.0 {
            self.force += d;
            self.stretch = self.rubber(self.force);
        }
    }

    /// A one-line summary of the state, for the log.
    fn describe(&self) -> String {
        let mode = if self.dragging {
            "drag"
        } else if self.snap.is_some() {
            "spring"
        } else if self.vel != 0.0 {
            "glide"
        } else if self.stretch != 0.0 {
            "stretched"
        } else {
            "still"
        };
        format!(
            "{mode} pos={:.0}/{:.0} stretch={:.1} vel={:.0} wheel_vel={:.0} phases={} momentum={} ignoring={}",
            self.pos,
            self.max,
            self.stretch,
            self.vel,
            self.wheel.vel,
            self.wheel.has_phases,
            self.wheel.momentum,
            self.wheel.ignore_momentum
        )
    }

    /// Advance by one frame of `dt` seconds: glide, bounce, spring back.
    fn step(&mut self, dt: f32) {
        if self.snap.is_some() {
            self.step_snap(dt);
        } else if self.vel != 0.0 && !self.dragging {
            let d = self.vel * dt;
            if self.pushes_out(d) {
                // A glide ran into an end: bounce with the speed it had.
                let vel = self.vel;
                self.snap_back(vel);
            } else {
                self.push(d);
                self.vel *= (-DECELERATION * dt).exp();
                if self.vel.abs() < 10.0 {
                    self.vel = 0.0;
                }
            }
        } else if self.stretch != 0.0 && !self.dragging && !self.wheel.fingers {
            // Stretched with nothing holding it there: let go.
            self.snap_back(0.0);
        }
    }

    /// Advance the spring by `dt` seconds.
    fn step_snap(&mut self, dt: f32) {
        let Some(mut snap) = self.snap else {
            return;
        };
        snap.t += dt;
        let k = (-snap.t * STIFFNESS / PERIOD).exp();
        let stretch = (snap.from + snap.vel * snap.t * AMPLITUDE) * k;
        // It may head away from the end first, so give it a moment before
        // calling it done.
        if stretch.abs() < 0.5 && snap.t > 0.024 {
            self.set_stretch(0.0);
            self.snap = None;
        } else {
            self.set_stretch(stretch);
            self.snap = Some(snap);
        }
    }

    /// Spring back to the end, starting with `vel` (which can carry it a
    /// little further out first, for a bounce).
    fn snap_back(&mut self, vel: f32) {
        self.vel = 0.0;
        self.snap = Some(Snap {
            from: self.stretch,
            vel,
            t: 0.0,
        });
    }
}

/// Mouse wheel or trackpad.
pub fn on_scroll(scroll: On<PointerScroll>, time: Res<Time>, mut s: ResMut<GridScroll>) {
    let now = time.elapsed_secs();
    let step = match scroll.unit {
        MouseScrollUnit::Line => 60.0,
        MouseScrollUnit::Pixel => 1.0,
    };
    let d = -scroll.y * step;
    let before = s.wheel.last_time;
    let outcome = handle_wheel(&mut s, now, wall_clock() as f32, scroll.phase, d);
    if LOG {
        info!(
            "scroll: wheel {:?} {:?} y={:.2} d={:.1} frame_dt={:.3} wall={:.3} -> {outcome} | {}",
            scroll.phase,
            scroll.unit,
            scroll.y,
            d,
            now - before,
            wall_clock(),
            s.describe()
        );
    }
}

/// What a wheel event does; returns what it decided, for the log.
fn handle_wheel(
    s: &mut GridScroll,
    now: f32,
    wall: f32,
    phase: TouchPhase,
    d: f32,
) -> &'static str {
    match phase {
        TouchPhase::Started => {
            s.wheel.has_phases = true;
            // Momentum is announced straight after the fingers lift.
            let momentum = s.wheel.lifted_at.is_some_and(|t| now - t < MOMENTUM_START);
            s.wheel.momentum = momentum;
            if !momentum {
                // Fingers down: take over from any glide or spring.
                s.wheel.fingers = true;
                s.wheel.ignore_momentum = false;
                s.snap = None;
                s.vel = 0.0;
                return "fingers down";
            }
            return "momentum starts";
        }
        TouchPhase::Ended | TouchPhase::Canceled => {
            s.wheel.has_phases = true;
            s.wheel.fingers = false;
            if s.wheel.momentum {
                s.wheel.momentum = false;
                s.wheel.ignore_momentum = false;
            } else {
                s.wheel.lifted_at = Some(now);
            }
            if s.stretch != 0.0 && s.snap.is_none() {
                let vel = s.wheel.vel;
                s.snap_back(vel);
                return "ended, spring back";
            }
            return "ended";
        }
        TouchPhase::Moved => {}
    }
    if d == 0.0 {
        return "zero";
    }

    let dt = now - s.wheel.last_time;
    // A pause or a change of direction starts a new stream of events.
    let new_stream = dt >= WHEEL_GAP || d.signum() != s.wheel.last_delta.signum();
    s.wheel.last_time = now;
    s.wheel.last_delta = d;
    if new_stream {
        s.wheel.recent.clear();
    }
    s.wheel.recent.retain(|&(t, _)| wall - t < SPEED_WINDOW);
    s.wheel.recent.push((wall, d));
    let span = (wall - s.wheel.recent[0].0).max(1.0 / 60.0);
    s.wheel.vel = s.wheel.recent.iter().map(|&(_, d)| d).sum::<f32>() / span;

    if s.wheel.has_phases {
        // A native trackpad says which events are momentum.
        let momentum = s.wheel.momentum;
        if s.wheel.ignore_momentum && momentum {
            return "ignored momentum";
        }
        if !momentum {
            s.snap = None;
        }
        s.vel = 0.0;
        if momentum && s.pushes_out(d) {
            // Momentum ran into an end: bounce now, and drop the rest of it.
            let vel = s.wheel.vel;
            s.snap_back(vel);
            s.wheel.ignore_momentum = true;
            return "momentum hit end, bounce";
        }
        s.push(d);
        return if momentum {
            "momentum scroll"
        } else {
            "scroll"
        };
    }

    // No phases (a mouse wheel, or the web): there's no telling fingers from
    // momentum, or when the gesture ends. So a stream that reaches an end
    // bounces off it at the speed it had, and the rest of that stream
    // pushing outward is ignored, as WebKit does with momentum.
    if new_stream {
        s.wheel.ignore_momentum = false;
    }
    if s.pushes_out(d) {
        if s.wheel.ignore_momentum {
            return "ignored (already bounced)";
        }
        let vel = s.wheel.vel;
        s.snap_back(vel);
        s.wheel.ignore_momentum = true;
        return "hit end, bounce";
    }
    s.snap = None;
    s.vel = 0.0;
    s.push(d);
    "scroll"
}

/// Touching stops a glide or a spring, and starts a fresh tap-or-drag.
pub fn on_press(_: On<PointerPress>, mut s: ResMut<GridScroll>) {
    s.vel = 0.0;
    s.snap = None;
    s.dragged = false;
}

pub fn on_drag_start(_: On<PointerDragStart>, mut s: ResMut<GridScroll>) {
    s.dragging = true;
    s.snap = None;
    s.vel = 0.0;
    s.drag_vel = 0.0;
    if LOG {
        info!(
            "scroll: drag start wall={:.3} | {}",
            wall_clock(),
            s.describe()
        );
    }
}

pub fn on_drag(drag: On<PointerDrag>, time: Res<Time>, mut s: ResMut<GridScroll>) {
    s.push(-drag.delta.y);
    // Track how fast the finger is moving, for the glide after.
    let speed = -drag.delta.y / time.delta_secs().max(1.0 / 240.0);
    s.drag_vel = s.drag_vel * 0.5 + speed * 0.5;
    s.last_drag = time.elapsed_secs();
    if drag.distance.length() > 12.0 {
        s.dragged = true;
    }
    if LOG {
        info!(
            "scroll: drag dy={:.1} speed={speed:.0} wall={:.3} | {}",
            drag.delta.y,
            wall_clock(),
            s.describe()
        );
    }
}

pub fn on_drag_end(_: On<PointerDragEnd>, time: Res<Time>, mut s: ResMut<GridScroll>) {
    s.dragging = false;
    // A finger that stopped before lifting doesn't fling.
    let vel = if time.elapsed_secs() - s.last_drag > WHEEL_GAP / 2.0 {
        0.0
    } else {
        s.drag_vel
    };
    if s.stretch != 0.0 {
        s.snap_back(vel);
    } else {
        s.vel = vel;
    }
    if LOG {
        info!(
            "scroll: drag end vel={vel:.0} wall={:.3} | {}",
            wall_clock(),
            s.describe()
        );
    }
}

/// Glide, bounce, spring back, and move the content.
pub fn settle_scroll(
    time: Res<Time>,
    mut s: ResMut<GridScroll>,
    scroller: Single<&ComputedNode, With<Scroller>>,
    mut content: Single<(&mut Node, &ComputedNode), With<ScrollContent>>,
    mut last_mode: Local<String>,
) {
    let (node, inner) = &mut *content;
    let scale = scroller.inverse_scale_factor;
    s.view = scroller.size.y * scale;
    s.max = ((inner.size.y - scroller.size.y) * scale).max(0.0);
    let dt = time.delta_secs();
    s.pos = s.pos.clamp(0.0, s.max);
    s.step(dt);

    let top = px(-(s.pos + s.stretch).round());
    if node.top != top {
        node.top = top;
    }
    if LOG {
        // Log changes of mode, and every frame it moves on its own.
        let state = s.describe();
        let mode = state.split(' ').next().unwrap_or_default().to_string();
        let moving = s.snap.is_some() || (s.vel != 0.0 && !s.dragging);
        if mode != *last_mode || moving {
            info!(
                "scroll: frame dt={dt:.3} wall={:.3} | {state}",
                wall_clock()
            );
            *last_mode = mode;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> GridScroll {
        GridScroll {
            view: 500.0,
            max: 600.0,
            ..default()
        }
    }

    /// Run the spring until it's done; returns the furthest stretch seen and
    /// how long it took.
    fn run_snap(s: &mut GridScroll) -> (f32, f32) {
        let mut furthest = s.stretch.abs();
        let mut t = 0.0;
        while s.snap.is_some() {
            t += 1.0 / 60.0;
            s.step_snap(1.0 / 60.0);
            furthest = furthest.max(s.stretch.abs());
            assert!(t < 3.0, "spring never settled");
        }
        (furthest, t)
    }

    #[test]
    fn rubber_band_matches_ios_and_inverts() {
        let s = grid();
        // b = (1 - 1/(x c / d + 1)) d with c = 0.55, d = 500.
        let x = 100.0;
        let b = (1.0 - 1.0 / (x * 0.55 / 500.0 + 1.0)) * 500.0;
        assert!((s.rubber(x) - b).abs() < 1e-3);
        assert!((s.rubber(-x) + b).abs() < 1e-3);
        for stretch in [-200.0, -3.0, 0.0, 7.5, 150.0] {
            assert!((s.rubber(s.force_for(stretch)) - stretch).abs() < 1e-2);
        }
    }

    #[test]
    fn scrolls_freely_then_stretches_with_resistance() {
        let mut s = grid();
        s.push(550.0);
        assert_eq!((s.pos, s.stretch), (550.0, 0.0));
        // 50 more reaches the end; the next 100 only stretches a bit.
        s.push(150.0);
        assert_eq!(s.pos, 600.0);
        assert!(s.stretch > 0.0 && s.stretch < 100.0);
        let first = s.stretch;
        // The same push again stretches less: it gets stiffer.
        s.push(100.0);
        assert!(s.stretch - first < first);
    }

    #[test]
    fn pushing_back_undoes_the_stretch_one_for_one() {
        let mut s = grid();
        s.pos = 600.0;
        s.push(300.0);
        let stretch = s.stretch;
        s.push(-10.0);
        assert!((s.stretch - (stretch - 10.0)).abs() < 1e-3);
        // Past the stretch, the rest scrolls the content.
        s.push(-(stretch - 10.0) - 40.0);
        assert_eq!(s.stretch, 0.0);
        assert!((s.pos - 560.0).abs() < 1e-3);
    }

    #[test]
    fn spring_returns_to_the_end() {
        let mut s = grid();
        s.push(-300.0);
        assert!(s.stretch < 0.0);
        s.snap_back(0.0);
        let (_, t) = run_snap(&mut s);
        assert_eq!(s.stretch, 0.0);
        assert!(t < 1.0, "took {t}s");
    }

    #[test]
    fn a_glide_into_the_end_bounces_out_and_back() {
        let mut s = grid();
        s.pos = 600.0;
        s.snap_back(2000.0);
        let (furthest, _) = run_snap(&mut s);
        assert!(furthest > 5.0 && furthest < 60.0, "bounced {furthest}px");
        assert_eq!(s.stretch, 0.0);
    }

    /// A trackpad flick to the bottom in Chrome, as logged: whole-pixel
    /// steps every few milliseconds and no phases, with a long tail of
    /// momentum after it reaches the end. (wall-clock time, pixels down)
    const WEB_FLICK: &[(f32, f32)] = &[
        (49.827, 2.),
        (49.835, 6.),
        (49.844, 4.),
        (49.844, 4.),
        (49.861, 8.),
        (49.861, 14.),
        (49.869, 12.),
        (49.877, 4.),
        (49.886, 10.),
        (49.902, 24.),
        (49.903, 16.),
        (49.911, 20.),
        (49.919, 20.),
        (49.936, 22.),
        (49.936, 20.),
        (49.944, 20.),
        (49.961, 24.),
        (49.961, 26.),
        (49.969, 22.),
        (49.977, 22.),
        (49.994, 20.),
        (49.994, 20.),
        (50.002, 20.),
        (50.011, 18.),
        (50.019, 18.),
        (50.027, 16.),
        (50.036, 16.),
        (50.044, 16.),
        (50.052, 16.),
        (50.061, 14.),
        (50.069, 14.),
        (50.077, 14.),
        (50.094, 14.),
        (50.094, 12.),
        (50.102, 12.),
        (50.111, 10.),
        (50.119, 10.),
        (50.136, 10.),
        (50.136, 10.),
        (50.144, 10.),
        (50.152, 8.),
        (50.161, 8.),
        (50.169, 8.),
        (50.177, 8.),
        (50.186, 8.),
        (50.194, 8.),
        (50.202, 6.),
        (50.211, 6.),
        (50.219, 6.),
        (50.227, 6.),
        (50.236, 6.),
        (50.244, 6.),
        (50.252, 6.),
        (50.261, 6.),
        (50.269, 6.),
        (50.277, 6.),
        (50.286, 6.),
        (50.294, 6.),
        (50.302, 4.),
        (50.319, 4.),
        (50.319, 4.),
        (50.327, 4.),
        (50.336, 4.),
        (50.344, 4.),
        (50.352, 4.),
        (50.361, 4.),
        (50.369, 4.),
        (50.377, 4.),
        (50.386, 4.),
        (50.394, 2.),
        (50.419, 6.),
        (50.435, 4.),
        (50.452, 4.),
        (50.469, 4.),
        (50.485, 4.),
        (50.494, 2.),
        (50.519, 2.),
        (50.535, 2.),
        (50.553, 2.),
        (50.561, 2.),
        (50.602, 2.),
        (50.636, 2.),
        (50.669, 2.),
        (50.736, 2.),
    ];

    #[test]
    fn a_web_flick_into_the_end_bounces_once_and_settles() {
        let mut s = GridScroll {
            view: 500.0,
            max: 329.0,
            ..default()
        };
        let frame = 1.0 / 120.0;
        let mut t = WEB_FLICK[0].0 - 1.0;
        let mut furthest: f32 = 0.0;
        let mut settled_at = None;
        let mut events = WEB_FLICK.iter().peekable();
        while t < 51.5 {
            while let Some(&&(at, d)) = events.peek() {
                if at > t {
                    break;
                }
                handle_wheel(&mut s, t, at, TouchPhase::Moved, d);
                events.next();
            }
            s.step(frame);
            t += frame;
            furthest = furthest.max(s.stretch.abs());
            if s.pos == s.max && s.stretch == 0.0 && s.snap.is_none() {
                settled_at.get_or_insert(t);
            } else {
                settled_at = None;
            }
        }
        assert_eq!(s.pos, 329.0);
        assert!(furthest < 40.0, "stretched {furthest}px");
        // It reaches the end at about 49.99 and settles there while the
        // momentum is still arriving (until 50.74), then stays put.
        let settled_at = settled_at.expect("never settled");
        assert!(settled_at < 50.7, "settled at {settled_at}");
        println!("bounced {furthest:.1}px, settled at {settled_at:.3}");
    }
}
