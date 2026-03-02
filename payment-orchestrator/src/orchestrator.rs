use std::sync::Arc;

use google_cloud_spanner::client::Client as SpannerClient;
use shared::{PaymentRequested, PaymentStatus};
use tracing::instrument;

use crate::customer::{CustomerProfile, EntitlementRequest};
use crate::error::OrchestratorError;
use crate::risk::{RiskEngine, RiskRequest};
use crate::spanner;

#[instrument(skip_all, fields(payment_id = %event.payment_id))]
pub async fn process_payment_requested<R: RiskEngine, C: CustomerProfile>(
    spanner_client: &Arc<SpannerClient>,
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

        // In a real system, we might want to store the reason for failure in
        // Spanner for auditing.
        spanner::update_payment_status(
            spanner_client,
            &event.payment_id,
            PaymentStatus::Rejected,
        )
        .await?;

        return Ok(());
    }

    // submit to risk engine
    risk_engine
        .submit(RiskRequest {
            payment_id: event.payment_id.clone(),
            user_id: event.user_id,
            from_account: event.from_account,
            to_user_id: event.to_user_id,
            amount: event.amount,
        })
        .await?;

    // update status to PROCESSING
    spanner::update_payment_status(
        spanner_client,
        &event.payment_id,
        PaymentStatus::Processing,
    )
    .await?;

    tracing::info!("submitted to risk engine, status PROCESSING");

    Ok(())
}
