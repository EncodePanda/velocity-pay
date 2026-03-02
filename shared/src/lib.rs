mod id;

use id::define_id;
use serde::{Deserialize, Serialize};
// ── Domain identifiers ───────────────────────────────────────

define_id!(PaymentId);
define_id!(UserId);
define_id!(AccountId);

// ── Project-wide constants ──────────────────────────────────

pub const PROJECT_ID: &str = "local-project";
pub const SPANNER_INSTANCE: &str = "velocity-instance";
pub const SPANNER_DATABASE: &str = "velocity-db";

// ── Pub/Sub topics ──────────────────────────────────────────

pub const TOPIC_PAYMENT_REQUESTED: &str = "payment-requested";
pub const TOPIC_PAYMENT_STATUS_CHANGED: &str = "payment-status-changed";

// ── Pub/Sub subscriptions ───────────────────────────────────

pub const SUB_PAYMENT_REQUESTED: &str = "payment-requested-sub";
pub const SUB_PAYMENT_STATUS_CHANGED: &str = "payment-status-changed-sub";

// ── Domain enums ────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaymentStatus {
    Received,
    Processing,
    Posted,
    Rejected,
    ReviewRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskDecision {
    Approved,
    Rejected,
    ReviewRequired,
}
