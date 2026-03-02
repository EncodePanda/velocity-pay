use std::sync::Arc;

use google_cloud_googleapis::pubsub::v1::PubsubMessage;
use google_cloud_pubsub::publisher::Publisher;
use google_cloud_spanner::client::Client as SpannerClient;
use shared::{AccountId, PaymentId, PaymentStatus, PaymentStatusChanged, RiskDecision};
use tracing::instrument;

use crate::error::OrchestratorError;
use crate::spanner;

#[instrument(skip_all, fields(%payment_id))]
pub async fn handle_risk_decision(
    spanner_client: &Arc<SpannerClient>,
    publisher: &Publisher,
    payment_id: PaymentId,
    decision: RiskDecision,
    score: f64,
    reason_code: String,
) -> Result<(), OrchestratorError> {
    spanner::store_risk_decision(
        spanner_client,
        &payment_id,
        decision,
        score,
        &reason_code,
    )
    .await?;

    let final_status = match decision {
        RiskDecision::Approved => {
            let payment = spanner::read_payment(spanner_client, &payment_id).await?;

            // In a real system, we would fetch the recipient's account details
            // from a user service. Here we just construct a placeholder.
            let to_account = AccountId::new(format!("acc-{}", payment.to_user_id));

            spanner::post_ledger_and_update_status(
                spanner_client,
                &payment_id,
                &payment.from_account,
                &to_account,
                payment.amount,
            )
            .await?;

            PaymentStatus::Posted
        }
        RiskDecision::Rejected => {
            spanner::update_payment_status(
                spanner_client,
                &payment_id,
                PaymentStatus::Rejected,
            )
            .await?;

            PaymentStatus::Rejected
        }
        RiskDecision::ReviewRequired => {
            spanner::update_payment_status(
                spanner_client,
                &payment_id,
                PaymentStatus::ReviewRequired,
            )
            .await?;

            PaymentStatus::ReviewRequired
        }
    };

    let event = PaymentStatusChanged {
        payment_id: payment_id.clone(),
        status: final_status,
        reason_code: if reason_code.is_empty() {
            None
        } else {
            Some(reason_code)
        },
    };
    let payload = serde_json::to_vec(&event)?;

    publisher
        .publish(PubsubMessage {
            data: payload.into(),
            ..Default::default()
        })
        .await
        .get()
        .await
        .map_err(OrchestratorError::PubSub)?;

    tracing::info!(
        status = final_status.as_str(),
        "payment finalized and event published"
    );

    Ok(())
}
