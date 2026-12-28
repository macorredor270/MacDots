//! Shell daemon: one JSON request per line on stdin, one JSON event per line on stdout.

mod admin;
mod bus;
mod chat;
mod desktop;
mod diagnostics;
mod equalizer;
mod files;
mod hyprland;
mod magick;
mod metrics;
mod monitors;
mod network;
mod performance;
mod processes;
mod reports;
mod settings;
mod startup;
mod theme;
mod updates;
mod wallpapers;
mod welcome;

use std::{env, io, thread};

use macdots_proto::message::Event;

/// Runs until the shell closes stdin, so it never outlives it.
fn main() -> io::Result<()> {
    // The lock screen only asks: the desktop is already as it should be.
    if env::args().any(|argument| argument == "--quiet") {
        if env::args().any(|argument| argument == "--metrics") {
            bus::start_metrics()?;
        }
        return bus::answer_requests(io::stdin().lock());
    }
    bus::start_metrics()?;
    for result in [
        settings::start(),
        monitors::apply_saved(),
        desktop::launcher::pin(),
    ] {
        if let Err(message) = result {
            bus::send(&Event::Error { message })?;
        }
    }
    // Nobody waits for it, and it only works when the picture is not the current one.
    thread::spawn(|| {
        if let Err(error) = wallpapers::lock::refresh() {
            eprintln!("macd: {error}");
        }
    });
    chat::start();
    bus::answer_requests(io::stdin().lock())
}
