//! Grips and short ledge transitions. The UI and autonomous movement use
//! the same tests for headroom, side-by-side windows and handholds.
use super::{Alice, Direction, Gesture, Phase, Request, Trip, Way, ease};
use crate::world::{Anchor, Ledge, Point, World};
use std::f32::consts::PI;

/// The menu and notebook share one decision, including the disabled reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepAction {
    #[default]
    None,
    Climb,
    Catch,
    PullUp,
    NoRoom,
}
impl StepAction {
    pub fn for_actor(actor: &Alice, w: &World) -> Self {
        let hanging = actor.anchor().is_some_and(|a| a.hang);
        match actor.step_up(w) {
            Some(l) if l.hang => Self::Catch,
            Some(_) if hanging => Self::PullUp,
            Some(_) => Self::Climb,
            None if hanging => Self::NoRoom,
            None => Self::None,
        }
    }
    pub fn enabled(self) -> bool {
        matches!(self, Self::Climb | Self::Catch | Self::PullUp)
    }
}

impl Alice {
    pub fn can_hang(&self, w: &World) -> bool {
        w.ledges().iter().any(|l| {
            l.screen == self.screen && l.grip().is_some_and(|g| g.length() > 0.16 * self.h)
        })
    }
    /// A full standing place on the lip directly above the two hands.
    fn above_hands(&self, w: &World) -> Option<Ledge> {
        if !self.home.hang {
            return None;
        }
        let mut standing = self.home;
        standing.hang = false;
        let (l, _) = w.track(standing)?;
        (!l.hang).then_some(l)
    }
    pub fn step_up(&self, w: &World) -> Option<Ledge> {
        if !self.phase.has_contact() {
            return None;
        }
        if self.home.hang {
            return self.above_hands(w);
        }
        let here = w.track(self.home)?.0;
        let cost = |l: &Ledge| {
            (l.clamp(self.pos.x) - self.pos.x).abs() + 0.7 * ((here.lip - l.lip) - self.h).abs()
        };
        // A maximized window behind the pair may expose a strip directly
        // above Alice. Rank actual side-by-side windows before that strip.
        // Only then compare headroom and how far she has to walk.
        let rank = |l: &Ledge| {
            let overlap = l.full.r.min(here.full.r) - l.full.l.max(here.full.l);
            let surrounds = l.full.l <= here.full.l && l.full.r >= here.full.r;
            (surrounds, overlap > 0.35 * self.h, l.hang)
        };
        w.ledges()
            .iter()
            .filter(|l| l.climbable_from(here))
            .min_by(|a, b| {
                rank(a)
                    .cmp(&rank(b))
                    .then_with(|| cost(a).total_cmp(&cost(b)))
            })
            .copied()
    }
    pub(super) fn scramble_to(&mut self, w: &World, ledge: Ledge, fast: bool) {
        if ledge.on == self.home.on {
            self.mantle(ledge.anchor(self.pos.x), false);
        } else {
            let x = ledge.clamp(self.pos.x);
            self.route(w, ledge, x, Some(Way::Scramble), fast);
        }
    }
    pub(super) fn go_hang(&mut self, w: &World) {
        if self.home.hang {
            self.stroll(w, false);
            return;
        }
        if let Some((here, _)) = w.track(self.home)
            && let Some(l) = here.grip()
            && l.length() >= self.h * 0.16
        {
            self.mantle(l.anchor(self.pos.x), true);
            return;
        }
        let cost = |l: &Ledge| {
            (l.clamp(self.pos.x) - self.pos.x).hypot(l.y - self.pos.y)
                + if l.lip == l.full.t && l.lip < self.h + w.monitor(self.screen).work.t {
                    0.
                } else {
                    self.h
                }
        };
        if let Some(l) = w
            .ledges()
            .iter()
            .filter(|l| l.screen == self.screen)
            .filter_map(|l| l.grip())
            .filter(|l| l.length() >= self.h * 0.16)
            .min_by(|a, b| cost(a).total_cmp(&cost(b)))
        {
            self.route(w, l, l.clamp(self.pos.x), None, true);
        }
    }
    pub(super) fn while_hanging(&mut self, w: &World) {
        let choice = self.rng.one();
        // A new handhold always gets a real sideways pass before she chooses to let go.
        if self.visits == 1 {
            self.stroll(w, false);
            return;
        }
        if self.visits >= 2
            && choice < 0.60
            && let Some(above) = self.above_hands(w)
        {
            self.scramble_to(w, above, false);
            return;
        }
        if !self.pinned
            && (choice > 0.70 || self.visits >= 4)
            && self.visit(w, Direction::Any, false)
        {
            return;
        }
        if choice > 0.31 {
            self.stroll(w, false);
        } else {
            let t = self.rng.between(0.6, 1.64);
            self.rest(Gesture::Hang, t);
        }
    }
    pub(super) fn free_hands(&mut self, w: &World, r: Request) {
        self.next = Some(r);
        if let Some(above) = self.above_hands(w) {
            self.scramble_to(w, above, false);
        } else {
            let below = w.under(self.pos, self.screen, 0.);
            self.ready(
                w,
                Trip {
                    goal: below.anchor(self.pos.x),
                    way: Way::Sail,
                },
            );
        }
    }
    pub(super) fn mantle(&mut self, to: Anchor, descending: bool) {
        let from = self.pos;
        self.velocity = Point::default();
        self.clasp = None;
        self.lean = 0.;
        self.side = self.face;
        let duration = if descending { 0.94 } else { 1.38 } / self.pace.multiplier();
        self.switch(
            Phase::Mantle {
                to,
                from,
                descending,
            },
            duration,
        );
    }
    /// Hop and catch with the leading hand, bring the chin over the edge,
    /// plant a knee and swing the other boot onto the new window.
    /// The reverse motion also takes a standing Alice down into a hanging position.
    pub(super) fn mantle_tick(
        &mut self,
        w: &World,
        to: Anchor,
        from: Point,
        down: bool,
        time: f32,
    ) {
        let Some((l, end)) = self.destination(w, to) else {
            return;
        };
        let d = self.side;
        let h = self.h;
        let t = if down { 1. - time } else { time };
        let edge = Point::new(end.x, l.lip);
        // When a window is moved, re-evaluate both hand contacts in the window's space.
        let same = to.on == self.home.on;
        let start = if same {
            Point::new(edge.x, edge.y + h)
        } else {
            from
        };
        let reach = Point::new(
            edge.x - d * h * if same { 0.09 } else { 0.23 },
            edge.y + 0.715 * h,
        );
        let pull = Point::new(edge.x - d * 0.157 * h, edge.y + 0.553 * h);
        let knee = Point::new(edge.x - d * 0.038 * h, edge.y + 0.016 * h);
        self.pos = if t < 0.25 {
            let z = t / 0.25;
            let mut p = start.blend(reach, ease(z));
            p.y -= 0.06 * h * (PI * z).sin();
            p
        } else if t < 0.43 {
            let z = (t - 0.25) / 0.18;
            let mut p = reach.blend(pull, ease(z));
            p.y += 0.031 * h * (PI * z).sin();
            p
        } else if t < 0.78 {
            let z = (t - 0.43) / 0.35;
            let mut p = pull.blend(knee, ease(z));
            p.y += 0.046 * h * (PI * z * 2.).sin();
            p
        } else {
            knee.blend(edge, ease((t - 0.78) / 0.22))
        };
        self.lean = if t < 0.31 {
            -0.075 * (t * PI / 0.31).sin()
        } else if t < 0.74 {
            0.055 + ease((t - 0.39) / 0.29) * 0.60
        } else {
            0.
        };
        // A moving target might hit the top of the screen during the vault.
        // With no standing room the hands catch the lip instead of dropping.
        if l.hang && !down {
            // The window has just moved to the monitor ceiling. The hands
            // are already on it. Keep that grip rather than climbing offscreen.
            self.pos = end;
            self.land(l);
            return;
        } else if down && !l.hang {
            self.pos = end;
        }
        if time >= 1. {
            self.pos = end;
            self.land(l);
        }
    }
    pub(super) fn mantle_gesture(&self, w: &World, to: Anchor, down: bool) -> Gesture {
        let t = (self.elapsed / self.duration).clamp(0., 1.);
        let t = if down { 1. - t } else { t };
        if !down && w.track(to).is_some_and(|(l, _)| l.hang) {
            return Gesture::Reach;
        }
        if t < 0.33 {
            Gesture::Reach
        } else if t < 0.732 {
            Gesture::Pull
        } else {
            Gesture::Kneel
        }
    }
}
