//! What a service beside gridplan needs, and what `gridpland` is built on:
//!
//! - [`access`]: known hosts, the own origin and a token, on this machine only unless decided otherwise
//! - [`secret`]: a secret from the environment or from a file
//! - [`ops`]: `/livez`, `/readyz` and `/metrics` on an address of their own
//! - [`journal`]: events in a file, read in pages
//! - [`problem()`]: refusals after RFC 9457
//! - [`stopped`]: waits for Ctrl-C or SIGTERM
//! - `mcp` (a feature): tools over HTTP without sessions
//!
//! It knows nothing of streets. `examples/own_service.rs` is a whole service on it.
#![forbid(unsafe_code)]

pub mod access;
pub mod journal;
#[cfg(feature = "mcp")]
pub mod mcp;
pub mod ops;
pub mod secret;

pub use access::{Access, Token};
pub use journal::Journal;

use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

/// Headers of every answer: nothing is kept, guessed or passed on.
pub const PLAIN: [(header::HeaderName, &str); 3] = [
    (header::CACHE_CONTROL, "no-store"),
    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (header::REFERRER_POLICY, "no-referrer"),
];

/// A refusal as RFC 9457 describes it. `more` is an object whose fields are added.
pub fn problem(status: StatusCode, title: &str, detail: &str, more: serde_json::Value) -> Response {
    let mut body = serde_json::json!({ "title": title, "status": status.as_u16(), "detail": detail });
    if let (Some(body), serde_json::Value::Object(more)) = (body.as_object_mut(), more) {
        body.extend(more);
    }
    (status, PLAIN, [(header::CONTENT_TYPE, "application/problem+json")], body.to_string()).into_response()
}

/// Waits until the program is asked to stop.
pub async fn stopped() {
    let interrupted = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut ended) = signal(SignalKind::terminate()) {
            tokio::select! { _ = interrupted => {}, _ = ended.recv() => {} }
            return;
        }
    }
    let _ = interrupted.await;
}
