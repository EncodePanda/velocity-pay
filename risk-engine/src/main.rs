mod engine;
mod otel;

pub mod proto {
    tonic::include_proto!("risk");
}

use opentelemetry::trace::TracerProvider;
use tonic::transport::Server;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::engine::Engine;
use crate::proto::risk_engine_service_server::RiskEngineServiceServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ── Telemetry ────────────────────────────────────
    let providers = otel::init_providers()?;

    let tracer = providers.tracer.tracer("risk-engine");
    let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);
    let fmt_layer =
        tracing_subscriber::fmt::layer().with_span_events(FmtSpan::NEW | FmtSpan::CLOSE);

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt_layer)
        .with(otel_layer)
        .init();

    // ── Config ───────────────────────────────────────
    let callback_url = std::env::var("ORCHESTRATOR_CALLBACK_URL")
        .unwrap_or_else(|_| "http://payment-orchestrator:50051".to_owned());

    let engine = Engine::new(callback_url.clone());

    let addr = "0.0.0.0:50051".parse()?;
    tracing::info!("Risk engine listening on {addr}");
    tracing::info!("Callback target: {callback_url}");

    Server::builder()
        .add_service(RiskEngineServiceServer::new(engine))
        .serve(addr)
        .await?;

    let _ = providers.tracer.shutdown();
    let _ = providers.meter.shutdown();

    Ok(())
}
