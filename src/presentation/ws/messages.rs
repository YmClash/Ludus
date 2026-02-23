use serde::{Deserialize, Serialize};

/// WebSocket message from client to server.
#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    /// Player makes a move.
    MakeMove {
        player_id: String,
        from: String,
        to: String,
        promotion: Option<String>,
    },
    /// Player resigns.
    Resign { player_id: String },
    /// Request current game state.
    GetState,
}

/// WebSocket message from server to client.
#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
    /// Full game state update.
    GameState {
        turn: String,
        status: String,
        legal_moves: Vec<String>,
        move_history: Vec<String>,
    },
    /// A move was accepted.
    MoveAccepted { notation: String, status: String },
    /// A move was rejected.
    MoveRejected { reason: String },
    /// The game has ended.
    GameOver { status: String },
    /// An error occurred.
    Error { message: String },
}

impl ServerMessage {
    pub fn is_terminal_status(status: &str) -> bool {
        matches!(
            status,
            "Checkmate" | "Stalemate" | "Draw" | "Resigned" | "TimedOut"
        )
    }
}
