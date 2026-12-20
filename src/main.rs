//! Native application entry point. The platform-independent crate is `alice_walk`.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod windows;

#[cfg(windows)]
fn main() {
    windows::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!(
        "ALICE Walk requires Windows. The library and offline tests are platform-independent."
    );
    std::process::exit(1);
}
