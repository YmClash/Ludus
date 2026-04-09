use axum::{
    extract::DefaultBodyLimit,
    routing::{delete, get, post, put},
    Router,
};

use super::handlers::auth_handler;
use super::handlers::bot_handler;
use super::handlers::game_handler;
use super::state::AppState;
use super::ws::handler as ws_handler;

/// Build the complete Axum router with all routes.
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health check
        .route("/health", get(health))
        // Auth API
        .route("/api/auth/signup", post(auth_handler::signup))
        .route("/api/auth/login",  post(auth_handler::login))
        .route("/api/auth/me",     get(auth_handler::me))
        // Leaderboard
        .route("/api/leaderboard", get(auth_handler::leaderboard))
        // User lookup
        .route("/api/users/{id}", get(auth_handler::get_user))
        // Game REST API
        .route("/api/games",              post(game_handler::create_game))
        .route("/api/games",              get(game_handler::list_games))
        .route("/api/games/{id}",         get(game_handler::get_game))
        .route("/api/games/{id}/join",    post(game_handler::join_game))
        .route("/api/games/{id}/moves",   post(game_handler::make_move))
        .route("/api/games/{id}/resign",  post(game_handler::resign))
        .route("/api/games/{id}/state",   get(game_handler::get_game_engine_state))
        // WebSocket
        .route("/ws/game/{id}", get(ws_handler::ws_upgrade))
        // ── Bot Garage ────────────────────────────────────────────────────────
        // Upload: 16 MB body limit for neural bots with embedded ONNX models.
        .route("/api/bots/upload",
            post(bot_handler::upload_bot)
                .layer(DefaultBodyLimit::max(16 * 1024 * 1024)))
        .route("/api/bots/me",         get(bot_handler::get_my_bots))
        .route("/api/bots/active",     put(bot_handler::set_active_bot))
        .route("/api/bots/{slug}",     delete(bot_handler::delete_bot))
        .with_state(state)
}

/// Simple health check endpoint.
async fn health() -> &'static str {
    "Ludus — Status: ONLINE"
}
