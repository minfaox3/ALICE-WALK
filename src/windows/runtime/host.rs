//! Single-instance startup, window registration, and the message loop.
use super::{APP, COME_BACK, Runtime, TITLE, TOGGLE_PARK, edit, events::window_proc, notice};
use crate::windows::{
    MASCOT_CLASS,
    settings::Settings,
    tray::icon,
    ui::{garden, panel},
    wide,
};
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::WindowsAndMessaging::*,
};

fn run_one(park: bool) -> Result<(), &'static str> {
    unsafe {
        let hi = GetModuleHandleW(null());
        let class = wide(MASCOT_CLASS);
        let ic = icon();
        let def = WNDCLASSW {
            hInstance: hi,
            hIcon: ic,
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            lpszClassName: class.as_ptr(),
            lpfnWndProc: Some(window_proc),
            ..zeroed()
        };
        if RegisterClassW(&def) == 0 {
            return Err("ウィンドウクラスを初期化できません。");
        }
        garden::register(hi, ic);
        panel::register(hi, ic);
        let h = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            class.as_ptr(),
            wide(TITLE).as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            hi,
            null(),
        );
        if h.is_null() {
            return Err("アリスの透過ウィンドウを開けませんでした。");
        }
        let runtime = Runtime::new(h);
        APP.with_borrow_mut(|a| *a = Some(runtime));
        edit(|app| {
            app.register_tray();
            if !park && (Settings::first_time() || std::env::args_os().any(|s| s == "--panel")) {
                app.notebook(true);
                app.opt.save();
            }
            app.pulse();
        });
        if park {
            PostMessageW(h, TOGGLE_PARK, 0, 0);
        }
        let mut msg: MSG = zeroed();
        let mut ret;
        loop {
            ret = GetMessageW(&mut msg, null_mut(), 0, 0);
            if ret <= 0 {
                break;
            }
            let book = panel::hwnd();
            if !book.is_null()
                && msg.message >= WM_KEYFIRST
                && msg.message <= WM_KEYLAST
                && IsDialogMessageW(book, &msg) != 0
            {
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let fail = APP.with_borrow_mut(|a| a.take().is_some_and(|m| m.error));
        if fail || ret < 0 {
            return Err("透過表示を続けられません。画面構成とメモリの空き容量を確認してください。");
        }
    }
    Ok(())
}
pub(crate) fn run() {
    let park = cfg!(feature = "lab") || std::env::args_os().any(|s| s == "--garden");
    unsafe {
        let lock = CreateMutexW(
            null(),
            0,
            wide(r"Local\ProjectALICE_Walk_0284A0A4").as_ptr(),
        );
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        if lock.is_null() {
            notice(null_mut(), "二重起動の確認に失敗しました。");
            return;
        }
        if exists {
            if cfg!(feature = "lab") {
                CloseHandle(lock);
                return;
            }
            let h = FindWindowW(wide(MASCOT_CLASS).as_ptr(), null());
            if !h.is_null() {
                PostMessageW(h, if park { TOGGLE_PARK } else { COME_BACK }, 0, 0);
            }
            CloseHandle(lock);
            return;
        }
        if let Err(reason) = run_one(park) {
            notice(null_mut(), reason);
        }
        CloseHandle(lock);
    }
}
