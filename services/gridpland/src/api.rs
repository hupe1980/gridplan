//! The desk and the interface for programs.

use crate::planner::{Planner, Unsaved};
use crate::view::Choice;
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use gridplan_service::{PLAIN, journal::NoPage, problem};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

/// Most bytes of a request: far more than any study has.
const MAX_BODY: usize = 1 << 20;
const DESK_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
/// A report brings its own policy; here it runs apart from the desk and cannot call the service.
const REPORT_POLICY: &str = "sandbox allow-scripts allow-downloads; frame-ancestors 'none'";

type Shared = State<Arc<Planner>>;

/// Everything the service answers. Serve it behind [`gridplan_service::Access::guard`].
pub fn router(planner: Arc<Planner>) -> Router {
    Router::new()
        .route("/", get(shell))
        .route("/streets", get(shell))
        .route("/open", get(shell))
        .route("/assumptions", get(shell))
        .route("/street/{file}", get(shell))
        .route("/assets/{file}", get(asset))
        .route("/openapi.json", get(described))
        .route("/api/v1/area", get(area))
        .route("/api/v1/area.csv", get(table))
        .route("/api/v1/streets/{file}", get(street))
        .route("/api/v1/streets/{file}/report", get(report))
        .route("/api/v1/streets/{file}/study", put(save))
        .route("/api/v1/studies", post(follow))
        .route("/api/v1/events", get(events))
        .nest_service("/mcp", gridplan_service::mcp::service(crate::mcp::tools(planner.clone())))
        .fallback(missing)
        .layer(middleware::from_fn(worded))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(planner)
}

async fn shell() -> impl IntoResponse {
    let page = Html(include_str!("../../../web/desk/dist/index.html"));
    (PLAIN, [(header::CONTENT_SECURITY_POLICY, DESK_POLICY)], page)
}

/// A page that does not exist is the desk saying so; anything else is an empty 404.
async fn missing(uri: axum::http::Uri) -> Response {
    let path = uri.path();
    if path.starts_with("/api/") || path.starts_with("/mcp") || path.starts_with("/assets/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    (StatusCode::NOT_FOUND, shell().await).into_response()
}

async fn asset(Path(file): Path<String>) -> Response {
    let (kind, text) = match file.as_str() {
        "desk.js" => ("text/javascript", include_str!("../../../web/desk/dist/assets/desk.js")),
        "desk.css" => ("text/css", include_str!("../../../web/desk/dist/assets/desk.css")),
        "favicon.svg" => ("image/svg+xml", include_str!("../../../web/desk/dist/assets/favicon.svg")),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    (PLAIN, [(header::CONTENT_TYPE, kind)], text).into_response()
}

async fn described() -> impl IntoResponse {
    (PLAIN, [(header::CONTENT_TYPE, "application/json")], include_str!("../openapi.json"))
}

/// Every refusal to a program is a problem document (RFC 9457), also what the framework refuses.
async fn worded(request: Request, next: Next) -> Response {
    let api = request.uri().path().starts_with("/api/");
    let response = next.run(request).await;
    let status = response.status();
    let kind = response.headers().get(header::CONTENT_TYPE);
    let told = kind.is_some_and(|kind| kind.as_bytes().starts_with(b"application/problem+json"));
    if !api || told || !(status.is_client_error() || status.is_server_error()) {
        return response;
    }
    let why = axum::body::to_bytes(response.into_body(), 1 << 12).await.unwrap_or_default();
    let why = String::from_utf8_lossy(&why);
    let why = if why.is_empty() { "the interface has nothing here; see /openapi.json" } else { &*why };
    problem(status, status.canonical_reason().unwrap_or("refused"), why, json!({}))
}

/// Runs what may take long, such as putting an area together, beside the requests of others.
async fn aside<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, Response> {
    tokio::task::spawn_blocking(work).await.map_err(|_| broken())
}

async fn area(State(planner): Shared, Query(choice): Query<Choice>) -> Result<impl IntoResponse, Response> {
    Ok((PLAIN, Json(aside(move || planner.now(&choice)).await?)))
}

async fn table(State(planner): Shared, Query(choice): Query<Choice>) -> Result<impl IntoResponse, Response> {
    let kind = [
        (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
        (header::CONTENT_DISPOSITION, "attachment; filename=\"area.csv\""),
    ];
    // With a byte order mark, spreadsheets read the umlauts.
    Ok((PLAIN, kind, aside(move || format!("\u{feff}{}", choice.table(&planner.area()))).await?))
}

async fn street(State(planner): Shared, Path(file): Path<String>, Query(choice): Query<Choice>) -> Response {
    match aside(move || planner.one(&file, &choice)).await {
        Ok(Some(one)) => (PLAIN, Json(one)).into_response(),
        Ok(None) => unknown(),
        Err(broken) => broken,
    }
}

async fn report(State(planner): Shared, Path(file): Path<String>) -> Response {
    match aside(move || planner.report(&file)).await {
        Ok(Some(page)) => {
            (PLAIN, [(header::CONTENT_SECURITY_POLICY, REPORT_POLICY)], Html(page)).into_response()
        }
        Ok(None) => unknown(),
        Err(broken) => broken,
    }
}

/// Which events.
#[derive(Deserialize)]
struct From {
    cursor: Option<String>,
    limit: Option<usize>,
}

async fn events(State(planner): Shared, Query(from): Query<From>) -> Response {
    // A page may read megabytes from the disk.
    let page = move || planner.journal().page(from.cursor.as_deref(), from.limit.unwrap_or(100));
    match tokio::task::spawn_blocking(page).await {
        Ok(Ok(page)) => (PLAIN, Json(page)).into_response(),
        Ok(Err(NoPage::Cursor)) => {
            let detail = "the events have no such place; start again without a cursor";
            problem(StatusCode::BAD_REQUEST, "unknown cursor", detail, json!({}))
        }
        Ok(Err(NoPage::Unreadable(why))) => {
            eprintln!("events: {why}");
            broken()
        }
        Err(_) => broken(),
    }
}

async fn save(
    State(planner): Shared,
    Path(file): Path<String>,
    headers: HeaderMap,
    text: String,
) -> Response {
    let etag =
        headers.get(header::IF_MATCH).and_then(|v| v.to_str().ok()).map(|v| v.trim_matches('"').to_owned());
    let Some(etag) = etag else {
        let detail = "send If-Match with the etag of the study you changed";
        return problem(StatusCode::PRECONDITION_REQUIRED, "etag missing", detail, json!({}));
    };
    // Reading a grid takes longer than a request may hold up the others.
    let saved = tokio::task::spawn_blocking(move || planner.save(&file, &text, &etag)).await;
    match saved {
        Ok(Ok(etag)) => (PLAIN, Json(json!({ "etag": etag }))).into_response(),
        Ok(Err(why)) => unsaved(why),
        Err(_) => broken(),
    }
}

/// Why nothing was saved.
fn unsaved(why: Unsaved) -> Response {
    match why {
        Unsaved::Unknown => unknown(),
        Unsaved::ReadOnly => {
            problem(StatusCode::FORBIDDEN, "read-only", "this service saves no studies", json!({}))
        }
        Unsaved::Changed => {
            let detail = "the study was changed since you read it; nothing was saved";
            problem(StatusCode::PRECONDITION_FAILED, "changed meanwhile", detail, json!({}))
        }
        Unsaved::Refused(problems) => {
            let detail = "the study is not accepted; nothing was saved";
            problem(
                StatusCode::UNPROCESSABLE_ENTITY,
                "study refused",
                detail,
                json!({ "problems": problems }),
            )
        }
    }
}

/// Which study the new ones follow.
#[derive(Deserialize)]
struct Like {
    like: String,
}

async fn follow(State(planner): Shared, Json(Like { like }): Json<Like>) -> Response {
    match tokio::task::spawn_blocking(move || planner.follow(&like)).await {
        Ok(Ok((written, refused))) => {
            (PLAIN, Json(json!({ "written": written, "refused": refused }))).into_response()
        }
        Ok(Err(why)) => unsaved(why),
        Err(_) => broken(),
    }
}

fn unknown() -> Response {
    problem(
        StatusCode::NOT_FOUND,
        "unknown",
        "the folder has no such study, or no answer to it yet",
        json!({}),
    )
}

fn broken() -> Response {
    let detail = "see the log of the service";
    problem(StatusCode::INTERNAL_SERVER_ERROR, "failed", detail, json!({}))
}
