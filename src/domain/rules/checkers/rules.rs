use serde::{Deserialize, Serialize};

use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::GameStatus;

use super::board::{CheckersBoard, CheckersColor, CheckersMove, CheckersPiece, CheckersSquare};

/// The checkers game state machine.
/// International / American rules: mandatory captures, multi-jump, kinging.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckersGame {
    pub board: CheckersBoard,
    pub status: GameStatus,
    pub move_history: Vec<String>,
}

impl CheckersGame {
    pub fn new() -> Self {
        Self {
            board: CheckersBoard::new(),
            status: GameStatus::InProgress,
            move_history: Vec::new(),
        }
    }

    pub fn turn(&self) -> CheckersColor {
        self.board.turn
    }

    /// Get all legal moves for the current player.
    /// If any captures are available, ONLY capture moves are legal (mandatory capture).
    pub fn legal_moves(&self) -> Vec<CheckersMove> {
        if self.status.is_terminal() {
            return vec![];
        }

        let color = self.board.turn;
        let captures = self.all_captures(color);

        // Mandatory capture rule: if you can capture, you must
        if !captures.is_empty() {
            return captures;
        }

        self.all_simple_moves(color)
    }

    /// Validate a move without applying it.
    pub fn validate_move(&self, mv: &CheckersMove) -> LudusResult<()> {
        if self.status.is_terminal() {
            return Err(LudusError::GameAlreadyFinished);
        }

        let legal = self.legal_moves();
        if !legal.contains(mv) {
            return Err(LudusError::InvalidMove(format!(
                "Illegal move: {}",
                mv.to_notation()
            )));
        }

        Ok(())
    }

    /// Apply a move, update status, return notation.
    pub fn make_move(&mut self, mv: &CheckersMove) -> LudusResult<String> {
        self.validate_move(mv)?;

        let notation = mv.to_notation();
        let piece = self
            .board
            .piece_at(mv.from())
            .ok_or_else(|| LudusError::InvalidMove("No piece at source".to_string()))?;

        // Apply the move
        if mv.is_jump() {
            // Process each jump in the path
            for i in 0..mv.path.len() - 1 {
                let from = mv.path[i];
                let to = mv.path[i + 1];

                // Remove captured piece (midpoint between from and to)
                let mid_row = ((from.row as i8 + to.row as i8) / 2) as u8;
                let mid_col = ((from.col as i8 + to.col as i8) / 2) as u8;
                self.board
                    .set_piece(CheckersSquare::new(mid_row, mid_col), None);

                // Move piece
                self.board.set_piece(from, None);
                self.board.set_piece(to, Some(piece));
            }
        } else {
            // Simple move
            self.board.set_piece(mv.from(), None);
            self.board.set_piece(mv.to(), Some(piece));
        }

        // Check for kinging (reaching the opposite end)
        let dest = mv.to();
        let should_king = match piece.color {
            CheckersColor::Red => dest.row == 7,
            CheckersColor::Black => dest.row == 0,
        };

        if should_king && !piece.is_king {
            self.board
                .set_piece(dest, Some(CheckersPiece::king(piece.color)));
        }

        // Record move
        self.move_history.push(notation.clone());

        // Switch turn
        self.board.turn = self.board.turn.opposite();

        // Update status
        self.update_status();

        Ok(notation)
    }

    /// Resign the game.
    pub fn resign(&mut self) {
        self.status = GameStatus::Resigned;
    }

    /// Update game status — check for win/draw.
    fn update_status(&mut self) {
        let current = self.board.turn;

        // If current player has no moves, they lose
        let legal = self.legal_moves();
        if legal.is_empty() {
            // Player with no moves loses (or it's a stalemate/draw)
            if self.board.count_pieces(current) == 0 {
                self.status = GameStatus::Checkmate; // Using Checkmate as "Win"
            } else {
                // Has pieces but no legal moves = blocked = loss
                self.status = GameStatus::Checkmate;
            }
            return;
        }

        // Check for draw (both sides have very few pieces)
        let red_count = self.board.count_pieces(CheckersColor::Red);
        let black_count = self.board.count_pieces(CheckersColor::Black);

        if red_count == 0 || black_count == 0 {
            self.status = GameStatus::Checkmate;
            return;
        }

        self.status = GameStatus::InProgress;
    }

    /// Get all simple (non-capture) moves for a color.
    fn all_simple_moves(&self, color: CheckersColor) -> Vec<CheckersMove> {
        let mut moves = Vec::new();

        for row in 0..8u8 {
            for col in 0..8u8 {
                let sq = CheckersSquare::new(row, col);
                if let Some(piece) = self.board.piece_at(sq) {
                    if piece.color == color {
                        moves.extend(self.simple_moves_for_piece(sq, &piece));
                    }
                }
            }
        }

        moves
    }

    /// Simple moves for a single piece.
    fn simple_moves_for_piece(
        &self,
        sq: CheckersSquare,
        piece: &CheckersPiece,
    ) -> Vec<CheckersMove> {
        let mut moves = Vec::new();
        let directions = self.move_directions(piece);

        for (dr, dc) in directions {
            let r = sq.row as i8 + dr;
            let c = sq.col as i8 + dc;

            if r >= 0 && r < 8 && c >= 0 && c < 8 {
                let target = CheckersSquare::new(r as u8, c as u8);
                if self.board.is_empty(target) {
                    moves.push(CheckersMove::simple(sq, target));
                }
            }
        }

        moves
    }

    /// Get all captures for a color (including multi-jumps).
    fn all_captures(&self, color: CheckersColor) -> Vec<CheckersMove> {
        let mut captures = Vec::new();

        for row in 0..8u8 {
            for col in 0..8u8 {
                let sq = CheckersSquare::new(row, col);
                if let Some(piece) = self.board.piece_at(sq) {
                    if piece.color == color {
                        let piece_captures = self.captures_for_piece(sq, &piece);
                        captures.extend(piece_captures);
                    }
                }
            }
        }

        // If there are multi-jump captures available, prefer the longest ones
        if !captures.is_empty() {
            let max_len = captures.iter().map(|c| c.path.len()).max().unwrap_or(0);
            captures.retain(|c| c.path.len() == max_len);
        }

        captures
    }

    /// Get all capture sequences for a single piece (including multi-jump).
    fn captures_for_piece(&self, sq: CheckersSquare, piece: &CheckersPiece) -> Vec<CheckersMove> {
        let mut results = Vec::new();
        let mut board_copy = self.board.clone();

        self.find_captures_recursive(sq, piece, &mut board_copy, &mut vec![sq], &mut results);

        results
    }

    /// Recursively find all capture paths (DFS for multi-jump).
    fn find_captures_recursive(
        &self,
        sq: CheckersSquare,
        piece: &CheckersPiece,
        board: &mut CheckersBoard,
        path: &mut Vec<CheckersSquare>,
        results: &mut Vec<CheckersMove>,
    ) {
        let directions = self.move_directions(piece);
        let mut found_capture = false;

        for (dr, dc) in directions {
            let mid_r = sq.row as i8 + dr;
            let mid_c = sq.col as i8 + dc;
            let land_r = sq.row as i8 + 2 * dr;
            let land_c = sq.col as i8 + 2 * dc;

            if land_r < 0 || land_r >= 8 || land_c < 0 || land_c >= 8 {
                continue;
            }

            let mid = CheckersSquare::new(mid_r as u8, mid_c as u8);
            let land = CheckersSquare::new(land_r as u8, land_c as u8);

            // Must jump over an enemy piece onto an empty square
            if let Some(mid_piece) = board.piece_at(mid) {
                if mid_piece.color != piece.color && board.is_empty(land) {
                    found_capture = true;

                    // Temporarily remove captured piece
                    board.set_piece(mid, None);
                    board.set_piece(sq, None);
                    board.set_piece(land, Some(*piece));
                    path.push(land);

                    // Recurse for multi-jump
                    self.find_captures_recursive(land, piece, board, path, results);

                    // Backtrack
                    path.pop();
                    board.set_piece(mid, Some(mid_piece));
                    board.set_piece(sq, Some(*piece));
                    board.set_piece(land, None);
                }
            }
        }

        // If no further captures found, save the current path (if it includes at least one jump)
        if !found_capture && path.len() > 1 {
            results.push(CheckersMove::jump(path.clone()));
        }
    }

    /// Get the diagonal directions a piece can move.
    fn move_directions(&self, piece: &CheckersPiece) -> Vec<(i8, i8)> {
        if piece.is_king {
            // Kings can move in all 4 diagonals
            vec![(-1, -1), (-1, 1), (1, -1), (1, 1)]
        } else {
            // Regular men move forward only
            let dir = piece.color.forward_direction();
            vec![(dir, -1), (dir, 1)]
        }
    }
}

impl Default for CheckersGame {
    fn default() -> Self {
        Self::new()
    }
}

/// Implement the GameEngine trait for CheckersGame.
impl super::super::game_engine::GameEngine for CheckersGame {
    type Move = CheckersMove;

    fn validate_move(&self, mv: &CheckersMove) -> LudusResult<()> {
        self.validate_move(mv)
    }

    fn apply_move(&mut self, mv: &CheckersMove) -> LudusResult<String> {
        self.make_move(mv)
    }

    fn status(&self) -> GameStatus {
        self.status
    }

    fn current_turn(&self) -> u8 {
        match self.board.turn {
            CheckersColor::Red => 0,
            CheckersColor::Black => 1,
        }
    }

    fn legal_moves(&self) -> Vec<CheckersMove> {
        self.legal_moves()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_game() {
        let game = CheckersGame::new();
        assert_eq!(game.status, GameStatus::InProgress);
        assert_eq!(game.turn(), CheckersColor::Red);
        assert_eq!(game.board.count_pieces(CheckersColor::Red), 12);
        assert_eq!(game.board.count_pieces(CheckersColor::Black), 12);
    }

    #[test]
    fn test_initial_moves() {
        let game = CheckersGame::new();
        let moves = game.legal_moves();
        // Red has 7 possible first moves (men on row 2 + edge of row 1)
        assert!(!moves.is_empty());
        // All should be simple moves (no captures at start)
        assert!(moves.iter().all(|m| !m.is_jump()));
    }

    #[test]
    fn test_simple_move() {
        let mut game = CheckersGame::new();
        let moves = game.legal_moves();
        let first_move = moves[0].clone();

        let notation = game.make_move(&first_move).unwrap();
        assert!(!notation.is_empty());
        assert_eq!(game.turn(), CheckersColor::Black);
    }

    #[test]
    fn test_capture() {
        // Set up a position where Red can capture Black
        let mut board = CheckersBoard::empty();
        board.set_piece(
            CheckersSquare::new(2, 1),
            Some(CheckersPiece::man(CheckersColor::Red)),
        );
        board.set_piece(
            CheckersSquare::new(3, 2),
            Some(CheckersPiece::man(CheckersColor::Black)),
        );
        // Landing square (4,3) must be empty
        board.turn = CheckersColor::Red;

        let mut game = CheckersGame {
            board,
            status: GameStatus::InProgress,
            move_history: Vec::new(),
        };

        let moves = game.legal_moves();
        // Must have a capture (mandatory)
        assert!(!moves.is_empty());
        assert!(moves.iter().all(|m| m.is_jump())); // Only captures allowed

        let capture = moves[0].clone();
        game.make_move(&capture).unwrap();

        // Black piece should be gone
        assert!(game.board.piece_at(CheckersSquare::new(3, 2)).is_none());
    }

    #[test]
    fn test_kinging() {
        // Red piece about to reach row 7
        let mut board = CheckersBoard::empty();
        board.set_piece(
            CheckersSquare::new(6, 1),
            Some(CheckersPiece::man(CheckersColor::Red)),
        );
        board.turn = CheckersColor::Red;

        let mut game = CheckersGame {
            board,
            status: GameStatus::InProgress,
            move_history: Vec::new(),
        };

        let moves = game.legal_moves();
        // Move to row 7
        let king_move = moves.iter().find(|m| m.to().row == 7).unwrap().clone();
        game.make_move(&king_move).unwrap();

        // Should now be a king
        let piece = game.board.piece_at(king_move.to()).unwrap();
        assert!(piece.is_king);
    }

    #[test]
    fn test_move_notation() {
        let mv = CheckersMove::from_notation("c3-d4").unwrap();
        assert_eq!(mv.from(), CheckersSquare::new(2, 2));
        assert_eq!(mv.to(), CheckersSquare::new(3, 3));
        assert_eq!(mv.to_notation(), "c3-d4");
    }

    #[test]
    fn test_jump_notation() {
        let mv = CheckersMove::from_notation("c3xe5").unwrap();
        assert!(mv.is_jump());
    }
}
