//! One runtime per UI thread. Native callbacks may re-enter the message loop,
//! so release the runtime borrow before opening a tray menu or message box.
mod commands;
mod events;
mod frame;
mod host;
mod input;
mod playground;

use super::{
    desktop::{self, Snapshot},
    layer::{Layer, set_through},
    settings::Settings,
    tray, wide,
};
use alice_walk::{
    motion::{Alice, Pose, Tour},
    render::Art,
    world::Point,
};
pub(crate) use host::run;
use std::{
    cell::RefCell,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

const TITLE: &str = "ALICE 星時計のおさんぽ";
const OPEN_MENU: u32 = WM_APP + 42;
const COME_BACK: u32 = WM_APP + 43;
const TOGGLE_PARK: u32 = WM_APP + 44;
const FRAME: usize = 20;
const SAVE_FAILED: u32 = WM_APP + 55;

thread_local! {
    static APP:RefCell<Option<Runtime>>=const{RefCell::new(None)};
}
fn edit(f: impl FnOnce(&mut Runtime)) {
    APP.with(|a| {
        if let Ok(mut state) = a.try_borrow_mut()
            && let Some(v) = state.as_mut()
        {
            f(v)
        }
    });
}
fn notice(h: HWND, text: &str) {
    unsafe {
        MessageBoxW(
            h,
            wide(text).as_ptr(),
            wide(TITLE).as_ptr(),
            MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND,
        );
    }
}
struct Hold {
    at: Point,
    offset: Point,
    last: Point,
    when: Instant,
    dragging: bool,
}
struct Runtime {
    h: HWND,
    art: Art,
    actor: Alice,
    snap: Snapshot,
    layer: Option<Layer>,
    opt: Settings,
    tray: bool,
    taskbar_msg: u32,
    opened: bool,
    last_menu: Instant,
    last: Instant,
    scan_deadline: Instant,
    monitor_deadline: Instant,
    timer: u32,
    holding: Option<Hold>,
    garden: Vec<HWND>,
    tour: Option<Tour>,
    error: bool,
    laps: usize,
    call_on_start: bool,
    menu: bool,
    first_lap_deadline: Instant,
    still_frame: Option<(Point, Pose, bool, u8)>,
}
impl Runtime {
    fn new(h: HWND) -> Self {
        let opt = Settings::load();
        let snap = desktop::scan(h, desktop::monitors(), opt.size as f32, None);
        let mut actor = Alice::new(
            &snap.world,
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64,
        );
        actor.set_pace(opt.pace);
        let art = Art::new(actor.height());
        let now = Instant::now();
        let taskbar_msg = unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) };
        Self {
            h,
            art,
            actor,
            snap,
            layer: None,
            opt,
            tray: false,
            taskbar_msg,
            opened: false,
            last_menu: now - Duration::from_secs(1),
            last: now,
            scan_deadline: now + Duration::from_millis(70),
            monitor_deadline: now + Duration::from_secs(3),
            timer: 0,
            holding: None,
            garden: vec![],
            tour: None,
            error: false,
            laps: 0,
            call_on_start: false,
            menu: false,
            first_lap_deadline: now,
            still_frame: None,
        }
    }
    fn register_tray(&mut self) {
        self.tray = tray::create(self.h);
        set_through(self.h, self.tray && self.opt.through);
    }
    fn update_clock(&mut self, ms: u32) {
        if self.timer != ms {
            self.timer = ms;
            unsafe {
                SetTimer(self.h, FRAME, ms, None);
            }
        }
    }
}
