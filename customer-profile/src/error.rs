#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum ProfileError {
    #[error("invalid request: {0}")]
    InvalidRequest(String),

    #[error("internal error: {0}")]
    Internal(String),
}
