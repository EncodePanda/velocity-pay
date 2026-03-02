use axum::Router;
use axum::routing::post;
use axum_tracing_opentelemetry::middleware::{OtelAxumLayer, OtelInResponseLayer};

use crate::handlers::check_entitlements;

pub fn create_router() -> Router {
    Router::new()
        .route("/entitlements/check", post(check_entitlements))
        .layer(OtelInResponseLayer::default())
        .layer(OtelAxumLayer::default())
}
