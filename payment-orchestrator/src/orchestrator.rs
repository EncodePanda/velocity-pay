use std::sync::Arc;

use google_cloud_pubsub::publisher::Publisher;
use google_cloud_spanner::client::Client as SpannerClient;
use shared::{PaymentRequested, PaymentStatus};
use tracing::instrument;

use crate::customer::{CustomerProfile, EntitlementRequest};
use crate::error::OrchestratorError;
use crate::risk::{RiskEngine, RiskRequest};
use crate::risk_decision_handler;
use crate::spanner;

#[instrument(skip_all, fields(payment_id = %event.payment_id))]
pub async fn process_payment_requested<R: RiskEngine, C: CustomerProfile>(
    spanner_client: &Arc<SpannerClient>,
    publisher: &Publisher,
    risk_engine: &R,
    customer_profile: &C,
    event: PaymentRequested,
) -> Result<(), OrchestratorError> {
    // idempotency check
    let status = spanner::read_payment_status(spanner_client, &event.payment_id).await?;

    if status != PaymentStatus::Received {
        tracing::info!(
            current_status = status.as_str(),
            "payment already processed, skipping"
        );
        return Ok(());
    }

    // customer profile check
    let entitlements = customer_profile
        .check_entitlements(EntitlementRequest {
            user_id: event.user_id.clone(),
            from_account: event.from_account.clone(),
            to_user_id: event.to_user_id.clone(),
            amount: event.amount,
        })
        .await?;

    if !entitlements.account_valid
        || !entitlements.within_limits
        || !entitlements.kyc_cleared
    {
        let reason = if !entitlements.account_valid {
            "ACCOUNT_INVALID"
        } else if !entitlements.within_limits {
            "LIMIT_EXCEEDED"
        } else {
            "KYC_FAILED"
        };

        tracing::warn!(reason, "entitlement check failed");

        spanner::update_payment_status(
            spanner_client,
            &event.payment_id,
            PaymentStatus::Rejected,
        )
        .await?;

        return Ok(());
    }

    // evaluate with risk engine (synchronous)
    let risk_response = risk_engine
        .evaluate(RiskRequest {
            payment_id: event.payment_id.clone(),
            user_id: event.user_id,
            from_account: event.from_account,
            to_user_id: event.to_user_id,
            amount: event.amount,
        })
        .await?;

    // handle risk decision inline
    risk_decision_handler::handle_risk_decision(
        spanner_client,
        publisher,
        event.payment_id,
        risk_response.decision,
        risk_response.score,
        risk_response.reason_code,
    )
    .await?;

    Ok(())
}
