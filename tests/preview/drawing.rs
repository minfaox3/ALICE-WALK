use super::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn paint(c: u32, a: u8) -> Paint<'static> {
    let mut ink = Paint::default();
    ink.set_color_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, a);
    ink
}
pub(super) fn fill(p: &mut Pixmap, b: &Path, c: u32, alpha: u8) {
    p.fill_path(
        b,
        &paint(c, alpha),
        FillRule::Winding,
        Transform::identity(),
        None,
    );
}
pub(super) fn round(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let mut b = PathBuilder::new();
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.quad_to(x + w, y, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.quad_to(x + w, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.quad_to(x, y + h, x, y + h - r);
    b.line_to(x, y + r);
    b.quad_to(x, y, x + r, y);
    b.close();
    b.finish().unwrap()
}
pub(super) fn star(p: &mut Pixmap, x: f32, y: f32, r: f32, color: u32, alpha: u8) {
    let mut b = PathBuilder::new();
    b.move_to(x, y - r * 1.12);
    b.quad_to(x + r * 0.16, y - r * 0.2, x + r, y);
    b.quad_to(x + r * 0.16, y + r * 0.2, x, y + r * 1.12);
    b.quad_to(x - r * 0.16, y + r * 0.2, x - r, y);
    b.quad_to(x - r * 0.16, y - r * 0.2, x, y - r * 1.12);
    b.close();
    fill(p, &b.finish().unwrap(), color, alpha);
}
/// Draw a small text run in a private memory DIB and composite its grayscale coverage.
pub(super) fn type_run(
    p: &mut Pixmap,
    text: &str,
    pos: (i32, i32),
    face: &str,
    size: i32,
    bold: bool,
    c: u32,
) {
    let w = size * text.chars().count() as i32 + 60;
    let ht = size * 2;
    unsafe {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -ht;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let dc = CreateCompatibleDC(null_mut());
        let mut bits = null_mut();
        let img = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        assert!(!img.is_null() && !bits.is_null());
        let old = SelectObject(dc, img);
        let f = CreateFontW(
            -size,
            0,
            0,
            0,
            if bold { 700 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            ANTIALIASED_QUALITY as u32,
            0,
            wide(face).as_ptr(),
        );
        let old_font = SelectObject(dc, f);
        PatBlt(dc, 0, 0, w, ht, BLACKNESS);
        SetBkMode(dc, TRANSPARENT as _);
        SetTextColor(dc, 0xffffff);
        let utf = wide(text);
        TextOutW(dc, 0, 0, utf.as_ptr(), utf.len() as i32 - 1);
        GdiFlush();
        let bytes = std::slice::from_raw_parts(bits.cast::<u8>(), (w * ht * 4) as usize);
        for (i, px) in bytes.as_chunks::<4>().0.iter().enumerate() {
            let opacity = px[1] as u32;
            if opacity == 0 {
                continue;
            }
            let x = pos.0 + (i as i32 % w);
            let y = pos.1 + (i as i32 / w);
            if x < 0 || y < 0 || x >= p.width() as i32 || y >= p.height() as i32 {
                continue;
            }
            let at = ((x + y * p.width() as i32) * 4) as usize;
            let rgb = &mut p.data_mut()[at..at + 3];
            for (j, byte) in rgb.iter_mut().enumerate() {
                *byte = ((*byte as u32 * (255 - opacity) + ((c >> (16 - j * 8)) & 255) * opacity)
                    / 255) as u8;
            }
        }
        SelectObject(dc, old_font);
        DeleteObject(f);
        SelectObject(dc, old);
        DeleteObject(img);
        DeleteDC(dc);
    }
}
pub(super) fn strip(p: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, c: u32) {
    fill(p, &round(x, y, w, h, h.min(w) * 0.5), c, 255)
}
