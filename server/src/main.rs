// server/src/main.rs
mod auth;
mod db;
mod ws;
mod api;
mod build;

use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    db::init();
    let app = Router::new()
        .route("/ws", get(ws::ws_handler))
        .route("/api/login", post(auth::login))
        .route("/api/bots", get(api::list_bots))
        .route("/api/bots/:id", get(api::get_bot))
        .route("/api/bots/:id/cmd", post(api::send_cmd))
        .route("/api/logs", get(api::get_logs))
        .route("/build", get(build::build_page))
        .route("/build/compile", post(build::compile))
        .nest_service("/panel", ServeDir::new("panel"))
        .fallback_service(ServeDir::new("panel"))
        .with_state(api::AppState::new());

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("[server] listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
