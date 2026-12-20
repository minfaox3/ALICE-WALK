//! GDI primitives, the header artwork and double-buffered background.
use super::{H, INK, PANEL, PAPER, SOFT, W, WHITE, state};
use crate::windows::wide;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub(super) fn header() -> tiny_skia::Pixmap {
    let mut pic = alice_walk::render::harbour();
    let pitch = pic.width() as usize;
    for (i, pixel) in pic.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % pitch) as f32 / pitch as f32;
        let factor = 0.13 + 0.87 * alice_walk::motion::ease((x - 0.08) / 0.72);
        for (j, bg) in [8., 24., 46.].into_iter().enumerate() {
            pixel[j] = (pixel[j] as f32 * factor + bg * (1. - factor)) as u8;
        }
        pixel.swap(0, 2);
    }

    pic
}

pub(super) fn rgb(c: u32) -> u32 {
    ((c >> 16) & 255) | (c & 0xff00) | ((c & 255) << 16)
}
pub(super) fn scaled(v: i32, k: f32) -> i32 {
    (v as f32 * k).round() as i32
}
pub(super) fn font_scale(h: HWND) -> f32 {
    let mut r = RECT::default();
    unsafe {
        GetClientRect(h, &mut r);
    }
    (r.right as f32 / W as f32).clamp(0.5, 6.)
}
pub(super) struct Paint {
    dc: HDC,
    k: f32,
}
impl Paint {
    pub(super) fn new(dc: HDC, h: HWND) -> Self {
        Self {
            dc,
            k: font_scale(h),
        }
    }
    fn rect(&self, b: [i32; 4]) -> RECT {
        let [x, y, w, h] = b;
        RECT {
            left: scaled(x, self.k),
            top: scaled(y, self.k),
            right: scaled(x + w, self.k),
            bottom: scaled(y + h, self.k),
        }
    }
    pub(super) fn block(&self, b: [i32; 4], c: u32) {
        unsafe {
            let brush = CreateSolidBrush(rgb(c));
            FillRect(self.dc, &self.rect(b), brush);
            DeleteObject(brush);
        }
    }
    pub(super) fn round(&self, b: [i32; 4], fill: u32, edge: u32, radius: i32) {
        let v = self.rect(b);
        let radius = scaled(radius * 2, self.k);
        unsafe {
            let brush = CreateSolidBrush(rgb(fill));
            let pen = CreatePen(PS_SOLID, 1, rgb(edge));
            let old1 = SelectObject(self.dc, brush);
            let old2 = SelectObject(self.dc, pen);
            RoundRect(self.dc, v.left, v.top, v.right, v.bottom, radius, radius);
            SelectObject(self.dc, old2);
            SelectObject(self.dc, old1);
            DeleteObject(brush);
            DeleteObject(pen);
        }
    }
    pub(super) fn label(&self, s: &str, b: [i32; 4], size: i32, weight: i32, c: u32, center: bool) {
        let face = if size > 22 {
            "Yu Mincho"
        } else if size == 11 {
            "Georgia"
        } else {
            "Yu Gothic UI"
        };
        let mut rect = self.rect(b);
        unsafe {
            let f = CreateFontW(
                -scaled(size, self.k),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET as _,
                0,
                0,
                CLEARTYPE_QUALITY as _,
                0,
                wide(face).as_ptr(),
            );
            let old = SelectObject(self.dc, f);
            SetBkMode(self.dc, TRANSPARENT as _);
            SetTextColor(self.dc, rgb(c));
            DrawTextW(
                self.dc,
                wide(s).as_ptr(),
                -1,
                &mut rect,
                DT_SINGLELINE
                    | DT_NOPREFIX
                    | DT_VCENTER
                    | DT_END_ELLIPSIS
                    | if center { DT_CENTER } else { DT_LEFT },
            );
            SelectObject(self.dc, old);
            DeleteObject(f);
        }
    }
    fn background(&self) {
        self.block([0, 0, W, H], PAPER);
        PANEL.with_borrow(|p| {
            if let Some(v) = p {
                let pic = &v.header;
                unsafe {
                    let mut info: BITMAPINFO = zeroed();
                    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                    info.bmiHeader.biWidth = pic.width() as i32;
                    info.bmiHeader.biHeight = -(pic.height() as i32);
                    info.bmiHeader.biPlanes = 1;
                    info.bmiHeader.biBitCount = 32;
                    info.bmiHeader.biCompression = BI_RGB;
                    SetStretchBltMode(self.dc, HALFTONE);
                    SetBrushOrgEx(self.dc, 0, 0, null_mut());
                    StretchDIBits(
                        self.dc,
                        0,
                        0,
                        scaled(W, self.k),
                        scaled(146, self.k),
                        0,
                        0,
                        pic.width() as i32,
                        pic.height() as i32,
                        pic.data().as_ptr().cast(),
                        &info,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
                }
            }
        });
        let q = state();
        self.label(
            "A L I C E       /       W A L K",
            [25, 19, 316, 19],
            11,
            700,
            0xffdf9d,
            false,
        );
        self.label("星時計のおさんぽ", [22, 41, 350, 46], 27, 600, WHITE, false);
        let title = if q.paused {
            "一時停止中"
        } else if q.hanging {
            "窓の縁にぶら下がり中"
        } else if q.pinned {
            "同じ足場でおさんぽ"
        } else if q.through {
            "クリックを通しています"
        } else {
            "おさんぽ中"
        };
        self.round(
            [25, 105, 9, 9],
            if q.paused { 0xffcb94 } else { 0x82efe3 },
            0xbbf7ed,
            5,
        );
        self.label(title, [41, 94, 225, 30], 13, 600, 0xffffff, false);
        self.label("しぐさ", [24, 220, 95, 27], 15, 700, INK, false);
        self.label(
            &format!("窓の足場　{}か所　   大きさ　{}", q.count, q.size),
            [208, 220, 232, 27],
            13,
            500,
            SOFT,
            true,
        );
        self.block([24, 366, W - 48, 1], 0xdfe4e0);
        self.label(
            "ドラッグで移動　・　右クリックでメニュー",
            [20, 372, W - 40, 23],
            13,
            500,
            SOFT,
            true,
        );
        self.label(
            "× で手帳を閉じても、おさんぽは続きます。",
            [20, 393, W - 40, 23],
            13,
            500,
            SOFT,
            true,
        );
    }
}

pub(super) fn paint(h: HWND) {
    unsafe {
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(h, &mut ps);
        let mut r = RECT::default();
        GetClientRect(h, &mut r);
        if r.right > 0 && r.bottom > 0 && !dc.is_null() {
            let surface = CreateCompatibleDC(dc);
            let b = CreateCompatibleBitmap(dc, r.right, r.bottom);
            let old = SelectObject(surface, b);
            let p = Paint::new(surface, h);
            p.background();
            BitBlt(dc, 0, 0, r.right, r.bottom, surface, 0, 0, SRCCOPY);
            SelectObject(surface, old);
            DeleteObject(b);
            DeleteDC(surface);
        }
        EndPaint(h, &ps);
    }
}
