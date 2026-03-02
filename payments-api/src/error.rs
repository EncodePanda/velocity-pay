use google_cloud_gax::grpc::Code;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    // ── Client errors ────────────────────────────────────
    #[error("invalid request: {0}")]
    InvalidRequest(String),

    #[error("payment not found: {0}")]
    PaymentNotFound(String),

    #[error("duplicate payment: {0}")]
    DuplicatePayment(String),

    // ── Infrastructure errors ────────────────────────────
    #[error("spanner error: {0}")]
    Spanner(google_cloud_spanner::client::Error),

    #[error("pubsub error: {0}")]
    PubSub(google_cloud_gax::grpc::Status),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("internal error: {0}")]
    Internal(String),
}

pub fn is_already_exists(err: &google_cloud_spanner::client::Error) -> bool {
    matches!(
        err,
        google_cloud_spanner::client::Error::GRPC(status)
            if status.code() == Code::AlreadyExists
    )
}
