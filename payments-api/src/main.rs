mod error;
mod handlers;
mod otel;
mod payments;
mod routes;
mod state;

use std::sync::Arc;

use google_cloud_pubsub::client::{Client as PubSubClient, ClientConfig as PubSubConfig};
use google_cloud_spanner::client::{
    Client as SpannerClient, ClientConfig as SpannerConfig,
};
use opentelemetry::trace::TracerProvider;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    // ── Telemetry ────────────────────────────────────
    let providers = otel::init_providers()?;

    let tracer = providers.tracer.tracer("payments-api");
    let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);
    let fmt_layer =
        tracing_subscriber::fmt::layer().with_span_events(FmtSpan::NEW | FmtSpan::CLOSE);

    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with(fmt_layer)
        .with(otel_layer)
        .init();

    // ── Spanner ──────────────────────────────────────
    let db_path = shared::database_path();
    let spanner = SpannerClient::new(&db_path, SpannerConfig::default()).await?;
    tracing::info!("Connected to Spanner");

    // ── Pub/Sub ──────────────────────────────────────
    let pubsub = PubSubClient::new(PubSubConfig::default()).await?;
    let topic = pubsub.topic(shared::TOPIC_PAYMENT_REQUESTED);
    let publisher = topic.new_publisher(None);
    tracing::info!("Pub/Sub publisher ready");

    // ── Server ───────────────────────────────────────
    let state = AppState {
        spanner: Arc::new(spanner),
        publisher,
    };

    let app = routes::create_router(state);
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("Listening on 0.0.0.0:3000");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    let _ = providers.tracer.shutdown();
    let _ = providers.meter.shutdown();

    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install signal handler");
    tracing::info!("shutdown signal received");
}
