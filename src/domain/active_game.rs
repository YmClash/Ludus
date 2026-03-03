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
    pub board: Vec<Vec<String>>,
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

    /// Serialize the board as a 2D array of piece strings.
    /// For chess: "wK", "bP", etc. Empty = ""
    /// For checkers: "r", "b", "R" (kinged red), "B" (kinged black), "" empty
    /// For ludo: returns empty (board not grid-based)
    pub fn board_json(&self) -> Vec<Vec<String>> {
        match self {
            ActiveGame::Chess(g) => {
                let mut rows = Vec::with_capacity(8);
                for row in 0..8usize {
                    let mut cols = Vec::with_capacity(8);
                    for col in 0..8usize {
                        let s = match g.board.squares[row][col] {
                            Some(piece) => {
                                let color_char = match piece.color {
                                    Color::White => "w",
                                    Color::Black => "b",
                                };
                                let type_char = match piece.piece_type {
                                    crate::domain::rules::chess::board::PieceType::King => "K",
                                    crate::domain::rules::chess::board::PieceType::Queen => "Q",
                                    crate::domain::rules::chess::board::PieceType::Rook => "R",
                                    crate::domain::rules::chess::board::PieceType::Bishop => "B",
                                    crate::domain::rules::chess::board::PieceType::Knight => "N",
                                    crate::domain::rules::chess::board::PieceType::Pawn => "P",
                                };
                                format!("{}{}", color_char, type_char)
                            }
                            None => String::new(),
                        };
                        cols.push(s);
                    }
                    rows.push(cols);
                }
                rows
            }
            ActiveGame::Checkers(g) => {
                let mut rows = Vec::with_capacity(8);
                for row in 0..8usize {
                    let mut cols = Vec::with_capacity(8);
                    for col in 0..8usize {
                        let s = match g.board.squares[row][col] {
                            Some(piece) => {
                                use crate::domain::rules::checkers::board::CheckersColor;
                                let is_king = piece.is_king;
                                match (piece.color, is_king) {
                                    (CheckersColor::Red, false) => "r".to_string(),
                                    (CheckersColor::Red, true) => "R".to_string(),
                                    (CheckersColor::Black, false) => "b".to_string(),
                                    (CheckersColor::Black, true) => "B".to_string(),
                                }
                            }
                            None => String::new(),
                        };
                        cols.push(s);
                    }
                    rows.push(cols);
                }
                rows
            }
            ActiveGame::Ludo(g) => {
                // Row 0: Red's 4 token positions
                // Row 1: Blue's 4 token positions
                // Row 2: [current_player, last_dice_roll]
                use crate::domain::rules::ludo::board::TokenPosition;
                let mut rows = Vec::with_capacity(3);
                for player in &g.players {
                    let tokens: Vec<String> = player
                        .tokens
                        .iter()
                        .map(|t| match t {
                            TokenPosition::Yard => "Yard".to_string(),
                            TokenPosition::Track(pos) => format!("T{}", pos),
                            TokenPosition::HomeStretch(pos) => format!("H{}", pos),
                            TokenPosition::Home => "Home".to_string(),
                        })
                        .collect();
                    rows.push(tokens);
                }
                // Extra info row
                rows.push(vec![
                    g.current_player.to_string(),
                    g.last_dice_roll.map_or("0".to_string(), |d| d.to_string()),
                ]);
                rows
            }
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
                let from = CheckersSquare::from_notation(&mv.from)
                    .ok_or_else(|| format!("Invalid from: {}", mv.from))?;
                let to = CheckersSquare::from_notation(&mv.to)
                    .ok_or_else(|| format!("Invalid to: {}", mv.to))?;

                // First, search legal moves for a jump that starts at `from` and ends at `to`.
                // This correctly handles captures (including multi-jump and king captures),
                // since the frontend only sends from+to but the engine needs the full path.
                let legal = g.legal_moves();
                if let Some(jump_move) = legal
                    .iter()
                    .find(|m| m.is_jump() && m.from() == from && m.to() == to)
                {
                    return g.make_move(jump_move).map_err(|e| e.to_string());
                }

                // Otherwise try as a simple move
                let cm = CheckersMove {
                    path: vec![from, to],
                };
                g.make_move(&cm).map_err(|e| e.to_string())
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
            board: self.board_json(),
        }
    }
}
