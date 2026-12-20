//! Transform from the character's local coordinates into the destination pixmap.
use super::atlas::Piece;
use crate::motion::ease;
use tiny_skia::*;
pub(super) type XY = (f32, f32);
type Ink = (u8, u8, u8, u8);
fn color(c: Ink) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c.0, c.1, c.2, c.3);
    p.anti_alias = true;
    p
}
pub(super) fn rotate(a: XY, angle: f32) -> XY {
    let (s, c) = angle.sin_cos();
    (c * a.0 - s * a.1, s * a.0 + c * a.1)
}
pub(super) fn add(a: XY, b: XY) -> XY {
    (a.0 + b.0, a.1 + b.1)
}

pub(super) struct Stage<'a> {
    buf: &'a mut Pixmap,
    x: f32,
    y: f32,
    s: f32,
    dir: f32,
}
impl<'a> Stage<'a> {
    pub(super) fn new(buf: &'a mut Pixmap, x: f32, y: f32, height: f32, dir: f32) -> Self {
        Self {
            buf,
            x,
            y,
            s: height / 500.,
            dir,
        }
    }
    pub(super) fn direction(&self) -> f32 {
        self.dir
    }
    fn tr(&self, pivot: XY, at: XY, angle: f32, k: f32) -> Transform {
        let (sn, cs) = angle.sin_cos();
        let sx = self.dir * self.s;
        let sy = self.s;
        Transform::from_row(
            cs * k * sx,
            sn * k * sy,
            -sn * k * sx,
            cs * k * sy,
            self.x + sx * (at.0 + (sn * pivot.1 - cs * pivot.0) * k),
            self.y + sy * (at.1 - (sn * pivot.0 + cs * pivot.1) * k),
        )
    }
    pub(super) fn piece(&mut self, p: &Piece, pivot: XY, at: XY, angle: f32, k: f32) {
        let u = ((pivot.0 - p.xy.0) / p.sample, (pivot.1 - p.xy.1) / p.sample);
        let m = self.tr(u, at, angle, p.sample * k);
        let paint = PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        };
        self.buf.draw_pixmap(0, 0, p.pix.as_ref(), &paint, m, None);
    }
    fn map(&self) -> Transform {
        Transform::from_row(self.dir * self.s, 0., 0., self.s, self.x, self.y)
    }
    fn fill(&mut self, path: &Path, c: Ink) {
        self.buf
            .fill_path(path, &color(c), FillRule::Winding, self.map(), None);
    }
    pub(super) fn line(&mut self, pts: &[XY], wd: f32, c: Ink) {
        let mut p = PathBuilder::new();
        p.move_to(pts[0].0, pts[0].1);
        for &(x, y) in &pts[1..] {
            p.line_to(x, y);
        }
        let stroke = Stroke {
            width: wd,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        if let Some(seg) = p.finish() {
            self.buf
                .stroke_path(&seg, &color(c), &stroke, self.map(), None)
        }
    }
    pub(super) fn oval(&mut self, (x, y): XY, rx: f32, ry: f32, c: Ink) {
        if let Some(p) =
            Rect::from_xywh(x - rx, y - ry, 2. * rx, 2. * ry).and_then(PathBuilder::from_oval)
        {
            self.fill(&p, c)
        }
    }
    pub(super) fn star(&mut self, (x, y): XY, r: f32, c: Ink) {
        if r < 0.1 {
            return;
        }
        let mut b = PathBuilder::new();
        b.move_to(x, y - r * 1.16);
        b.quad_to(x + 0.16 * r, y - 0.20 * r, x + r, y);
        b.quad_to(x + 0.16 * r, y + 0.20 * r, x, y + 1.16 * r);
        b.quad_to(x - 0.16 * r, y + 0.20 * r, x - r, y);
        b.quad_to(x - 0.16 * r, y - 0.20 * r, x, y - r * 1.16);
        b.close();
        self.fill(&b.finish().unwrap(), c);
    }
    pub(super) fn wink(&mut self, center: XY, width: f32, height: f32, angle: f32) {
        // Blend a soft cheek tone into the lid. Retain the silvery edge of the
        // fringe and the warm shading already present on the cheeks.
        let (sine, cosine) = angle.sin_cos();
        let cx = self.x + center.0 * self.s * self.dir;
        let cy = self.y + center.1 * self.s;
        let dw = width * self.s;
        let dh = height * self.s;
        let d = 1.36 * dw.max(dh);
        let stride = self.buf.width() as usize;
        let rows = self.buf.height() as usize;
        for y in ((cy - d) as usize)..((cy + d + 1.) as usize).min(rows) {
            for x in ((cx - d) as usize)..((cx + d + 1.) as usize).min(stride) {
                let dx = (x as f32 + 0.5 - cx) * self.dir;
                let dy = y as f32 + 0.5 - cy;
                let u = (cosine * dx + sine * dy) / dw;
                let v = (cosine * dy - sine * dx) / dh;
                let q = u.hypot(v);
                if q > 1.26 {
                    continue;
                }
                let px = &mut self.buf.data_mut()[(y * stride + x) * 4..][..4];
                if px[3] < 210 {
                    continue;
                }
                let [r, g, b] = [px[0] as f32, px[1] as f32, px[2] as f32];
                let hair = b > r + 6. && r > 99. && b > g + 4.;
                if hair && q > 0.82 && (u.abs() > 0.71 || v < -0.65) {
                    continue;
                }
                let blend = if r > 222. && r > b + 12. && g >= 155. {
                    ease((1.11 - q) * 2.6)
                } else {
                    ease((1.26 - q) * 7.)
                };
                let shade = ease((v - 0.05) * 1.04) * ease((1.1 - u.abs()) * 1.15);
                let warm = ease((-v - 0.16) * 1.38);
                let skin = [
                    254.,
                    230. - 25. * shade - 12. * warm,
                    218. - 27. * shade - 14. * warm,
                ];
                for (k, c) in skin.into_iter().enumerate() {
                    px[k] = (px[k] as f32 * (1. - blend) + c * blend).min(px[3] as f32) as u8;
                }
            }
        }
        let pt = |x: f32, y: f32| add(center, rotate((x * width, y * height), angle));
        let mut eyelid = PathBuilder::new();
        let m = pt(-0.94, 0.02);
        eyelid.move_to(m.0, m.1);
        for pts in [
            [-0.24, 0.44, 0.36, 0.34, 0.96, -0.03],
            [0.53, 0.56, -0.36, 0.85, -0.94, 0.02],
        ] {
            let l = pt(pts[0], pts[1]);
            let m = pt(pts[2], pts[3]);
            let n = pt(pts[4], pts[5]);
            eyelid.cubic_to(l.0, l.1, m.0, m.1, n.0, n.1);
        }
        eyelid.close();
        self.fill(&eyelid.finish().unwrap(), (51, 26, 42, 255));
        for s in [-1., 1.] {
            self.line(
                &[pt(0.75 * s, 0.21), pt(0.91 * s, 0.33)],
                1.4,
                (94, 45, 49, 254),
            );
        }
    }
}
