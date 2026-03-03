use opentelemetry::propagation::Extractor;
use rand::Rng;
use tonic::metadata::MetadataMap;
use tonic::{Request, Response, Status};
use tracing::Instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::proto::risk_engine_service_server::RiskEngineService;
use crate::proto::{Decision, EvaluatePaymentRequest, RiskDecisionResult};

const APPROVE_THRESHOLD: f64 = 0.7;
const REJECT_THRESHOLD: f64 = 0.9;

pub struct Engine;

impl Engine {
    pub fn new() -> Self {
        Self
    }
}

#[tonic::async_trait]
impl RiskEngineService for Engine {
    async fn evaluate_payment(
        &self,
        request: Request<EvaluatePaymentRequest>,
    ) -> Result<Response<RiskDecisionResult>, Status> {
        let parent_cx = opentelemetry::global::get_text_map_propagator(|propagator| {
            propagator.extract(&MetadataExtractor(request.metadata()))
        });

        let span = tracing::info_span!(
            "evaluate_payment",
            payment_id = %request.get_ref().payment_id,
        );
        let _ = span.set_parent(parent_cx);

        self.do_evaluate(request.into_inner()).instrument(span).await
    }
}

impl Engine {
    async fn do_evaluate(
        &self,
        req: EvaluatePaymentRequest,
    ) -> Result<Response<RiskDecisionResult>, Status> {
        let delay = rand::rng().random_range(50..=200);
        tokio::time::sleep(std::time::Duration::from_millis(delay)).await;

        let score: f64 = rand::rng().random();
        let (decision, reason_code) = if score < APPROVE_THRESHOLD {
            (Decision::Approved, "LOW_RISK")
        } else if score < REJECT_THRESHOLD {
            (Decision::ReviewRequired, "MEDIUM_RISK")
        } else {
            (Decision::Rejected, "HIGH_RISK")
        };

        tracing::info!(
            score,
            decision = ?decision,
            reason_code,
            "scored payment"
        );

        Ok(Response::new(RiskDecisionResult {
            payment_id: req.payment_id,
            decision: decision.into(),
            score,
            reason_code: reason_code.to_owned(),
        }))
    }
}

// ── Trace-context helpers ───────────────────────────────────

struct MetadataExtractor<'a>(&'a MetadataMap);

impl Extractor for MetadataExtractor<'_> {
    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).and_then(|v| v.to_str().ok())
    }

    fn keys(&self) -> Vec<&str> {
        self.0.keys().filter_map(|k| match k {
            tonic::metadata::KeyRef::Ascii(k) => Some(k.as_str()),
            _ => None,
        }).collect()
    }
}
