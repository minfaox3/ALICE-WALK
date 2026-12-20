//! Translate Win32 menu and button IDs at the edge of the application.
use crate::windows::settings::Preference;
use alice_walk::motion::{Pace, Request};

pub(super) mod id {
    pub const NEXT: u32 = 1;
    pub const WALK: u32 = 2;
    pub const SPRINT: u32 = 3;
    pub const BOUNCE: u32 = 4;
    pub const CLIMB: u32 = 5;
    pub const GLIDE: u32 = 6;
    pub const PEEK: u32 = 7;
    pub const SIT: u32 = 8;
    pub const READ: u32 = 9;
    pub const NAP: u32 = 10;
    pub const WAVE: u32 = 11;
    pub const HANG: u32 = 12;
    pub const SCRAMBLE: u32 = 13;
    pub const PAUSE: u32 = 20;
    pub const HOLD: u32 = 21;
    pub const CALL: u32 = 22;
    pub const GARDEN: u32 = 23;
    pub const ABOUT: u32 = 24;
    pub const QUIT: u32 = 25;
    pub const NOTEBOOK: u32 = 26;
    pub const MORE: u32 = 39;
    pub const STARS: u32 = 110;
    pub const THROUGH: u32 = 111;
    pub const HIDE_FULL: u32 = 112;
    pub const LOW_POWER: u32 = 113;
    pub const QUIET: u32 = 120;
    pub const NORMAL: u32 = 121;
    pub const BUSY: u32 = 122;
    pub const OPAQUE: u32 = 130;
    pub const SOFT: u32 = 131;
    pub const HALF: u32 = 132;
    pub const SIZE_BASE: u32 = 200;
    pub const MOVE: u32 = 700;
    pub const SIZE_FIRST: u32 = SIZE_BASE + 1;
    pub const SIZE_LAST: u32 = SIZE_BASE + 240;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Act(Request),
    Pause,
    Hold,
    Call,
    Garden,
    Notebook,
    About,
    Quit,
    Move(usize),
    Change(Preference),
}

impl Command {
    pub fn from_id(id: u32) -> Option<Self> {
        use id::*;
        Some(match id {
            NEXT => Self::Act(Request::Next),
            WALK => Self::Act(Request::TakeWalk),
            SPRINT => Self::Act(Request::Sprint),
            BOUNCE => Self::Act(Request::Bounce),
            CLIMB => Self::Act(Request::Climb),
            GLIDE => Self::Act(Request::Glide),
            PEEK => Self::Act(Request::Peek),
            SIT => Self::Act(Request::Sit),
            READ => Self::Act(Request::Read),
            NAP => Self::Act(Request::Nap),
            WAVE => Self::Act(Request::Wave),
            HANG => Self::Act(Request::Hang),
            SCRAMBLE => Self::Act(Request::Scramble),
            PAUSE => Self::Pause,
            HOLD => Self::Hold,
            CALL => Self::Call,
            GARDEN => Self::Garden,
            NOTEBOOK => Self::Notebook,
            ABOUT => Self::About,
            QUIT => Self::Quit,
            STARS => Self::Change(Preference::Stars),
            THROUGH => Self::Change(Preference::Through),
            HIDE_FULL => Self::Change(Preference::HideFull),
            LOW_POWER => Self::Change(Preference::LowPower),
            QUIET => Self::Change(Preference::Pace(Pace::Quiet)),
            NORMAL => Self::Change(Preference::Pace(Pace::Normal)),
            BUSY => Self::Change(Preference::Pace(Pace::Busy)),
            OPAQUE => Self::Change(Preference::Opacity(255)),
            SOFT => Self::Change(Preference::Opacity(206)),
            HALF => Self::Change(Preference::Opacity(147)),
            SIZE_FIRST..=SIZE_LAST => Self::Change(Preference::Size((id - SIZE_BASE) as u16)),
            MOVE.. => Self::Move((id - MOVE) as usize),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands_preserve_existing_menu_ids() {
        for (i, expected) in [
            Request::Next,
            Request::TakeWalk,
            Request::Sprint,
            Request::Bounce,
            Request::Climb,
            Request::Glide,
            Request::Peek,
            Request::Sit,
            Request::Read,
            Request::Nap,
            Request::Wave,
            Request::Hang,
            Request::Scramble,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(Command::from_id(i as u32 + 1), Some(Command::Act(expected)));
        }
        assert_eq!(
            Command::from_id(111),
            Some(Command::Change(Preference::Through))
        );
        assert_eq!(
            Command::from_id(328),
            Some(Command::Change(Preference::Size(128)))
        );
        assert_eq!(Command::from_id(702), Some(Command::Move(2)));
        for id in [0, 14, 200, 441, 699] {
            assert_eq!(Command::from_id(id), None);
        }
    }
}
