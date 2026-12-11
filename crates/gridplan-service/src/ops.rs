//! Probes and metrics for whoever runs the service, on an address of their own.

use axum::Router;
use axum::http::{StatusCode, header};
use axum::routing::get;
use std::fmt::Write;
use std::sync::Arc;

/// What the service says about itself.
#[derive(Clone, Debug, Default)]
pub struct Health {
    /// Why it is not ready, if it is not.
    pub trouble: Option<String>,
    /// Numbers that go up and down: name, meaning, value.
    pub gauges: Vec<(&'static str, &'static str, f64)>,
}

/// `/livez`, `/readyz` and `/metrics` (`OpenMetrics`). Metric names start with `prefix`.
pub fn router(
    prefix: &'static str,
    version: &'static str,
    health: impl Fn() -> Health + Send + Sync + 'static,
) -> Router {
    let health = Arc::new(health);
    let numbers = health.clone();
    let ready = async move || match health().trouble {
        None => (StatusCode::OK, "ready\n".to_owned()),
        Some(trouble) => (StatusCode::SERVICE_UNAVAILABLE, format!("not ready: {trouble}\n")),
    };
    let metrics = async move || {
        let kind = "application/openmetrics-text; version=1.0.0; charset=utf-8";
        ([(header::CONTENT_TYPE, kind)], exposition(prefix, version, &numbers()))
    };
    Router::new()
        .route("/livez", get(async || "ok\n"))
        .route("/readyz", get(ready))
        .route("/metrics", get(metrics))
}

fn exposition(prefix: &str, version: &str, health: &Health) -> String {
    let mut text = format!("# TYPE {prefix}_build info\n{prefix}_build_info{{version=\"{version}\"}} 1\n");
    let ready =
        ("ready", "Whether the service can do its work", f64::from(u8::from(health.trouble.is_none())));
    for (name, meaning, value) in std::iter::once(&ready).chain(&health.gauges) {
        let name = format!("{prefix}_{name}");
        let _ = write!(text, "# HELP {name} {meaning}.\n# TYPE {name} gauge\n{name} {value}\n");
    }
    text + "# EOF\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_are_open_metrics() {
        let health = Health { trouble: None, gauges: vec![("streets", "Streets in the folder", 12.0)] };
        let text = exposition("gridplan", "0.1.0", &health);
        assert_eq!(
            text,
            "# TYPE gridplan_build info\ngridplan_build_info{version=\"0.1.0\"} 1\n\
             # HELP gridplan_ready Whether the service can do its work.\n# TYPE gridplan_ready gauge\ngridplan_ready 1\n\
             # HELP gridplan_streets Streets in the folder.\n# TYPE gridplan_streets gauge\ngridplan_streets 12\n# EOF\n"
        );
    }
}
