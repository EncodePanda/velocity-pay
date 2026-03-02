use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::entitlements::{self, EntitlementCheckRequest, EntitlementCheckResponse};
use crate::error::ProfileError;

#[derive(serde::Serialize)]
struct ErrorBody {
    error: &'static str,
    message: String,
}

impl IntoResponse for ProfileError {
    fn into_response(self) -> Response {
        let (status, error_code) = match &self {
            ProfileError::InvalidRequest(_) => (StatusCode::BAD_REQUEST, "INVALID_REQUEST"),
            ProfileError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR"),
        };

        match status.as_u16() {
            400..=499 => tracing::warn!(error = %self, "client error"),
            _ => tracing::error!(error = %self, "server error"),
        }

        let body = ErrorBody {
            error: error_code,
            message: self.to_string(),
        };

        (status, Json(body)).into_response()
    }
}

impl From<JsonRejection> for ProfileError {
    fn from(rejection: JsonRejection) -> Self {
        ProfileError::InvalidRequest(rejection.body_text())
    }
}

pub async fn check_entitlements(
    body: Result<Json<EntitlementCheckRequest>, JsonRejection>,
) -> Result<Json<EntitlementCheckResponse>, ProfileError> {
    let Json(req) = body?;
    let response = entitlements::check(&req);
    Ok(Json(response))
}
