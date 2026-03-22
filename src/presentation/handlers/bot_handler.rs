/// Bot upload/management REST endpoints.
///
/// Routes:
///   POST   /api/bots/upload   — upload .wasm file (JWT required)
///   GET    /api/bots/me       — check if a bot is registered
///   DELETE /api/bots/me       — remove registered bot
use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Serialize;
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;

use crate::presentation::middleware::auth::Claims;
use crate::presentation::state::AppState;

// Directory where WASM bots are stored: data/bots/<user_id>.wasm
const BOT_DIR: &str = "data/bots";

// Max allowed .wasm file size: 16 MB (matches sandbox memory limit).
// Neural bots embed an ONNX model and need ~10-15 MB.
const MAX_WASM_SIZE: usize = 16 * 1024 * 1024;

#[derive(Serialize)]
struct BotInfo {
    registered: bool,
    path: Option<String>,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

fn bot_path(user_id: &str) -> PathBuf {
    PathBuf::from(BOT_DIR).join(format!("{}.wasm", user_id))
}

/// POST /api/bots/upload
///
/// Expects raw binary body (the .wasm file).
/// Requires JWT Authorization header.
pub async fn upload_bot(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    // ── Authenticate ────────────────────────────────────────────────────────
    let claims = match extract_claims(&headers, &state) {
        Ok(c) => c,
        Err(e) => {
            return (StatusCode::UNAUTHORIZED, Json(ErrorResponse { error: e })).into_response();
        }
    };

    // ── Size limit ──────────────────────────────────────────────────────────
    if body.len() > MAX_WASM_SIZE {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(ErrorResponse {
                error: format!(
                    "WASM file too large (max {} MB)",
                    MAX_WASM_SIZE / 1024 / 1024
                ),
            }),
        )
            .into_response();
    }

    // ── Basic WASM magic bytes check ("\0asm") ──────────────────────────────
    if body.len() < 4 || &body[0..4] != b"\0asm" {
        return (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Not a valid WASM file (missing magic bytes \\0asm)".to_string(),
            }),
        )
            .into_response();
    }

    // ── Quick sandbox smoke test before saving ───────────────────────────────
    // We just try to compile the module; we don't call it yet.
    let test_result = state
        .bot_executor
        .execute(&body, r#"{"type":"ping"}"#)
        .await;

    // If it's a compile error, reject it. Fuel/trap errors are OK (bot is syntactically valid).
    if let Err(crate::application::ports::bot_executor::BotError::CompileError(msg)) = test_result {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ErrorResponse {
                error: format!("WASM compile error: {}", msg),
            }),
        )
            .into_response();
    }

    // ── Save to disk ────────────────────────────────────────────────────────
    let path = bot_path(&claims.sub);

    // Ensure directory exists
    if let Err(e) = tokio::fs::create_dir_all(BOT_DIR).await {
        tracing::error!("Failed to create bot dir: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Storage error".to_string(),
            }),
        )
            .into_response();
    }

    let mut file = match tokio::fs::File::create(&path).await {
        Ok(f) => f,
        Err(e) => {
            tracing::error!("Failed to create bot file: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "Storage error".to_string(),
                }),
            )
                .into_response();
        }
    };

    if let Err(e) = file.write_all(&body).await {
        tracing::error!("Failed to write bot file: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Storage error".to_string(),
            }),
        )
            .into_response();
    }

    tracing::info!(user = %claims.sub, "Bot uploaded ({} bytes)", body.len());

    (
        StatusCode::OK,
        Json(serde_json::json!({
            "ok": true,
            "message": "Bot registered successfully!",
            "size": body.len()
        })),
    )
        .into_response()
}

/// GET /api/bots/me
pub async fn get_my_bot(State(_state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &_state) {
        Ok(c) => c,
        Err(e) => {
            return (StatusCode::UNAUTHORIZED, Json(ErrorResponse { error: e })).into_response();
        }
    };

    let path = bot_path(&claims.sub);
    let registered = path.exists();

    Json(BotInfo {
        registered,
        path: if registered {
            Some(path.to_string_lossy().into_owned())
        } else {
            None
        },
    })
    .into_response()
}

/// DELETE /api/bots/me
pub async fn delete_my_bot(
    State(_state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &_state) {
        Ok(c) => c,
        Err(e) => {
            return (StatusCode::UNAUTHORIZED, Json(ErrorResponse { error: e })).into_response();
        }
    };

    let path = bot_path(&claims.sub);
    if path.exists() {
        let _ = tokio::fs::remove_file(&path).await;
    }

    Json(serde_json::json!({ "ok": true })).into_response()
}

// ─── Helper: Extract JWT Claims from header ──────────────

fn extract_claims(headers: &HeaderMap, state: &AppState) -> Result<Claims, String> {
    use jsonwebtoken::{decode, DecodingKey, Validation};

    let auth_header = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| "Missing Authorization header".to_string())?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| "Authorization header must start with 'Bearer '".to_string())?;

    // Use the JWT secret from env (same as auth middleware)
    //let secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "ludus_default_secret".to_string());
    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "dev-secret-change-in-production".to_string());

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|e| format!("Invalid token: {}", e))
}
