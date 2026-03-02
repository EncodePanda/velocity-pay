use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::error::ApiError;
use crate::payments;
use crate::state::AppState;
use shared::{CreatePaymentRequest, PaymentId};

#[derive(serde::Serialize)]
struct ErrorBody {
    error: &'static str,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_code) = match &self {
            ApiError::InvalidRequest(_) => (StatusCode::BAD_REQUEST, "INVALID_REQUEST"),
            ApiError::PaymentNotFound(_) => (StatusCode::NOT_FOUND, "PAYMENT_NOT_FOUND"),
            ApiError::DuplicatePayment(_) => (StatusCode::CONFLICT, "DUPLICATE_PAYMENT"),
            ApiError::Spanner(_) | ApiError::PubSub(_) => {
                (StatusCode::SERVICE_UNAVAILABLE, "SERVICE_UNAVAILABLE")
            }
            ApiError::Serialization(_) | ApiError::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR")
            }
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

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        ApiError::InvalidRequest(rejection.body_text())
    }
}

#[derive(serde::Serialize)]
struct CreatePaymentResponse {
    payment_id: PaymentId,
}

pub async fn create_payment(
    State(state): State<AppState>,
    body: Result<Json<CreatePaymentRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(req) = body?;

    let payment_id =
        payments::create(&state.spanner, &state.publisher, req).await?;

    Ok((
        StatusCode::ACCEPTED,
        Json(CreatePaymentResponse { payment_id }),
    ))
}

pub async fn get_payment(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let payment = payments::get(&state.spanner, &id).await?;
    Ok(Json(payment))
}
