//! Decode source sheets once and crop the pieces needed by each animation.
mod edges;
mod gait;
mod poses;
mod rest;

use super::canvas::XY;
use tiny_skia::*;

pub(super) struct EdgeParts {
    pub(super) hang_top: [Piece; 5],
    pub(super) hang_bottom: [Piece; 5],
    pub(super) vault: [Piece; 7],
}

pub(super) struct PoseParts {
    pub(super) front_head: Piece,
    pub(super) front_base: Piece,
    pub(super) turn: Piece,
    pub(super) back: Piece,
    pub(super) wave: Piece,
    pub(super) wave_arm: Piece,
    pub(super) leap: Piece,
    pub(super) climb: Piece,
    pub(super) climb_parts: [Piece; 4],
    pub(super) glide: Piece,
    pub(super) peek: Piece,
    pub(super) crouch: Piece,
    pub(super) held: Piece,
    pub(super) back_climb: Piece,
    pub(super) yawn: Piece,
}

pub(super) struct RestParts {
    pub(super) seated: [Piece; 2],
    pub(super) sleeping: [Piece; 2],
    pub(super) reading: [Piece; 2],
    pub(super) sit_boot: [Piece; 2],
    pub(super) nap_boot: [Piece; 2],
    pub(super) book_boot: [Piece; 2],
}

pub(super) struct GaitParts {
    pub(super) head: Piece,
    pub(super) body: Piece,
    pub(super) shoulder: Piece,
    pub(super) fast_head: Piece,
    pub(super) fast_head2: Piece,
    pub(super) fast_body: Piece,
    pub(super) fast_cape: Piece,
    pub(super) boot: Piece,
    pub(super) sleeve: Piece,
}

pub(super) struct Sheet {
    image: Pixmap,
    native: bool,
}

impl Sheet {
    pub(super) fn decode(bytes: &[u8], native: bool) -> Self {
        Self {
            image: png(bytes),
            native,
        }
    }

    fn cut(&self, pts: &[(i32, i32)]) -> Piece {
        Piece::poly(&self.image, pts, self.native)
    }

    fn rect(&self, left: i32, top: i32, right: i32, bottom: i32) -> Piece {
        self.cut(&[(left, top), (right, top), (right, bottom), (left, bottom)])
    }
}

fn path(points: &[(i32, i32)]) -> Path {
    let mut b = PathBuilder::new();
    b.move_to(points[0].0 as _, points[0].1 as _);
    for &(x, y) in &points[1..] {
        b.line_to(x as _, y as _);
    }
    b.close();
    b.finish().unwrap()
}
fn png(bytes: &[u8]) -> Pixmap {
    let mut p = Pixmap::decode_png(bytes).expect("embedded ALICE sprite");
    assert_eq!((p.width(), p.height()), (1536, 1024));
    // Remove very faint compression haze without clipping the antialiased outer ink.
    for rgba in p.data_mut().as_chunks_mut::<4>().0 {
        let a = rgba[3] as u16;
        if a < 11 {
            rgba.fill(0);
            continue;
        }
        let alpha = (((a - 10) * 255 + 113) / 226).min(255);
        for c in &mut rgba[0..3] {
            *c = ((*c as u16 * alpha + a / 2) / a).min(alpha) as u8;
        }
        rgba[3] = alpha as u8;
    }
    p
}
pub(super) struct Piece {
    pub(super) pix: Pixmap,
    pub(super) xy: XY,
    pub(super) sample: f32,
}
impl Piece {
    fn poly(sheet: &Pixmap, points: &[(i32, i32)], native: bool) -> Self {
        let shape = path(points);
        let b = shape.bounds();
        let l = b.left().floor() as i32 - 3;
        let t = b.top().floor() as i32 - 3;
        let w = (b.width().ceil() as u32 + 7) & !1;
        let h = (b.height().ceil() as u32 + 7) & !1;
        let mut mask = Mask::new(w, h).unwrap();
        mask.fill_path(
            &shape,
            FillRule::Winding,
            true,
            Transform::from_translate(-l as f32, -t as f32),
        );
        if native {
            let mut pix = Pixmap::new(w, h).unwrap();
            pix.draw_pixmap(
                -l,
                -t,
                sheet.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                Some(&mask),
            );
            return Self {
                pix,
                xy: (l as f32, t as f32),
                sample: 1.,
            };
        }
        let mut pix = Pixmap::new(w / 2, h / 2).unwrap();
        for (i, out) in pix.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = (i % (w as usize / 2)) * 2;
            let y = i / (w as usize / 2) * 2;
            let mut sum = [0u32; 4];
            for j in [y, y + 1] {
                for k in [x, x + 1] {
                    let a = mask.data()[j * w as usize + k] as u32;
                    if a == 0 {
                        continue;
                    }
                    let sx = (l + k as i32) as u32;
                    let sy = (t + j as i32) as u32;
                    if sx >= sheet.width() || sy >= sheet.height() {
                        continue;
                    }
                    let at = ((sy * sheet.width() + sx) * 4) as usize;
                    for (m, q) in sum.iter_mut().enumerate() {
                        *q += a * (sheet.data()[at + m] as u32);
                    }
                }
            }
            for j in 0..4 {
                out[j] = ((sum[j] + 510) / 1020) as u8;
            }
        }
        Self {
            pix,
            xy: (l as f32, t as f32),
            sample: 2.,
        }
    }
}
