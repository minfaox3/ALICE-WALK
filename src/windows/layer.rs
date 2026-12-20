//! Transparent window, input pass-through and ownership of the GDI back buffer.
use alice_walk::{motion::Pose, render::Art, world::Point};
use std::{
    mem::{size_of, zeroed},
    ptr::null_mut,
};
use tiny_skia::{Color, Pixmap};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, SIZE},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::*,
};

pub(super) fn set_through(h: HWND, on: bool) {
    unsafe {
        let old = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        let style = if on {
            old | WS_EX_TRANSPARENT
        } else {
            old & !WS_EX_TRANSPARENT
        };
        if style != old {
            SetWindowLongPtrW(h, GWL_EXSTYLE, style as isize);
            SetWindowPos(
                h,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE | SWP_FRAMECHANGED,
            );
        }
    }
}

/// Owns the selected DIB, its memory DC and the premultiplied drawing buffer.
pub struct Layer {
    image: Pixmap,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    pixels: *mut u8,
    anchor: (i32, i32),
}
impl Layer {
    pub fn dims(h: f32, rope: f32) -> (i32, i32, i32) {
        let anchor = (1.265 * h).max(rope + 0.08 * h).ceil() as i32;
        let width = ((1.36 * h).ceil() as i32 + 1) & !1;
        (width, anchor + (0.303 * h).ceil() as i32, anchor)
    }
    pub fn fits(&self, d: (i32, i32, i32)) -> bool {
        self.image.width() as i32 == d.0 && self.image.height() as i32 == d.1
    }
    pub fn new((width, height, anchor): (i32, i32, i32)) -> Option<Self> {
        if width <= 0 || height <= 0 || width > 2048 || height > 20000 {
            return None;
        }
        let image = Pixmap::new(width as _, height as _)?;
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = -height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            if old.is_null() {
                DeleteObject(bitmap);
                DeleteDC(dc);
                return None;
            }
            Some(Self {
                image,
                dc,
                bitmap,
                old,
                pixels: bits.cast(),
                anchor: (width / 2, anchor),
            })
        }
    }
    pub fn draw(&mut self, h: HWND, art: &Art, pos: Point, p: Pose, fx: bool, opacity: u8) -> bool {
        let (x, y) = self.anchor;
        self.image.fill(Color::TRANSPARENT);
        art.render(&mut self.image, x as f32, y as f32, p, fx);
        let screen = POINT {
            x: pos.x.round() as i32 - x,
            y: pos.y.round() as i32 - y,
        };
        let size = SIZE {
            cx: self.image.width() as i32,
            cy: self.image.height() as i32,
        };
        let origin = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: opacity,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            // SAFETY: the DIB is top down with a packed 32-bit BGRA row, valid until Drop.
            let dest = std::slice::from_raw_parts_mut(self.pixels, self.image.data().len());
            for (src, to) in self
                .image
                .data()
                .as_chunks::<4>()
                .0
                .iter()
                .zip(dest.as_chunks_mut::<4>().0)
            {
                to.copy_from_slice(&[src[2], src[1], src[0], src[3]]);
            }
            UpdateLayeredWindow(
                h,
                null_mut(),
                &screen,
                &size,
                self.dc,
                &origin,
                0,
                &blend,
                ULW_ALPHA,
            ) != 0
        }
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
