use std::sync::Arc;

use google_cloud_pubsub::publisher::Publisher;
use google_cloud_spanner::client::Client as SpannerClient;
use shared::RiskDecision;
use tonic::{Request, Response, Status};

use crate::proto;
use crate::risk_decision_handler;
use crate::proto::risk_callback_service_server::RiskCallbackService;

pub struct CallbackServer {
    pub spanner: Arc<SpannerClient>,
    pub publisher: Publisher,
}

#[tonic::async_trait]
impl RiskCallbackService for CallbackServer {
    async fn submit_decision(
        &self,
        request: Request<proto::RiskDecisionResult>,
    ) -> Result<Response<proto::RiskDecisionAck>, Status> {
        let req = request.into_inner();

        let decision = match proto::Decision::try_from(req.decision) {
            Ok(proto::Decision::Approved) => RiskDecision::Approved,
            Ok(proto::Decision::Rejected) => RiskDecision::Rejected,
            Ok(proto::Decision::ReviewRequired) => RiskDecision::ReviewRequired,
            _ => {
                return Err(Status::invalid_argument("unknown decision value"));
            }
        };

        let payment_id = shared::PaymentId::new(req.payment_id);

        risk_decision_handler::handle_risk_decision(
            &self.spanner,
            &self.publisher,
            payment_id,
            decision,
            req.score,
            req.reason_code,
        )
        .await
        .map_err(|e| Status::internal(e.to_string()))?;

        Ok(Response::new(proto::RiskDecisionAck {}))
    }
}
