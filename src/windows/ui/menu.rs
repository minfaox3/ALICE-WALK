//! Build a popup menu from an immutable snapshot. No runtime borrow crosses TrackPopupMenu.
use super::{Command, id::*, step_label};
use crate::windows::{settings::Settings, wide};
use alice_walk::motion::{Pace, StepAction};
use std::ptr::null;
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

struct Menu(HMENU);
impl Menu {
    fn new() -> Self {
        Self(unsafe { CreatePopupMenu() })
    }
    fn add(&self, id: u32, title: &str, checked: bool, enabled: bool) {
        unsafe {
            let style = MF_STRING
                | if checked { MF_CHECKED } else { MF_UNCHECKED }
                | if enabled { MF_ENABLED } else { MF_GRAYED };
            AppendMenuW(self.0, style, id as usize, wide(title).as_ptr());
        }
    }
    fn item(&self, id: u32, title: &str) {
        self.add(id, title, false, true)
    }
    fn check(&self, id: u32, title: &str, value: bool) {
        self.add(id, title, value, true)
    }
    fn sep(&self) {
        unsafe {
            AppendMenuW(self.0, MF_SEPARATOR, 0, null());
        }
    }
    fn sub(&self, title: &str, menu: Menu) {
        if unsafe { AppendMenuW(self.0, MF_POPUP, menu.0 as usize, wide(title).as_ptr()) } != 0 {
            std::mem::forget(menu); // parent now owns it
        }
    }
}
impl Drop for Menu {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.0);
        }
    }
}

pub struct Context {
    pub settings: Settings,
    pub pause: bool,
    pub stay: bool,
    pub garden: bool,
    pub count: usize,
    pub displays: Vec<(u64, String, bool)>,
    pub tray: bool,
    pub can_up: bool,
    pub can_down: bool,
    pub can_hang: bool,
    pub step: StepAction,
}
impl Context {
    fn actions(&self, m: &Menu) {
        let detail = match self.count {
            0 => String::from("画面の下をおさんぽ"),
            n => format!("窓の足場　{n}か所"),
        };
        m.add(0, &format!("✦  アリス　・　{detail}"), false, false);
        m.sep();
        m.item(NOTEBOOK, "おさんぽ手帳を開く");
        m.item(
            PAUSE,
            if self.pause {
                "おさんぽを再開"
            } else {
                "一時停止"
            },
        );
        m.add(NEXT, "次の窓へ", false, self.count > 0);
        m.item(CALL, "こちらに呼ぶ");
        m.check(HOLD, "今いる足場にとどまる", self.stay);
        let g = Menu::new();
        for (i, t) in [
            (WALK, "てくてく歩く"),
            (SPRINT, "走り回る"),
            (BOUNCE, "ぴょんと跳ぶ"),
            (HANG, "縁にぶら下がって進む"),
            (SCRAMBLE, step_label(self.step)),
            (CLIMB, "星のはしごで登る"),
            (GLIDE, "傘をさして降りる"),
            (PEEK, "窓をのぞく"),
            (SIT, "腰かける"),
            (READ, "本を読む"),
            (NAP, "お昼寝する"),
            (WAVE, "手を振る"),
        ] {
            if i == PEEK {
                g.sep()
            }
            g.add(
                i,
                t,
                false,
                match i {
                    HANG => self.can_hang,
                    SCRAMBLE => self.step.enabled(),
                    CLIMB => self.can_up,
                    GLIDE => self.can_down,
                    _ => true,
                },
            );
        }
        m.sub("しぐさ", g);
        if self.displays.len() > 1 {
            let list = Menu::new();
            for (i, (_, name, current)) in self.displays.iter().enumerate() {
                list.check(MOVE + i as u32, name, *current)
            }
            m.sub("モニターを移る", list)
        }
        m.item(
            GARDEN,
            if self.garden {
                "遊び場の窓を閉じる"
            } else {
                "遊び場を開く　（窓を3枚）"
            },
        );
        m.sep();
    }

    fn preferences(&self, m: &Menu) {
        let s = &self.settings;
        let q = Menu::new();
        q.check(QUIET, "のんびり", s.pace == Pace::Quiet);
        q.check(NORMAL, "気まま", s.pace == Pace::Normal);
        q.check(BUSY, "元気いっぱい", s.pace == Pace::Busy);
        m.sub("おさんぽの調子", q);
        let sizes = Menu::new();
        for (n, name) in [
            (72, "極小"),
            (96, "小さめ"),
            (128, "標準"),
            (160, "大きめ"),
            (200, "特大"),
            (240, "最大"),
        ] {
            sizes.check(n + SIZE_BASE, &format!("{name}　{n}"), n == s.size as u32);
        }
        m.sub(&format!("大きさ　{}", s.size), sizes);
        let look = Menu::new();
        for (id, n, name) in [
            (OPAQUE, 255, "くっきり"),
            (SOFT, 206, "少し透かす"),
            (HALF, 147, "半透明"),
        ] {
            look.check(id, name, n == s.opacity);
        }
        look.sep();
        look.check(STARS, "星のきらめき", s.stars);
        look.check(HIDE_FULL, "全画面のときは隠れる", s.hide_full);
        look.check(LOW_POWER, "省電力で描画する", s.low);
        m.sub("表示", look);
        m.add(
            THROUGH,
            "クリックを下の窓に通す",
            s.through,
            self.tray || s.through,
        );
    }

    pub fn show(&self, h: HWND, x: i32, y: i32) -> Option<Command> {
        let m = Menu::new();
        if m.0.is_null() {
            return None;
        }
        self.actions(&m);
        self.preferences(&m);
        m.sep();
        m.item(ABOUT, "アリスの操作方法");
        m.item(QUIT, "アリスを終了");
        unsafe {
            SetForegroundWindow(h);
            let cmd = TrackPopupMenu(
                m.0,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY | TPM_LEFTALIGN,
                x,
                y,
                0,
                h,
                null(),
            );
            PostMessageW(h, WM_NULL, 0, 0);
            Command::from_id(cmd as u32)
        }
    }
}
