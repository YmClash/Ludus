use serde::{Deserialize, Serialize};

use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::GameStatus;

use super::board::{Board, ChessMove, Color};
use super::moves::{all_legal_moves, apply_move_unchecked, is_square_attacked, move_to_notation};

/// The chess game state machine.
/// Encapsulates the board, manages turns, and detects game-ending conditions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChessGame {
    pub board: Board,
    pub status: GameStatus,
    pub move_history: Vec<String>,
    positions: Vec<u64>, // simple position hashes for threefold repetition
}

impl ChessGame {
    /// Create a new game from the standard starting position.
    pub fn new() -> Self {
        let board = Board::new();
        let hash = simple_position_hash(&board);
        Self {
            board,
            status: GameStatus::InProgress,
            move_history: Vec::new(),
            positions: vec![hash],
        }
    }

    /// Create a game from an arbitrary board (for engine/test use).
    pub fn from_board(board: Board) -> Self {
        let hash = simple_position_hash(&board);
        let mut game = Self {
            board,
            status: GameStatus::InProgress,
            move_history: Vec::new(),
            positions: vec![hash],
        };
        game.update_status();
        game
    }

    /// Get the current turn color.
    pub fn turn(&self) -> Color {
        self.board.turn
    }

    /// Get all legal moves in the current position.
    pub fn legal_moves(&self) -> Vec<ChessMove> {
        if self.status.is_terminal() {
            return vec![];
        }
        all_legal_moves(&self.board)
    }

    /// Validate a move without applying it.
    pub fn validate_move(&self, mv: &ChessMove) -> LudusResult<()> {
        if self.status.is_terminal() {
            return Err(LudusError::GameAlreadyFinished);
        }

        // Check that a piece exists at the source square
        let piece = self
            .board
            .piece_at(mv.from)
            .ok_or_else(|| LudusError::InvalidMove("No piece at source square".to_string()))?;

        // Check that it's the right color's turn
        if piece.color != self.board.turn {
            return Err(LudusError::NotYourTurn);
        }

        // Check that the move is in the list of legal moves
        let legal = self.legal_moves();
        if !legal.contains(mv) {
            return Err(LudusError::InvalidMove(format!(
                "Illegal move: {} to {}",
                mv.from, mv.to
            )));
        }

        Ok(())
    }

    /// Apply a move, update status, and return the algebraic notation.
    pub fn make_move(&mut self, mv: &ChessMove) -> LudusResult<String> {
        self.validate_move(mv)?;

        // Generate notation before applying
        let notation = move_to_notation(&self.board, mv);

        // Apply the move
        apply_move_unchecked(&mut self.board, mv);

        // Record notation
        self.move_history.push(notation.clone());

        // Record position for repetition detection
        let hash = simple_position_hash(&self.board);
        self.positions.push(hash);

        // Update game status
        self.update_status();

        Ok(notation)
    }

    /// Resign the game — the current player loses.
    pub fn resign(&mut self) {
        self.status = GameStatus::Resigned;
    }

    /// Offer/accept draw (both players must agree — simplified here).
    pub fn draw_by_agreement(&mut self) {
        self.status = GameStatus::Draw;
    }

    /// Update the game status after a move.
    fn update_status(&mut self) {
        let legal = all_legal_moves(&self.board);
        let color = self.board.turn;
        let king_sq = match self.board.find_king(color) {
            Some(sq) => sq,
            None => {
                self.status = GameStatus::Checkmate;
                return;
            }
        };

        let in_check = is_square_attacked(&self.board, king_sq, color.opposite());

        if legal.is_empty() {
            if in_check {
                self.status = GameStatus::Checkmate;
            } else {
                self.status = GameStatus::Stalemate;
            }
        } else if in_check {
            self.status = GameStatus::Check;
        } else if self.is_draw() {
            self.status = GameStatus::Draw;
        } else {
            self.status = GameStatus::InProgress;
        }
    }

    /// Check for draw conditions.
    fn is_draw(&self) -> bool {
        // 50-move rule
        if self.board.halfmove_clock >= 100 {
            return true;
        }

        // Threefold repetition
        if let Some(last_hash) = self.positions.last() {
            let count = self.positions.iter().filter(|h| *h == last_hash).count();
            if count >= 3 {
                return true;
            }
        }

        // Insufficient material
        if self.is_insufficient_material() {
            return true;
        }

        false
    }

    /// Check if neither player has enough material to checkmate.
    fn is_insufficient_material(&self) -> bool {
        let mut white_pieces = Vec::new();
        let mut black_pieces = Vec::new();

        for row in 0..8 {
            for col in 0..8 {
                if let Some(piece) = self.board.squares[row][col] {
                    match piece.color {
                        Color::White => white_pieces.push(piece.piece_type),
                        Color::Black => black_pieces.push(piece.piece_type),
                    }
                }
            }
        }

        use super::board::PieceType::*;

        // King vs King
        if white_pieces.len() == 1 && black_pieces.len() == 1 {
            return true;
        }

        // King + minor piece vs King
        if white_pieces.len() == 1 && black_pieces.len() == 2 {
            if black_pieces.iter().any(|p| *p == Bishop || *p == Knight) {
                return true;
            }
        }
        if black_pieces.len() == 1 && white_pieces.len() == 2 {
            if white_pieces.iter().any(|p| *p == Bishop || *p == Knight) {
                return true;
            }
        }

        // King + Bishop vs King + Bishop (same color bishops)
        if white_pieces.len() == 2 && black_pieces.len() == 2 {
            let w_has_bishop = white_pieces.iter().any(|p| *p == Bishop);
            let b_has_bishop = black_pieces.iter().any(|p| *p == Bishop);
            if w_has_bishop && b_has_bishop {
                // Simplified: just check if it's only bishops left
                return true;
            }
        }

        false
    }
}

impl Default for ChessGame {
    fn default() -> Self {
        Self::new()
    }
}

/// Simple position hash for repetition detection.
/// This is not a full Zobrist hash but sufficient for basic detection.
fn simple_position_hash(board: &Board) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    for row in 0..8 {
        for col in 0..8 {
            let sq = board.squares[row][col];
            sq.map(|p| (p.piece_type as u8, p.color as u8))
                .hash(&mut hasher);
        }
    }
    board.turn.hash(&mut hasher);
    board.castling.white_kingside.hash(&mut hasher);
    board.castling.white_queenside.hash(&mut hasher);
    board.castling.black_kingside.hash(&mut hasher);
    board.castling.black_queenside.hash(&mut hasher);
    board
        .en_passant
        .map(|sq| (sq.row, sq.col))
        .hash(&mut hasher);
    hasher.finish()
}

/// Implement the GameEngine trait for ChessGame.
impl super::super::game_engine::GameEngine for ChessGame {
    type Move = ChessMove;

    fn validate_move(&self, mv: &ChessMove) -> LudusResult<()> {
        self.validate_move(mv)
    }

    fn apply_move(&mut self, mv: &ChessMove) -> LudusResult<String> {
        self.make_move(mv)
    }

    fn status(&self) -> GameStatus {
        self.status
    }

    fn current_turn(&self) -> u8 {
        match self.board.turn {
            Color::White => 0,
            Color::Black => 1,
        }
    }

    fn legal_moves(&self) -> Vec<ChessMove> {
        self.legal_moves()
    }
}

#[cfg(test)]
mod tests {
    use super::super::board::{Piece, PieceType, Square};
    use super::*;

    #[test]
    fn test_new_game() {
        let game = ChessGame::new();
        assert_eq!(game.status, GameStatus::InProgress);
        assert_eq!(game.turn(), Color::White);
        assert_eq!(game.move_history.len(), 0);
    }

    #[test]
    fn test_basic_moves() {
        let mut game = ChessGame::new();

        // 1. e4
        let mv = ChessMove::from_uci("e2e4").unwrap();
        let notation = game.make_move(&mv).unwrap();
        assert_eq!(notation, "e4");
        assert_eq!(game.turn(), Color::Black);

        // 1... e5
        let mv = ChessMove::from_uci("e7e5").unwrap();
        let notation = game.make_move(&mv).unwrap();
        assert_eq!(notation, "e5");
        assert_eq!(game.turn(), Color::White);
    }

    #[test]
    fn test_invalid_move() {
        let mut game = ChessGame::new();

        // Try to move black's pawn on white's turn
        let mv = ChessMove::from_uci("e7e5").unwrap();
        assert!(game.make_move(&mv).is_err());
    }

    #[test]
    fn test_scholars_mate() {
        let mut game = ChessGame::new();

        // 1. e4 e5
        game.make_move(&ChessMove::from_uci("e2e4").unwrap())
            .unwrap();
        game.make_move(&ChessMove::from_uci("e7e5").unwrap())
            .unwrap();

        // 2. Bc4 Nc6
        game.make_move(&ChessMove::from_uci("f1c4").unwrap())
            .unwrap();
        game.make_move(&ChessMove::from_uci("b8c6").unwrap())
            .unwrap();

        // 3. Qh5 Nf6??
        game.make_move(&ChessMove::from_uci("d1h5").unwrap())
            .unwrap();
        game.make_move(&ChessMove::from_uci("g8f6").unwrap())
            .unwrap();

        // 4. Qxf7# (Scholar's mate)
        let notation = game
            .make_move(&ChessMove::from_uci("h5f7").unwrap())
            .unwrap();
        assert_eq!(notation, "Qxf7#");
        assert_eq!(game.status, GameStatus::Checkmate);
        assert!(game.legal_moves().is_empty());
    }

    #[test]
    fn test_resign() {
        let mut game = ChessGame::new();
        game.resign();
        assert_eq!(game.status, GameStatus::Resigned);
        assert!(game.legal_moves().is_empty());
    }

    #[test]
    fn test_stalemate() {
        // Set up a known stalemate position:
        // White King on h1, White Queen on g6, Black King on h8
        let mut board = Board::empty();
        board.set_piece(
            Square::new(0, 7),
            Some(Piece::new(PieceType::King, Color::White)),
        );
        board.set_piece(
            Square::new(5, 6),
            Some(Piece::new(PieceType::Queen, Color::White)),
        );
        board.set_piece(
            Square::new(7, 7),
            Some(Piece::new(PieceType::King, Color::Black)),
        );
        board.turn = Color::Black;

        let mut game = ChessGame {
            board,
            status: GameStatus::InProgress,
            move_history: Vec::new(),
            positions: Vec::new(),
        };

        // Black has no legal moves but is not in check = stalemate
        let legal = game.legal_moves();
        assert!(legal.is_empty());

        // Verify status after a hypothetical update
        game.update_status();
        assert_eq!(game.status, GameStatus::Stalemate);
    }
}
