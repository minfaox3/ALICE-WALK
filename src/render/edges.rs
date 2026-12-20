//! Hanging, shimmying along a rim and pulling up onto the next ledge.
use super::{
    Art,
    canvas::{Stage, add, rotate},
};
use crate::motion::{Gesture, Pose, ease};
use std::f32::consts::{PI, TAU};

impl Art {
    /// Two alternating grips on the lip. The lower half pivots separately at
    /// the waist. One wrist carries the weight while the opposite hand reaches.
    pub(super) fn traverse(&self, s: &mut Stage, p: Pose, stars: bool) {
        let f = p.gait;
        let phase = f * TAU;
        let walking = p.act == Gesture::Shimmy;
        // The two drawn hand spans are 146 and 228 units. Advancing the feet
        // 82 units per cycle locks the supporting fist in screen coordinates.
        let (i, pivot, waist, x, span, angle) = if !walking {
            (0, (282., 63.), (286., 304.), 0., 91., 0.)
        } else if !(0.08..0.92).contains(&f) {
            (
                2,
                (1261., 63.),
                (1262., 308.),
                (f.round() - f) * 82.,
                73.,
                0.,
            )
        } else if f < 0.42 {
            (
                3,
                (190., 63.),
                (291., 300.),
                -73. - f * 82.,
                0.,
                -0.112 * ((f - 0.08) * PI / 0.34).sin(),
            )
        } else if f < 0.58 {
            (1, (767., 63.), (761., 302.), (0.5 - f) * 82., 114., 0.)
        } else {
            (
                4,
                (855., 63.),
                (756., 300.),
                155. - f * 82.,
                0.,
                0.091 * ((f - 0.58) * PI / 0.34).sin(),
            )
        };
        let anchor = (x, -500. + p.rail);
        let mut hip = add(
            anchor,
            rotate((waist.0 - pivot.0, waist.1 - pivot.1), angle),
        );
        if !walking {
            hip.0 += (p.time * 2.6).sin() * 5.;
            hip.1 += (p.time * 2.2).cos() * 2.;
        }
        // At the screen boundary golden grips keep the curl in view. Only
        // the wrist that is currently carrying weight gets a support.
        if p.rail > 6. {
            for dir in [-1., 1.] {
                if dir > 0. && span == 0. {
                    break;
                }
                let hand = add(anchor, (dir * span, 0.));
                let top = (hand.0, -497.);
                s.line(&[top, hand], 12., (42, 31, 50, 255));
                s.line(&[top, hand], 7., (243, 181, 80, 255));
                s.line(
                    &[(hand.0 - 10., -497.), (hand.0 + 10., -497.)],
                    6.,
                    (254, 225, 159, 255),
                );
                if stars {
                    s.star((hand.0, -482.), 10., (255, 239, 178, 255));
                }
            }
        }
        let lag = if walking {
            0.136 * (phase - 0.76).sin()
        } else {
            0.086 * (p.time * 2.42 - 0.63).sin()
        };
        s.piece(&self.edges.hang_bottom[i], waist, hip, angle + lag, 1.);
        s.piece(&self.edges.hang_top[i], pivot, anchor, angle, 1.);
        if i == 0 && p.blink {
            for x in [253., 326.] {
                s.wink(add(anchor, (x - pivot.0, 164. - pivot.1)), 26.5, 20.8, 0.);
            }
        }
    }
    pub(super) fn over_edge(&self, s: &mut Stage, p: Pose, stars: bool) {
        let t = p.progress;
        let hand = p.hand.map(|h| (h.x, h.y));
        match p.act {
            Gesture::Reach if (p.same_edge && t < 0.204) || hand.is_none() => {
                let hold = hand.unwrap_or((0., -500. + p.rail));
                s.piece(&self.edges.vault[3], (1260., 63.), hold, 0., 1.);
            }
            Gesture::Reach => {
                let v = hand.unwrap();
                let k = ease((t - 0.13) / 0.12);
                let wrist = (138. + (v.0 - 138.) * k, -354. + (v.1 + 354.) * k);
                s.piece(&self.edges.vault[0], (404., 632.), wrist, p.tilt, 1.);
            }
            Gesture::Pull if t < 0.526 => {
                let hold = hand.unwrap_or((92., -270.));
                s.piece(
                    &self.edges.vault[1],
                    (853., 689.),
                    hold,
                    p.tilt.min(0.24),
                    1.,
                );
            }
            Gesture::Pull if t < 0.627 => {
                let hold = hand.unwrap_or((68., -160.));
                s.piece(
                    &self.edges.vault[4],
                    (310., 838.),
                    hold,
                    -0.055 + 0.10 * ease((t - 0.53) / 0.1),
                    1.,
                );
            }
            Gesture::Pull => {
                let hold = hand.unwrap_or((52., -96.));
                s.piece(
                    &self.edges.vault[5],
                    (807., 836.),
                    hold,
                    0.06 * ease((t - 0.627) / 0.092),
                    1.,
                );
            }
            Gesture::Kneel if t < 0.867 => {
                let hold = hand.unwrap_or((0., 0.));
                let z = ease((t - 0.71) / 0.16);
                s.piece(
                    &self.edges.vault[2],
                    (1260., 902.),
                    (hold.0 - 19. + z * 19., hold.1 - 2.),
                    -0.038 * z,
                    1.,
                );
            }
            Gesture::Kneel => {
                let hold = hand.unwrap_or((0., 0.));
                let z = ease((t - 0.867) / 0.133);
                s.piece(
                    &self.edges.vault[6],
                    (1253., 910.),
                    (hold.0 + z * 9., hold.1 - 1.),
                    -0.042 * z,
                    1.,
                );
            }
            _ => {}
        }
        if stars && let Some(hand) = hand {
            let k = (1. - (t - 0.29).abs() / 0.12).max(0.);
            if k > 0. {
                s.star((hand.0 + 15., hand.1 - 18.), k * 18., (254, 216, 119, 254))
            }
        }
    }
}
