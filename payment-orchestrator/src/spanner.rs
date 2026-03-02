use std::sync::Arc;

use google_cloud_spanner::client::Client as SpannerClient;
use google_cloud_spanner::mutation::{insert, update};
use google_cloud_spanner::statement::{Statement, ToKind};
use google_cloud_spanner::value::CommitTimestamp;
use shared::{AccountId, PaymentId, PaymentStatus, RiskDecision};
use uuid::Uuid;

use crate::error::OrchestratorError;

pub async fn read_payment_status(
    spanner: &Arc<SpannerClient>,
    payment_id: &PaymentId,
) -> Result<PaymentStatus, OrchestratorError> {
    let mut tx = spanner.single().await.map_err(OrchestratorError::Spanner)?;

    let mut stmt = Statement::new("SELECT status FROM payments WHERE payment_id = @id");
    stmt.add_param("id", &payment_id.as_str());

    let mut reader = tx
        .query(stmt)
        .await
        .map_err(|e| OrchestratorError::Internal(format!("status query failed: {e}")))?;

    let row = reader
        .next()
        .await
        .map_err(|e| OrchestratorError::Internal(format!("row read failed: {e}")))?
        .ok_or_else(|| OrchestratorError::PaymentNotFound(payment_id.to_string()))?;

    let status_str: String = row
        .column_by_name("status")
        .map_err(|e| OrchestratorError::Internal(e.to_string()))?;

    PaymentStatus::parse(&status_str).ok_or_else(|| {
        OrchestratorError::Internal(format!("unknown status: {status_str}"))
    })
}

pub struct PaymentRow {
    pub from_account: AccountId,
    pub to_user_id: shared::UserId,
    pub amount: f64,
}

pub async fn read_payment(
    spanner: &Arc<SpannerClient>,
    payment_id: &PaymentId,
) -> Result<PaymentRow, OrchestratorError> {
    let mut tx = spanner.single().await.map_err(OrchestratorError::Spanner)?;

    let mut stmt = Statement::new(
        "SELECT from_account, to_user_id, amount \
         FROM payments WHERE payment_id = @id",
    );
    stmt.add_param("id", &payment_id.as_str());

    let mut reader = tx
        .query(stmt)
        .await
        .map_err(|e| OrchestratorError::Internal(format!("payment query failed: {e}")))?;

    let row = reader
        .next()
        .await
        .map_err(|e| OrchestratorError::Internal(format!("row read failed: {e}")))?
        .ok_or_else(|| OrchestratorError::PaymentNotFound(payment_id.to_string()))?;

    let col = |name| {
        row.column_by_name::<String>(name)
            .map_err(|e| OrchestratorError::Internal(e.to_string()))
    };

    Ok(PaymentRow {
        from_account: col("from_account")?.into(),
        to_user_id: col("to_user_id")?.into(),
        amount: row
            .column_by_name("amount")
            .map_err(|e| OrchestratorError::Internal(e.to_string()))?,
    })
}

pub async fn update_payment_status(
    spanner: &Arc<SpannerClient>,
    payment_id: &PaymentId,
    status: PaymentStatus,
) -> Result<(), OrchestratorError> {
    let ts = CommitTimestamp::new();
    let status_str = status.as_str();
    let m = update(
        "payments",
        &["payment_id", "status", "updated_at"],
        &[
            &payment_id.as_str() as &dyn ToKind,
            &status_str as &dyn ToKind,
            &ts as &dyn ToKind,
        ],
    );

    spanner
        .apply(vec![m])
        .await
        .map_err(OrchestratorError::Spanner)?;

    Ok(())
}

