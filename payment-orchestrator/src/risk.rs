use shared::{AccountId, PaymentId, UserId};
use tonic::Request;
use tracing::instrument;

use crate::error::OrchestratorError;
use crate::proto::risk_engine_service_client::RiskEngineServiceClient;
use crate::proto::EvaluatePaymentRequest;

// ── Trait ────────────────────────────────────────────────────

pub trait RiskEngine: Send + Sync {
    fn submit(
        &self,
        req: RiskRequest,
    ) -> impl Future<Output = Result<(), OrchestratorError>> + Send;
}

pub struct RiskRequest {
    pub payment_id: PaymentId,
    pub user_id: UserId,
    pub from_account: AccountId,
    pub to_user_id: UserId,
    pub amount: f64,
}

// ── gRPC implementation ─────────────────────────────────────

pub struct GrpcRiskEngine {
    client: RiskEngineServiceClient<tonic::transport::Channel>,
}

impl GrpcRiskEngine {
    pub async fn connect(url: &str) -> Result<Self, tonic::transport::Error> {
        let client = RiskEngineServiceClient::connect(url.to_owned()).await?;
        Ok(Self { client })
    }
}

impl RiskEngine for GrpcRiskEngine {
    #[instrument(skip_all, fields(payment_id = %req.payment_id))]
    async fn submit(&self, req: RiskRequest) -> Result<(), OrchestratorError> {
        let mut client = self.client.clone();
        client
            .evaluate_payment(Request::new(EvaluatePaymentRequest {
                payment_id: req.payment_id.to_string(),
                user_id: req.user_id.to_string(),
                from_account: req.from_account.to_string(),
                to_user_id: req.to_user_id.to_string(),
                amount: req.amount,
            }))
            .await
            .map_err(|e| OrchestratorError::RiskEngine(e.to_string()))?;

        Ok(())
    }
}
