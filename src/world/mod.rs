//! Model of a single desktop snapshot, independent of any window system.
//!
//! Use [World::resolve] for new destinations and [World::track] for existing
//! contacts. Keeping those paths separate prevents a z-order change from
//! disconnecting a climber from a window that is still present.

mod geometry;
mod layout;
mod ledge;

pub use geometry::{Box2, Id, Point, Screen, Window};
pub use ledge::{Anchor, Ledge, Surface};

#[derive(Clone, Debug)]
pub struct World {
    screens: Vec<Screen>,
    ledges: Vec<Ledge>,
    size: f32,
    /// Uncut top edges of the windows still present. Used only for established contacts.
    active: Vec<Ledge>,
}

impl World {
    pub fn screens(&self) -> &[Screen] {
        &self.screens
    }

    /// Segments visible to the route planner in front-to-back order.
    pub fn ledges(&self) -> &[Ledge] {
        &self.ledges
    }

    pub fn size(&self) -> f32 {
        self.size
    }

    pub fn monitor(&self, id: Id) -> Screen {
        self.screens
            .iter()
            .find(|s| s.id == id)
            .copied()
            .unwrap_or(self.screens[0])
    }
    pub fn closest(&self, p: Point) -> Screen {
        *self
            .screens
            .iter()
            .min_by(|a, b| a.rect.distance(p).total_cmp(&b.rect.distance(p)))
            .unwrap()
    }
    pub fn height(&self, m: Id) -> f32 {
        layout::height(self.monitor(m), self.size)
    }
    pub fn floor(&self, m: Id) -> Ledge {
        *self
            .ledges
            .iter()
            .find(|l| l.on == Surface::Desk(m))
            .unwrap_or_else(|| self.ledges.last().unwrap())
    }
    fn nearest(set: &[Ledge], a: Anchor) -> Option<(Ledge, Point)> {
        let cost = |l: &Ledge| {
            (l.raw(a) - l.clamp(l.raw(a))).abs() + if a.screen == l.screen { 0. } else { 2. }
        };
        let l = set
            .iter()
            .filter(|l| l.on == a.on)
            .map(|l| l.for_anchor(a))
            .min_by(|a, b| cost(a).total_cmp(&cost(b)))?;
        if cost(&l) > l.h * 0.44 {
            return None;
        }
        Some((l, l.point(a)))
    }
    /// Query visible segments for planning new journeys.
    pub fn resolve(&self, a: Anchor) -> Option<(Ledge, Point)> {
        Self::nearest(&self.ledges, a)
    }
    /// A z-order change must not release the window already being climbed.
    /// Resolve by window identity and its full width until contact is released.
    /// Missing, minimized and cloaked windows have no active record.
    pub fn track(&self, a: Anchor) -> Option<(Ledge, Point)> {
        let visible = self.resolve(a);
        if a.on.floor() || visible.is_some_and(|(l, p)| (p.x - l.raw(a)).abs() < 0.5) {
            return visible;
        }
        Self::nearest(&self.active, a).or(visible)
    }
    /// Restore tracking after the host independently verifies a window missed
    /// by enumeration. This never adds a new route for the planner.
    pub fn confirm_contact(&mut self, win: Window) {
        let retained = Self::build(self.screens.clone(), &[win], self.size);
        self.active.extend(retained.active);
    }
    pub fn grip_near(&self, p: Point, m: Id) -> Option<Ledge> {
        self.ledges
            .iter()
            .filter(|l| {
                l.screen == m
                    && l.hang
                    && (l.y - p.y).abs() <= 0.26 * l.h
                    && (l.clamp(p.x) - p.x).abs() <= l.h * 0.09
            })
            .min_by(|a, b| (a.y - p.y).abs().total_cmp(&(b.y - p.y).abs()))
            .copied()
    }
    pub fn under(&self, p: Point, m: Id, pad: f32) -> Ledge {
        self.ledges
            .iter()
            .filter(|e| {
                e.screen == m
                    && !e.hang
                    && e.y >= p.y - pad
                    && (e.clamp(p.x) - p.x).abs() <= e.h * 0.085
            })
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .copied()
            .unwrap_or_else(|| self.floor(m))
    }
    pub fn spawn(&self, m: Id) -> Ledge {
        self.ledges
            .iter()
            .copied()
            .find(|e| e.screen == m && !e.on.floor() && e.length() > e.h * 0.78)
            .or_else(|| self.ledges.iter().find(|e| e.screen == m).copied())
            .unwrap_or_else(|| self.floor(m))
    }
    pub fn main_id(&self) -> Id {
        self.screens
            .iter()
            .find(|s| s.primary)
            .unwrap_or(&self.screens[0])
            .id
    }
}
