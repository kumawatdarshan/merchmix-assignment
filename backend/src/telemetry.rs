use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

pub fn init() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,assignment=debug,tower_http=debug,sqlx=warn"));

    let formatting_layer = BunyanFormattingLayer::new("assignment".into(), std::io::stdout);

    tracing_subscriber::registry()
        .with(filter)
        .with(JsonStorageLayer)
        .with(formatting_layer)
        .init();
}
