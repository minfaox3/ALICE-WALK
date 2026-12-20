//! Translate the current phase into drawing data without mutating the simulation.
use super::{Alice, Phase, Way};
use crate::world::{Point, World};

/// A drawable action. Movement and timing live in the simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Gesture {
    Idle,
    Wave,
    Sit,
    Read,
    Sleep,
    Stretch,
    Look,
    Peek,
    Watch,
    Walk,
    Run,
    Jump,
    Climb,
    Glide,
    Held,
    Land,
    Fall,
    Hang,
    Shimmy,
    Reach,
    Pull,
    Kneel,
}

/// Animation frame. Attachments are local to a 500-unit-tall reference character.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub act: Gesture,
    pub face: f32,
    pub age: f32,
    pub remain: f32,
    pub time: f32,
    pub gait: f32,
    pub blink: bool,
    pub tilt: f32,
    pub height: f32,
    pub on_ground: bool,
    pub ladder: Option<Point>,
    pub rail: f32,
    pub same_edge: bool,
    pub hand: Option<Point>,
    pub progress: f32,
    pub energy: f32,
    pub wink: bool,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            act: Gesture::Idle,
            face: 1.,
            age: 0.,
            remain: 10.,
            time: 0.,
            gait: 0.,
            blink: false,
            tilt: 0.,
            height: 144.,
            on_ground: true,
            ladder: None,
            rail: 0.,
            same_edge: false,
            hand: None,
            progress: 0.,
            energy: 0.,
            wink: false,
        }
    }
}

impl Alice {
    fn gesture(&self, w: &World) -> Gesture {
        match self.phase {
            Phase::Travel { .. } if self.home.hang => Gesture::Shimmy,
            p if p.has_contact() && self.home.hang => Gesture::Hang,
            Phase::Mantle { to, descending, .. } => self.mantle_gesture(w, to, descending),
            Phase::Still(g) => g,
            Phase::Travel { fast, .. } => {
                if fast {
                    Gesture::Run
                } else {
                    Gesture::Walk
                }
            }
            Phase::Ready(_) => Gesture::Land,
            Phase::Arc { trip, .. }
                if trip.way == Way::Hop
                    && self.duration - self.elapsed <= 0.165
                    && w.track(trip.goal).is_some_and(|(l, _)| l.hang) =>
            {
                Gesture::Reach
            }
            Phase::Arc { .. } => Gesture::Jump,
            Phase::Ladder { to, .. } => {
                if self.duration - self.elapsed < 0.32 {
                    if w.track(to).is_some_and(|(l, _)| l.hang) {
                        Gesture::Reach
                    } else {
                        Gesture::Jump
                    }
                } else {
                    Gesture::Climb
                }
            }
            Phase::Chute { .. } => {
                if self.elapsed < 0.115 {
                    Gesture::Jump
                } else {
                    Gesture::Glide
                }
            }
            Phase::Drop => Gesture::Fall,
            Phase::Grab => Gesture::Held,
            Phase::Impact => Gesture::Land,
        }
    }
    pub fn pose(&self, w: &World) -> Pose {
        let mut act = self.gesture(w);
        let mut age = self.elapsed;
        let mut remain = self.duration - self.elapsed;
        if act == Gesture::Peek && (age < 0.49 || remain < 0.33) {
            act = Gesture::Look;
        }
        if act == Gesture::Peek {
            age -= 0.49;
            remain -= 0.33;
        }
        let desk = w.monitor(self.screen).work;
        let on_floor = self.pos.y > desk.b - 0.226 * self.h;
        let tilt = if matches!(
            self.phase,
            Phase::Still(_) | Phase::Ready(_) | Phase::Travel { .. }
        ) {
            0.
        } else {
            self.lean
        };
        let mut progress = (self.elapsed / self.duration).clamp(0., 1.);
        if let Phase::Mantle {
            descending: true, ..
        } = self.phase
        {
            progress = 1. - progress
        }
        // At the top of a display, leave enough space for the curl above the hands.
        let rail = if matches!(act, Gesture::Hang | Gesture::Shimmy | Gesture::Reach) {
            (72. - (self.pos.y - self.h - desk.t) * 500. / self.h).clamp(0., 72.)
        } else {
            0.
        };
        let same_edge = matches!(self.phase, Phase::Mantle { to, .. } if to.on == self.home.on);
        let hand = if let Phase::Mantle { to, .. } = self.phase {
            w.track(to).map(|(l, p)| {
                Point::new(
                    (p.x - self.pos.x) / self.h * 500. * self.face,
                    (l.lip - self.pos.y) / self.h * 500.,
                )
            })
        } else {
            None
        };
        Pose {
            act,
            face: self.face,
            age,
            remain,
            rail,
            same_edge,
            hand,
            progress,
            time: (self.clock % (std::f64::consts::TAU * 1000.)) as f32,
            gait: self.steps,
            blink: self.clock >= self.blink_at && self.clock < self.blink_at + 0.135,
            tilt,
            height: self.h,
            on_ground: on_floor,
            ladder: self.clasp.map(|p| {
                Point::new(
                    (p.x - self.pos.x) / self.h * 500.,
                    (p.y - self.pos.y) / self.h * 500.,
                )
            }),
            energy: self.fx,
            wink: self.clock.sin() > 0.86,
        }
    }
}
