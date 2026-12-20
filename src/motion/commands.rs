//! User requests, direct placement and drag/release handling.
use super::{Alice, Direction, Gesture, Phase, Trip, Way, sign};
use crate::world::{Ledge, Point, World};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Request {
    Next,
    TakeWalk,
    Sprint,
    Nap,
    Read,
    Peek,
    Wave,
    Bounce,
    Sit,
    Climb,
    Glide,
    Hang,
    Scramble,
    Call(Point),
}

impl Alice {
    pub fn grab(&mut self) {
        self.next = None;
        self.velocity = Point::default();
        self.clasp = None;
        self.lean = 0.;
        self.switch(Phase::Grab, 1.);
    }
    /// Move to the new foot position and estimate velocity from elapsed seconds.
    pub fn drag(&mut self, p: Point, w: &World, dt: f32) {
        let m = w.closest(p);
        self.screen = m.id;
        self.h = w.height(m.id);
        let amt = (dt.max(0.012)).recip();
        self.velocity.x = (self.velocity.x * 0.54 + (p.x - self.pos.x) * amt * 0.46)
            .clamp(-self.h * 3.6, self.h * 3.6);
        self.velocity.y = (self.velocity.y * 0.54 + (p.y - self.pos.y) * amt * 0.46)
            .clamp(-self.h * 1.9, self.h * 2.8);
        self.pos = p;
        self.clamp_to(w);
        self.lean = (-self.velocity.x / self.h * 0.072).clamp(-0.23, 0.23);
    }
    pub fn release(&mut self, w: &World, throw: bool) {
        if !throw {
            self.velocity = Point::default()
        }
        if let Some(l) = w.grip_near(self.pos, self.screen) {
            self.land(l);
            return;
        }
        if self.paused {
            let floor = w.under(self.pos, self.screen, 0.14 * self.h);
            self.home = floor.anchor(self.pos.x);
            self.pos = floor.point(self.home);
            self.rest(Gesture::Idle, 1.);
            return;
        }
        self.face = sign(self.velocity.x, self.face);
        self.switch(Phase::Drop, 8.);
    }

    /// Resume and handle a request. During a transfer, keep the most recent
    /// request until landing. Calling Alice to a point takes effect immediately.
    pub fn command(&mut self, r: Request, w: &World) {
        self.paused = false;
        if let Request::Call(p) = r {
            self.next = None;
            let m = w.closest(p);
            let l = w.under(Point::new(p.x, p.y - self.h * 0.28), m.id, self.h * 0.2);
            if self.screen == m.id && self.phase.has_contact() && self.home.on != l.on {
                self.route(w, l, p.x, None, true);
            } else if self.screen == m.id && self.phase.has_contact() && self.home.on == l.on {
                self.face = sign(p.x - self.pos.x, self.face);
                self.stride(l.anchor(p.x), true, None);
            } else {
                let x = l.clamp(p.x);
                self.rest_on(l, (x - l.left) / l.length(), Gesture::Wave, 1.7);
                self.fx = 1.;
            }
            return;
        }
        if !self.phase.has_contact() {
            self.next = Some(r);
            return;
        }
        self.next = None;
        if self.home.hang
            && matches!(
                r,
                Request::Nap
                    | Request::Read
                    | Request::Sit
                    | Request::Peek
                    | Request::Wave
                    | Request::Bounce
                    | Request::TakeWalk
                    | Request::Sprint
            )
        {
            self.free_hands(w, r);
            return;
        }
        match r {
            Request::Hang => self.go_hang(w),
            Request::Scramble => {
                if let Some(l) = self.step_up(w) {
                    self.scramble_to(w, l, true);
                }
            }
            Request::Next | Request::Climb | Request::Glide => {
                let direction = match r {
                    Request::Climb => Direction::Up,
                    Request::Glide => Direction::Down,
                    _ => Direction::Any,
                };
                if !self.visit(w, direction, true) && !self.visit(w, Direction::Any, true) {
                    self.stroll(w, true)
                }
            }
            Request::TakeWalk => self.stroll(w, false),
            Request::Sprint => self.stroll(w, true),
            Request::Nap => self.rest(Gesture::Sleep, 20.),
            Request::Read => self.rest(Gesture::Read, 13.),
            Request::Sit => self.rest(Gesture::Sit, 12.),
            Request::Peek => self.rest(Gesture::Peek, 3.6),
            Request::Wave => {
                self.rest(Gesture::Wave, 1.7);
                self.fx = 1.;
            }
            Request::Bounce => {
                let Some((l, _)) = w.track(self.home) else {
                    self.fall();
                    return;
                };
                let mut p = l.clamp(self.pos.x + self.face * self.h * 0.57);
                if (p - self.pos.x).abs() < self.h * 0.24 {
                    p = l.clamp(self.pos.x - self.face * self.h * 0.57);
                }
                self.ready(
                    w,
                    Trip {
                        goal: l.anchor(p),
                        way: Way::Hop,
                    },
                );
            }
            Request::Call(_) => unreachable!(),
        }
    }

    pub fn go_to(&mut self, w: &World, l: Ledge) {
        let x = l.left + l.length() * 0.50;
        self.pinned = false;
        self.paused = false;
        self.next = None;
        if self.screen != l.screen || !self.phase.has_contact() {
            self.rest_on(l, 0.5, Gesture::Wave, 1.7);
        } else if self.home.on == l.on {
            self.stride(l.anchor(x), true, None)
        } else {
            self.route(w, l, x, None, true)
        }
    }
}
