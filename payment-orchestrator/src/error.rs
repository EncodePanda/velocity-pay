#[derive(Debug, thiserror::Error)]
pub enum OrchestratorError {
    #[error("spanner error: {0}")]
    Spanner(google_cloud_spanner::client::Error),

    #[error("pubsub error: {0}")]
    PubSub(google_cloud_gax::grpc::Status),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("risk engine error: {0}")]
    RiskEngine(String),

    #[error("customer profile error: {0}")]
    CustomerProfile(String),

    #[error("payment not found: {0}")]
    PaymentNotFound(String),

    #[error("internal error: {0}")]
    Internal(String),
}
