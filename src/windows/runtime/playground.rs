//! Lifecycle of the optional three-window playground and the guided walk.
use super::Runtime;
use crate::windows::ui::{garden, panel};
use alice_walk::{motion::Tour, world::Surface};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::HWND;

impl Runtime {
    pub(super) fn park(&mut self) {
        if self.garden.is_empty() {
            panel::close();
            self.garden = garden::open(
                self.h,
                self.snap.world.monitor(self.actor.screen_id()),
                self.actor.height(),
            );
            self.call_on_start = true;
            self.first_lap_deadline = Instant::now() + Duration::from_secs(3);
        } else {
            garden::close(&mut self.garden);
            self.tour = None;
        }
        self.refresh(true);
    }

    pub(super) fn first_lap(&mut self) {
        if self.garden.len() != 3 || Instant::now() >= self.first_lap_deadline {
            self.call_on_start = false;
            return;
        }
        if self.call_on_start {
            let ids = [
                self.garden[0] as u64,
                self.garden[1] as u64,
                self.garden[2] as u64,
            ];
            self.refresh(true);
            self.tour = Tour::start(&mut self.actor, &self.snap.world, ids);
            if self.tour.is_some() {
                self.call_on_start = false;
            }
        }
    }

    pub(super) fn summon(&mut self, window: HWND) {
        if !self.garden.contains(&window) || !garden::belongs(window) {
            return;
        }
        self.tour = None;
        self.call_on_start = false;
        self.refresh(false);
        let world = &self.snap.world;
        if let Some(&ledge) = world
            .ledges()
            .iter()
            .find(|l| l.on == Surface::App(window as u64))
        {
            self.actor.go_to(world, ledge);
        }
    }
}
