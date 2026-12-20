//! Walking and running cycles with separate contact and return phases.
use super::{
    Art,
    canvas::{Stage, add, rotate},
};
use crate::motion::{Gesture, Pose, ease};
use std::f32::consts::{PI, TAU};

impl Art {
    fn leg(&self, s: &mut Stage, near: bool, phase: f32, run: bool, bob: f32) {
        // Constant horizontal world speed during contact; cubic return while airborne.
        let duty = if run { 0.31 } else { 0.56 };
        let span = if run { 578. } else { 342. };
        let half = span * duty * 0.5;
        let off = if near { -5.5 } else { 5.5 };
        let (x, y, pitch) = if phase < duty {
            let t = phase / duty;
            (half - span * phase, -36., -0.085 * (t * PI).cos())
        } else {
            let t = (phase - duty) / (1. - duty);
            let arc = (t * PI).sin();
            let flex = if run { 1.18 } else { 0.44 };
            let drag = if run { 49. } else { 16. };
            let lift = if run { 73. } else { 37. };
            (
                -half + half * 2. * ease(t) - drag * (TAU * t).sin() * arc,
                -36. - arc * lift * (1. + 0.27 * (TAU * t).sin()),
                flex * arc * (TAU * (t - 0.18)).cos() + 0.09 * (PI * t).cos(),
            )
        };
        let hip = (off * 1.6 + if run { -14. } else { 0. }, -132. + bob);
        let ankle = (x + off, y);
        let dx = ankle.0 - hip.0;
        let dy = ankle.1 - hip.1;
        let r = dx.hypot(dy).max(1.);
        let bend = (71.0_f32.powi(2) - (r * 0.5).powi(2))
            .max(0.)
            .sqrt()
            .min(55.);
        let knee = (
            (hip.0 + ankle.0) * 0.5 + dy / r * bend,
            (hip.1 + ankle.1) * 0.5 - dx / r * bend,
        );
        s.line(&[hip, knee, ankle], 42.5, (27, 21, 44, 255));
        s.line(
            &[hip, knee, ankle],
            37.,
            if near {
                (74, 63, 91, 255)
            } else {
                (54, 46, 70, 255)
            },
        );
        s.line(
            &[(knee.0 + 5., knee.1), (ankle.0 + 6., ankle.1)],
            12.,
            if near {
                (88, 76, 105, 175)
            } else {
                (77, 66, 90, 156)
            },
        );
        s.piece(&self.gait.boot, (750., 466.), ankle, pitch, 1.);
    }
    pub(super) fn moving(&self, s: &mut Stage, p: Pose) {
        let run = p.act == Gesture::Run;
        let wave = TAU * p.gait;
        let pulse = (wave * 2. - if run { 1.95 } else { 3.15 }).cos();
        let bob = if run {
            pulse * 12. - 6.
        } else {
            pulse * 5. - 3.
        };
        let arm = (wave + if run { 0.62 } else { -0.02 }).cos() * if run { 1.22 } else { 0.83 };
        let fwd = if run { 14. } else { 0. };
        let arm_pos = (fwd + 36., -186. + bob);
        s.piece(
            &self.gait.sleeve,
            (235., 335.),
            arm_pos,
            -0.55 - arm - 0.19,
            1.19,
        );
        self.leg(s, false, (p.gait + 0.5).fract(), run, bob);
        self.leg(s, true, p.gait, run, bob);
        let lean = wave.sin() * 0.024;
        if run {
            s.piece(
                &self.gait.fast_body,
                (772., 401.),
                (-3., -88. + bob),
                lean,
                1.,
            );
            s.piece(
                &self.gait.sleeve,
                (235., 335.),
                (0., -190. + bob),
                arm - 0.57,
                1.28,
            );
            s.piece(
                &self.gait.fast_cape,
                (801., 275.),
                (27., -215. + bob),
                -0.021 + 0.052 * (wave * 2. - 1.6).sin(),
                1.,
            );
            let (sprite, pivot) = if p.gait < 0.5 {
                (&self.gait.fast_head, (806., 263.))
            } else {
                (&self.gait.fast_head2, (1324., 263.))
            };
            let tilt = -0.012 + 0.049 * (wave * 2. - 1.1).sin();
            s.piece(
                sprite,
                pivot,
                (34. - lean * 100., -223. + bob * 0.82),
                tilt,
                1.,
            );
        } else {
            s.piece(&self.gait.body, (273., 408.), (0., -89. + bob), lean, 1.);
            s.piece(
                &self.gait.sleeve,
                (235., 335.),
                (-19., -194. + bob),
                arm - 0.54,
                1.19,
            );
            s.piece(
                &self.gait.shoulder,
                (274., 293.),
                (1., -204. + bob),
                lean + 0.028 * wave.sin(),
                1.,
            );
            let tilt = 0.034 * (wave * 2. - 0.7).sin();
            let at = (26. - lean * 104., -237. + bob * 0.83);
            s.piece(&self.gait.head, (302., 255.), at, tilt, 1.);
            if p.blink {
                s.wink(add(at, rotate((33., -63.), tilt)), 27., 23., tilt - 0.24)
            }
        }
    }
}
