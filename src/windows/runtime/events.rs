//! Win32 message dispatch. Handle modal UI outside the runtime borrow.
use super::{COME_BACK, FRAME, OPEN_MENU, SAVE_FAILED, TOGGLE_PARK, edit, notice};
use crate::windows::{
    desktop::cursor,
    tray::{self, TRAY},
    ui::{Command, garden, panel},
};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::*,
    UI::{Shell::NIN_SELECT, WindowsAndMessaging::*},
};

fn show_menu(h: HWND) {
    let at = cursor();
    let mut ctx = None;
    edit(|app| {
        if !app.menu {
            app.menu = true;
            app.release(true);
            ctx = Some(app.context());
        }
    });
    if let Some(context) = ctx {
        let command = context.show(h, at.x as i32, at.y as i32);
        if command == Some(Command::About) {
            notice(
                h,
                "星時計のおさんぽ　　ALICE Walk  1.1\n\n左クリック　手を振る／小さなジャンプ\nドラッグ　　つまんで別の窓へ移動\n右クリック　しぐさや大きさの変更・終了\n\n窓の上に余白があると歩き、画面上端では縁にぶら下がります。\n身長ほどの段差は、隣の窓に手をかけてよじ登れます。\n段差がないときは「遊び場を開く」をどうぞ。\n遊び場の絵をダブルクリックすると、その窓へ向かいます。\n\nクリックを通している間は通知領域のアリスから操作できます。\nもう一度起動すると手帳を開き、マウスのある画面に戻ります。",
            );
        }
        edit(|app| {
            app.menu = false;
            app.last = Instant::now();
            if let Some(command) = command {
                app.dispatch(command, at);
            }
        });
    }
}
pub(super) unsafe extern "system" fn window_proc(
    h: HWND,
    m: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    // Dispatch never holds an exclusive reference across a modal menu.
    unsafe {
        match m {
            WM_TIMER if wp == FRAME => edit(|s| {
                if s.call_on_start && (s.laps.is_multiple_of(5) || !s.opened) {
                    s.first_lap();
                }
                s.pulse()
            }),
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_LBUTTONDOWN => edit(|s| s.begin()),
            WM_LBUTTONUP => edit(|s| s.release(false)),
            WM_MOUSEMOVE => edit(|s| {
                if s.holding.is_some() {
                    s.drag_to(cursor());
                }
            }),
            WM_CANCELMODE | WM_CAPTURECHANGED => edit(|s| s.release(true)),
            WM_RBUTTONUP | WM_CONTEXTMENU => {
                PostMessageW(h, OPEN_MENU, 0, 0);
            }
            OPEN_MENU => show_menu(h),
            TOGGLE_PARK => edit(|s| s.dispatch(Command::Garden, cursor())),
            COME_BACK => edit(|s| s.return_to_mouse()),
            panel::COMMAND => {
                if wp as u32 == panel::MORE {
                    PostMessageW(h, OPEN_MENU, 0, 0);
                } else if let Some(command) = Command::from_id(wp as u32) {
                    edit(|s| s.dispatch(command, cursor()))
                }
            }
            garden::SUMMON => edit(|s| s.summon(lp as HWND)),
            TRAY => {
                let evt = (lp as u32) & 0xffff;
                if matches!(
                    evt,
                    WM_CONTEXTMENU | NIN_SELECT | WM_RBUTTONUP | WM_LBUTTONUP
                ) || evt == NIN_SELECT + 1
                {
                    // Version 4 sends SELECT on mouse release. Coalesce duplicate notifications.
                    let mut push = false;
                    edit(|s| {
                        if s.last_menu.elapsed() > Duration::from_millis(180) {
                            s.last_menu = Instant::now();
                            push = true;
                        }
                    });
                    if push {
                        PostMessageW(h, OPEN_MENU, 0, 0);
                    }
                }
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
                edit(|s| {
                    s.monitor_deadline = Instant::now();
                    s.scan_deadline = Instant::now();
                });
            }
            WM_CLOSE => {
                DestroyWindow(h);
            }
            WM_DESTROY => {
                edit(|s| {
                    KillTimer(h, FRAME);
                    panel::close();
                    garden::close(&mut s.garden);
                    if s.tray {
                        tray::remove(h);
                    }
                });
                PostQuitMessage(0);
            }
            SAVE_FAILED => notice(
                h,
                "設定を書き込めませんでした。変更は今回の起動中だけ有効です。",
            ),
            other => {
                if other >= 0xc000 {
                    edit(|a| {
                        if other == a.taskbar_msg {
                            a.register_tray();
                        }
                    });
                }
                return DefWindowProcW(h, m, wp, lp);
            }
        }
        0
    }
}
