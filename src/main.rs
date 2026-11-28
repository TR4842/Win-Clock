#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod config;

#[cfg(windows)]
mod windows_app;

#[cfg(windows)]
fn main() {
    windows_app::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Win Clock is a native Windows application. Build it on Windows with `cargo build --release`.");
}
