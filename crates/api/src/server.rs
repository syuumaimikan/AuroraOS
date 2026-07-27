use axum::{Router, routing::get};

async fn index() -> &'static str {
    "AuroraOS API Running"
}

pub fn router() -> Router {
    Router::new().route("/", get(index))
}
