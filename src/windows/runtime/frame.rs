//! Scan on a slower timer, validate the current contact each frame,
//! then advance the simulation and present the frame when it changes.
use super::Runtime;
use crate::windows::{
    desktop::{self, cursor},
    layer::Layer,
    ui::{garden, panel},
};
use alice_walk::{
    motion::{Gesture, Pose},
    render::Art,
    world::Surface,
};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

impl Runtime {
    pub(super) fn refresh(&mut self, all: bool) {
        let now = Instant::now();
        let screens = if all || now >= self.monitor_deadline {
            self.monitor_deadline = now + Duration::from_secs(4);
            if !self.tray {
                self.register_tray();
            }
            desktop::monitors()
        } else {
            self.snap.world.screens().to_vec()
        };
        self.snap = desktop::scan(self.h, screens, self.opt.size as f32, self.actor.contact());
        if !self.garden.is_empty() {
            self.garden.retain(|h| garden::belongs(*h));
            if self.garden.is_empty() || self.snap.garden.is_empty() {
                self.tour = None;
            }
        }
        self.actor.adapt(&self.snap.world);
        panel::sync(self.panel_state());
        let delay = if self.actor.is_paused() {
            170
        } else if self.opened {
            116
        } else {
            350
        };
        self.scan_deadline = now + Duration::from_millis(delay);
    }

    fn check_contact(&mut self, now: Instant) {
        if now >= self.scan_deadline {
            self.refresh(false)
        } else if let Some(q) = self.actor.contact()
            && let Surface::App(id) = q.on
        {
            let h = id as usize as HWND;
            if unsafe { IsIconic(h) != 0 || IsWindowVisible(h) == 0 }
                || desktop::visible_rect(h) != self.snap.world.track(q).map(|(l, _)| l.full)
            {
                self.refresh(false);
            }
        }
    }

    pub(super) fn pulse(&mut self) {
        if self.menu {
            return;
        }
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.12);
        self.last = now;
        self.check_contact(now);
        if self.opt.hide_full
            && self.snap.cover == Some(self.actor.screen_id())
            && self.holding.is_none()
        {
            if self.opened {
                unsafe {
                    ShowWindow(self.h, SW_HIDE);
                }
                self.opened = false;
            }
            self.update_clock(360);
            return;
        }
        if self.holding.is_some() {
            self.drag_to(cursor());
            if unsafe { GetCapture() != self.h || GetAsyncKeyState(VK_LBUTTON as i32) >= 0 } {
                self.release(false);
            }
        }
        let pose = self.advance(dt);
        self.schedule(pose.act);
        self.draw(pose);
    }

    fn advance(&mut self, dt: f32) -> Pose {
        let w = &self.snap.world;
        if self.holding.as_ref().is_none_or(|h| h.dragging) {
            self.actor.tick(dt, w);
        }
        if !self.actor.frozen()
            && let Some(t) = &mut self.tour
            && !t.advance(&mut self.actor, w)
        {
            self.tour = None;
        }
        self.actor.pose(w)
    }

    fn schedule(&mut self, action: Gesture) {
        use Gesture::*;
        let idle = matches!(
            action,
            Idle | Read | Sleep | Sit | Watch | Peek | Look | Hang
        );
        let delay = if self.holding.is_some() {
            15
        } else if self.actor.frozen() {
            110
        } else if self.opt.low {
            if idle { 108 } else { 55 }
        } else if idle {
            51
        } else {
            24
        };
        self.update_clock(delay);
    }

    fn draw(&mut self, pose: Pose) {
        // A paused companion only needs a redraw when the ledge or appearance changes.
        let image = self.actor.frozen().then_some((
            self.actor.position(),
            pose,
            self.opt.stars,
            self.opt.opacity,
        ));
        if image.is_some() && self.opened && image == self.still_frame {
            return;
        }
        self.still_frame = image;
        if !self.art.matches(pose.height) {
            self.art = Art::new(pose.height);
        }
        let rope = pose
            .ladder
            .map_or(0., |p| (-p.y * pose.height / 500. / 96.).ceil() * 96.);
        let dims = Layer::dims(pose.height, rope);
        if self.layer.as_ref().is_none_or(|b| !b.fits(dims)) {
            self.layer = Layer::new(dims)
        }
        let ok = self.layer.as_mut().is_some_and(|b| {
            b.draw(
                self.h,
                &self.art,
                self.actor.position(),
                pose,
                self.opt.stars,
                self.opt.opacity,
            )
        });
        if !ok {
            if !self.error {
                self.error = true;
                unsafe {
                    PostMessageW(self.h, WM_CLOSE, 0, 0);
                }
            }
            return;
        }
        if !self.opened {
            unsafe {
                SetWindowPos(
                    self.h,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                );
            }
            self.opened = true;
        }
        self.laps = self.laps.wrapping_add(1);
        #[cfg(feature = "lab")]
        crate::windows::lab::after(self.h, &mut self.actor, &self.snap, &self.garden, self.tray);
    }
}
