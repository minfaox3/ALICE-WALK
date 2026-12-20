//! Waving, looking over the rim and climbing a ladder.
use super::{
    Art,
    canvas::{Stage, add, rotate},
};
use crate::motion::{Gesture, Pose, ease};
use std::f32::consts::{PI, TAU};

impl Art {
    pub(super) fn ladder(&self, s: &mut Stage, p: Pose) {
        if let Some(goal) = p.ladder {
            let gx = goal.x * s.direction();
            let gy = goal.y;
            let top = (gx, gy - 6.);
            let bottom = (123., -177.);
            if gy < -156. {
                let alpha = if p.act == Gesture::Climb {
                    1.
                } else {
                    (p.age * 4.).min(1.)
                };
                let n = ((bottom.1 - top.1) / 91.).ceil().max(1.) as usize;
                let a = (199. * alpha) as u8;
                let b = (252. * alpha) as u8;
                let r = (bottom.1 - top.1).recip();
                for side in [-1., 1.] {
                    let end = (bottom.0 + side * 17., bottom.1);
                    s.line(&[top, end], 8.7, (54, 39, 68, a));
                    s.line(&[top, end], 4.4, (253, 211, 124, b));
                }
                for i in 0..n {
                    let y = top.1 + i as f32 * 91.;
                    let frac = (y - top.1) * r;
                    let x = top.0 + (bottom.0 - top.0) * frac;
                    s.line(
                        &[(x - 20. * frac, y), (x + 20. * frac, y)],
                        6.3,
                        (247, 215, 158, b),
                    );
                    s.star((x, y), if i == 0 { 22. } else { 11. }, (80, 58, 70, a));
                    s.star((x, y), if i == 0 { 17. } else { 8. }, (255, 234, 149, b));
                }
            }
        }
    }

    pub(super) fn wave(&self, s: &mut Stage, a: f32, sparkles: bool) {
        let shake = 0.012 * (a * 9.).sin();
        s.piece(&self.poses.wave, (292., 1016.), (0., 0.), shake, 0.989);
        let at = rotate((-64., -232.), shake);
        s.piece(
            &self.poses.wave_arm,
            (228., 785.),
            at,
            (a * 11.).sin() * 0.257 - 0.05,
            0.989,
        );
        if sparkles {
            for i in 0..3 {
                let q = (a * 1.1 + i as f32 / 3.).fract();
                let sz = (q * PI).sin();
                s.star(
                    (-167. - q * 32., -257. - q * 134.),
                    sz * 12.,
                    (249, 191, 74, 255),
                );
                s.star(
                    (-167. - q * 32., -257. - q * 134.),
                    sz * 7.4,
                    (255, 248, 189, 255),
                );
            }
        }
    }

    pub(super) fn peek(&self, s: &mut Stage, p: Pose) {
        let a = p.age;
        let t = p.time;
        let show = ease((a * 3.7).min(p.remain * 3.7));
        let y = if p.on_ground { -10. } else { -1. };
        let tilt = 0.041 * (t * 2.92).sin() * show;
        let at = ((t * 2.61).sin() * 12., y - 3.);
        s.piece(
            &self.poses.peek,
            (283., 920.),
            at,
            tilt,
            0.68 * (0.91 + 0.09 * show),
        );
        if p.blink {
            for (x0, y0) in [(218., 824.), (342., 820.)] {
                let k = 0.68 * (0.91 + 0.09 * show);
                s.wink(
                    add(at, rotate(((x0 - 283.) * k, (y0 - 920.) * k), tilt)),
                    52. * k,
                    34. * k,
                    tilt,
                );
            }
        }
    }

    pub(super) fn climb(&self, s: &mut Stage, p: Pose) {
        let a = p.age;
        let q = TAU * p.gait;
        let pos = ((q * 2.).cos() * 5., -251. + 8. * (q * 2.).sin());
        if a < 0.135 || p.remain < 0.54 {
            s.piece(&self.poses.back_climb, (764., 750.), pos, p.tilt, 1.);
        } else {
            let angle = p.tilt - 0.033 * (q * 2.).sin();
            let anchor = |x: f32, y: f32| add(pos, rotate((x - 765., y - 258.), angle));
            let legs = q.cos();
            s.piece(
                &self.poses.climb_parts[2],
                (742., 378.),
                anchor(742., 378.),
                angle + 0.24 * legs,
                1.,
            );
            s.piece(
                &self.poses.climb_parts[3],
                (799., 350.),
                anchor(799., 350.),
                angle - 0.31 * legs,
                1.,
            );
            s.piece(
                &self.poses.climb_parts[0],
                (837., 237.),
                anchor(837., 237.),
                angle + 0.38 * (q - 0.7).sin(),
                1.,
            );
            s.piece(&self.poses.climb, (765., 258.), pos, angle, 1.);
            s.piece(
                &self.poses.climb_parts[1],
                (776., 291.),
                anchor(776., 291.),
                angle - 0.49 * (q - 0.7).sin(),
                1.07,
            );
        }
    }
}
