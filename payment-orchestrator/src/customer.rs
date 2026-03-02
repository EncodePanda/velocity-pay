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

pub struct EntitlementResponse {
    pub account_valid: bool,
    pub within_limits: bool,
    pub kyc_cleared: bool,
    pub to_account: AccountId,
}

// ── Stub ─────────────────────────────────────────────────────

pub struct StubCustomerProfile;

impl CustomerProfile for StubCustomerProfile {
    async fn check_entitlements(
        &self,
        req: EntitlementRequest,
    ) -> Result<EntitlementResponse, OrchestratorError> {
        tracing::info!(
            user_id = %req.user_id,
            "stub: all entitlement checks passed"
        );

        Ok(EntitlementResponse {
            account_valid: true,
            within_limits: true,
            kyc_cleared: true,
            to_account: AccountId::new(format!("acc-{}", req.to_user_id)),
        })
    }
}
