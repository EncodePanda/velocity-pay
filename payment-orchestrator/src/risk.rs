use opentelemetry::propagation::Injector;
use shared::{AccountId, PaymentId, RiskDecision, UserId};
use tonic::metadata::{MetadataKey, MetadataMap, MetadataValue};
use tonic::Request;
use tracing::instrument;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::error::OrchestratorError;
use crate::proto::risk_engine_service_client::RiskEngineServiceClient;
use crate::proto::{Decision, EvaluatePaymentRequest};

// ── Types ───────────────────────────────────────────────────

pub struct RiskRequest {
    pub payment_id: PaymentId,
    pub user_id: UserId,
    pub from_account: AccountId,
    pub to_user_id: UserId,
    pub amount: f64,
}

pub struct RiskResponse {
    pub decision: RiskDecision,
    pub score: f64,
    pub reason_code: String,
}

// ── Trait ────────────────────────────────────────────────────

pub trait RiskEngine: Send + Sync {
    fn evaluate(
        &self,
        req: RiskRequest,
    ) -> impl Future<Output = Result<RiskResponse, OrchestratorError>> + Send;
}

// ── gRPC implementation ─────────────────────────────────────

pub struct GrpcRiskEngine {
    client: RiskEngineServiceClient<tonic::transport::Channel>,
}

impl GrpcRiskEngine {
    pub async fn connect(url: &str) -> Result<Self, tonic::transport::Error> {
        let client = RiskEngineServiceClient::connect(url.to_owned()).await?;
        Ok(Self { client })
    }
}

impl RiskEngine for GrpcRiskEngine {
    #[instrument(skip_all, fields(payment_id = %req.payment_id))]
    async fn evaluate(&self, req: RiskRequest) -> Result<RiskResponse, OrchestratorError> {
        let mut client = self.client.clone();

        let mut grpc_request = Request::new(EvaluatePaymentRequest {
            payment_id: req.payment_id.to_string(),
            user_id: req.user_id.to_string(),
            from_account: req.from_account.to_string(),
            to_user_id: req.to_user_id.to_string(),
            amount: req.amount,
        });

        opentelemetry::global::get_text_map_propagator(|propagator| {
            propagator.inject_context(
                &tracing::Span::current().context(),
                &mut MetadataInjector(grpc_request.metadata_mut()),
            );
        });

        let resp = client
            .evaluate_payment(grpc_request)
            .await
            .map_err(|e| OrchestratorError::RiskEngine(e.to_string()))?;

        let result = resp.into_inner();

        let decision = match Decision::try_from(result.decision) {
            Ok(Decision::Approved) => RiskDecision::Approved,
            Ok(Decision::Rejected) => RiskDecision::Rejected,
            Ok(Decision::ReviewRequired) => RiskDecision::ReviewRequired,
            _ => {
                return Err(OrchestratorError::RiskEngine(
                    "unknown decision value".to_owned(),
                ));
            }
        };

        Ok(RiskResponse {
            decision,
            score: result.score,
            reason_code: result.reason_code,
        })
    }
}

// ── Trace-context helpers ───────────────────────────────────

struct MetadataInjector<'a>(&'a mut MetadataMap);

impl Injector for MetadataInjector<'_> {
    fn set(&mut self, key: &str, value: String) {
        if let (Ok(k), Ok(v)) = (key.parse::<MetadataKey<_>>(), value.parse::<MetadataValue<_>>()) {
            self.0.insert(k, v);
        }
    }
}
