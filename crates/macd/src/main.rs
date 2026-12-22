//! Shell daemon: one JSON request per line on stdin, one JSON event per line on stdout.

mod bus;
mod chat;
mod desktop;
mod metrics;
mod processes;
mod settings;
mod theme;
mod updates;
mod wallpapers;

use std::io;

/// Runs until the shell closes stdin, so it never outlives it.
fn main() -> io::Result<()> {
    bus::start_metrics()?;
    bus::answer_requests(io::stdin().lock())
}
