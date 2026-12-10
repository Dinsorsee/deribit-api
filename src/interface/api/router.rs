use axum::{extract::MatchedPath, http::Request, routing::get, Router};
use tower_http::trace::TraceLayer;

use super::handlers::{health::health_handler, orders::list_orders_handler};
use super::AppState;

pub fn create(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/api/orders", get(list_orders_handler))
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &Request<_>| {
                let route = request
                    .extensions()
                    .get::<MatchedPath>()
                    .map_or("<unmatched>", MatchedPath::as_str);
                tracing::debug_span!("http_request", method = %request.method(), route)
            }),
        )
        .with_state(state)
}
