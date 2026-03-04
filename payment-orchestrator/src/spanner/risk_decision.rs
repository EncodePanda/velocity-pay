use std::sync::Arc;

use google_cloud_spanner::client::Client as SpannerClient;
use google_cloud_spanner::mutation::insert;
use google_cloud_spanner::statement::ToKind;
use google_cloud_spanner::value::CommitTimestamp;
use shared::{PaymentId, RiskDecision};

use tracing::instrument;

use crate::error::OrchestratorError;

#[instrument(skip_all, fields(%payment_id))]
pub async fn store_risk_decision(
    spanner: &Arc<SpannerClient>,
    payment_id: &PaymentId,
    decision: RiskDecision,
    score: f64,
    reason_code: &str,
) -> Result<(), OrchestratorError> {
    let ts = CommitTimestamp::new();
    let decision_str = match decision {
        RiskDecision::Approved => "APPROVED",
        RiskDecision::Rejected => "REJECTED",
        RiskDecision::ReviewRequired => "REVIEW_REQUIRED",
    };

    let m = insert(
        "risk_decisions",
        &[
            "payment_id",
            "decision",
            "score",
            "reason_code",
            "decided_at",
        ],
        &[
            &payment_id.as_str() as &dyn ToKind,
            &decision_str as &dyn ToKind,
            &score as &dyn ToKind,
            &reason_code as &dyn ToKind,
            &ts as &dyn ToKind,
        ],
    );

    spanner
        .apply(vec![m])
        .await
        .map_err(OrchestratorError::Spanner)?;

    Ok(())
}
