#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("invalid request: {0}")]
    InvalidRequest(String),

    #[error("internal error: {0}")]
    Internal(String),
}
