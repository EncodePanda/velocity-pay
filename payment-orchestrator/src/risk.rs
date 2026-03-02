use shared::{AccountId, PaymentId, UserId};

use crate::error::OrchestratorError;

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

// ── Stub ─────────────────────────────────────────────────────

pub struct StubRiskEngine;

impl RiskEngine for StubRiskEngine {
    async fn submit(&self, _req: RiskRequest) -> Result<(), OrchestratorError> {
        Ok(())
    }
}
