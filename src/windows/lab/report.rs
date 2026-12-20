//! Observe the test actor and the application's own postcard windows.
use super::Lab;
use crate::windows::{
    desktop::{self, Snapshot},
    layer::set_through,
};
use alice_walk::{
    motion::{Alice, Gesture},
    world::Surface,
};
use std::fmt::Write;
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::WindowFromPoint};

impl Lab {
    pub(super) fn record_contact(
        &mut self,
        alice: &Alice,
        snap: &Snapshot,
        action: Gesture,
        sec: f32,
    ) {
        if !self.poses.contains(&action) {
            self.poses.push(action);
        }
        if self.frames == 15 || self.frames == 45 {
            let visible = self
                .initial
                .iter()
                .filter(|&&card| {
                    snap.world
                        .ledges()
                        .iter()
                        .any(|l| l.on == Surface::App(card as u64))
                })
                .count();
            let _ = writeln!(
                &mut self.log,
                "test cards in snapshot={} reachable={visible}",
                snap.garden.len()
            );
        }
        let current = alice.anchor().and_then(|pin| {
            self.initial
                .iter()
                .position(|a| pin.on == Surface::App(*a as u64))
        });

        if let Some(i) = current {
            self.seen |= 1 << i;
            let hwnd = self.initial[i];
            if let Some(b) = desktop::visible_rect(hwnd) {
                let offset = if alice.anchor().is_some_and(|pin| pin.hang) {
                    alice.height()
                } else {
                    0.
                };
                let reference = b.t.max(snap.world.monitor(alice.screen_id()).work.t);
                self.maxerr = self
                    .maxerr
                    .max((reference + offset - alice.position().y).abs());
            }
        }
        if self.last != Some(action) {
            self.last = Some(action);
            self.save = true;
            let _ = writeln!(
                &mut self.log,
                "{sec:6.2}  {:?}  postcard={current:?}",
                action
            );
        }
    }

    pub(super) fn inspect_window(&mut self, h: HWND, alice: &Alice, sec: f32) {
        // Only check the test actor's own non-rectangular hit region. No clicks.
        if self.frames == 28 {
            use windows_sys::Win32::Foundation::POINT;
            let pt = POINT {
                x: alice.position().x.round() as i32,
                y: (alice.position().y - 0.63 * alice.height()).round() as i32,
            };
            let blank = POINT {
                x: pt.x + (0.61 * alice.height()) as i32,
                y: pt.y,
            };
            let hits = |p| unsafe { WindowFromPoint(p) == h };
            let body = hits(pt);
            let clear = !hits(blank);
            set_through(h, true);
            let pass = !hits(pt);
            set_through(h, false);
            let restored = hits(pt);
            let _ = writeln!(
                &mut self.log,
                "mask body={body} blank={clear} through={pass} restored={restored}"
            );
            self.save = true;
        }
        if self.frames == 30 || self.frames.is_multiple_of(150) {
            use windows_sys::Win32::System::Threading::{
                GR_GDIOBJECTS, GR_USEROBJECTS, GetCurrentProcess, GetGuiResources,
            };
            let gdi = unsafe { GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS) };
            let user = unsafe { GetGuiResources(GetCurrentProcess(), GR_USEROBJECTS) };
            let _ = writeln!(&mut self.log, "  resources {sec:.1}s GDI={gdi} USER={user}");
        }
    }

    pub(super) fn write_report(&self, windows: usize, landings: u32) {
        let dest = std::env::current_exe().unwrap().with_file_name("lab.txt");
        let state = format!(
            "frames={} tray={} garden={} visited={:03b} poses={:?} landings={} edge_error={:.2}px\n{}",
            self.frames, self.tray, windows, self.seen, self.poses, landings, self.maxerr, self.log
        );
        let _ = std::fs::write(dest, state);
    }
}
