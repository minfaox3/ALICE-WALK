//! Win32 boundary. EnumWindows supplies rectangles in foreground order.
//! Never paints onto a window owned by another process.
use super::{GARDEN_CLASS, MASCOT_CLASS};
use alice_walk::world::*;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, POINT, RECT},
    Graphics::{Dwm::*, Gdi::*},
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

pub fn cursor() -> Point {
    let mut at = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut at);
    }
    Point::new(at.x as f32, at.y as f32)
}
fn box2(b: RECT) -> Box2 {
    Box2::new(b.left, b.top, b.right, b.bottom)
}
fn attr<T: Default>(h: HWND, key: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut out = T::default();
    // SAFETY: only RECT and DWORD from the two matching definitions below.
    let result = unsafe {
        DwmGetWindowAttribute(
            h,
            key as u32,
            (&mut out as *mut T).cast(),
            size_of::<T>() as u32,
        )
    };
    (result >= 0).then_some(out)
}
pub fn visible_rect(h: HWND) -> Option<Box2> {
    if let Some(b) = attr::<RECT>(h, DWMWA_EXTENDED_FRAME_BOUNDS)
        && b.left < b.right
        && b.top < b.bottom
    {
        return Some(box2(b));
    }
    let mut b = RECT::default();
    (unsafe { GetWindowRect(h, &mut b) } != 0).then(|| box2(b))
}
unsafe extern "system" fn monitor_cb(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> i32 {
    // SAFETY: 'data' is the stack vector in monitors(), used only during the synchronous callback.
    unsafe {
        let list = &mut *(data as *mut Vec<Screen>);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(h, &mut mi) != 0 {
            let mut x = 96;
            let mut y = 96;
            GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            list.push(Screen {
                id: h as u64,
                rect: box2(mi.rcMonitor),
                work: box2(mi.rcWork),
                dpi: (x as f32 / 96.).clamp(0.66, 4.),
                primary: mi.dwFlags & MONITORINFOF_PRIMARY != 0,
            });
        }
    }
    1
}
pub fn monitors() -> Vec<Screen> {
    let mut result = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(monitor_cb),
            (&mut result as *mut Vec<Screen>) as LPARAM,
        );
    }
    result
}
struct Query {
    actor: HWND,
    fg: HWND,
    fg_bounds: Option<Box2>,
    list: Vec<Window>,
    stages: Vec<Id>,
}
unsafe extern "system" fn window_cb(h: HWND, data: LPARAM) -> i32 {
    // SAFETY: all queries tolerate a window closing. No WM_GETTEXT, screen copy or message hook.
    unsafe {
        let q = &mut *(data as *mut Query);
        if h == q.actor || IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return 1;
        }
        let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        if style & WS_CHILD != 0 || ex & WS_EX_TRANSPARENT != 0 {
            return 1;
        }
        let mut class = [0u16; 160];
        let n =
            GetClassNameW(h, class.as_mut_ptr(), class.len() as i32).clamp(0, class.len() as i32);
        let name = String::from_utf16_lossy(&class[..n as usize]);
        if matches!(
            name.as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "tooltips_class32"
                | "#32768"
                | "SysShadow"
                | "IME"
                | "MSCTFIME UI"
                | "Windows.UI.Composition.DesktopWindowContentBridge"
                | "TaskListThumbnailWnd"
                | "MultitaskingViewFrame"
                | "ApplicationManager_DesktopShellWindow"
                | "XamlExplorerHostIslandWindow"
                | MASCOT_CLASS
        ) {
            return 1;
        }
        if attr::<u32>(h, DWMWA_CLOAKED).unwrap_or(0) != 0 {
            return 1;
        }
        let Some(r) = visible_rect(h) else { return 1 };
        if r.width() < 25. || r.height() < 20. {
            return 1;
        }
        let stage = name == GARDEN_CLASS;
        let usable = stage
            || (ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0
                && (style & WS_CAPTION != 0
                    || style & WS_THICKFRAME != 0
                    || style & WS_POPUP == 0
                    || ex & WS_EX_APPWINDOW != 0));
        if !usable && ex & WS_EX_LAYERED != 0 {
            return 1;
        }
        if stage {
            q.stages.push(h as u64);
        }
        if h == q.fg && IsZoomed(h) == 0 && ex & WS_EX_TOOLWINDOW == 0 {
            q.fg_bounds = Some(r);
        }
        q.list.push(Window {
            id: h as u64,
            rect: r,
            solid: usable,
        });
    }
    1
}
pub struct Snapshot {
    pub world: World,
    pub cover: Option<Id>,
    pub garden: Vec<Id>,
}
pub fn scan(actor: HWND, screens: Vec<Screen>, size: f32, contact: Option<Anchor>) -> Snapshot {
    let mut q = Query {
        actor,
        fg: unsafe { GetForegroundWindow() },
        fg_bounds: None,
        list: Vec::with_capacity(80),
        stages: vec![],
    };
    unsafe {
        EnumWindows(Some(window_cb), (&mut q as *mut Query) as LPARAM);
    }
    let cover = q.fg_bounds.and_then(|r| {
        screens
            .iter()
            .find(|s| {
                r.l <= s.rect.l + 1.
                    && r.t <= s.rect.t + 1.
                    && r.r >= s.rect.r - 1.
                    && r.b >= s.rect.b - 1.
            })
            .map(|s| s.id)
    });
    let mut world = World::build(screens, &q.list, size);
    // Enumeration and activation are not atomic. If the current HWND was
    // missed, check that exact window once before letting the climber fall.
    // This recovery never exposes an occluded edge to new route planning.
    if let Some(a) = contact
        && let Surface::App(id) = a.on
        && world.track(a).is_none()
    {
        let h = id as usize as HWND;
        if unsafe { IsWindow(h) != 0 && IsWindowVisible(h) != 0 && IsIconic(h) == 0 }
            && attr::<u32>(h, DWMWA_CLOAKED).unwrap_or_default() == 0
            && let Some(rect) = visible_rect(h)
        {
            world.confirm_contact(Window {
                id,
                rect,
                solid: true,
            });
        }
    }
    Snapshot {
        world,
        cover,
        garden: q.stages,
    }
}
