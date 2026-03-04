use shared::{AccountId, UserId};

use crate::error::OrchestratorError;

// ── Trait ────────────────────────────────────────────────────

pub trait CustomerProfile: Send + Sync {
    fn check_entitlements(
        &self,
        req: EntitlementRequest,
    ) -> impl Future<Output = Result<EntitlementResponse, OrchestratorError>> + Send;
}

pub struct EntitlementRequest {
    pub user_id: UserId,
    pub from_account: AccountId,
    pub to_user_id: UserId,
    pub amount: f64,
}

#[allow(dead_code)]
pub struct EntitlementResponse {
    pub account_valid: bool,
    pub within_limits: bool,
    pub kyc_cleared: bool,
    pub to_account: AccountId,
}
