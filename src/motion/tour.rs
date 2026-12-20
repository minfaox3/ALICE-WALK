//! A scripted opening lap for three postcard windows. All movements use the same
//! transitions as free roaming, so the tour follows moved or resized windows.
use super::{Alice, Gesture, Phase, Way};
use crate::world::{Id, Ledge, Surface, World};

/// The destination and approach for each trip between postcards.
#[derive(Clone, Copy)]
enum Leg {
    ToBridge,
    ToObservatory,
    GlideToHarbour,
    ReturnToBridge,
}

#[derive(Clone, Copy)]
enum Stage {
    Transfer(Leg),
    Lower,
    Traverse,
    PullUp,
    Peek,
    Read,
    Roam,
}

/// A short first lap through the three optional postcard windows. Uses the normal
/// walking, landing and window-following code. Any manual input cancels this lap.
#[derive(Clone, Copy)]
pub struct Tour {
    ids: [Id; 3],
    stage: Stage,
    until: f64,
    expect: u32,
}
impl Tour {
    fn ledge(w: &World, id: Id) -> Option<Ledge> {
        w.ledges()
            .iter()
            .find(|l| l.on == Surface::App(id))
            .copied()
    }
    /// Start on the first postcard. IDs are ordered from the lowest to the highest window.
    pub fn start(a: &mut Alice, w: &World, ids: [Id; 3]) -> Option<Self> {
        let l = Self::ledge(w, ids[0])?;
        a.paused = false;
        a.pinned = false;
        a.next = None;
        a.face = 1.;
        a.fx = 1.;
        a.rest_on(l, 0.12, Gesture::Wave, 1.44);
        Some(Self {
            ids,
            stage: Stage::Transfer(Leg::ToBridge),
            until: a.clock + 1.37,
            expect: a.landed,
        })
    }
    /// Call after ticking Alice. Returns false when the tour ends or loses a window.
    pub fn advance(&mut self, a: &mut Alice, w: &World) -> bool {
        if self.ids.iter().any(|i| Self::ledge(w, *i).is_none()) {
            return false;
        }
        if a.landed != self.expect && self.until + 13. < a.clock {
            return false;
        }
        if a.clock < self.until
            || a.landed != self.expect
            || !a.phase.has_contact()
            || matches!(a.phase, Phase::Impact)
        {
            return true;
        }
        // Wait for the movement itself, including its landing, on any screen size.
        if matches!(a.phase, Phase::Travel { .. } | Phase::Ready(_)) {
            return true;
        }
        self.until = a.clock;
        let Some(next) = self.perform(a, w) else {
            return false;
        };
        self.stage = next;
        true
    }

    fn perform(&mut self, a: &mut Alice, w: &World) -> Option<Stage> {
        match self.stage {
            Stage::Transfer(leg) => self.transfer(a, w, leg),
            Stage::Lower => {
                let (l, _) = w.track(a.home)?;
                let Some(grip) = l.grip().filter(|g| g.length() >= a.h * 0.25) else {
                    return Some(Stage::Peek);
                };
                self.expect = a.landed.wrapping_add(1);
                a.face = 1.;
                a.mantle(grip.anchor(a.pos.x), true);
                Some(Stage::Traverse)
            }
            Stage::Traverse => {
                let (l, _) = w.track(a.home)?;
                if !l.hang {
                    return None;
                }
                a.stride(l.anchor((a.pos.x + a.h * 1.06).min(l.right)), false, None);
                Some(Stage::PullUp)
            }
            Stage::PullUp => {
                let stand = a.step_up(w)?;
                self.expect = a.landed.wrapping_add(1);
                a.scramble_to(w, stand, false);
                Some(Stage::Peek)
            }
            Stage::Peek => {
                a.rest(Gesture::Peek, 2.52);
                self.until = a.clock + 2.48;
                Some(Stage::Transfer(Leg::ToObservatory))
            }
            Stage::Read => {
                a.rest(Gesture::Read, 3.10);
                self.until = a.clock + 3.04;
                Some(Stage::Transfer(Leg::GlideToHarbour))
            }
            Stage::Roam => {
                a.stroll(w, true);
                None
            }
        }
    }

    fn transfer(&mut self, a: &mut Alice, w: &World, leg: Leg) -> Option<Stage> {
        let (index, fraction, next) = match leg {
            Leg::ToBridge => (1, 0., Stage::Lower),
            Leg::ToObservatory => (2, 0.21, Stage::Read),
            Leg::GlideToHarbour => (0, 0.78, Stage::Transfer(Leg::ReturnToBridge)),
            Leg::ReturnToBridge => (1, 0.21, Stage::Roam),
        };
        let l = Self::ledge(w, self.ids[index])?;
        if l.screen != a.screen || l.hang {
            return None;
        }
        self.expect = a.landed.wrapping_add(1);
        let dy = (a.pos.y - l.y) / a.h;
        let x = l.left + l.length() * fraction;
        let way = match leg {
            Leg::ToBridge
                if w.track(a.home)
                    .is_some_and(|(old, _)| l.climbable_from(old)) =>
            {
                Way::Scramble
            }
            Leg::ToObservatory if dy > 0.57 => Way::Rise,
            Leg::GlideToHarbour if dy < -0.24 => Way::Sail,
            _ if dy > 1.34 => Way::Rise,
            _ => Way::Hop,
        };
        a.route(w, l, x, Some(way), matches!(leg, Leg::ToObservatory));
        if let Phase::Travel { fast, .. } = &mut a.phase {
            *fast = matches!(leg, Leg::ToObservatory | Leg::ReturnToBridge);
        }
        Some(next)
    }
}
