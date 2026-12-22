//! HTTP contract between the chat client and the community server.

use serde::{Deserialize, Serialize};

/// Same route as the 1.x server.
pub const HEALTH: &str = "/salud";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Health {
    pub ok: bool,
}
