use serde::{Deserialize, Serialize};
use shared::{AccountId, UserId};

// ── Wire types ──────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct EntitlementCheckRequest {
    pub user_id: UserId,
    pub from_account: AccountId,
    pub to_user_id: UserId,
    pub amount: f64,
}

#[derive(Debug, Serialize)]
pub struct EntitlementCheckResponse {
    pub account_valid: bool,
    pub within_limits: bool,
    pub kyc_cleared: bool,
    pub to_account: AccountId,
}

// ── Business logic ──────────────────────────────────────────

const PAYMENT_LIMIT: f64 = 10_000.0;

pub fn check(req: &EntitlementCheckRequest) -> EntitlementCheckResponse {
    let account_valid = !req.from_account.as_str().starts_with("blocked-");
    let within_limits = req.amount <= PAYMENT_LIMIT;
    let kyc_cleared = !req.user_id.as_str().starts_with("kyc-pending-");
    let to_account = AccountId::new(format!("acc-{}", req.to_user_id));

    tracing::info!(
        user_id = %req.user_id,
        account_valid,
        within_limits,
        kyc_cleared,
        "entitlement check complete"
    );

    EntitlementCheckResponse {
        account_valid,
        within_limits,
        kyc_cleared,
        to_account,
    }
}
