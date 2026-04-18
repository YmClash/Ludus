use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use uuid::Uuid;

use crate::application::use_cases::process_move::ProcessMove;
use crate::domain::active_game::{GenericMove, MoveOutcome};

use crate::shared::types::{DuelMode, GameStatus};

use super::messages::{ClientMessage, ServerMessage};
use super::sessions::BroadcastMsg;
use crate::presentation::state::AppState;

use crate::presentation::handlers::bot_handler::active_bot_path;

/// WebSocket upgrade handler — GET /ws/game/:id
pub async fn ws_upgrade(
    ws: WebSocketUpgrade,
    Path(game_id): Path<Uuid>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, game_id, state))
}

/// Handle an active WebSocket connection for a game.
async fn handle_ws(socket: WebSocket, game_id: Uuid, state: AppState) {
    tracing::info!(game_id = %game_id, "WebSocket connected");

    // Join the broadcast room for this game
    let (tx, mut rx) = state.sessions.join(game_id).await;

    // Split socket into sender/receiver
    let (mut ws_sender, mut ws_receiver) = socket.split();

    // Send initial game state to this player
    if let Ok(Some(active_game)) = state.game_cache.get(&game_id).await {
        let snapshot = active_game.snapshot();
        let msg = ServerMessage::GameState {
            turn: snapshot.turn,
            status: format!("{:?}", snapshot.status),
            legal_moves: snapshot.legal_moves,
            move_history: snapshot.move_history,
            board: snapshot.board,
        };
        let _ = ws_sender
            .send(Message::Text(serde_json::to_string(&msg).unwrap().into()))
            .await;

        // Bootstrap BotVsBot: start ONE dedicated loop per game.
        // Guard with active_bot_games to prevent duplicate loops on reconnect.
        if active_game.status() == GameStatus::InProgress {
            if let Ok(Some(game)) = state.game_repo.find_by_id(&game_id).await {
                if game.duel_mode == DuelMode::BotVsBot {
                    // Atomic check-and-insert: only spawn if not already running
                    let already_running = {
                        let mut guard = state.active_bot_games.lock().unwrap();
                        !guard.insert(game_id) // insert returns false if already present
                    };
                    if !already_running {
                        let state_loop = state.clone();
                        let tx_loop = tx.clone();
                        tokio::spawn(async move {
                            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                            loop {
                                let played =
                                    try_bot_move(game_id, state_loop.clone(), tx_loop.clone())
                                        .await;
                                if !played {
                                    break;
                                }
                                tokio::time::sleep(tokio::time::Duration::from_millis(600)).await;
                            }
                            // Remove from active set so a future game can restart
                            let mut guard = state_loop.active_bot_games.lock().unwrap();
                            guard.remove(&game_id);
                            tracing::info!(game_id = %game_id, "🤖 BotVsBot loop ended");
                        });
                    } else {
                        tracing::debug!(game_id = %game_id, "🤖 BotVsBot loop already running, skipping duplicate spawn");
                    }
                }
            }
        }
    }

    // Channel to forward both broadcast messages and pings to the sender task
    let (inner_tx, mut inner_rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
    let inner_tx_ping = inner_tx.clone();
    let inner_tx_broadcast = inner_tx.clone();

    // Task 1a: Forward inner_rx → WebSocket sender
    let mut send_task = tokio::spawn(async move {
        while let Some(msg) = inner_rx.recv().await {
            if ws_sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    // Task 1b: Relay broadcast channel → inner_tx
    let mut relay_task = tokio::spawn(async move {
        while let Ok(broadcast) = rx.recv().await {
            let _ = inner_tx_broadcast.send(Message::Text(broadcast.json.into()));
        }
    });

    // Task 1c: Heartbeat — ping every 30s
    let mut ping_task = tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(30));
        loop {
            interval.tick().await;
            let _ = inner_tx_ping.send(Message::Ping(vec![].into()));
        }
    });

    // Task 2: Receive messages from this WebSocket → process + broadcast
    let tx2 = tx.clone();
    let state2 = state.clone();
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = ws_receiver.next().await {
            match msg {
                Message::Text(text) => {
                    tracing::info!(game_id = %game_id, "WS recv: {}", text);
                    let response = handle_client_message(&text, game_id, &state2).await;
                    let json = serde_json::to_string(&response).unwrap();
                    tracing::info!(game_id = %game_id, "WS response type: {:?}", std::mem::discriminant(&response));

                    // If move accepted, broadcast updated state to ALL players
                    if let ServerMessage::MoveAccepted { ref status, .. } = response {
                        // Broadcast the MoveAccepted to all
                        let send_result = tx2.send(BroadcastMsg { json: json.clone() });
                        tracing::info!(game_id = %game_id, receivers = ?send_result.map(|n| n), "Broadcast MoveAccepted");

                        // Also broadcast updated GameState so all clients refresh
                        if let Ok(Some(active_game)) = state2.game_cache.get(&game_id).await {
                            let snapshot = active_game.snapshot();
                            let state_msg = ServerMessage::GameState {
                                turn: snapshot.turn,
                                status: format!("{:?}", snapshot.status),
                                legal_moves: snapshot.legal_moves,
                                move_history: snapshot.move_history,
                                board: snapshot.board,
                            };
                            let send_result = tx2.send(BroadcastMsg {
                                json: serde_json::to_string(&state_msg).unwrap(),
                            });
                            tracing::info!(game_id = %game_id, receivers = ?send_result.map(|n| n), "Broadcast GameState with board");
                        }

                        // If game over, broadcast that too
                        if ServerMessage::is_terminal_status(status) {
                            let game_over = ServerMessage::GameOver {
                                status: status.clone(),
                            };
                            let _ = tx2.send(BroadcastMsg {
                                json: serde_json::to_string(&game_over).unwrap(),
                            });
                        } else {
                            // 🤖 HumanVsBot: trigger a single bot move for the next player
                            let state_bot = state2.clone();
                            let tx_bot = tx2.clone();
                            tokio::spawn(async move {
                                tokio::time::sleep(tokio::time::Duration::from_millis(400)).await;
                                try_bot_move(game_id, state_bot, tx_bot).await;
                            });
                        }
                    } else if let ServerMessage::DiceRolled { .. } = response {
                        // Broadcast DiceRolled to all players
                        let _ = tx2.send(BroadcastMsg { json });

                        // Also broadcast updated GameState so all clients get the new turn
                        if let Ok(Some(active_game)) = state2.game_cache.get(&game_id).await {
                            let snapshot = active_game.snapshot();
                            let state_msg = ServerMessage::GameState {
                                turn: snapshot.turn,
                                status: format!("{:?}", snapshot.status),
                                legal_moves: snapshot.legal_moves,
                                move_history: snapshot.move_history,
                                board: snapshot.board,
                            };
                            let _ = tx2.send(BroadcastMsg {
                                json: serde_json::to_string(&state_msg).unwrap(),
                            });
                        }
                    } else if let ServerMessage::GameOver { .. } = response {
                        // Resignation — broadcast to all
                        let _ = tx2.send(BroadcastMsg { json });
                    } else {
                        // Errors or state requests — broadcast (harmless)
                        let _ = tx2.send(BroadcastMsg { json });
                    }
                }
                Message::Pong(_) => {
                    tracing::debug!(game_id = %game_id, "WS pong received");
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    // Wait for any task to finish, then abort the others
    tokio::select! {
        _ = &mut send_task  => { recv_task.abort(); relay_task.abort(); ping_task.abort(); }
        _ = &mut recv_task  => { send_task.abort(); relay_task.abort(); ping_task.abort(); }
        _ = &mut relay_task => { send_task.abort(); recv_task.abort();  ping_task.abort(); }
        _ = &mut ping_task  => { send_task.abort(); recv_task.abort();  relay_task.abort(); }
    }

    // Cleanup
    state.sessions.cleanup(&game_id).await;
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
                    board: snapshot.board,
                }
            }
            _ => ServerMessage::Error {
                message: "Game not found".to_string(),
            },
        },

        ClientMessage::RollDice { player_id } => {
            let player_uuid = match Uuid::parse_str(&player_id) {
                Ok(id) => id,
                Err(_) => {
                    return ServerMessage::Error {
                        message: "Invalid player ID".to_string(),
                    }
                }
            };

            match state.game_cache.get(&game_id).await {
                Ok(Some(mut active_game)) => {
                    use crate::domain::active_game::ActiveGame;
                    if let ActiveGame::Ludo(ref mut ludo_game) = active_game {
                        let game = match state.game_repo.find_by_id(&game_id).await {
                            Ok(Some(g)) => g,
                            _ => {
                                return ServerMessage::Error {
                                    message: "Game not found in database".to_string(),
                                }
                            }
                        };
                        let is_correct_player = if ludo_game.current_player == 0 {
                            player_uuid == game.player_white
                        } else {
                            game.player_black.as_ref() == Some(&player_uuid)
                        };
                        if !is_correct_player {
                            return ServerMessage::MoveRejected {
                                reason: "Ce n'est pas votre tour !".to_string(),
                            };
                        }

                        let dice_value = ludo_game.roll_dice();
                        let legal_moves: Vec<String> = ludo_game
                            .legal_moves()
                            .iter()
                            .map(|m| m.to_notation())
                            .collect();

                        if legal_moves.is_empty() {
                            ludo_game.skip_turn();
                        }

                        let _ = state.game_cache.store(&game_id, &active_game).await;

                        ServerMessage::DiceRolled {
                            value: dice_value,
                            legal_moves,
                        }
                    } else {
                        ServerMessage::Error {
                            message: "RollDice is only for Ludo games".to_string(),
                        }
                    }
                }
                _ => ServerMessage::Error {
                    message: "Game not found".to_string(),
                },
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Bot Auto-Play Engine
// ─────────────────────────────────────────────────────────────────────────────

/// Parse bot output into (from, to, promotion).
/// All returned values are owned Strings — no non-Send borrow crosses an await.
/// Automatically adds queen promotion when a pawn reaches the back rank.
fn parse_bot_move(move_json: &str) -> Option<(String, String, Option<String>)> {
    // Try JSON object: {"from":"e2","to":"e4"} or {"from":"e2","to":"e4","promotion":"q"}
    if let Ok(obj) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(move_json) {
        let from = obj
            .get("from")
            .and_then(|v| v.as_str())
            .map(str::to_owned)?;
        let to = obj.get("to").and_then(|v| v.as_str()).map(str::to_owned)?;
        let extra = obj
            .get("promotion")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
            .or_else(|| auto_promotion(&to));
        return Some((from, to, extra));
    }
    // Try JSON-quoted UCI string: "\"e2e4\""
    if let Ok(s) = serde_json::from_str::<String>(move_json) {
        if s.len() >= 4 {
            let to = s[2..4].to_owned();
            let extra = if s.len() == 5 {
                Some(s[4..5].to_owned())
            } else {
                auto_promotion(&to)
            };
            return Some((s[0..2].to_owned(), to, extra));
        }
    }
    // Try plain UCI text: e2e4 or e7e8q
    let t = move_json.trim();
    if t.len() >= 4 {
        let to = t[2..4].to_owned();
        let extra = if t.len() >= 5 {
            Some(t[4..5].to_owned())
        } else {
            auto_promotion(&to)
        };
        Some((t[0..2].to_owned(), to, extra))
    } else {
        None
    }
}

/// If a move ends on rank 1 or rank 8 it's a pawn promotion — default to queen.
fn auto_promotion(to_square: &str) -> Option<String> {
    if to_square.ends_with('1') || to_square.ends_with('8') {
        Some("q".to_owned())
    } else {
        None
    }
}

/// Try to play a **single** bot move for the current player.
///
/// Returns `true` if a move was successfully played (BotVsBot caller should loop),
/// `false` if the game is over, no bot file exists, or an error occurred.
///
/// **Send-safe**: all non-Send locals are dropped before every `.await` by using
/// explicit scoped `{ ... }` blocks. The function takes owned (`AppState`, `Sender`)
/// so it compiles cleanly with `tokio::spawn`.
async fn try_bot_move(
    game_id: Uuid,
    state: AppState,
    tx: tokio::sync::broadcast::Sender<BroadcastMsg>,
) -> bool {
    // ── 1. Game status + whose turn ──────────────────────────────────────────
    // Scoped block: `g` (ActiveGame, not Send) is dropped before the next .await.
    let (is_terminal, is_first_player) = {
        match state.game_cache.get(&game_id).await {
            Ok(Some(g)) => (g.status().is_terminal(), g.is_first_player_turn()),
            _ => return false,
        }
    };
    if is_terminal {
        // Free warm sessions for this finished game
        state.orchestrator.cleanup_game(game_id);
        return false;
    }

    // ── 2. Current player UUID ───────────────────────────────────────────────
    let current_player_id = {
        match state.game_repo.find_by_id(&game_id).await {
            Ok(Some(g)) => {
                if is_first_player {
                    g.player_white
                } else {
                    match g.player_black {
                        Some(id) => id,
                        None => return false,
                    }
                }
            }
            _ => return false,
        }
    };

    // ── 3. Read active bot WASM ──────────────────────────────────────────────
    let wasm_path = match active_bot_path(&current_player_id.to_string()) {
        Some(p) => p,
        None => {
            // No active bot for this player — human's turn, stop the loop
            return false;
        }
    };
    let wasm_bytes: Vec<u8> = match tokio::fs::read(&wasm_path).await {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!(player = %current_player_id, "Bot WASM read error: {}", e);
            return false;
        }
    };

    // ── 4. Build GameState JSON ──────────────────────────────────────────────
    // Scoped block: `ag` and `snap` are dropped before the execute .await.
    let state_json: String = {
        let ag = match state.game_cache.get(&game_id).await {
            Ok(Some(g)) => g,
            _ => return false,
        };
        let snap = ag.snapshot();
        serde_json::json!({
            "turn": snap.turn,
            "status": format!("{:?}", ag.status()),
            "legal_moves": snap.legal_moves,
            "move_history": snap.move_history,
            "board": snap.board,
        })
        .to_string()
    };

    // ── 5. Execute bot via MatchOrchestrator (warm session) ──────────────────
    // First call: compiles module (or hits cache) + creates WarmSession (model loads once).
    // Subsequent calls: reuses warm instance — model state persists, ~0ms overhead.
    tracing::info!(game_id = %game_id, player = %current_player_id, "🤖 Bot thinking...");
    let move_json: String = match state
        .orchestrator
        .execute_for_session(game_id, current_player_id, wasm_bytes, state_json)
        .await
    {
        Ok(j) => j,
        Err(e) => {
            tracing::warn!(game_id = %game_id, "Orchestrator error: {}", e);
            return false;
        }
    };

    // ── 6. Parse move (pure sync — no .await) ───────────────────────────────
    // If the bot returned garbage, we'll still run apply_move_or_fallback with it;
    // apply_move_or_fallback will try the bot move first (it will fail), then fall
    // back to iterating all current legal moves automatically.
    let (from, to, extra) = parse_bot_move(&move_json).unwrap_or_else(|| {
        tracing::warn!(game_id = %game_id, "Bot bad move output: {:?} — will use fallback", move_json);
        (String::new(), String::new(), None) // sentinel: empty move will fail, triggering fallback
    });

    // ── 7. Apply move — with full fallback over all current legal moves ─────────
    let outcome = apply_move_or_fallback(
        game_id,
        &state,
        &current_player_id,
        from.clone(),
        to.clone(),
        extra.clone(),
    )
    .await;

    let outcome = match outcome {
        Some(o) => o,
        None => {
            tracing::warn!(game_id = %game_id, "All legal moves rejected — stopping bot loop");
            return false;
        }
    };

    // ── 8. Broadcast the outcome ─────────────────────────────────────────────
    tracing::info!(
        game_id = %game_id, player = %current_player_id,
        "🤖 Bot played {} → {} ({})", from, to, outcome.notation
    );
    let terminal = outcome.status.is_terminal();

    let _ = tx.send(BroadcastMsg {
        json: serde_json::to_string(&ServerMessage::MoveAccepted {
            notation: outcome.notation,
            status: format!("{:?}", outcome.status),
        })
        .unwrap(),
    });

    if let Ok(Some(updated)) = state.game_cache.get(&game_id).await {
        let snap = updated.snapshot();
        let _ = tx.send(BroadcastMsg {
            json: serde_json::to_string(&ServerMessage::GameState {
                turn: snap.turn,
                status: format!("{:?}", updated.status()),
                legal_moves: snap.legal_moves,
                move_history: snap.move_history,
                board: snap.board,
            })
            .unwrap(),
        });
    }

    if terminal {
        // Game over — free warm WASM sessions for all players in this game
        state.orchestrator.cleanup_game(game_id);
        let _ = tx.send(BroadcastMsg {
            json: serde_json::to_string(&ServerMessage::GameOver {
                status: format!("{:?}", outcome.status),
            })
            .unwrap(),
        });
        return false;
    }
    true
}

/// Try the bot-chosen move first; if rejected, iterate ALL current legal moves
/// until one succeeds. This handles:
/// - Race conditions (bot saw stale legal_moves before human's last move)
/// - Pseudo-legal moves the engine later rejects
/// - Unparseable bot output (sentinel empty move fails immediately, then we iterate)
async fn apply_move_or_fallback(
    game_id: Uuid,
    state: &AppState,
    player_id: &Uuid,
    from: String,
    to: String,
    extra: Option<String>,
) -> Option<MoveOutcome> {
    // 1. Try the bot's chosen move first
    let generic = GenericMove {
        from: from.clone(),
        to: to.clone(),
        extra,
    };
    let use_case = ProcessMove::new(state.game_repo.clone(), state.game_cache.clone());
    if let Ok(outcome) = use_case.execute(&game_id, player_id, &generic).await {
        return Some(outcome);
    }
    tracing::warn!(game_id = %game_id, "Bot move {}→{} rejected — trying all current legal moves", from, to);

    // 2. Load FRESH legal_moves from cache (not from the bot's (possibly stale) snapshot)
    let legal_uci: Vec<String> = {
        let ag = state.game_cache.get(&game_id).await.ok()??;
        ag.legal_moves_strings()
    };
    if legal_uci.is_empty() {
        tracing::warn!(game_id = %game_id, "No legal moves available — game may be over");
        return None;
    }

    // 3. Try each legal move in order until one is accepted
    for mv_uci in &legal_uci {
        if mv_uci.len() < 4 {
            continue;
        }
        // legal_moves_strings() already encodes promotions correctly as 5-char UCI
        // (e.g. "a2a1q" for pawn promotion). Do NOT add auto_promotion here —
        // that would break moves by rooks/kings/queens that happen to land on rank 1 or 8.
        let fb_to = mv_uci[2..4].to_owned();
        let fb_extra = if mv_uci.len() >= 5 {
            Some(mv_uci[4..5].to_owned())
        } else {
            None // not a promotion — don't guess
        };
        let fb = GenericMove {
            from: mv_uci[0..2].to_owned(),
            to: fb_to,
            extra: fb_extra,
        };
        let uc = ProcessMove::new(state.game_repo.clone(), state.game_cache.clone());
        if let Ok(outcome) = uc.execute(&game_id, player_id, &fb).await {
            tracing::info!(game_id = %game_id, "Bot fallback played {}", mv_uci);
            return Some(outcome);
        }
    }

    tracing::warn!(
        game_id = %game_id,
        "All {} legal moves rejected — engine inconsistency, stopping bot",
        legal_uci.len()
    );
    None
}
