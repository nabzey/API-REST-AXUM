use axum::routing::get;
use framework_axum::prelude::*;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt().init();
    let routes = Router::new()
        .route("/", get(|| async { "Bonjour depuis framework_axum !" }))
        .route("/health", get(|| async { "ok" }));

    Framework::from_env()?.merge(routes).serve().await
}
