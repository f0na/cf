use axum::{
    routing::{get, post, delete},
    Router,
    Json,
};
use serde_json::json;
use std::sync::Arc;
use worker::Env;

use crate::handlers::{auth, links};

pub fn api_router(env: Env) -> Router {
    let app_state = Arc::new(env);

    Router::new()
        // Health check
        .route("/api/health", get(|| async { Json(json!({"status": "ok"})) }))
        // Auth routes
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/me", get(auth::me))
        // Links routes
        .route("/api/links", get(links::list).post(links::create))
        .route("/api/links/{id}", delete(links::delete))
        .with_state(app_state)
}