use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::use_cases::process_move::ProcessMove;
use crate::application::use_cases::resign_game::ResignGame;
use crate::application::use_cases::start_duel::StartDuel;
use crate::domain::active_game::GenericMove;
use crate::shared::types::{DuelMode, GameType, Stake};

use super::super::state::AppState;

// ─── Request / Response DTOs ───────────────────────────────

#[derive(Deserialize)]
pub struct CreateGameRequest {
    pub game_type: GameType,
    pub duel_mode: DuelMode,
    pub player_id: Uuid,
    pub stake_amount: u64,
}

#[derive(Serialize)]
pub struct CreateGameResponse {
    pub game_id: Uuid,
    pub message: String,
}

#[derive(Deserialize)]
pub struct JoinGameRequest {
    pub player_id: Uuid,
}

#[derive(Deserialize)]
pub struct MakeMoveRequest {
    pub player_id: Uuid,
    pub from: String,
    pub to: String,
    pub promotion: Option<String>,
}

#[derive(Serialize)]
pub struct MoveResponse {
    pub notation: String,
    pub status: String,
    pub turn: String,
    pub legal_moves: Vec<String>,
}

#[derive(Deserialize)]
pub struct ResignRequest {
    pub player_id: Uuid,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

// ─── Handlers ──────────────────────────────────────────────

/// POST /api/games — Create a new duel.
pub async fn create_game(
    State(state): State<AppState>,
    Json(req): Json<CreateGameRequest>,
) -> impl IntoResponse {
    let use_case = StartDuel::new(state.game_repo.clone(), state.game_cache.clone());

    match use_case
        .execute(
            req.game_type,
            req.duel_mode,
            req.player_id,
            Stake::new(req.stake_amount),
        )
        .await
    {
        Ok(game_id) => (
            StatusCode::CREATED,
            Json(CreateGameResponse {
                game_id,
                message: format!("⚔️ Duel created. Waiting for opponent."),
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

/// GET /api/games — List recent games.
pub async fn list_games(State(state): State<AppState>) -> impl IntoResponse {
    match state.game_repo.list_recent(20).await {
        Ok(games) => (StatusCode::OK, Json(games)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// GET /api/games/:id — Get game metadata.
pub async fn get_game(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    match state.game_repo.find_by_id(&id).await {
        Ok(Some(game)) => (StatusCode::OK, Json(game)).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Game {} not found", id),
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

/// POST /api/games/:id/join — Join an existing game.
pub async fn join_game(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<JoinGameRequest>,
) -> impl IntoResponse {
    let game = match state.game_repo.find_by_id(&id).await {
        Ok(Some(g)) => g,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: format!("Game {} not found", id),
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

    let mut game = game;
    match game.join(req.player_id) {
        Ok(()) => match state.game_repo.save(&game).await {
            Ok(()) => (
                StatusCode::OK,
                Json(serde_json::json!({
                    "message": "⚔️ Player joined! Duel begins.",
                    "game_id": id
                })),
            )
                .into_response(),
            Err(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: e.to_string(),
                }),
            )
                .into_response(),
        },
        Err(e) => (StatusCode::BAD_REQUEST, Json(ErrorResponse { error: e })).into_response(),
    }
}

/// POST /api/games/:id/moves — Make a move (works for all game types).
pub async fn make_move(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<MakeMoveRequest>,
) -> impl IntoResponse {
    let generic_move = GenericMove {
        from: req.from,
        to: req.to,
        extra: req.promotion,
    };

    let use_case = ProcessMove::new(state.game_repo.clone(), state.game_cache.clone());

    match use_case.execute(&id, &req.player_id, &generic_move).await {
        Ok(outcome) => (
            StatusCode::OK,
            Json(MoveResponse {
                notation: outcome.notation,
                status: format!("{:?}", outcome.status),
                turn: outcome.turn,
                legal_moves: outcome.legal_moves,
            }),
        )
            .into_response(),
        Err(e) => {
            let status = match &e {
                crate::shared::errors::LudusError::InvalidMove(_) => StatusCode::BAD_REQUEST,
                crate::shared::errors::LudusError::NotYourTurn => StatusCode::FORBIDDEN,
                crate::shared::errors::LudusError::GameNotFound(_) => StatusCode::NOT_FOUND,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (
                status,
                Json(ErrorResponse {
                    error: e.to_string(),
                }),
            )
                .into_response()
        }
    }
}

/// POST /api/games/:id/resign — Resign from a game.
pub async fn resign(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<ResignRequest>,
) -> impl IntoResponse {
    let use_case = ResignGame::new(state.game_repo.clone(), state.game_cache.clone());

    match use_case.execute(&id, &req.player_id).await {
        Ok(result) => (StatusCode::OK, Json(result)).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// GET /api/games/:id/state — Get the live game engine state.
pub async fn get_game_engine_state(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match state.game_cache.get(&id).await {
        Ok(Some(active_game)) => {
            let snapshot = active_game.snapshot();
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "turn": snapshot.turn,
                    "status": format!("{:?}", snapshot.status),
                    "legal_moves": snapshot.legal_moves,
                    "move_history": snapshot.move_history,
                })),
            )
                .into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Game {} not in active play", id),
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
