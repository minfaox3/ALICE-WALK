//! Fixed-size substeps and locomotion on a single ledge. Route selection,
//! airborne movement and handholds are implemented by their respective modules.
use super::{Alice, Gesture, Pace, Phase, Trip, sign};
use crate::world::{Anchor, World};

impl Alice {
    /// Advance by elapsed seconds. Bound both the catch-up interval and each
    /// physics step so resuming a stalled window never skips a whole ledge.
    pub fn tick(&mut self, dt: f32, w: &World) {
        self.adapt(w);
        if self.frozen() {
            return;
        }
        let mut left = dt.clamp(0., 0.2);
        while left > 0.000001 {
            let sub = left.min(1. / 90.);
            self.integrate(sub, w);
            left -= sub;
        }
    }
    fn integrate(&mut self, dt: f32, w: &World) {
        self.clock += f64::from(dt);
        self.elapsed += dt;
        self.fx = (self.fx - dt * 1.85).max(0.);
        if self.clock > self.blink_at + 0.135 {
            self.blink_at = self.clock + f64::from(self.rng.between(2.2, 5.35));
        }
        let t = (self.elapsed / self.duration).min(1.);
        let done = t >= 1.;
        match self.phase {
            Phase::Still(Gesture::Sleep) if done => self.rest(Gesture::Stretch, 1.72),
            Phase::Still(_) if done => self.choose_action(w),
            Phase::Travel { to, fast, trip } => self.travel_tick(w, to, fast, trip, dt, done),
            Phase::Ready(trip) if done => self.begin_flight(w, trip),
            Phase::Arc {
                trip,
                from,
                clearance,
            } => self.arc_tick(w, trip, from, clearance, t),
            Phase::Ladder { to, from } => self.ladder_tick(w, to, from, t, dt),
            Phase::Mantle {
                to,
                from,
                descending,
            } => self.mantle_tick(w, to, from, descending, t),
            Phase::Chute { to, from } => self.glide_tick(w, to, from, t),
            Phase::Drop => self.drop_tick(w, dt, done),
            Phase::Grab => self.lean *= (-dt * 2.8).exp(),
            Phase::Impact if done => self.after_landing(w),
            Phase::Still(_) | Phase::Ready(_) | Phase::Impact => {}
        }
        self.clamp_to(w);
    }

    fn travel_tick(
        &mut self,
        w: &World,
        to: Anchor,
        fast: bool,
        trip: Option<Trip>,
        dt: f32,
        done: bool,
    ) {
        let h = self.h;
        let (Some((dest, end)), Some((l, _))) = (w.track(to), w.track(self.home)) else {
            self.rest(Gesture::Look, 0.60);
            return;
        };
        if (l.left - dest.left).abs() > 0.1 || dest.screen != self.screen {
            self.rest(Gesture::Look, 0.45);
            return;
        }
        let dx = end.x - self.pos.x;
        self.face = sign(dx, self.face);
        let speed = h
            * self.pace.multiplier()
            * if l.hang {
                if fast { 0.39 } else { 0.265 }
            } else if fast {
                1.86
            } else {
                0.71
            };
        let accel = h * if fast { 10.7 } else { 4.6 };
        let target = speed.min((2. * accel * dx.abs()).sqrt());
        self.velocity.x += (target - self.velocity.x).clamp(-dt * accel, dt * accel);
        let d = (self.velocity.x * dt).min(dx.abs());
        self.pos.x += dx.signum() * d;
        self.steps = (self.steps
            + d / (h * if l.hang {
                0.164
            } else if fast {
                1.156
            } else {
                0.684
            }))
        .fract();
        self.home = l.anchor(self.pos.x);
        self.pos.x = l.raw(self.home);
        if dx.abs() - d < 0.42 || done {
            self.pos.x = end.x;
            self.home = dest.anchor(end.x);
            self.velocity.x = 0.;
            if let Some(a) = trip {
                self.ready(w, a)
            } else {
                if !l.hang {
                    self.face = -self.face;
                }
                if self.pace == Pace::Busy {
                    self.rest(Gesture::Idle, 0.25)
                } else {
                    let g = if self.rng.one() < 0.32 {
                        Gesture::Look
                    } else {
                        Gesture::Idle
                    };
                    let duration = self.rng.between(0.5, 1.85) / self.pace.multiplier();
                    self.rest(g, duration);
                }
            }
        }
    }

    fn after_landing(&mut self, w: &World) {
        if let Some(r) = self.next.take() {
            self.command(r, w)
        } else {
            let idle = if self.home.hang {
                0.40
            } else {
                self.rng.between(0.55, 1.88) / self.pace.multiplier()
            };
            let g = if self.rng.one() < 0.23 {
                Gesture::Look
            } else {
                Gesture::Idle
            };
            self.rest(g, idle);
        }
    }
}
