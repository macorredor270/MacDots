//! Shell daemon: one JSON request per line on stdin, one JSON event per line on stdout.

mod bus;
mod chat;
mod desktop;
mod equalizer;
mod files;
mod hyprland;
mod metrics;
mod monitors;
mod network;
mod processes;
mod settings;
mod theme;
mod updates;
mod wallpapers;

use std::io;

use macdots_proto::message::Event;

/// Runs until the shell closes stdin, so it never outlives it.
fn main() -> io::Result<()> {
    bus::start_metrics()?;
    for result in [settings::start(), monitors::apply_saved()] {
        if let Err(message) = result {
            bus::send(&Event::Error { message })?;
        }
    }
    bus::answer_requests(io::stdin().lock())
}
