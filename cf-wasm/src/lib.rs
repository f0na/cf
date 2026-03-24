mod auth;
mod db;
mod error;
mod handlers;
mod models;
mod router;

use tower_http::cors::{Any, CorsLayer};
use tower_service::Service;
use worker::*;

#[event(fetch)]
pub async fn main(
    req: HttpRequest,
    env: Env,
    _ctx: Context,
) -> Result<axum::http::Response<axum::body::Body>> {
    console_error_panic_hook::set_once();

    let cors = CorsLayer::new()
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_origin(Any);

    let mut app = router::api_router(env).layer(cors);

    Ok(app.call(req).await?)
}