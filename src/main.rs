#![cfg_attr(not(windows), allow(dead_code))]
#![cfg_attr(windows, windows_subsystem = "windows")]
mod art;
mod model;
mod ui;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    unsafe { win::run() }
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Halo runs on Windows 10/11 x64. Run cargo test for platform-independent tests.")
}
