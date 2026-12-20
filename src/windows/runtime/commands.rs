//! Snapshot information for the controls and apply their typed commands.
use super::{Runtime, SAVE_FAILED};
use crate::windows::{
    desktop::cursor,
    layer::set_through,
    ui::{Command, menu, panel},
};
use alice_walk::{
    motion::{Gesture, Request, StepAction},
    world::{Ledge, Point, Surface},
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

impl Runtime {
    pub(super) fn context(&mut self) -> menu::Context {
        self.refresh(false);
        let w = &self.snap.world;
        let here = |l: &&Ledge| l.screen == self.actor.screen_id();
        let state = self.panel_state();
        let can_up = w
            .ledges()
            .iter()
            .filter(here)
            .any(|l| l.y <= self.actor.position().y - self.actor.height() * 0.64);
        let can_down = w
            .ledges()
            .iter()
            .filter(here)
            .any(|l| l.y >= self.actor.position().y + self.actor.height() * 0.36);
        let displays = w
            .screens()
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let name = format!(
                    "画面 {}　{} × {}{}",
                    i + 1,
                    m.rect.width() as i32,
                    m.rect.height() as i32,
                    if m.primary { "　メイン" } else { "" }
                );
                (m.id, name, m.id == self.actor.screen_id())
            })
            .collect();
        menu::Context {
            settings: self.opt.clone(),
            pause: state.paused,
            stay: state.pinned,
            garden: state.park,
            count: state.count,
            displays,
            tray: self.tray,
            can_up,
            can_down,
            can_hang: state.can_hang,
            step: state.step,
        }
    }

    pub(super) fn panel_state(&self) -> panel::State {
        panel::State {
            paused: self.actor.is_paused(),
            park: !self.garden.is_empty(),
            count: self
                .snap
                .world
                .ledges()
                .iter()
                .filter(|l| !l.on.floor() && l.screen == self.actor.screen_id())
                .count(),
            through: self.opt.through && self.tray,
            pinned: self.actor.is_pinned(),
            size: self.opt.size,
            can_hang: self.actor.can_hang(&self.snap.world),
            step: StepAction::for_actor(&self.actor, &self.snap.world),
            hanging: self.actor.anchor().is_some_and(|a| a.hang),
        }
    }
    pub(super) fn notebook(&mut self, first: bool) {
        panel::open(
            self.h,
            self.snap.world.monitor(self.actor.screen_id()),
            self.actor.height(),
            self.panel_state(),
            !first,
        );
        self.refresh(true);
        let id = panel::hwnd() as u64;
        if first
            && let Some(l) = self
                .snap
                .world
                .ledges()
                .iter()
                .find(|l| l.on == Surface::App(id))
        {
            self.actor.rest_on(*l, 0.32, Gesture::Wave, 1.8);
        }
    }

    pub(super) fn dispatch(&mut self, command: Command, at: Point) {
        self.tour = None;
        self.call_on_start = false;
        let w = &self.snap.world;
        match command {
            Command::Act(request) => self.actor.command(request, w),
            Command::Pause => self.actor.set_paused(!self.actor.is_paused()),
            Command::Hold => self.actor.set_pinned(!self.actor.is_pinned()),
            Command::Call => self.actor.command(Request::Call(at), w),
            Command::Garden => self.park(),
            Command::Notebook => self.notebook(false),
            Command::Quit => unsafe {
                PostMessageW(self.h, WM_CLOSE, 0, 0);
            },
            Command::Move(index) => {
                if let Some(screen) = w.screens().get(index) {
                    self.actor.choose_new_home(w, screen.id);
                }
            }
            Command::Change(change) => {
                self.opt.apply(change);
                self.actor.set_pace(self.opt.pace);
                set_through(self.h, self.tray && self.opt.through);
                if !self.opt.save() {
                    unsafe {
                        PostMessageW(self.h, SAVE_FAILED, 0, 0);
                    }
                }
                self.refresh(true);
            }
            // The notice was already displayed without borrowing the runtime.
            Command::About => {}
        }
        panel::sync(self.panel_state());
        self.update_clock(20);
    }

    pub(super) fn return_to_mouse(&mut self) {
        self.tour = None;
        self.call_on_start = false;
        self.refresh(true);
        if self.opt.through {
            self.opt.through = false;
            self.opt.save();
            set_through(self.h, false);
        }
        let at = cursor();
        let w = &self.snap.world;
        let m = w.closest(at);
        self.actor.choose_new_home(w, m.id);
        if self.opened {
            unsafe {
                ShowWindow(self.h, SW_HIDE);
            }
            self.opened = false;
        }
        self.notebook(false);
        self.pulse();
    }
}
