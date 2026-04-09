/// Bot management REST endpoints — "Bot Garage"
///
/// Storage layout:
///   data/bots/<user_id>/registry.json   — metadata + active selection
///   data/bots/<user_id>/<slug>.wasm     — compiled WASM files
///
/// Routes:
///   POST   /api/bots/upload         — upload .wasm with X-Bot-Name header
///   GET    /api/bots/me             — list all bots + active
///   DELETE /api/bots/{slug}         — remove a specific bot
///   PUT    /api/bots/active         — set active bot { "slug": "..." }
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;

use crate::presentation::middleware::auth::Claims;
use crate::presentation::state::AppState;

const BOT_DIR: &str = "data/bots";
const MAX_WASM_SIZE: usize = 16 * 1024 * 1024; // 16 MB
const MAX_BOTS_PER_USER: usize = 10;

// ─── Data Model ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotMeta {
    pub name:         String,
    pub slug:         String,
    pub size_bytes:   usize,
    pub uploaded_at:  String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BotRegistry {
    pub bots:   Vec<BotMeta>,
    pub active: Option<String>, // slug of the active bot
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

// ─── Paths ───────────────────────────────────────────────────────────────────

fn user_dir(user_id: &str) -> PathBuf {
    PathBuf::from(BOT_DIR).join(user_id)
}

fn registry_path(user_id: &str) -> PathBuf {
    user_dir(user_id).join("registry.json")
}

fn wasm_path(user_id: &str, slug: &str) -> PathBuf {
    user_dir(user_id).join(format!("{}.wasm", slug))
}

/// Returns the path to the active bot's WASM, or None if no active bot.
pub fn active_bot_path(user_id: &str) -> Option<PathBuf> {
    let reg = load_registry_sync(user_id)?;
    let slug = reg.active?;
    let path = wasm_path(user_id, &slug);
    if path.exists() { Some(path) } else { None }
}

// ─── Registry I/O ────────────────────────────────────────────────────────────

async fn load_registry(user_id: &str) -> BotRegistry {
    let path = registry_path(user_id);
    match tokio::fs::read_to_string(&path).await {
        Ok(s)  => serde_json::from_str(&s).unwrap_or_default(),
        Err(_) => BotRegistry::default(),
    }
}

fn load_registry_sync(user_id: &str) -> Option<BotRegistry> {
    let path = registry_path(user_id);
    let s = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&s).ok()
}

async fn save_registry(user_id: &str, reg: &BotRegistry) -> std::io::Result<()> {
    let path = registry_path(user_id);
    let json = serde_json::to_string_pretty(reg).unwrap();
    tokio::fs::write(path, json).await
}

/// Slugify a bot name: lowercase, spaces→underscores, strip non-alphanumeric.
fn slugify(name: &str) -> String {
    let s: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    // Collapse consecutive underscores and trim
    let mut slug = String::new();
    let mut last_underscore = true;
    for c in s.chars() {
        if c == '_' {
            if !last_underscore { slug.push('_'); }
            last_underscore = true;
        } else {
            slug.push(c);
            last_underscore = false;
        }
    }
    slug.trim_matches('_').to_string()
}

// ─── POST /api/bots/upload ───────────────────────────────────────────────────

pub async fn upload_bot(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state) {
        Ok(c)  => c,
        Err(e) => return err(StatusCode::UNAUTHORIZED, e),
    };

    // ── Bot name from header ──────────────────────────────────────────────────
    let bot_name = headers
        .get("X-Bot-Name")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("Mon Bot")
        .trim()
        .to_string();
    let bot_name = if bot_name.is_empty() { "Mon Bot".to_string() } else { bot_name };
    let mut slug = slugify(&bot_name);
    if slug.is_empty() { slug = "bot".to_string(); }

    // ── Size check ───────────────────────────────────────────────────────────
    if body.len() > MAX_WASM_SIZE {
        return err(StatusCode::PAYLOAD_TOO_LARGE,
            format!("WASM trop grand (max {} MB)", MAX_WASM_SIZE / 1024 / 1024));
    }

    // ── WASM magic bytes ─────────────────────────────────────────────────────
    if body.len() < 4 || &body[0..4] != b"\0asm" {
        return err(StatusCode::BAD_REQUEST, "Pas un fichier WASM valide (magic bytes \\0asm manquants)".into());
    }

    // ── Load registry + quota ─────────────────────────────────────────────────
    let dir = user_dir(&claims.sub);
    if let Err(e) = tokio::fs::create_dir_all(&dir).await {
        tracing::error!("create bot dir: {}", e);
        return err(StatusCode::INTERNAL_SERVER_ERROR, "Storage error".into());
    }

    let mut registry = load_registry(&claims.sub).await;
    if registry.bots.len() >= MAX_BOTS_PER_USER && !registry.bots.iter().any(|b| b.slug == slug) {
        return err(StatusCode::UNPROCESSABLE_ENTITY,
            format!("Limite de {} bots atteinte", MAX_BOTS_PER_USER));
    }

    // ── Make slug unique if needed ───────────────────────────────────────────
    if registry.bots.iter().any(|b| b.slug == slug) {
        let base = slug.clone();
        let mut i = 2u32;
        loop {
            let candidate = format!("{}_{}", base, i);
            if !registry.bots.iter().any(|b| b.slug == candidate) {
                slug = candidate;
                break;
            }
            i += 1;
        }
    }

    // ── Write WASM file ───────────────────────────────────────────────────────
    let path = wasm_path(&claims.sub, &slug);
    let mut file = match tokio::fs::File::create(&path).await {
        Ok(f)  => f,
        Err(e) => {
            tracing::error!("create bot file: {}", e);
            return err(StatusCode::INTERNAL_SERVER_ERROR, "Storage error".into());
        }
    };
    if let Err(e) = file.write_all(&body).await {
        tracing::error!("write bot file: {}", e);
        return err(StatusCode::INTERNAL_SERVER_ERROR, "Storage error".into());
    }

    // ── Update registry ───────────────────────────────────────────────────────
    let meta = BotMeta {
        name:        bot_name.clone(),
        slug:        slug.clone(),
        size_bytes:  body.len(),
        uploaded_at: chrono::Utc::now().to_rfc3339(),
    };
    registry.bots.push(meta);

    // First bot becomes active automatically
    if registry.active.is_none() {
        registry.active = Some(slug.clone());
    }

    if let Err(e) = save_registry(&claims.sub, &registry).await {
        tracing::error!("save registry: {}", e);
    }

    tracing::info!(user = %claims.sub, bot = %slug, size = body.len(), "Bot uploaded");

    (StatusCode::OK, Json(serde_json::json!({
        "ok": true,
        "slug": slug,
        "name": bot_name,
        "size": body.len(),
        "active": registry.active.as_deref() == Some(&slug),
    }))).into_response()
}

// ─── GET /api/bots/me ────────────────────────────────────────────────────────

pub async fn get_my_bots(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state) {
        Ok(c)  => c,
        Err(e) => return err(StatusCode::UNAUTHORIZED, e),
    };
    let registry = load_registry(&claims.sub).await;
    Json(registry).into_response()
}

// ─── DELETE /api/bots/{slug} ─────────────────────────────────────────────────

pub async fn delete_bot(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state) {
        Ok(c)  => c,
        Err(e) => return err(StatusCode::UNAUTHORIZED, e),
    };

    let mut registry = load_registry(&claims.sub).await;

    if !registry.bots.iter().any(|b| b.slug == slug) {
        return err(StatusCode::NOT_FOUND, format!("Bot '{}' introuvable", slug));
    }

    // Delete WASM file
    let path = wasm_path(&claims.sub, &slug);
    let _ = tokio::fs::remove_file(&path).await;

    // Update registry
    registry.bots.retain(|b| b.slug != slug);
    if registry.active.as_deref() == Some(&slug) {
        registry.active = registry.bots.first().map(|b| b.slug.clone());
    }
    let _ = save_registry(&claims.sub, &registry).await;

    Json(serde_json::json!({ "ok": true, "active": registry.active })).into_response()
}

// ─── PUT /api/bots/active ────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct SetActiveBody {
    slug: String,
}

pub async fn set_active_bot(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SetActiveBody>,
) -> impl IntoResponse {
    let claims = match extract_claims(&headers, &state) {
        Ok(c)  => c,
        Err(e) => return err(StatusCode::UNAUTHORIZED, e),
    };

    let mut registry = load_registry(&claims.sub).await;

    if !registry.bots.iter().any(|b| b.slug == body.slug) {
        return err(StatusCode::NOT_FOUND, format!("Bot '{}' introuvable", body.slug));
    }

    registry.active = Some(body.slug.clone());
    let _ = save_registry(&claims.sub, &registry).await;

    Json(serde_json::json!({ "ok": true, "active": body.slug })).into_response()
}

// ─── Helper: JWT ─────────────────────────────────────────────────────────────

fn extract_claims(headers: &HeaderMap, state: &AppState) -> Result<Claims, String> {
    use jsonwebtoken::{decode, DecodingKey, Validation};
    let auth = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| "Missing Authorization header".to_string())?;
    let token = auth
        .strip_prefix("Bearer ")
        .ok_or_else(|| "Authorization must start with 'Bearer '".to_string())?;
    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "dev-secret-change-in-production".to_string());
    decode::<Claims>(token, &DecodingKey::from_secret(secret.as_bytes()), &Validation::default())
        .map(|d| d.claims)
        .map_err(|e| format!("Token invalide: {}", e))
}

fn err(status: StatusCode, msg: String) -> axum::response::Response {
    (status, Json(ErrorResponse { error: msg })).into_response()
}
