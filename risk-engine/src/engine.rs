use rand::Rng;
use tonic::{Request, Response, Status};
use tracing::instrument;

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
    #[instrument(skip_all, fields(payment_id = %request.get_ref().payment_id))]
    async fn evaluate_payment(
        &self,
        request: Request<EvaluatePaymentRequest>,
    ) -> Result<Response<RiskDecisionResult>, Status> {
        let req = request.into_inner();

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
