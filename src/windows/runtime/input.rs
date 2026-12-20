//! Click versus drag, capture loss and release velocity.
use super::{Hold, Runtime};
use crate::windows::desktop::cursor;
use alice_walk::{motion::Request, world::Point};
use std::time::{Duration, Instant};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};

impl Runtime {
    pub(super) fn begin(&mut self) {
        let at = cursor();
        self.tour = None;
        self.call_on_start = false;
        self.holding = Some(Hold {
            at,
            last: at,
            offset: Point::new(
                self.actor.position().x - at.x,
                self.actor.position().y - at.y,
            ),
            when: Instant::now(),
            dragging: false,
        });
        unsafe {
            SetCapture(self.h);
        }
    }
    pub(super) fn drag_to(&mut self, p: Point) {
        let Some(hold) = &mut self.holding else {
            return;
        };
        if !hold.dragging && hold.at.distance(p) > 5.0 {
            hold.dragging = true;
            self.actor.grab();
        }
        if hold.dragging && p.distance(hold.last) > 0.5 {
            let now = Instant::now();
            let q = Point::new(p.x + hold.offset.x, p.y + hold.offset.y);
            self.actor
                .drag(q, &self.snap.world, (now - hold.when).as_secs_f32());
            hold.when = now;
            hold.last = p;
        }
    }
    pub(super) fn release(&mut self, cancel: bool) {
        let Some(hold) = self.holding.take() else {
            return;
        };
        if unsafe { GetCapture() == self.h } {
            unsafe {
                ReleaseCapture();
            }
        }
        if hold.dragging {
            let flight = !cancel && hold.when.elapsed() < Duration::from_millis(70);
            self.actor.release(&self.snap.world, flight);
        } else if !cancel {
            let action = if self.laps.is_multiple_of(3) {
                Request::Bounce
            } else {
                Request::Wave
            };
            self.actor.command(action, &self.snap.world);
        }
        self.update_clock(20);
    }
}
