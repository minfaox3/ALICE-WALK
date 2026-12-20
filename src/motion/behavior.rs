//! Decisions made when no explicit request is pending.
use super::{Alice, Direction, Gesture};
use crate::world::World;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    Quiet,
    Normal,
    Busy,
}
impl Pace {
    pub(super) fn multiplier(self) -> f32 {
        match self {
            Self::Quiet => 0.78,
            Self::Normal => 1.,
            Self::Busy => 1.21,
        }
    }
}

impl Alice {
    pub(super) fn choose_action(&mut self, w: &World) {
        self.visits = self.visits.saturating_add(1);
        if self.home.hang {
            self.while_hanging(w);
            return;
        }
        if !self.pinned && w.resolve(self.home).is_none() && self.visit(w, Direction::Any, false) {
            return;
        }
        let talk = self.pace == Pace::Busy;
        let quiet = self.pace == Pace::Quiet;
        let choice = self.rng.one();
        // Short neighbouring steps can be climbed by hand as well as jumped.
        if !self.pinned
            && choice < 0.31
            && let Some(l) = self.step_up(w)
        {
            self.scramble_to(w, l, false);
            return;
        }
        if choice > 0.91
            && let Some((l, _)) = w.resolve(self.home)
            && l.grip().is_some_and(|g| g.length() > 0.29 * self.h)
        {
            self.go_hang(w);
            return;
        }
        // Start with a few steps, then favour travelling between different windows.
        if self.clock < 3. && self.visits == 1 {
            if !self.pinned && self.visit(w, Direction::Any, false) {
                return;
            }
            self.stroll(w, false);
            return;
        }
        let eager = if quiet {
            0.14
        } else if talk {
            0.62
        } else {
            0.42
        };
        if !self.pinned
            && (choice < eager || self.visits > 3)
            && self.visit(w, Direction::Any, false)
        {
            return;
        }
        if choice < (if quiet { 0.49 } else { 0.80 }) || self.visits > 4 {
            let fast = talk || !quiet && self.rng.one() < 0.39;
            self.stroll(w, fast);
            if self.visits > 4 {
                self.visits = 1
            }
            return;
        }
        let allow_sit = self.pos.y + self.h * 0.23 < w.monitor(self.screen).rect.b;
        let list = [
            Gesture::Look,
            Gesture::Peek,
            Gesture::Read,
            Gesture::Wave,
            Gesture::Sit,
            Gesture::Idle,
            Gesture::Sleep,
            Gesture::Watch,
            Gesture::Stretch,
        ];
        let mut g = list[(self.rng.one() * list.len() as f32) as usize];
        if !allow_sit
            && matches!(
                g,
                Gesture::Read | Gesture::Sit | Gesture::Sleep | Gesture::Peek
            )
        {
            g = if quiet {
                Gesture::Sleep
            } else if talk {
                Gesture::Stretch
            } else {
                Gesture::Watch
            };
        }
        if self.last_rest == g {
            g = Gesture::Idle;
        }
        let sec = match g {
            Gesture::Sleep => self.rng.between(8., 15.),
            Gesture::Sit | Gesture::Read => self.rng.between(5., 11.),
            Gesture::Peek => self.rng.between(2.4, 4.8),
            Gesture::Wave | Gesture::Stretch => self.rng.between(1.5, 2.1),
            _ => self.rng.between(1.5, 4.),
        };
        self.rest(g, sec / (self.pace.multiplier().powi(2)));
    }
}
