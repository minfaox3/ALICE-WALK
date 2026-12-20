//! Optional, non-modal control panel. Its top edge doubles as a normal ledge.
mod controls;
mod paint;
use crate::windows::wide;
use alice_walk::{motion::StepAction, world::Screen};
use controls::{button, controls};
use paint::{paint, rgb, scaled};
use std::{
    cell::RefCell,
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{Controls::DRAWITEMSTRUCT, HiDpi::*, WindowsAndMessaging::*},
};
const CLASS: &str = "AliceWalk.Logbook.v1";
pub const TITLE: &str = "ALICE　おさんぽ手帳";
pub const COMMAND: u32 = WM_APP + 74;
pub use super::id::MORE;
const STYLE: u32 = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
const W: i32 = 460;
const H: i32 = 480;
const WHITE: u32 = 0xffffff;
const PAPER: u32 = 0xfaf9f4;
const INK: u32 = 0x172d47;
const TEAL: u32 = 0x106e6c;
const SOFT: u32 = 0x486376;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct State {
    pub paused: bool,
    pub park: bool,
    pub count: usize,
    pub through: bool,
    pub pinned: bool,
    pub size: u16,
    pub can_hang: bool,
    pub step: StepAction,
    pub hanging: bool,
}
struct Panel {
    window: HWND,
    owner: HWND,
    state: State,
    header: tiny_skia::Pixmap,
}
thread_local! {static PANEL:RefCell<Option<Panel>>=const{RefCell::new(None)};}
pub fn hwnd() -> HWND {
    PANEL.with_borrow(|p| p.as_ref().map_or(null_mut(), |p| p.window))
}
fn state() -> State {
    PANEL.with_borrow(|p| p.as_ref().map_or(State::default(), |p| p.state))
}
pub fn close() {
    let h = hwnd();
    if !h.is_null() {
        unsafe {
            DestroyWindow(h);
        }
    }
}
unsafe extern "system" fn panel_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                paint(h);
                0
            }
            WM_DRAWITEM => {
                if lp != 0 {
                    button(h, &*(lp as *const DRAWITEMSTRUCT));
                }
                1
            }
            WM_COMMAND => {
                let id = (wp & 0xffff) as u32;
                if id == IDCANCEL as u32 && lp == 0 {
                    DestroyWindow(h);
                    return 0;
                }
                if lp != 0 && (wp >> 16) as u32 == BN_CLICKED {
                    let a = PANEL.with_borrow(|s| s.as_ref().map(|p| p.owner));
                    if let Some(owner) = a {
                        PostMessageW(owner, COMMAND, id as _, 0);
                    }
                }
                0
            }
            WM_DPICHANGED => {
                let r = *(lp as *const RECT);
                SetWindowPos(
                    h,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                controls(h, false);
                InvalidateRect(h, null(), 0);
                0
            }
            WM_CLOSE => {
                DestroyWindow(h);
                0
            }
            WM_DESTROY => {
                PANEL.with_borrow_mut(|c| *c = None);
                0
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}
pub fn register(hi: HINSTANCE, ico: HICON) {
    let name = wide(CLASS);
    unsafe {
        let cls = WNDCLASSW {
            lpfnWndProc: Some(panel_proc),
            hInstance: hi,
            hIcon: ico,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: name.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&cls);
    }
}
pub fn sync(s: State) {
    let h = PANEL.with_borrow_mut(|p| {
        if let Some(p) = p
            && p.state != s
        {
            p.state = s;
            return Some(p.window);
        }
        None
    });
    if let Some(h) = h {
        controls(h, false);
        unsafe {
            InvalidateRect(h, null(), 0);
        }
    }
}
pub fn open(owner: HWND, m: Screen, ah: f32, s: State, focus: bool) {
    let h = hwnd();
    if !h.is_null() {
        sync(s);
        unsafe {
            ShowWindow(h, SW_RESTORE);
            SetForegroundWindow(h);
        }
        return;
    }
    let desk = m.work;
    let k = m
        .dpi
        .min((desk.width() - 18.) / W as f32)
        .min((desk.height() - 64.) / H as f32)
        .max(0.5);
    let mut r = RECT {
        left: 0,
        top: 0,
        right: scaled(W, k),
        bottom: scaled(H, k),
    };
    unsafe {
        AdjustWindowRectExForDpi(
            &mut r,
            STYLE,
            0,
            WS_EX_APPWINDOW,
            (m.dpi * 96.).round() as u32,
        );
        let width = r.right - r.left;
        let ht = r.bottom - r.top;
        let left = desk.midpoint().x - width as f32 * 0.5;
        let top = (desk.t + (desk.height() - ht as f32) * 0.49)
            .max(desk.t + ah + 22.)
            .min(desk.b - ht as f32 - 8.);
        let h = CreateWindowExW(
            WS_EX_APPWINDOW,
            wide(CLASS).as_ptr(),
            wide(TITLE).as_ptr(),
            STYLE,
            left as i32,
            top as i32,
            width,
            ht,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if h.is_null() {
            return;
        }
        let pic = paint::header();
        PANEL.with_borrow_mut(|p| {
            *p = Some(Panel {
                owner,
                window: h,
                state: s,
                header: pic,
            })
        });
        for (key, col) in [
            (DWMWA_CAPTION_COLOR, 0x0b1d34),
            (DWMWA_TEXT_COLOR, 0xffe9be),
        ] {
            let c = rgb(col);
            DwmSetWindowAttribute(h, key as _, (&c as *const u32).cast(), 4);
        }
        controls(h, true);
        ShowWindow(h, if focus { SW_SHOW } else { SW_SHOWNOACTIVATE });
        if focus {
            SetForegroundWindow(h);
        }
    }
}
