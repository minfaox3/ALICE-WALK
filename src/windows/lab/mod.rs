//! Optional live test for a developer build, never compiled into the normal binary.
//! Only report the actor and our own three test windows. No external window data.
mod report;
mod scenario;

use super::desktop::Snapshot;
use alice_walk::motion::{Alice, Gesture};
use std::{cell::RefCell, time::Instant};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE},
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Stage {
    WaitForClimb,
    CoveredTarget,
    ReachedTarget,
    AtCeiling,
    Traversing,
    AdjacentStep,
    ClimbingStep,
    OnHandhold,
    Minimized,
    Falling,
    Done,
    Failed,
}

struct Lab {
    start: Instant,
    frames: u32,
    poses: Vec<Gesture>,
    save: bool,
    seen: u8,
    phase: Stage,
    log: String,
    goal: Option<HWND>,
    last: Option<Gesture>,
    tray: bool,
    maxerr: f32,
    stamp: f32,
    base_x: f32,
    obscured: bool,
    initial: Vec<HWND>,
}

thread_local! {
    static LAB: RefCell<Lab> = RefCell::new(Lab::new());
}

pub fn after(h: HWND, alice: &mut Alice, snap: &Snapshot, garden: &[HWND], tray: bool) {
    LAB.with_borrow_mut(|q| q.sample(h, alice, snap, garden, tray));
}

impl Lab {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            frames: 0,
            poses: Vec::new(),
            save: false,
            seen: 0,
            phase: Stage::WaitForClimb,
            log: String::new(),
            goal: None,
            last: None,
            tray: false,
            maxerr: 0.,
            stamp: 0.,
            base_x: 0.,
            obscured: false,
            initial: Vec::new(),
        }
    }

    fn sample(&mut self, h: HWND, alice: &mut Alice, snap: &Snapshot, garden: &[HWND], tray: bool) {
        let sec = self.start.elapsed().as_secs_f32();
        self.frames += 1;
        self.tray |= tray;
        let p = alice.pose(&snap.world);
        self.save = self.frames == 1 || self.frames.is_multiple_of(30);
        self.prepare(h, garden);
        self.record_contact(alice, snap, p.act, sec);
        self.inspect_window(h, alice, sec);
        self.check_climb(alice, snap, garden, p, sec);
        self.set_up_step(alice, snap, p, sec);
        self.check_transfer(alice, snap, p, sec);
        self.check_release(alice, p, sec);
        if sec > 53.
            || self.phase == Stage::Failed
            || (self.phase == Stage::Done && sec > self.stamp + 0.39)
        {
            if self.phase != Stage::Done {
                self.log.push_str("FAIL test incomplete\n");
            }
            self.log.push_str("end of run\n");
            self.save = true;
            unsafe {
                PostMessageW(h, WM_CLOSE, 0, 0);
            }
        }
        if self.save {
            self.write_report(garden.len(), alice.landings());
        }
    }
}
