//! Manage contact with a moving window, including the handoff between ledges.
//! New routes use visible edges. A transfer already in progress follows its
//! target by window ID until landing, even while another window covers it.
use super::{Alice, Gesture, Phase};
use crate::world::{Anchor, Id, Ledge, Point, World};

impl Alice {
    /// Current footing or handhold when Alice is stationary or walking on a ledge.
    pub fn anchor(&self) -> Option<Anchor> {
        if self.phase.has_contact() {
            Some(self.home)
        } else {
            None
        }
    }

    /// Place the actor at a fraction of a ledge and start a timed resting pose.
    pub fn rest_on(&mut self, l: Ledge, u: f32, g: Gesture, seconds: f32) {
        self.home = l.at(u);
        self.screen = l.screen;
        self.h = l.h;
        self.pos = l.point(self.home);
        self.rest(g, seconds);
    }
    /// Resume roaming on a different monitor, dropping any queued request.
    pub fn choose_new_home(&mut self, w: &World, m: Id) {
        let l = w.spawn(m);
        self.pinned = false;
        self.paused = false;
        self.next = None;
        self.rest_on(l, 0.46, Gesture::Wave, 1.5);
        self.fx = 1.;
    }
    /// Window to recheck during a desktop scan. This may be the destination
    /// while [Self::anchor] still refers to the current footing.
    pub fn contact(&self) -> Option<Anchor> {
        match self.phase {
            Phase::Arc { trip, .. } | Phase::Ready(trip) => Some(trip.goal),
            Phase::Ladder { to, .. } | Phase::Chute { to, .. } | Phase::Mantle { to, .. } => {
                Some(to)
            }
            _ => self.anchor(),
        }
    }
    /// Re-resolve a committed transfer by window identity, even during occlusion.
    /// Every kind of transfer releases the same invalid or cross-monitor target.
    pub(super) fn destination(&mut self, w: &World, target: Anchor) -> Option<(Ledge, Point)> {
        let contact = w.track(target).filter(|(l, _)| l.screen == self.screen);
        if contact.is_none() {
            self.fall();
        }
        contact
    }
    pub(super) fn fall(&mut self) {
        self.velocity = Point::default();
        self.clasp = None;
        self.switch(Phase::Drop, 8.);
    }
    pub(super) fn clamp_to(&mut self, w: &World) {
        let work = w.monitor(self.screen).work;
        let pad = 0.36 * self.h;
        self.pos.x = self.pos.x.clamp(work.l + pad, work.r - pad);
        self.pos.y = self.pos.y.clamp(work.t + self.h * 0.997, work.b);
    }

    /// Reconcile a moved, resized or disconnected monitor and follow the
    /// current window even when the animation clock is paused.
    pub fn adapt(&mut self, w: &World) {
        if !w.screens().iter().any(|s| s.id == self.screen) {
            self.choose_new_home(w, w.closest(self.pos).id);
            return;
        }
        self.h = w.height(self.screen);
        if self.phase.has_contact() {
            if let Some((l, p)) = w.track(self.home) {
                self.pos = p;
                self.screen = l.screen;
                self.h = l.h;
                if l.hang != self.home.hang {
                    self.visits = 0;
                }
                // Keep the same fraction while the window moves or resizes. A
                // round trip through a negative screen coordinate loses precision.
                if self.home.screen != l.screen
                    || self.home.hang != l.hang
                    || l.raw(self.home) != p.x
                {
                    self.home = l.anchor(p.x);
                }
            } else if self.paused {
                self.rest_on(w.floor(self.screen), 0.5, Gesture::Idle, 1.);
            } else {
                self.fall();
            }
        }
        self.clamp_to(w);
    }

    pub(super) fn land(&mut self, l: Ledge) {
        let old = self.home.on;
        self.home = l.anchor(self.pos.x);
        self.pos = l.point(self.home);
        self.screen = l.screen;
        self.h = l.h;
        if old != l.on {
            self.last = Some(old)
        }
        self.visits = 0;
        self.landed = self.landed.wrapping_add(1);
        self.velocity = Point::default();
        self.clasp = None;
        self.fx = 1.;
        self.lean = 0.;
        self.switch(Phase::Impact, 0.23);
    }
}
