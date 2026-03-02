use rand::Rng;
use tonic::{Request, Response, Status};
use tracing::instrument;

use crate::proto::risk_callback_service_client::RiskCallbackServiceClient;
use crate::proto::risk_engine_service_server::RiskEngineService;
use crate::proto::{
    Decision, EvaluatePaymentAck, EvaluatePaymentRequest, RiskDecisionResult,
};

const APPROVE_THRESHOLD: f64 = 0.7;
const REJECT_THRESHOLD: f64 = 0.9;

pub struct Engine {
    callback_url: String,
}

impl Engine {
    pub fn new(callback_url: String) -> Self {
        Self { callback_url }
    }
}

#[tonic::async_trait]
impl RiskEngineService for Engine {
    #[instrument(skip_all, fields(payment_id = %request.get_ref().payment_id))]
    async fn evaluate_payment(
        &self,
        request: Request<EvaluatePaymentRequest>,
    ) -> Result<Response<EvaluatePaymentAck>, Status> {
        let req = request.into_inner();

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

        let callback_url = self.callback_url.clone();
        let result = RiskDecisionResult {
            payment_id: req.payment_id,
            decision: decision.into(),
            score,
            reason_code: reason_code.to_owned(),
        };

        tokio::spawn(async move {
            if let Err(e) = send_callback(&callback_url, result).await {
                tracing::error!("callback failed: {e}");
            }
        });

        Ok(Response::new(EvaluatePaymentAck {}))
    }
}

#[instrument(skip_all, fields(payment_id = %result.payment_id))]
async fn send_callback(
    callback_url: &str,
    result: RiskDecisionResult,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut client = RiskCallbackServiceClient::connect(callback_url.to_owned()).await?;
    client.submit_decision(Request::new(result)).await?;
    tracing::info!("callback delivered");
    Ok(())
}
