use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};

use crate::domain::entities::player::Player;
use crate::presentation::middleware::auth::Claims;
use crate::presentation::state::AppState;

use super::game_handler::ErrorResponse;

// ─── Request / Response DTOs ────────────────────────────

#[derive(Deserialize)]
pub struct SignupRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub player_id: uuid::Uuid,
    pub username: String,
    pub elo_rating: i32,
}

#[derive(Serialize)]
pub struct ProfileResponse {
    pub id: uuid::Uuid,
    pub username: String,
    pub elo_rating: i32,
    pub games_played: u32,
    pub games_won: u32,
    pub games_lost: u32,
    pub games_drawn: u32,
    pub win_rate: f64,
}

// ─── Handlers ───────────────────────────────────────────

/// POST /api/auth/signup — Create a new account.
pub async fn signup(
    State(state): State<AppState>,
    Json(req): Json<SignupRequest>,
) -> impl IntoResponse {
    // Validate
    if req.username.len() < 3 || req.username.len() > 30 {
        return (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Le nom d'utilisateur doit contenir entre 3 et 30 caractères".to_string(),
            }),
        )
            .into_response();
    }
    if req.password.len() < 6 {
        return (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Le mot de passe doit contenir au moins 6 caractères".to_string(),
            }),
        )
            .into_response();
    }

    // Check if username taken
    let user_repo = match &state.user_repo {
        Some(repo) => repo,
        None => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorResponse {
                    error: "Auth service unavailable".to_string(),
                }),
            )
                .into_response()
        }
    };

    match user_repo.find_by_username(&req.username).await {
        Ok(Some(_)) => {
            return (
                StatusCode::CONFLICT,
                Json(ErrorResponse {
                    error: "Ce nom d'utilisateur est déjà pris".to_string(),
                }),
            )
                .into_response()
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: e.to_string(),
                }),
            )
                .into_response()
        }
        Ok(None) => {} // Username available
    }

    // Hash password
    let password_hash = match bcrypt::hash(&req.password, bcrypt::DEFAULT_COST) {
        Ok(h) => h,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: format!("Hash error: {}", e),
                }),
            )
                .into_response()
        }
    };

    // Create player
    let player = Player::new(req.username.clone(), password_hash);
    if let Err(e) = user_repo.save(&player).await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response();
    }

    // Generate JWT
    let token = match generate_token(&player) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: format!("Token error: {}", e),
                }),
            )
                .into_response()
        }
    };

    tracing::info!(username = %player.username, id = %player.id, "New user registered");

    (
        StatusCode::CREATED,
        Json(AuthResponse {
            token,
            player_id: player.id,
            username: player.username,
            elo_rating: player.elo_rating,
        }),
    )
        .into_response()
}

/// POST /api/auth/login — Authenticate and get JWT.
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    let user_repo = match &state.user_repo {
        Some(repo) => repo,
        None => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorResponse {
                    error: "Auth service unavailable".to_string(),
                }),
            )
                .into_response()
        }
    };

    // Find user
    let player = match user_repo.find_by_username(&req.username).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: "Nom d'utilisateur ou mot de passe incorrect".to_string(),
                }),
            )
                .into_response()
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: e.to_string(),
                }),
            )
                .into_response()
        }
    };

    // Verify password
    match bcrypt::verify(&req.password, &player.password_hash) {
        Ok(true) => {}
        _ => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: "Nom d'utilisateur ou mot de passe incorrect".to_string(),
                }),
            )
                .into_response()
        }
    }

    // Generate JWT
    let token = match generate_token(&player) {
        Ok(t) => t,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: format!("Token error: {}", e),
                }),
            )
                .into_response()
        }
    };

    tracing::info!(username = %player.username, "User logged in");

    (
        StatusCode::OK,
        Json(AuthResponse {
            token,
            player_id: player.id,
            username: player.username,
            elo_rating: player.elo_rating,
        }),
    )
        .into_response()
}

/// GET /api/auth/me — Get current user profile (requires JWT).
pub async fn me(
    State(state): State<AppState>,
    request: axum::extract::Request,
) -> impl IntoResponse {
    // Extract player_id from Authorization header
    let auth_header = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok());

    let token = match auth_header {
        Some(h) if h.starts_with("Bearer ") => &h[7..],
        _ => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: "Missing token".to_string(),
                }),
            )
                .into_response()
        }
    };

    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "dev-secret-change-in-production".to_string());

    let claims = match jsonwebtoken::decode::<Claims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(secret.as_bytes()),
        &jsonwebtoken::Validation::default(),
    ) {
        Ok(data) => data.claims,
        Err(e) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: format!("Invalid token: {}", e),
                }),
            )
                .into_response()
        }
    };

    let player_id: uuid::Uuid = match claims.sub.parse() {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "Invalid player ID in token".to_string(),
                }),
            )
                .into_response()
        }
    };

    let user_repo = match &state.user_repo {
        Some(repo) => repo,
        None => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorResponse {
                    error: "Auth service unavailable".to_string(),
                }),
            )
                .into_response()
        }
    };

    match user_repo.find_by_id(&player_id).await {
        Ok(Some(player)) => {
            let win_rate = player.win_rate();
            (
                StatusCode::OK,
                Json(ProfileResponse {
                    id: player.id,
                    username: player.username,
                    elo_rating: player.elo_rating,
                    games_played: player.games_played,
                    games_won: player.games_won,
                    games_lost: player.games_lost,
                    games_drawn: player.games_drawn,
                    win_rate,
                }),
            )
        }
        .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "User not found".to_string(),
            }),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// GET /api/leaderboard — Top players by ELO.
pub async fn leaderboard(State(state): State<AppState>) -> impl IntoResponse {
    let user_repo = match &state.user_repo {
        Some(repo) => repo,
        None => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorResponse {
                    error: "Auth service unavailable".to_string(),
                }),
            )
                .into_response()
        }
    };

    match user_repo.leaderboard(50).await {
        Ok(players) => {
            let entries: Vec<ProfileResponse> = players
                .into_iter()
                .map(|p| {
                    let win_rate = p.win_rate();
                    ProfileResponse {
                        id: p.id,
                        username: p.username,
                        elo_rating: p.elo_rating,
                        games_played: p.games_played,
                        games_won: p.games_won,
                        games_lost: p.games_lost,
                        games_drawn: p.games_drawn,
                        win_rate,
                    }
                })
                .collect();
            (StatusCode::OK, Json(entries)).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// Generate a JWT token for a player (24h expiry).
fn generate_token(player: &Player) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "dev-secret-change-in-production".to_string());

    let expiration = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::hours(24))
        .unwrap()
        .timestamp() as usize;

    let claims = Claims {
        sub: player.id.to_string(),
        username: player.username.clone(),
        exp: expiration,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

/// GET /api/users/:id — Public user info (name, ELO).
pub async fn get_user(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<uuid::Uuid>,
) -> impl IntoResponse {
    let user_repo = match &state.user_repo {
        Some(repo) => repo,
        None => {
            // Fallback: return the UUID as the name
            return (
                StatusCode::OK,
                Json(serde_json::json!({
                    "id": id.to_string(),
                    "username": id.to_string().chars().take(8).collect::<String>() + "...",
                    "elo_rating": 1200
                })),
            )
                .into_response();
        }
    };

    match user_repo.find_by_id(&id).await {
        Ok(Some(player)) => {
            let win_rate = player.win_rate();
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "id": player.id,
                    "username": player.username,
                    "elo_rating": player.elo_rating,
                    "games_played": player.games_played,
                    "win_rate": win_rate
                })),
            )
                .into_response()
        }
        _ => (
            StatusCode::OK,
            Json(serde_json::json!({
                "id": id.to_string(),
                "username": id.to_string().chars().take(8).collect::<String>() + "...",
                "elo_rating": 1200
            })),
        )
            .into_response(),
    }
}
