//! Deterministic movement in physical pixels. A fixed seed and the same list
//! of [World] snapshots yield the same motion in the app, previews and tests.
//!
//! [Request] describes intent, `Phase` tracks progress and [Pose] is the
//! read-only result consumed by the renderer.

mod behavior;
mod commands;
mod contact;
mod edges;
mod flight;
mod movement;
mod pose;
mod routing;
mod tour;

pub use behavior::Pace;
pub use commands::Request;
pub use edges::StepAction;
pub use pose::{Gesture, Pose};
pub use tour::Tour;

use crate::world::{Anchor, Id, Point, Surface, World};
use routing::{Direction, Trip, Way};

#[derive(Debug, Clone, Copy)]
enum Phase {
    Still(Gesture),
    Travel {
        to: Anchor,
        fast: bool,
        trip: Option<Trip>,
    },
    Ready(Trip),
    Arc {
        trip: Trip,
        from: Point,
        clearance: f32,
    },
    Ladder {
        to: Anchor,
        from: Point,
    },
    Chute {
        to: Anchor,
        from: Point,
    },
    Mantle {
        to: Anchor,
        from: Point,
        descending: bool,
    },
    Drop,
    Grab,
    Impact,
}
impl Phase {
    fn has_contact(self) -> bool {
        matches!(
            self,
            Self::Still(_) | Self::Ready(_) | Self::Travel { .. } | Self::Impact
        )
    }
}

/// Small reproducible RNG, only used to select behaviours.
#[derive(Clone, Copy)]
struct Dice(u64);
impl Dice {
    fn one(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / 16777216.
    }
    fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.one()
    }
}

/// Smoothstep interpolation, clamped to the unit interval.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn sign(diff: f32, default: f32) -> f32 {
    if diff.abs() < 1. {
        default
    } else {
        diff.signum()
    }
}

/// One companion. Only motion code can change her position or current contact.
pub struct Alice {
    pos: Point,
    h: f32,
    screen: Id,
    face: f32,
    pace: Pace,
    pinned: bool,
    paused: bool,
    clock: f64,
    steps: f32,
    landed: u32,
    home: Anchor,
    phase: Phase,
    elapsed: f32,
    duration: f32,
    velocity: Point,
    rng: Dice,
    blink_at: f64,
    fx: f32,
    lean: f32,
    last: Option<Surface>,
    visits: u32,
    last_rest: Gesture,
    next: Option<Request>,
    clasp: Option<Point>,
    side: f32,
}

impl Alice {
    /// Spawn on the primary display. The seed controls autonomous choices.
    pub fn new(w: &World, seed: u64) -> Self {
        let l = w.spawn(w.main_id());
        let home = l.at(0.37);
        Self {
            pos: l.point(home),
            h: l.h,
            screen: l.screen,
            face: 1.,
            pace: Pace::Normal,
            pinned: false,
            paused: false,
            clock: 0.,
            steps: 0.,
            landed: 0,
            home,
            phase: Phase::Still(Gesture::Wave),
            elapsed: 0.,
            duration: 1.65,
            velocity: Point::default(),
            rng: Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1),
            blink_at: 2.73,
            fx: 1.,
            lean: 0.,
            last: None,
            visits: 0,
            last_rest: Gesture::Wave,
            next: None,
            clasp: None,
            side: 1.,
        }
    }
    /// Foot position in desktop pixels, including while hanging.
    pub fn position(&self) -> Point {
        self.pos
    }
    pub fn height(&self) -> f32 {
        self.h
    }
    pub fn screen_id(&self) -> Id {
        self.screen
    }
    /// Elapsed simulation time in seconds.
    pub fn clock(&self) -> f64 {
        self.clock
    }
    pub fn landings(&self) -> u32 {
        self.landed
    }
    pub fn is_paused(&self) -> bool {
        self.paused
    }
    pub fn is_pinned(&self) -> bool {
        self.pinned
    }

    pub fn set_pace(&mut self, pace: Pace) {
        self.pace = pace;
    }
    /// Stop the animation clock. Dragging and window tracking still work.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Restrict roaming to this ledge and cancel any pending approach.
    /// A transfer already in flight is allowed to finish.
    pub fn set_pinned(&mut self, pin: bool) {
        if pin && !self.pinned && self.phase.has_contact() {
            self.next = None;
            self.rest(Gesture::Wave, 1.7);
        }
        self.pinned = pin;
    }

    fn switch(&mut self, state: Phase, duration: f32) {
        self.phase = state;
        self.elapsed = 0.;
        self.duration = duration.max(0.01);
    }
    fn rest(&mut self, g: Gesture, duration: f32) {
        self.velocity = Point::default();
        self.clasp = None;
        self.last_rest = g;
        self.switch(Phase::Still(g), duration);
    }
    pub fn holding(&self) -> bool {
        matches!(self.phase, Phase::Grab)
    }
    pub fn frozen(&self) -> bool {
        self.paused && !self.holding()
    }
}
