pub mod schema;
use axum::{
    Router, http::Request, middleware::Next, response::Response, routing::{get, post}
};
use axum_tracing_opentelemetry::middleware::{OtelAxumLayer, OtelInResponseLayer};
mod client;
mod config;
mod error;
mod routes;
use self::{error::ServerError, routes::*};
pub use config::{Config, TableConfig};

pub fn router(otel_enabled: bool) -> Router {
    let mut router = Router::new()
        .route("/capabilities", get(get_capabilities))
        .route("/schema", post(post_schema))
        .route("/query", post(post_query))
        .route("/mutation", post(post_mutation))
        .route("/raw", post(post_raw))
        .route("/explain", post(post_explain))
        .fallback(fallback);
    if otel_enabled {
        router = router
            .layer(OtelInResponseLayer)// include trace context as header into the response
            .layer(OtelAxumLayer::default()) //start OpenTelemetry trace on incoming request
    }
    else {
        router = router.layer(axum::middleware::from_fn(log_to_console));
    }
    return router.route("/health", get(get_health)) // request processed without span / trace
}

async fn log_to_console<B>(request: Request<B>, next: Next<B>) -> Response {
    let uri = request.uri().clone();
    let response = next.run(request).await;
    println!("{:?} -> {:?}", uri, response.status());
    response
}

#[axum_macros::debug_handler]
async fn fallback(uri: axum::http::Uri) -> impl axum::response::IntoResponse {
    ServerError::NotFound(uri)
}
