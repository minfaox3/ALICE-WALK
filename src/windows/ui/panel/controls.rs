//! Button layout, owner drawing and native state updates.
use super::{
    INK, PAPER, State, TEAL, WHITE,
    paint::{Paint, font_scale, scaled},
    state,
};
use crate::windows::{
    ui::{
        id::{GARDEN, HANG, MORE, NAP, NEXT, PAUSE, PEEK, QUIT, READ, SCRAMBLE, SPRINT},
        step_label,
    },
    wide,
};
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Gdi::InvalidateRect,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Controls::{DRAWITEMSTRUCT, ODS_DISABLED, ODS_FOCUS, ODS_SELECTED},
        WindowsAndMessaging::*,
    },
};

fn layout(q: State) -> [(u32, [i32; 4], &'static str); 11] {
    [
        (
            GARDEN,
            [24, 163, 200, 44],
            if q.park {
                "遊び場を閉じる"
            } else {
                "遊び場を開く"
            },
        ),
        (NEXT, [236, 163, 200, 44], "次の窓へ　→"),
        (SPRINT, [24, 256, 95, 43], "駆け足"),
        (PEEK, [129, 256, 95, 43], "のぞく"),
        (READ, [235, 256, 95, 43], "本を読む"),
        (NAP, [341, 256, 95, 43], "お昼寝"),
        (
            HANG,
            [24, 308, 200, 40],
            if q.hanging {
                "縁をつたって進む"
            } else {
                "ぶら下がって進む"
            },
        ),
        (SCRAMBLE, [236, 308, 200, 40], step_label(q.step)),
        (
            PAUSE,
            [24, 428, 132, 36],
            if q.paused { "再開" } else { "一時停止" },
        ),
        (MORE, [166, 428, 165, 36], "表示・設定　▾"),
        (QUIT, [341, 428, 95, 36], "終了"),
    ]
}
pub(super) fn button(h: HWND, info: &DRAWITEMSTRUCT) {
    let q = state();
    if let Some(&(id, [_, _, w, hgt], text)) = layout(q).iter().find(|(i, _, _)| *i == info.CtlID) {
        let c = Paint::new(info.hDC, h);
        let focus = info.itemState & ODS_FOCUS != 0;
        let down = info.itemState & ODS_SELECTED != 0;
        let disabled = info.itemState & ODS_DISABLED != 0;
        let (fill, edge, ink) = if disabled {
            (0xeff0ef, 0xe3e4e2, 0x7e8a8d)
        } else if id == GARDEN {
            (if down { 0x0b504e } else { TEAL }, TEAL, WHITE)
        } else if id == NEXT {
            (if down { 0xc3dfd8 } else { 0xe1f1ec }, 0xb3d7ce, TEAL)
        } else if id == QUIT {
            (if down { 0xede3dd } else { PAPER }, 0xe0d9d0, 0x905846)
        } else {
            (if down { 0xe1eeea } else { WHITE }, 0xd3dcd8, INK)
        };
        c.block([0, 0, w + 2, hgt + 2], PAPER);
        c.round(
            [0, 0, w - 1, hgt - 1],
            fill,
            if focus { 0x9d7228 } else { edge },
            10,
        );
        c.label(
            text,
            [1, down as i32, w - 2, hgt - 1],
            if hgt == 44 { 15 } else { 14 },
            600,
            ink,
            true,
        );
    }
}
pub(super) fn controls(h: HWND, create: bool) {
    let q = state();
    let k = font_scale(h);
    unsafe {
        for (id, [x, y, w, hgt], label) in layout(q) {
            let item = if create {
                CreateWindowExW(
                    0,
                    wide("BUTTON").as_ptr(),
                    wide(label).as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW as u32,
                    0,
                    0,
                    1,
                    1,
                    h,
                    id as usize as HMENU,
                    GetModuleHandleW(null()),
                    null(),
                )
            } else {
                GetDlgItem(h, id as i32)
            };
            if !item.is_null() {
                MoveWindow(
                    item,
                    scaled(x, k),
                    scaled(y, k),
                    scaled(w, k),
                    scaled(hgt, k),
                    1,
                );
                if matches!(id, PAUSE | GARDEN | HANG | SCRAMBLE) {
                    SetWindowTextW(item, wide(label).as_ptr());
                }
                if matches!(id, NEXT | HANG | SCRAMBLE) {
                    let available = match id {
                        HANG => q.can_hang,
                        SCRAMBLE => q.step.enabled(),
                        _ => q.count > 0,
                    };
                    windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow(
                        item,
                        available as _,
                    );
                }
                InvalidateRect(item, null(), 0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows::ui::Command;

    #[test]
    fn notebook_buttons_are_unique_and_dispatchable() {
        let mut ids = std::collections::HashSet::new();
        for (id, _, _) in layout(State::default()) {
            assert!(ids.insert(id), "duplicate button {id}");
            assert!(
                id == MORE || Command::from_id(id).is_some(),
                "unknown button {id}"
            );
        }
    }
}
