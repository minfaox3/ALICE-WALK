//! In-flight motion. Each destination follows its original window via Alice::destination.
use super::{Alice, Gesture, Phase, Trip, Way, ease};
use crate::world::{Anchor, Box2, Point, World};
use std::f32::consts::{PI, TAU};

impl Alice {
    pub(super) fn begin_flight(&mut self, w: &World, trip: Trip) {
        let Some((destination, p)) = w.track(trip.goal) else {
            self.rest(Gesture::Look, 0.67);
            return;
        };
        let up = (self.pos.y - p.y) / self.h;
        let across = (self.pos.x - p.x).abs() / self.h;
        let from = self.pos;
        self.velocity = Point::default();
        self.fx = 0.74;
        // Recheck available headroom at takeoff. A short step ending at
        // the screen ceiling is a lateral leap to a grip at the same height.
        let trip = if trip.way == Way::Scramble && destination.hang {
            Trip {
                goal: destination.anchor(p.x),
                way: Way::Hop,
            }
        } else {
            trip
        };
        match trip.way {
            Way::Scramble => self.mantle(trip.goal, false),
            Way::Sail => {
                let t = (across / 1.95)
                    .max(0.85 + (-up).max(0.) * 0.62)
                    .clamp(0.82, 6.5);
                self.switch(
                    Phase::Chute {
                        to: trip.goal,
                        from,
                    },
                    t,
                );
            }
            Way::Rise => {
                // Hop and catch the star ladder, then climb the remaining height.
                let join = Self::join(p, self.h, self.side, from, w.monitor(self.screen).work);
                self.clasp = Some(p);
                let t = (0.43 + 0.217 * (join.x - from.x).abs() / self.h).clamp(0.36, 1.65);
                self.switch(
                    Phase::Arc {
                        trip,
                        from,
                        clearance: self.h * 0.34,
                    },
                    t,
                );
            }
            Way::Hop => {
                let t = (0.56 + 0.15 * across + up.abs() * 0.09).clamp(0.55, 1.2);
                let clearance = (0.38 + 0.25 * up.abs() + across * 0.058).min(0.96) * self.h;
                self.switch(
                    Phase::Arc {
                        trip,
                        from,
                        clearance,
                    },
                    t,
                );
            }
        }
    }
    fn join(p: Point, h: f32, dir: f32, from: Point, work: Box2) -> Point {
        Point::new(
            (p.x - dir * 0.44 * h).clamp(work.l + h * 0.36, work.r - h * 0.36),
            (from.y - 0.135 * h).max(p.y + 0.63 * h).min(work.b),
        )
    }
    pub(super) fn arc_tick(&mut self, w: &World, trip: Trip, from: Point, clearance: f32, t: f32) {
        let Some((l, end)) = self.destination(w, trip.goal) else {
            return;
        };
        let desk = w.monitor(self.screen).work;
        let h = self.h;
        let rise = trip.way == Way::Rise;
        let goal = if rise {
            Self::join(end, h, self.side, from, desk)
        } else {
            end
        };
        if rise {
            self.clasp = Some(Point::new(end.x, l.lip))
        }
        // A ballistic arc through the two contacts. Reserve headroom on the last step.
        let room = (from.y.min(goal.y) - desk.t - h).max(0.);
        let clearance = clearance.min(room + (from.y - goal.y).abs() * 0.19);
        self.pos = from.blend(goal, t);
        self.pos.y -= 4. * clearance * t * (1. - t);
        self.lean = 0.125 * (1. - 2. * t);
        if t >= 1. {
            if rise {
                let seconds = ((self.pos.y - end.y - 0.5 * h) / h / 0.72).clamp(0.48, 10.) + 0.4;
                self.steps = 0.;
                self.switch(
                    Phase::Ladder {
                        to: trip.goal,
                        from: self.pos,
                    },
                    seconds,
                );
            } else {
                self.land(l)
            }
        }
    }

    pub(super) fn ladder_tick(&mut self, w: &World, to: Anchor, from: Point, t: f32, dt: f32) {
        let Some((l, end)) = self.destination(w, to) else {
            return;
        };
        let desk = w.monitor(self.screen).work;
        let h = self.h;
        self.clasp = Some(Point::new(end.x, l.lip));
        let before = self.pos;
        let dist = (from.y - end.y).max(0.);
        let target = Point::new(
            end.x - self.side * if l.hang { 0.12 } else { 0.44 } * h,
            end.y + dist.min(if l.hang { 0.22 * h } else { 0.59 * h }),
        );
        let part = ((self.duration - 0.38) / self.duration).max(0.48);
        if t < part {
            let v = t / part;
            let n = ((dist / h - 0.55) / 0.35).round().max(1.);
            self.steps = (n * v).fract();
            let beat = TAU * n * v;
            self.pos = from.blend(target, v - 0.019 * (beat * 2.).sin() / n);
            self.pos.x += beat.sin() * 0.021 * h;
            self.lean = beat.sin() * 0.06;
        } else {
            let v = (t - part) / (1. - part);
            self.pos = target.blend(end, ease(v));
            let arc = (end.y - desk.t - h).max(0.).min(0.15 * h);
            self.pos.y -= arc * (v * PI).sin();
            self.lean = -0.16 * (v * PI).sin();
            if v > 0.68 {
                self.clasp = None;
            }
        }
        self.velocity.y = (self.pos.y - before.y) / dt;
        if t >= 1. {
            self.land(l)
        }
    }

    pub(super) fn glide_tick(&mut self, w: &World, to: Anchor, from: Point, t: f32) {
        let Some((l, end)) = self.destination(w, to) else {
            return;
        };
        let h = self.h;
        let sway = (self.elapsed * 4.85).sin();
        self.pos = from.blend(end, ease(t) * 0.45 + t * 0.55);
        self.pos.x += h * 0.081 * sway * (t * PI).sin();
        let q = (t * 5.2).min(1.);
        self.pos.y = from.y + (end.y - from.y) * t.powf(1.26) - 0.18 * h * (PI * q).sin();
        self.lean = sway * 0.119 + 0.036;
        if t >= 1. {
            self.land(l)
        }
    }

    pub(super) fn drop_tick(&mut self, w: &World, dt: f32, done: bool) {
        let desk = w.monitor(self.screen).work;
        let h = self.h;
        let prev = self.pos;
        self.velocity.x *= (-dt * 1.67).exp();
        self.velocity.y = (self.velocity.y + dt * h * 7.25).min(h * 3.62);
        self.pos.x += self.velocity.x * dt;
        let next_y = prev.y + self.velocity.y * dt;
        let landing = w.under(
            Point::new(self.pos.x, prev.y),
            self.screen,
            if self.elapsed < 0.016 {
                0.108 * h
            } else {
                0.08
            },
        );
        if self.velocity.y >= 0. && next_y >= landing.y || done {
            self.land(landing);
        } else {
            self.pos.y = next_y;
            if self.pos.y <= desk.t + h && self.velocity.y < 0. {
                self.velocity.y = 0.;
            }
        }
        self.lean *= (-dt * 4.8).exp();
    }
}
