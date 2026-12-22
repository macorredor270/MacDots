//! `mac askpass` asks the shell for a password: one JSON line each way over a Unix socket.

use serde::{Deserialize, Serialize};

/// Inside `$XDG_RUNTIME_DIR`, which only its owner can open.
pub const SOCKET: &str = "macdots-askpass.sock";

#[derive(Serialize, Deserialize)]
pub struct Question {
    pub message: String,
}

#[derive(Serialize, Deserialize)]
pub struct Answer {
    /// `None` when the person cancels.
    pub password: Option<String>,
}
