//! Shadow and optional star trails, shared across poses.
use super::canvas::Stage;
use crate::motion::{Gesture, Pose};
use std::f32::consts::PI;

pub(super) fn shadow(s: &mut Stage, action: Gesture) {
    use Gesture::*;
    let seat = matches!(action, Sit | Read | Sleep);
    if matches!(
        action,
        Idle | Watch | Wave | Walk | Run | Look | Land | Stretch
    ) || seat
    {
        let w = if seat { 102. } else { 72. };
        s.oval((0., -2.), w * 1.08, 6., (25, 23, 48, 39));
        s.oval((0., -2.7), w * 0.76, 4., (25, 26, 45, 60));
    }
}

pub(super) fn stars(s: &mut Stage, p: Pose) {
    use Gesture::*;
    let t = p.time;
    if p.energy > 0.01 {
        let e = p.energy;
        for i in 0..5 {
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let pos = (
                sign * (71. + (1. - e) * (72. + (i * 13) as f32)),
                -11. - (1. - e) * (55. + ((i * 113) % 158) as f32),
            );
            s.star(
                pos,
                e * (12. + i as f32 * 1.9),
                (149, 103, 43, (226. * e.sqrt()) as _),
            );
            s.star(
                pos,
                e * (9. + i as f32 * 1.33),
                (255, 234, 135, (255. * e.sqrt()) as _),
            );
        }
    }
    if matches!(p.act, Run | Glide | Jump) {
        for i in 0..3 {
            let q = (1.82 * t + i as f32 / 3.).fract();
            let sz = (q * PI).sin();
            let x = -142. - q * (103. + i as f32 * 15.);
            let y = if p.act == Run {
                -45. - q * 52.
            } else {
                -132. - (q * 7. + i as f32).sin() * 35.
            };
            s.star((x, y), sz * 9.5, (45, 99, 144, 186));
            s.star((x, y), sz * 6.6, (193, 255, 250, 229));
        }
    }
}
