mod id;

use id::define_id;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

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

// ── Spanner resource path ───────────────────────────────────

pub fn database_path() -> String {
    format!(
        "projects/{PROJECT_ID}/instances/{SPANNER_INSTANCE}\
         /databases/{SPANNER_DATABASE}"
    )
}

// ── Domain enums ────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaymentStatus {
    Received,
    Processing,
    Posted,
    Rejected,
    ReviewRequired,
}

impl PaymentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Received => "RECEIVED",
            Self::Processing => "PROCESSING",
            Self::Posted => "POSTED",
            Self::Rejected => "REJECTED",
            Self::ReviewRequired => "REVIEW_REQUIRED",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "RECEIVED" => Some(Self::Received),
            "PROCESSING" => Some(Self::Processing),
            "POSTED" => Some(Self::Posted),
            "REJECTED" => Some(Self::Rejected),
            "REVIEW_REQUIRED" => Some(Self::ReviewRequired),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskDecision {
    Approved,
    Rejected,
    ReviewRequired,
}

// ── Wire types ──────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreatePaymentRequest {
    pub user_id: UserId,
    pub from_account: AccountId,
    pub to_user_id: UserId,
    pub amount: f64,
}

#[derive(Debug, Serialize)]
pub struct Payment {
    pub payment_id: PaymentId,
    pub user_id: UserId,
    pub from_account: AccountId,
    pub to_user_id: UserId,
    pub amount: f64,
    pub status: PaymentStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaymentRequested {
    pub payment_id: PaymentId,
    pub user_id: UserId,
    pub from_account: AccountId,
    pub to_user_id: UserId,
    pub amount: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaymentStatusChanged {
    pub payment_id: PaymentId,
    pub status: PaymentStatus,
    pub reason_code: Option<String>,
}
