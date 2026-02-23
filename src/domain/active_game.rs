//! Unified active game wrapper.
//! Provides a single enum that can hold the live state for any game type,
//! allowing the cache and use cases to be game-type agnostic.

use serde::{Deserialize, Serialize};

use crate::domain::rules::checkers::board::{CheckersMove, CheckersSquare};
use crate::domain::rules::checkers::rules::CheckersGame;
use crate::domain::rules::chess::board::{ChessMove, Color, PieceType, Square};
use crate::domain::rules::chess::rules::ChessGame;
use crate::domain::rules::ludo::board::LudoMove;
use crate::domain::rules::ludo::rules::LudoGame;
use crate::shared::types::GameStatus;

/// A generic move representation used across all game types.
#[derive(Debug, Clone)]
pub struct GenericMove {
    pub from: String,
    pub to: String,
    pub extra: Option<String>, // promotion piece, dice roll, etc.
}

/// Unified wrapper for any active game engine state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActiveGame {
    Chess(ChessGame),
    Checkers(CheckersGame),
    Ludo(LudoGame),
}

/// Result of making a move on any game type.
#[derive(Debug)]
pub struct MoveOutcome {
    pub notation: String,
    pub status: GameStatus,
    pub turn: String,
    pub legal_moves: Vec<String>,
    pub move_history: Vec<String>,
}

impl ActiveGame {
    /// Get the current game status.
    pub fn status(&self) -> GameStatus {
        match self {
            ActiveGame::Chess(g) => g.status,
            ActiveGame::Checkers(g) => g.status,
            ActiveGame::Ludo(g) => g.status,
        }
    }

    /// Get current turn as a display string.
    pub fn turn_display(&self) -> String {
        match self {
            ActiveGame::Chess(g) => format!("{}", g.turn()),
            ActiveGame::Checkers(g) => format!("{:?}", g.turn()),
            ActiveGame::Ludo(g) => {
                if g.current_player == 0 {
                    "Red".to_string()
                } else {
                    "Blue".to_string()
                }
            }
        }
    }

    /// Get legal moves as UCI/notation strings.
    pub fn legal_moves_strings(&self) -> Vec<String> {
        match self {
            ActiveGame::Chess(g) => g.legal_moves().iter().map(|m| m.to_uci()).collect(),
            ActiveGame::Checkers(g) => g.legal_moves().iter().map(|m| m.to_notation()).collect(),
            ActiveGame::Ludo(g) => g.legal_moves().iter().map(|m| m.to_notation()).collect(),
        }
    }

    /// Get move history as notation strings.
    pub fn move_history(&self) -> Vec<String> {
        match self {
            ActiveGame::Chess(g) => g.move_history.clone(),
            ActiveGame::Checkers(g) => g.move_history.clone(),
            ActiveGame::Ludo(g) => g.move_history.clone(),
        }
    }

    /// Check if current player is the "first" player (white/red/player0).
    pub fn is_first_player_turn(&self) -> bool {
        match self {
            ActiveGame::Chess(g) => g.turn() == Color::White,
            ActiveGame::Checkers(g) => {
                g.turn() == crate::domain::rules::checkers::board::CheckersColor::Red
            }
            ActiveGame::Ludo(g) => g.current_player == 0,
        }
    }

    /// Apply a generic move. Returns notation on success.
    pub fn apply_move(&mut self, mv: &GenericMove) -> Result<String, String> {
        match self {
            ActiveGame::Chess(g) => {
                let from = Square::from_algebraic(&mv.from)
                    .ok_or_else(|| format!("Invalid from square: {}", mv.from))?;
                let to = Square::from_algebraic(&mv.to)
                    .ok_or_else(|| format!("Invalid to square: {}", mv.to))?;

                let promotion = mv.extra.as_deref().and_then(|p| match p {
                    "q" | "Q" => Some(PieceType::Queen),
                    "r" | "R" => Some(PieceType::Rook),
                    "b" | "B" => Some(PieceType::Bishop),
                    "n" | "N" => Some(PieceType::Knight),
                    _ => None,
                });

                let chess_move = match promotion {
                    Some(p) => ChessMove::with_promotion(from, to, p),
                    None => ChessMove::new(from, to),
                };

                g.make_move(&chess_move).map_err(|e| e.to_string())
            }
            ActiveGame::Checkers(g) => {
                // Parse "from-to" or "from×to" notation
                if let Some(cm) = CheckersMove::from_notation(&format!("{}-{}", mv.from, mv.to)) {
                    g.make_move(&cm).map_err(|e| e.to_string())
                } else {
                    let from = CheckersSquare::from_notation(&mv.from)
                        .ok_or_else(|| format!("Invalid from: {}", mv.from))?;
                    let to = CheckersSquare::from_notation(&mv.to)
                        .ok_or_else(|| format!("Invalid to: {}", mv.to))?;
                    let cm = CheckersMove {
                        path: vec![from, to],
                    };
                    g.make_move(&cm).map_err(|e| e.to_string())
                }
            }
            ActiveGame::Ludo(g) => {
                // "from" = dice value, "to" = token index
                let dice: u8 = mv
                    .from
                    .parse()
                    .map_err(|_| format!("Invalid dice value: {}", mv.from))?;
                let token_index: usize = mv
                    .to
                    .parse()
                    .map_err(|_| format!("Invalid token index: {}", mv.to))?;

                let ludo_move = LudoMove::new(token_index, dice);
                g.make_move(&ludo_move).map_err(|e| e.to_string())
            }
        }
    }

    /// Get a full state snapshot for sending over WebSocket.
    pub fn snapshot(&self) -> MoveOutcome {
        MoveOutcome {
            notation: String::new(),
            status: self.status(),
            turn: self.turn_display(),
            legal_moves: self.legal_moves_strings(),
            move_history: self.move_history(),
        }
    }
}
