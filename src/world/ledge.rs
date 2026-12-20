//! Unclipped anchors keep a stable position as visible windows split and merge.

use super::{Box2, Id, Point};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Surface {
    Desk(Id),
    App(Id),
}
impl Surface {
    pub fn floor(self) -> bool {
        matches!(self, Self::Desk(_))
    }
}

/// Fractional positions use the whole window width, even when another window splits the edge.
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub on: Surface,
    pub u: f32,
    pub screen: Id,
    pub hang: bool,
}

/// A usable part of a window edge or the bottom of the work area.
#[derive(Debug, Clone, Copy)]
pub struct Ledge {
    pub on: Surface,
    pub screen: Id,
    pub full: Box2,
    pub left: f32,
    pub right: f32,
    pub y: f32,
    pub h: f32,
    /// The actual window lip. y is the position of the feet, including while hanging.
    pub lip: f32,
    pub hang: bool,
    pub(super) can_hang: bool,
}
impl Ledge {
    /// The top of the same window can be used either as a floor or a handhold.
    pub fn grip(mut self) -> Option<Self> {
        if !self.can_hang {
            return None;
        }
        if !self.hang {
            self.left += self.h * 0.087;
            self.right -= self.h * 0.087;
            if self.right - self.left < self.h * 0.055 {
                return None;
            }
        }
        self.hang = true;
        self.y = self.lip + self.h;
        Some(self)
    }
    pub(super) fn for_anchor(self, a: Anchor) -> Self {
        if a.hang {
            self.grip().unwrap_or(self)
        } else {
            self
        }
    }
    pub fn gap(self, other: Self) -> f32 {
        (self.left - other.right)
            .max(other.left - self.right)
            .max(0.)
    }
    pub fn climbable_from(self, from: Self) -> bool {
        // The top edge needs a wider margin for a pair of hands than a boot.
        // Allow the same physical gap (about half her height) in both cases.
        let margin = if self.hang { 0.947 } else { 0.86 };
        let up = (from.lip - self.lip) / from.h;
        self.screen == from.screen
            && (!self.hang || self.length() >= from.h * 0.26)
            && !from.hang
            && !self.on.floor()
            && !from.on.floor()
            && self.on != from.on
            && (0.63..=1.32).contains(&up)
            && from.gap(self) <= margin * from.h
    }
    pub fn length(self) -> f32 {
        self.right - self.left
    }
    pub fn clamp(self, x: f32) -> f32 {
        x.clamp(self.left, self.right)
    }
    pub fn anchor(self, x: f32) -> Anchor {
        Anchor {
            on: self.on,
            u: ((self.clamp(x) - self.full.l) / self.full.width()).clamp(0., 1.),
            screen: self.screen,
            hang: self.hang,
        }
    }
    pub fn point(self, a: Anchor) -> Point {
        Point::new(self.clamp(self.raw(a)), self.y)
    }
    pub fn raw(self, a: Anchor) -> f32 {
        self.full.l + a.u * self.full.width()
    }
    /// Map a fraction of this visible segment to a full-window anchor.
    pub fn at(self, u: f32) -> Anchor {
        self.anchor(self.left + u * self.length())
    }
}
