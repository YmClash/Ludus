use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    response::IntoResponse,
};
use uuid::Uuid;

use crate::application::use_cases::process_move::ProcessMove;
use crate::domain::active_game::GenericMove;

use super::messages::{ClientMessage, ServerMessage};
use crate::presentation::state::AppState;

/// WebSocket upgrade handler — GET /ws/game/:id
pub async fn ws_upgrade(
    ws: WebSocketUpgrade,
    Path(game_id): Path<Uuid>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, game_id, state))
}

/// Handle an active WebSocket connection for a game.
async fn handle_ws(mut socket: WebSocket, game_id: Uuid, state: AppState) {
    tracing::info!(game_id = %game_id, "WebSocket connected");

    // Send initial game state
    if let Ok(Some(active_game)) = state.game_cache.get(&game_id).await {
        let snapshot = active_game.snapshot();
        let msg = ServerMessage::GameState {
            turn: snapshot.turn,
            status: format!("{:?}", snapshot.status),
            legal_moves: snapshot.legal_moves,
            move_history: snapshot.move_history,
        };
        let _ = socket
            .send(Message::Text(serde_json::to_string(&msg).unwrap().into()))
            .await;
    }

    // Process incoming messages
    while let Some(Ok(msg)) = socket.recv().await {
        match msg {
            Message::Text(text) => {
                let response = handle_client_message(&text, game_id, &state).await;
                let json = serde_json::to_string(&response).unwrap();
                if socket.send(Message::Text(json.into())).await.is_err() {
                    break;
                }

                // If game is over after a move, send game over notification
                if let ServerMessage::MoveAccepted { ref status, .. } = response {
                    if ServerMessage::is_terminal_status(status) {
                        let game_over = ServerMessage::GameOver {
                            status: status.clone(),
                        };
                        let _ = socket
                            .send(Message::Text(
                                serde_json::to_string(&game_over).unwrap().into(),
                            ))
                            .await;
                    }
                }

                // After a move or state request, also send updated state
                match response {
                    ServerMessage::MoveAccepted { .. } | ServerMessage::GameState { .. } => {}
                    _ => {}
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }

    tracing::info!(game_id = %game_id, "WebSocket disconnected");
}

/// Process a client message and return a server response.
async fn handle_client_message(text: &str, game_id: Uuid, state: &AppState) -> ServerMessage {
    let client_msg: ClientMessage = match serde_json::from_str(text) {
        Ok(msg) => msg,
        Err(e) => {
            return ServerMessage::Error {
                message: format!("Invalid message: {}", e),
            }
        }
    };

    match client_msg {
        ClientMessage::MakeMove {
            player_id,
            from,
            to,
            promotion,
        } => {
            let player_uuid = match Uuid::parse_str(&player_id) {
                Ok(id) => id,
                Err(_) => {
                    return ServerMessage::Error {
                        message: "Invalid player ID".to_string(),
                    }
                }
            };

            let generic_move = GenericMove {
                from,
                to,
                extra: promotion,
            };

            let use_case = ProcessMove::new(state.game_repo.clone(), state.game_cache.clone());

            match use_case
                .execute(&game_id, &player_uuid, &generic_move)
                .await
            {
                Ok(outcome) => ServerMessage::MoveAccepted {
                    notation: outcome.notation,
                    status: format!("{:?}", outcome.status),
                },
                Err(e) => ServerMessage::MoveRejected {
                    reason: e.to_string(),
                },
            }
        }

        ClientMessage::Resign { player_id } => {
            let player_uuid = match Uuid::parse_str(&player_id) {
                Ok(id) => id,
                Err(_) => {
                    return ServerMessage::Error {
                        message: "Invalid player ID".to_string(),
                    }
                }
            };

            let use_case = crate::application::use_cases::resign_game::ResignGame::new(
                state.game_repo.clone(),
                state.game_cache.clone(),
            );

            match use_case.execute(&game_id, &player_uuid).await {
                Ok(_) => ServerMessage::GameOver {
                    status: "Resigned".to_string(),
                },
                Err(e) => ServerMessage::Error {
                    message: e.to_string(),
                },
            }
        }

        ClientMessage::GetState => match state.game_cache.get(&game_id).await {
            Ok(Some(active_game)) => {
                let snapshot = active_game.snapshot();
                ServerMessage::GameState {
                    turn: snapshot.turn,
                    status: format!("{:?}", snapshot.status),
                    legal_moves: snapshot.legal_moves,
                    move_history: snapshot.move_history,
                }
            }
            _ => ServerMessage::Error {
                message: "Game not found".to_string(),
            },
        },
    }
}
