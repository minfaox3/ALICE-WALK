//! Original illustrated pose sheets. Scale in art space is 500 units per standing height.
//! Use the native art resolution on large displays and filtered cutouts on small overlays.
mod actions;
mod atlas;
mod canvas;
mod edges;
mod effects;
mod gait;
mod rest;

use crate::motion::{Gesture, Pose};
use atlas::{EdgeParts, GaitParts, PoseParts, RestParts, Sheet};
use canvas::Stage;
use tiny_skia::Pixmap;

const NATIVE_THRESHOLD: f32 = 240.;

pub fn harbour() -> Pixmap {
    Pixmap::decode_png(include_bytes!("../../art/Harbour.png")).expect("embedded harbour art")
}

/// Reusable cutouts for a range of display heights. Keep this between frames.
pub struct Art {
    native: bool,
    gait: GaitParts,
    poses: PoseParts,
    edges: EdgeParts,
    rest: RestParts,
}

impl Art {
    pub fn matches(&self, height: f32) -> bool {
        self.native == (height > NATIVE_THRESHOLD)
    }

    pub fn new(height: f32) -> Self {
        let native = height > NATIVE_THRESHOLD;
        let edges = {
            let edges = Sheet::decode(include_bytes!("../../art/Alice-Edges.png"), native);
            let vaults = Sheet::decode(include_bytes!("../../art/Alice-Vault.png"), native);
            EdgeParts::load(&edges, &vaults)
        };
        let standard = Sheet::decode(include_bytes!("../../art/Alice-SD.png"), native);
        let outings = Sheet::decode(include_bytes!("../../art/Alice-Outings.png"), native);
        let motion = Sheet::decode(include_bytes!("../../art/Alice-Motion.png"), native);
        Self {
            native,
            edges,
            poses: PoseParts::load(&standard, &outings, &motion),
            gait: GaitParts::load(&motion, &standard),
            rest: RestParts::load(&outings, &standard),
        }
    }

    /// Draw a pose relative to its contact point in the caller's buffer.
    pub fn render(&self, buf: &mut Pixmap, x: f32, y: f32, p: Pose, sparkles: bool) {
        use Gesture::*;
        let t = p.time;
        let a = p.age;
        let wave = (t * 2.47).sin();
        let slow = (t * 1.87).sin();
        let forward = matches!(
            p.act,
            Idle | Wave | Sit | Read | Sleep | Stretch | Peek | Held | Watch
        );
        let mut s = Stage::new(buf, x, y, p.height, if forward { 1. } else { p.face });
        effects::shadow(&mut s, p.act);
        self.ladder(&mut s, p);
        match p.act {
            Hang | Shimmy => self.traverse(&mut s, p, sparkles),
            Reach | Pull | Kneel => self.over_edge(&mut s, p, sparkles),
            Walk | Run => self.moving(&mut s, p),
            Idle => self.idle(&mut s, p),

            Wave => self.wave(&mut s, a, sparkles),

            Sit | Read | Sleep => self.sitting(&mut s, p),
            Stretch => s.piece(
                &self.poses.yawn,
                (1280., 1003.),
                (0., 0.),
                0.022 * wave,
                0.983 + 0.019 * (a * 3.).sin(),
            ),
            Look => {
                if a < 0.132 && p.remain > 0.2 {
                    s.piece(&self.poses.turn, (777., 502.), (0., 0.), 0., 1.)
                } else {
                    s.piece(
                        &self.poses.crouch,
                        (1234., 989.),
                        (0., 0.),
                        0.022 * slow,
                        0.95 + 0.015 * wave,
                    );
                }
            }

            Peek => self.peek(&mut s, p),

            Watch => s.piece(&self.poses.back, (1246., 502.), (0., 0.), 0.014 * wave, 1.),
            Held => s.piece(
                &self.poses.held,
                (282., 698.),
                (0., -292. + wave * 6.),
                p.tilt + 0.058 * (a * 6.1).sin(),
                1.,
            ),
            Jump => s.piece(&self.poses.leap, (1271., 769.), (0., -248.), p.tilt, 1.),

            Climb => self.climb(&mut s, p),

            Glide => s.piece(
                &self.poses.glide,
                (1293., 213.),
                (0., -318. + wave * 6.),
                p.tilt,
                1.117,
            ),
            Fall => s.piece(
                &self.poses.held,
                (286., 705.),
                (0., -289.),
                p.tilt * p.face,
                1.,
            ),
            Land => s.piece(
                &self.poses.crouch,
                (1234., 989.),
                (0., 0.),
                0.,
                0.955 + 0.037 * (a * 22.).cos(),
            ),
        }
        if sparkles {
            effects::stars(&mut s, p);
        }
    }
}
