use std::collections::HashMap;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use shared::{AccountId, UserId};
use tracing::instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::customer::{CustomerProfile, EntitlementRequest, EntitlementResponse};
use crate::error::OrchestratorError;

// ── Wire types (local to avoid coupling domain structs to serde) ─

#[derive(Serialize)]
struct WireRequest {
    user_id: UserId,
    from_account: AccountId,
    to_user_id: UserId,
    amount: f64,
}

#[derive(Deserialize)]
struct WireResponse {
    account_valid: bool,
    within_limits: bool,
    kyc_cleared: bool,
    to_account: AccountId,
}

// ── HTTP client ─────────────────────────────────────────────

pub struct HttpCustomerProfile {
    client: Client,
    base_url: String,
}

impl HttpCustomerProfile {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }
}

impl CustomerProfile for HttpCustomerProfile {
    #[instrument(skip_all, fields(user_id = %req.user_id))]
    async fn check_entitlements(
        &self,
        req: EntitlementRequest,
    ) -> Result<EntitlementResponse, OrchestratorError> {
        let url = format!("{}/entitlements/check", self.base_url);

        let wire_req = WireRequest {
            user_id: req.user_id,
            from_account: req.from_account,
            to_user_id: req.to_user_id,
            amount: req.amount,
        };

        let mut trace_headers = HashMap::new();
        opentelemetry::global::get_text_map_propagator(|propagator| {
            propagator.inject_context(
                &tracing::Span::current().context(),
                &mut trace_headers,
            );
        });

        let mut request = self.client.post(&url).json(&wire_req);
        for (key, value) in &trace_headers {
            request = request.header(key.as_str(), value.as_str());
        }

        let resp = request
            .send()
            .await
            .map_err(|e| OrchestratorError::CustomerProfile(e.to_string()))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp
                .text()
                .await
                .unwrap_or_else(|_| "<no body>".to_owned());
            return Err(OrchestratorError::CustomerProfile(format!(
                "HTTP {status}: {body}"
            )));
        }

        let wire_resp: WireResponse = resp
            .json()
            .await
            .map_err(|e| OrchestratorError::CustomerProfile(e.to_string()))?;

        Ok(EntitlementResponse {
            account_valid: wire_resp.account_valid,
            within_limits: wire_resp.within_limits,
            kyc_cleared: wire_resp.kyc_cleared,
            to_account: wire_resp.to_account,
        })
    }
}
