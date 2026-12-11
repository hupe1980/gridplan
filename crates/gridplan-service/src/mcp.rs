//! Tools for agents over HTTP.

use rmcp::ServerHandler;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use std::sync::Arc;

/// These tools without sessions, to be mounted behind [`crate::access`], which checks host and
/// origin before.
pub fn service<S>(tools: S) -> StreamableHttpService<S, NeverSessionManager>
where
    S: ServerHandler + Clone + Sync,
{
    let config = StreamableHttpServerConfig::default()
        .with_json_response(true)
        .with_legacy_session_mode(false)
        .disable_allowed_hosts()
        .disable_allowed_origins();
    StreamableHttpService::new(move || Ok(tools.clone()), Arc::new(NeverSessionManager::default()), config)
}
