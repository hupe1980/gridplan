//! A service of one's own beside gridplan: it counts visits, says so in events, and is protected,
//! probed and stopped like `gridpland`.
//!
//! ```sh
//! cargo run -p gridplan-service --example own_service
//! curl http://127.0.0.1:8091/visit && curl http://127.0.0.1:8091/events
//! curl http://127.0.0.1:9465/readyz
//! ```

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use gridplan_service::ops::{self, Health};
use gridplan_service::{Access, Journal, Token, problem, secret::secret, stopped};
use serde_json::json;
use std::sync::Arc;

type Shared = State<Arc<Journal>>;

async fn visit(State(journal): Shared) -> Response {
    let now = jiff::Timestamp::now();
    let event = json!({
        "specversion": "1.0", "type": "com.example.visited", "source": "https://example.com/visits",
        "id": now.as_nanosecond().to_string(), "time": now.to_string(), "data": {},
    });
    match journal.append(&event) {
        Ok(()) => "thank you\n".into_response(),
        Err(e) => problem(StatusCode::INTERNAL_SERVER_ERROR, "not noted", &e.to_string(), json!({})),
    }
}

async fn events(State(journal): Shared) -> Response {
    match journal.page(None, 100) {
        Ok(page) => Json(page).into_response(),
        Err(e) => problem(StatusCode::INTERNAL_SERVER_ERROR, "unreadable", &format!("{e:?}"), json!({})),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let journal = Arc::new(Journal::open(&std::env::temp_dir().join("visits.jsonl"))?);
    let routes = Router::new().route("/visit", get(visit)).route("/events", get(events));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8091").await?;
    let token = secret("OWN_TOKEN")?.map(|token| Token::new(&token));
    let access = Access::new(listener.local_addr()?, None, token)?;

    let probes = tokio::net::TcpListener::bind("127.0.0.1:9465").await?;
    let health = ops::router("own", env!("CARGO_PKG_VERSION"), Health::default);
    tokio::spawn(async move { axum::serve(probes, health).await });

    println!("http://{}/visit", listener.local_addr()?);
    let serving = axum::serve(listener, access.guard(routes.with_state(journal)));
    Ok(serving.with_graceful_shutdown(stopped()).await?)
}
