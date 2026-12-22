//! Why something is not done. The client recognises the reasons: they do not change.

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    pub code: u16,
    pub reason: String,
    /// Seconds until it is worth trying again.
    pub wait: u64,
}

pub type Answer<T> = Result<T, Refusal>;

pub fn refuse<T>(code: u16, reason: &str) -> Answer<T> {
    refuse_for(code, reason, 0)
}

pub fn refuse_for<T>(code: u16, reason: &str, wait: u64) -> Answer<T> {
    Err(Refusal {
        code,
        reason: reason.into(),
        wait,
    })
}

/// Something of ours: the details stay in the journal.
fn broken(error: &dyn std::fmt::Display) -> Refusal {
    crate::journal::write("ERROR", "error", &[("causa", json!(error.to_string()))]);
    Refusal {
        code: 500,
        reason: "error del servidor".into(),
        wait: 0,
    }
}

impl From<rusqlite::Error> for Refusal {
    fn from(error: rusqlite::Error) -> Self {
        broken(&error)
    }
}

impl From<std::io::Error> for Refusal {
    fn from(error: std::io::Error) -> Self {
        broken(&error)
    }
}

impl From<tokio::task::JoinError> for Refusal {
    fn from(error: tokio::task::JoinError) -> Self {
        broken(&error)
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let body = Json(json!({ "error": self.reason, "espera": self.wait }));
        let mut response = (status, body).into_response();
        if self.wait > 0 {
            let headers = response.headers_mut();
            headers.insert(header::RETRY_AFTER, HeaderValue::from(self.wait));
        }
        // For the journal.
        response.extensions_mut().insert(self);
        response
    }
}
