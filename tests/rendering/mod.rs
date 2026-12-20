use crate::fixtures::proof_dir as dir;
use alice_walk::{
    motion::{Gesture::*, Pose},
    render::Art,
};
use tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

mod edges;
mod frames;
mod icon;
