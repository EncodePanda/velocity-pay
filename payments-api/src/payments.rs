use std::collections::HashMap;
use std::sync::Arc;

use google_cloud_googleapis::pubsub::v1::PubsubMessage;
use google_cloud_pubsub::publisher::Publisher;
use google_cloud_spanner::client::Client as SpannerClient;
use google_cloud_spanner::mutation::insert;
use google_cloud_spanner::statement::{Statement, ToKind};
use google_cloud_spanner::value::CommitTimestamp;
use tracing::{Instrument, instrument};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use uuid::Uuid;

use crate::error::{ApiError, is_already_exists};
use shared::{CreatePaymentRequest, Payment, PaymentId, PaymentRequested, PaymentStatus};

fn validate(req: &CreatePaymentRequest) -> Result<(), ApiError> {
    if req.amount <= 0.0 {
        return Err(ApiError::InvalidRequest("amount must be positive".into()));
    }
    if req.user_id.is_empty() {
        return Err(ApiError::InvalidRequest("user_id is required".into()));
    }
    if req.from_account.is_empty() {
        return Err(ApiError::InvalidRequest("from_account is required".into()));
    }
    if req.to_user_id.is_empty() {
        return Err(ApiError::InvalidRequest("to_user_id is required".into()));
    }
    Ok(())
}

#[instrument(skip(spanner, publisher, req), fields(payment_id))]
pub async fn create(
    spanner: &Arc<SpannerClient>,
    publisher: &Publisher,
    req: CreatePaymentRequest,
) -> Result<PaymentId, ApiError> {
    validate(&req)?;

    let payment_id = PaymentId::new(Uuid::new_v4().to_string());
    tracing::Span::current().record("payment_id", payment_id.as_str());

    insert_payment(spanner, &payment_id, &req).await?;
    publish_payment_requested(publisher, payment_id.clone(), req).await?;

    Ok(payment_id)
}

#[instrument(skip_all)]
async fn insert_payment(
    spanner: &Arc<SpannerClient>,
    payment_id: &PaymentId,
    req: &CreatePaymentRequest,
) -> Result<(), ApiError> {
    let status_str = PaymentStatus::Received.as_str();
    let ts = CommitTimestamp::new();
    let m = insert(
        "payments",
        &[
            "payment_id",
            "user_id",
            "from_account",
            "to_user_id",
            "amount",
            "status",
            "created_at",
            "updated_at",
        ],
        &[
            &payment_id.as_str() as &dyn ToKind,
            &req.user_id.as_str() as &dyn ToKind,
            &req.from_account.as_str() as &dyn ToKind,
            &req.to_user_id.as_str() as &dyn ToKind,
            &req.amount as &dyn ToKind,
            &status_str as &dyn ToKind,
            &ts as &dyn ToKind,
            &ts as &dyn ToKind,
        ],
    );

    match spanner.apply(vec![m]).await {
        Ok(_) => {
            tracing::info!("payment persisted to spanner");
            Ok(())
        }
        Err(e) if is_already_exists(&e) => {
            Err(ApiError::DuplicatePayment(payment_id.to_string()))
        }
        Err(e) => Err(ApiError::Spanner(e)),
    }
}

#[instrument(skip_all)]
async fn publish_payment_requested(
    publisher: &Publisher,
    payment_id: PaymentId,
    req: CreatePaymentRequest,
) -> Result<(), ApiError> {
    let event = PaymentRequested {
        payment_id,
        user_id: req.user_id,
        from_account: req.from_account,
        to_user_id: req.to_user_id,
        amount: req.amount,
    };
    let payload = serde_json::to_vec(&event)?;

    let mut attributes = HashMap::new();
    opentelemetry::global::get_text_map_propagator(|propagator| {
        propagator.inject_context(&tracing::Span::current().context(), &mut attributes);
    });

    let awaiter = publisher
        .publish(PubsubMessage {
            data: payload.into(),
            attributes,
            ..Default::default()
        })
        .instrument(tracing::info_span!("publish"))
        .await;

    awaiter
        .get()
        .instrument(tracing::info_span!("acknowledge"))
        .await
        .map_err(ApiError::PubSub)?;

    tracing::info!("payment_requested event published");

    Ok(())
}

#[instrument(skip(spanner))]
pub async fn get(
    spanner: &Arc<SpannerClient>,
    payment_id: &str,
) -> Result<Payment, ApiError> {
    let mut tx = spanner.single().await.map_err(ApiError::Spanner)?;

    let mut stmt = Statement::new(
        "SELECT payment_id, user_id, from_account, \
         to_user_id, amount, status, created_at, updated_at \
         FROM payments WHERE payment_id = @id",
    );
    stmt.add_param("id", &payment_id);

    let mut reader = tx
        .query(stmt)
        .await
        .map_err(|e| ApiError::Internal(format!("query failed: {e}")))?;

    let row = reader
        .next()
        .await
        .map_err(|e| ApiError::Internal(format!("row read failed: {e}")))?
        .ok_or_else(|| ApiError::PaymentNotFound(payment_id.to_owned()))?;

    let status_str: String = row
        .column_by_name("status")
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let status = PaymentStatus::parse(&status_str).unwrap_or(PaymentStatus::Received);

    let created_at: CommitTimestamp = row
        .column_by_name("created_at")
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let updated_at: CommitTimestamp = row
        .column_by_name("updated_at")
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let col = |name| {
        row.column_by_name::<String>(name)
            .map_err(|e| ApiError::Internal(e.to_string()))
    };

    Ok(Payment {
        payment_id: col("payment_id")?.into(),
        user_id: col("user_id")?.into(),
        from_account: col("from_account")?.into(),
        to_user_id: col("to_user_id")?.into(),
        amount: row
            .column_by_name("amount")
            .map_err(|e| ApiError::Internal(e.to_string()))?,
        status,
        created_at: created_at.into(),
        updated_at: updated_at.into(),
    })
}
