//! Idle, sitting, reading and sleeping poses.
use super::{
    Art,
    canvas::{Stage, add, rotate},
};
use crate::motion::{Gesture, Pose};
use std::f32::consts::PI;

impl Art {
    pub(super) fn idle(&self, s: &mut Stage, p: Pose) {
        let t = p.time;
        let breath = (t * 2.38).sin();
        let tilt = 0.049 * (t * 1.59).sin() + 0.022 * (t * 3.1).cos();
        let at = (tilt * 28., -243. + breath * 3.);
        s.piece(&self.poses.front_base, (291., 503.), (0., 0.), 0., 1.);
        s.piece(&self.poses.front_head, (291., 262.), at, tilt, 1.);
        if p.blink {
            s.wink(add(at, rotate((-48., -61.), tilt)), 32.8, 23.5, tilt - 0.08);
            s.wink(add(at, rotate((49.5, -62.), tilt)), 32.5, 23.5, tilt + 0.08);
        }
        if p.wink {
            let pin = add(at, rotate((78., -152.), tilt));
            s.star(
                add(pin, (-21., -15.)),
                6. + (6. * t).sin() * 4.,
                (255, 252, 212, 245),
            );
        }
    }
    pub(super) fn sitting(&self, s: &mut Stage, p: Pose) {
        let sleep = p.act == Gesture::Sleep;
        let book = p.act == Gesture::Read;
        let t = p.time;
        let (pair, boots, mid, neck, pins, edge, base_y) = if sleep {
            (
                &self.rest.sleeping,
                &self.rest.nap_boot,
                763.,
                (771., 795.),
                [(740., 924.), (794., 924.)],
                944.,
                1013.,
            )
        } else if book {
            (
                &self.rest.reading,
                &self.rest.book_boot,
                765.,
                (775., 769.),
                [(740., 909.), (795., 909.)],
                923.,
                1009.,
            )
        } else {
            (
                &self.rest.seated,
                &self.rest.sit_boot,
                298.,
                (296., 271.),
                [(274., 400.), (317., 400.)],
                407.,
                503.,
            )
        };
        let y = if p.on_ground { base_y } else { edge };
        let breath = (t * if sleep { 1.65 } else { 2.18 }).sin();
        let tilt = if sleep {
            0.085 * (t * 1.42).sin()
        } else if book {
            0.044 * (t * 1.8).sin()
        } else {
            0.054 * (t * 2.03).sin()
        };
        let at = (neck.0 - mid, neck.1 - y + breath * 2.);
        let swing = if sleep {
            0.028
        } else if book {
            0.111
        } else {
            0.215
        };
        s.piece(&pair[1], (mid, y), (0., 0.), 0., 1.);
        for i in 0..2 {
            let sign = if i == 0 { 1. } else { -1. };
            let wave = t * if book { 3.12 } else { 4.17 };
            let motion = swing * (wave.cos() * sign + (0.83 * wave).sin() * 0.32);
            s.piece(
                &boots[i],
                pins[i],
                (pins[i].0 - mid, pins[i].1 - y),
                motion,
                1.,
            );
        }
        s.piece(&pair[0], neck, at, tilt, 1.);
        if p.blink && !sleep {
            let eyes = if book {
                [(729., 724.), (816., 714.)]
            } else {
                [(246., 214.), (337., 201.)]
            };
            for (x, ey) in eyes {
                let pos = add(at, rotate((x - neck.0, ey - neck.1), tilt));
                s.wink(pos, if book { 34.5 } else { 36. }, 24., tilt - 0.13);
            }
        }
        if sleep {
            for i in 0..2 {
                let q = (t * 0.36 + i as f32 * 0.4).fract();
                let k = (q * PI).sin();
                let x = 143. + 22. * q;
                let z = -314. - 85. * q;
                let pts = [
                    (x, z),
                    (x + 23. * k, z - 3.),
                    (x + 3., z + 23. * k),
                    (x + 27. * k, z + 20. * k),
                ];
                s.line(&pts, 11., (26, 39, 77, (198. * k) as u8));
                s.line(&pts, 6., (252, 235, 183, (255. * k) as u8));
            }
        } else if book {
            let k = (t * 2.72).sin().max(0.);
            s.star((75., 824. - y), k * 12., (255, 247, 201, 241));
        }
    }
}
