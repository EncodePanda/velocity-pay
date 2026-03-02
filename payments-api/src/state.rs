use std::sync::Arc;

use google_cloud_pubsub::publisher::Publisher;
use google_cloud_spanner::client::Client as SpannerClient;

#[derive(Clone)]
pub struct AppState {
    pub spanner: Arc<SpannerClient>,
    pub publisher: Publisher,
}
