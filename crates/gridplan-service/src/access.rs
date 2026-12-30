//! Who may call: known hosts, the service's own origin, and the token where there is one.

use crate::problem;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;
use subtle::ConstantTimeEq;

/// A token, kept as its digest so that it can neither be printed nor guessed by timing.
#[derive(Clone)]
pub struct Token([u8; 32]);

impl Token {
    /// The token of this text.
    pub fn new(text: &str) -> Token {
        Token(Sha256::digest(text.as_bytes()).into())
    }

    fn is(&self, candidate: &str) -> bool {
        self.0.ct_eq(&Token::new(candidate).0).into()
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(…)")
    }
}

/// What a request has to show.
#[derive(Clone, Debug)]
pub struct Access {
    origins: Vec<String>,
    token: Option<Token>,
}

impl Access {
    /// Access to a service at this address and, behind a proxy, at `origin`.
    ///
    /// # Errors
    /// An address beyond this machine without a token and an origin, or an origin that is none.
    pub fn new(at: SocketAddr, origin: Option<&str>, token: Option<Token>) -> Result<Access, String> {
        let mut origins = Vec::new();
        if at.ip().is_loopback() {
            let names = [at.ip().to_string(), "localhost".into(), "[::1]".into()];
            origins.extend(names.iter().map(|name| format!("http://{name}:{}", at.port())));
        } else if token.is_none() || origin.is_none() {
            return Err(format!(
                "{} can be reached from other machines: that needs a token and the address under which the service is opened",
                at.ip()
            ));
        }
        if let Some(origin) = origin {
            let host = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://"));
            if host.is_none_or(|h| h.is_empty() || h.contains(['/', '?', '#', '@', ' '])) {
                return Err("an origin is a scheme and a host, such as https://plan.example".into());
            }
            origins.push(origin.to_lowercase());
        }
        Ok(Access { origins, token })
    }

    /// The routes, behind this access.
    pub fn guard(self, routes: Router) -> Router {
        routes.layer(axum::middleware::from_fn_with_state(Arc::new(self), gate))
    }

    /// Why a request is refused.
    fn refusal(&self, headers: &HeaderMap) -> Option<Response> {
        let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
        let host = text(header::HOST).unwrap_or_default().to_lowercase();
        let known = |origin: &String| origin.split_once("://").is_some_and(|(_, at)| at == host);
        if !self.origins.iter().any(known) {
            return Some(problem(
                StatusCode::FORBIDDEN,
                "unknown host",
                "the service is not known under this address; see --origin",
                json!({}),
            ));
        }
        let foreign = |origin: &str| !self.origins.iter().any(|own| own == origin);
        if headers.contains_key(header::ORIGIN) && text(header::ORIGIN).is_none_or(foreign) {
            return Some(problem(
                StatusCode::FORBIDDEN,
                "foreign origin",
                "a page of another origin may not call the service",
                json!({}),
            ));
        }
        let wanted = self.token.as_ref()?;
        let given = text(header::AUTHORIZATION).unwrap_or_default();
        // A browser asks for a name and a password; the name does not matter.
        let basic = given.strip_prefix("Basic ").and_then(|v| STANDARD.decode(v).ok());
        let basic = basic.and_then(|v| String::from_utf8(v).ok());
        let password = basic.as_deref().and_then(|v| Some(v.split_once(':')?.1));
        if given.strip_prefix("Bearer ").or(password).is_some_and(|candidate| wanted.is(candidate)) {
            return None;
        }
        let ask = [(header::WWW_AUTHENTICATE, "Basic realm=\"gridplan\", charset=\"UTF-8\"")];
        Some(
            (
                ask,
                problem(StatusCode::UNAUTHORIZED, "token needed", "send the token of the service", json!({})),
            )
                .into_response(),
        )
    }
}

async fn gate(State(access): State<Arc<Access>>, request: Request, next: Next) -> Response {
    match access.refusal(request.headers()) {
        Some(refused) => refused,
        None => next.run(request).await,
    }
}
