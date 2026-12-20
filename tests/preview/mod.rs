//! Off-screen postcard demonstration. Only generated pixels and our own artwork are used.
//! This module is a developer test; no recording or encoder is present in the release program.
use crate::fixtures::proof_dir as dir;
use alice_walk::{
    motion::{Alice, Gesture, Request, Tour},
    render::Art,
    world::*,
};
use std::{
    io::Write,
    mem::{size_of, zeroed},
    process::{Command, Stdio},
    ptr::null_mut,
};
use tiny_skia::{
    FillRule, FilterQuality, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Transform,
};
use windows_sys::Win32::Graphics::Gdi::*;

const W: u32 = 1600;
const H: u32 = 900;
const HEIGHT: f32 = 171.;
const FPS: usize = 30;
const SECONDS: usize = 39;

mod backdrop;
mod drawing;
mod export;
mod intro;
mod tour;

use backdrop::backdrop;
use drawing::{fill, round, star, strip, type_run};
use intro::introduction;
use tour::{performance, steps};
