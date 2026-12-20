//! Win32 host. Only this binary queries real windows and owns OS resources.
mod desktop;
#[cfg(feature = "lab")]
mod lab;
mod layer;
mod runtime;
mod settings;
mod tray;
mod ui;

pub(crate) use runtime::run;

const MASCOT_CLASS: &str = "AliceWalk.Mascot.v1";
const GARDEN_CLASS: &str = "AliceWalk.Garden.v1";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
