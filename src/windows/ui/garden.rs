//! Optional, ordinary resizable top-level windows. They go through the normal geometry scanner.
use crate::windows::{GARDEN_CLASS as CLASS, wide};
use alice_walk::{render::harbour, world::Screen};
use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use tiny_skia::Pixmap;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::*,
};

pub const TITLES: [&str; 3] = [
    "ALICE　01　港の時計塔",
    "ALICE　02　星渡りの鉄道橋",
    "ALICE　03　月見の天文台",
];
pub const SUMMON: u32 = WM_APP + 67;
thread_local! {
    static HARBOUR:RefCell<Option<Pixmap>>=const{RefCell::new(None)};
    static ACTOR:RefCell<HWND>=const{RefCell::new(null_mut())};
}
pub fn register(hi: HINSTANCE, icon: HICON) {
    let name = wide(CLASS);
    unsafe {
        let cls = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(garden_proc),
            hInstance: hi,
            hIcon: icon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: name.as_ptr(),
            ..zeroed()
        };
        RegisterClassW(&cls);
    }
}
fn paint(h: HWND) {
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(h, &mut ps);
        let mut r = RECT::default();
        GetClientRect(h, &mut r);
        let k = GetWindowLongPtrW(h, GWLP_USERDATA).clamp(0, 2) as i32;
        if r.bottom > 0 && r.right > 0 && !dc.is_null() {
            HARBOUR.with_borrow(|pic| {
                if let Some(p) = pic {
                    let mut info: BITMAPINFO = zeroed();
                    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                    info.bmiHeader.biWidth = p.width() as i32;
                    info.bmiHeader.biHeight = -(p.height() as i32);
                    info.bmiHeader.biPlanes = 1;
                    info.bmiHeader.biBitCount = 32;
                    info.bmiHeader.biCompression = BI_RGB;
                    let nw = p.width() as i32 / 3;
                    let nh = p.height() as i32;
                    let scale = (r.right as f32 / nw as f32).max(r.bottom as f32 / nh as f32);
                    let sw = (r.right as f32 / scale).round() as i32;
                    let sh = (r.bottom as f32 / scale).round() as i32;
                    let sx = k * nw + (nw - sw) / 2;
                    let sy = ((nh - sh) as f32 * if k == 2 { 0.32 } else { 0.56 }) as i32;
                    SetStretchBltMode(dc, HALFTONE);
                    SetBrushOrgEx(dc, 0, 0, null_mut());
                    StretchDIBits(
                        dc,
                        0,
                        0,
                        r.right,
                        r.bottom,
                        sx,
                        sy,
                        sw,
                        sh,
                        p.data().as_ptr().cast(),
                        &info,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
                }
            });
        }
        EndPaint(h, &ps);
    }
}
unsafe extern "system" fn garden_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                paint(h);
                0
            }
            WM_ERASEBKGND => 1,
            WM_LBUTTONDBLCLK => {
                ACTOR.with_borrow(|app| {
                    if !app.is_null() {
                        PostMessageW(*app, SUMMON, 0, h as LPARAM);
                    }
                });
                0
            }
            WM_DPICHANGED => {
                let b = *(lp as *const RECT);
                SetWindowPos(
                    h,
                    null_mut(),
                    b.left,
                    b.top,
                    b.right - b.left,
                    b.bottom - b.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                0
            }
            WM_GETMINMAXINFO => {
                let info = &mut *(lp as *mut MINMAXINFO);
                info.ptMinTrackSize = POINT { x: 165, y: 132 };
                0
            }
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}
pub fn open(actor: HWND, m: Screen, height: f32) -> Vec<HWND> {
    let area = m.work;
    let w = area.width();
    let h = area.height();
    let name = wide(CLASS);
    ACTOR.with_borrow_mut(|h| *h = actor);
    HARBOUR.with_borrow_mut(|source| {
        if source.is_none() {
            let mut pic = harbour();
            for px in pic.data_mut().as_chunks_mut::<4>().0 {
                px.swap(0, 2);
            }
            *source = Some(pic);
        }
    });
    let mut result = vec![];
    let hi = unsafe { GetModuleHandleW(null()) };
    let width = (w * 0.276).min(h * 0.394).min(426. * m.dpi);
    let highest = (h * 0.232).max(height * 1.09 + 9.);
    let lowest = (h * 0.619).max(highest + height * 2.09).min(h * 0.8);
    let mid = lowest - (0.91 * height).min((lowest - highest) * 0.46);
    let spacing = (width + (h * 0.052).min(height * 0.23)).min((w - width) * 0.45);
    for i in 0..3 {
        let at = area.midpoint().x + (i as f32 - 1.) * spacing - width / 2.;
        let y = [lowest, mid, highest][i];
        let tall = (width + 14. * m.dpi).min(h - y - 0.024 * h);
        let title = wide(TITLES[i]);
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW,
                name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                at as i32,
                (area.t + y) as i32,
                width as i32,
                tall as i32,
                null_mut(),
                null_mut(),
                hi,
                null(),
            );
            if !hwnd.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, i as isize);
                for (k, c) in [
                    (DWMWA_CAPTION_COLOR, 0x00372214u32),
                    (DWMWA_TEXT_COLOR, 0x00cfebffu32),
                    (DWMWA_BORDER_COLOR, 0x008a995fu32),
                ] {
                    DwmSetWindowAttribute(hwnd, k as u32, (&c as *const u32).cast(), 4);
                }
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                result.push(hwnd)
            }
        }
    }
    result
}
pub fn belongs(h: HWND) -> bool {
    let mut name = [0u16; 80];
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(h, &mut pid);
        let n = GetClassNameW(h, name.as_mut_ptr(), name.len() as i32).max(0) as usize;
        pid == std::process::id() && String::from_utf16_lossy(&name[..n]) == CLASS
    }
}
pub fn close(list: &mut Vec<HWND>) {
    for h in list.drain(..) {
        if belongs(h) {
            unsafe {
                DestroyWindow(h);
            }
        }
    }
    HARBOUR.with_borrow_mut(|pic| *pic = None);
}
