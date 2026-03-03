mod customer;
mod customer_http;
mod error;
mod orchestrator;
mod otel;
mod risk;
mod risk_decision_handler;
mod spanner;

pub mod proto {
    tonic::include_proto!("risk");
}

use std::sync::Arc;

use futures_util::StreamExt;
use opentelemetry::trace::TraceContextExt;
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use google_cloud_pubsub::client::{Client as PubSubClient, ClientConfig as PubSubConfig};
use google_cloud_pubsub::publisher::Publisher;
use google_cloud_spanner::client::{
    Client as SpannerClient, ClientConfig as SpannerConfig,
};
use opentelemetry::trace::TracerProvider;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::customer_http::HttpCustomerProfile;
use crate::risk::GrpcRiskEngine;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ── Telemetry ────────────────────────────────────
    let providers = otel::init_providers()?;

    let tracer = providers.tracer.tracer("payment-orchestrator");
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
    let spanner_client = SpannerClient::new(&db_path, SpannerConfig::default()).await?;
    let spanner = Arc::new(spanner_client);
    tracing::info!("Connected to Spanner");

    // ── Pub/Sub ──────────────────────────────────────
    let pubsub = PubSubClient::new(PubSubConfig::default()).await?;

    let topic = pubsub.topic(shared::TOPIC_PAYMENT_STATUS_CHANGED);
    let publisher = topic.new_publisher(None);

    let subscription = pubsub.subscription(shared::SUB_PAYMENT_REQUESTED);
    tracing::info!("Pub/Sub ready");

    // ── Risk Engine ───────────────────────────────────
    let risk_engine_url = std::env::var("RISK_ENGINE_URL")
        .unwrap_or_else(|_| "http://risk-engine:50051".to_owned());
    tracing::info!("Connecting to risk engine at {risk_engine_url}");
    let risk_engine = GrpcRiskEngine::connect(&risk_engine_url).await?;

    // ── Customer Profile ─────────────────────────────
    let customer_profile_url = std::env::var("CUSTOMER_PROFILE_URL")
        .unwrap_or_else(|_| "http://customer-profile:3001".to_owned());
    tracing::info!("Customer profile at {customer_profile_url}");
    let customer_profile = HttpCustomerProfile::new(customer_profile_url);

    // ── Subscriber loop ──────────────────────────────
    tracing::info!("Subscribing to '{}'", shared::SUB_PAYMENT_REQUESTED);

    tokio::select! {
        _ = run_subscriber(
            spanner,
            subscription,
            &publisher,
            &risk_engine,
            &customer_profile,
        ) => {}
        _ = shutdown_signal() => {
            tracing::info!("shutting down");
        }
    }

    let _ = providers.tracer.shutdown();
    let _ = providers.meter.shutdown();

    Ok(())
}

async fn run_subscriber<R: risk::RiskEngine, C: customer::CustomerProfile>(
    spanner: Arc<SpannerClient>,
    subscription: google_cloud_pubsub::subscription::Subscription,
    publisher: &Publisher,
    risk_engine: &R,
    customer_profile: &C,
) {
    let mut stream = match subscription.subscribe(None).await {
        Ok(s) => s,
        Err(e) => {
            tracing::error!("failed to subscribe: {e}");
            return;
        }
    };

    tracing::info!("listening for payment events");

    while let Some(message) = stream.next().await {
        let event: shared::PaymentRequested =
            match serde_json::from_slice(&message.message.data) {
                Ok(e) => e,
                Err(e) => {
                    tracing::warn!("poison message, skipping: {e}");
                    let _ = message.ack().await;
                    continue;
                }
            };

        let producer_cx = opentelemetry::global::get_text_map_propagator(|propagator| {
            propagator.extract(&message.message.attributes)
        });
        let process_span = tracing::info_span!("process_payment_event");
        process_span.add_link(producer_cx.span().span_context().clone());

        match orchestrator::process_payment_requested(
            &spanner,
            publisher,
            risk_engine,
            customer_profile,
            event,
        )
        .instrument(process_span)
        .await
        {
            Ok(()) => {
                let _ = message.ack().await;
            }
            Err(e) => {
                tracing::error!("processing failed, will retry: {e}");
                // Don't ack — Pub/Sub will redeliver
            }
        }
    }
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install signal handler");
    tracing::info!("shutdown signal received");
}
