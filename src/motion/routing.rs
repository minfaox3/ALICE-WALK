//! Select reachable destinations, choose travel mode and plan the approach.
use super::{Alice, Gesture, Pace, Phase, sign};
use crate::world::{Anchor, Ledge, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    Hop,
    Rise,
    Sail,
    Scramble,
}
#[derive(Debug, Clone, Copy)]
pub(super) struct Trip {
    pub(super) goal: Anchor,
    pub(super) way: Way,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Direction {
    Any,
    Up,
    Down,
}

impl Alice {
    pub(super) fn stride(&mut self, to: Anchor, fast: bool, trip: Option<Trip>) {
        self.velocity.x = 0.;
        self.steps = 0.025;
        self.clasp = None;
        self.switch(Phase::Travel { to, fast, trip }, 60.);
    }
    pub(super) fn stroll(&mut self, w: &World, fast: bool) {
        let Some((l, _)) = w.track(self.home) else {
            self.fall();
            return;
        };
        if l.length() < self.h * 0.26 {
            self.rest(Gesture::Look, 1.3);
            self.visits += 1;
            return;
        }
        let frac = (self.pos.x - l.left) / l.length();
        let toward = if frac < 0.28 {
            true
        } else if frac > 0.72 {
            false
        } else {
            self.face > 0.
        };
        let far = if fast { 0.05 } else { 0.24 };
        let f = self.rng.between(0., far);
        if l.hang {
            // Traverse only a few body lengths per pass, even on a wide monitor.
            let d = self.rng.between(1.18, 2.47) * self.h;
            self.face = if toward { 1. } else { -1. };
            self.stride(l.anchor(self.pos.x + self.face * d), fast, None);
            return;
        }
        self.face = if toward { 1. } else { -1. };
        self.stride(l.at(if toward { 1. - f } else { f }), fast, None);
    }

    pub(super) fn route(&mut self, w: &World, l: Ledge, x: f32, way: Option<Way>, force: bool) {
        let Some((here, _)) = w.track(self.home) else {
            self.fall();
            return;
        };
        let step = l.climbable_from(here);
        let way = if way.is_none() && step && self.rng.one() < 0.58 {
            Some(Way::Scramble)
        } else {
            way
        };
        let x = if way == Some(Way::Scramble) {
            let edge = l.clamp(self.pos.x);
            let direction = sign(edge - self.pos.x, self.face);
            l.clamp(edge + direction * 0.145 * self.h)
        } else {
            x
        };
        let goal = l.anchor(x);
        let end = l.point(goal);
        let up = (self.pos.y - end.y) / self.h;
        let dx = (here.clamp(end.x) - end.x).abs() / self.h;
        let way = way.unwrap_or(if up > 1.06 {
            Way::Rise
        } else if up < -1.02 || dx > 2.7 && up <= 0. {
            Way::Sail
        } else if dx > 2.7 {
            Way::Rise
        } else {
            Way::Hop
        });
        let trip = Trip { goal, way };
        let side = sign(end.x - self.pos.x, self.face);
        let run = force || self.pace == Pace::Busy || self.rng.one() < 0.26;
        let reach = match way {
            Way::Rise => 0.44,
            Way::Sail => 1.46,
            Way::Hop => 0.96,
            Way::Scramble => 0.34,
        };
        let start = here.clamp(end.x - side * reach * self.h);
        if (start - self.pos.x).abs() > self.h * if way == Way::Scramble { 0.065 } else { 0.32 } {
            self.face = sign(start - self.pos.x, self.face);
            self.stride(
                here.anchor(start),
                run || (start - self.pos.x).abs() > self.h * 2.6,
                Some(trip),
            );
        } else {
            self.ready(w, trip);
        }
    }
    pub(super) fn ready(&mut self, w: &World, trip: Trip) {
        let Some((_, end)) = w.track(trip.goal) else {
            self.rest(Gesture::Look, 0.65);
            return;
        };
        self.face = sign(end.x - self.pos.x, self.face);
        self.side = self.face;
        self.switch(Phase::Ready(trip), 0.17);
    }

    fn select(&mut self, w: &World, direction: Direction) -> Option<Ledge> {
        let mut best = -1.;
        let mut pick = None;
        let real = w
            .ledges()
            .iter()
            .any(|l| l.screen == self.screen && !l.on.floor() && l.on != self.home.on);
        for &l in w.ledges() {
            if l.screen != self.screen || self.home.on == l.on {
                continue;
            }
            let up = (self.pos.y - l.y) / self.h;
            if (direction == Direction::Up && up < 0.64)
                || (direction == Direction::Down && up > -0.36)
            {
                continue;
            }
            let near = (self.pos.x - l.clamp(self.pos.x)).abs() / self.h;
            let mut score = self.rng.between(0.34, 1.4) / (1. + near * 0.23 + up.abs() * 0.113);
            if Some(l.on) == self.last {
                score *= 0.47;
            }
            if l.on.floor() && real {
                score *= 0.24;
            }
            if (up.abs() - 0.58).abs() < 0.48 {
                score *= 1.21;
            }
            if score > best {
                best = score;
                pick = Some(l);
            }
        }
        pick
    }

    pub(super) fn visit(&mut self, w: &World, direction: Direction, fast: bool) -> bool {
        if let Some(l) = self.select(w, direction) {
            let dx = if self.pos.x < l.left {
                1.
            } else if self.pos.x > l.right {
                -1.
            } else {
                self.face
            };
            let x = l.clamp(self.pos.x + dx * self.h * self.rng.between(0.85, 1.7));
            let way = match direction {
                Direction::Up => Some(Way::Rise),
                Direction::Down => Some(Way::Sail),
                Direction::Any => None,
            };
            self.route(w, l, x, way, fast);
            true
        } else {
            false
        }
    }
}
