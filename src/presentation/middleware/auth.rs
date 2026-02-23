use axum::{
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

/// JWT claims structure.
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// Subject (user/player ID).
    pub sub: String,
    /// Username.
    pub username: String,
    /// Expiration time (as UTC timestamp).
    pub exp: usize,
}

/// Auth middleware — validates JWT token from Authorization header.
/// Currently a placeholder that can be enabled on specific routes.
pub async fn auth_middleware(request: Request, next: Next) -> Result<Response, Response> {
    let auth_header = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok());

    let token = match auth_header {
        Some(h) if h.starts_with("Bearer ") => &h[7..],
        _ => {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "Missing or invalid Authorization header" })),
            )
                .into_response());
        }
    };

    // Get JWT secret from environment
    let secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "dev-secret-change-in-production".to_string());

    match decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    ) {
        Ok(_token_data) => {
            // Token is valid, proceed with the request
            // In production, you'd insert claims into request extensions:
            // request.extensions_mut().insert(token_data.claims);
            Ok(next.run(request).await)
        }
        Err(e) => Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": format!("Invalid token: {}", e) })),
        )
            .into_response()),
    }
}
