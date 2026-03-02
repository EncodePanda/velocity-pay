mod entitlements;
mod error;
mod handlers;
mod otel;
mod routes;

use opentelemetry::trace::TracerProvider;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ── Telemetry ────────────────────────────────────
    let providers = otel::init_providers()?;

    let tracer = providers.tracer.tracer("customer-profile");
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

    // ── Server ───────────────────────────────────────
    let app = routes::create_router();
    let listener = TcpListener::bind("0.0.0.0:3001").await?;
    tracing::info!("Listening on 0.0.0.0:3001");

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
