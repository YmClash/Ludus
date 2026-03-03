/// Ludus Chess Engine
/// Alpha-Beta Pruning with Piece-Square Tables (PST)
/// Used by the built-in bot and for win probability estimation.
use super::board::{Board, ChessMove, Color, PieceType};
use super::rules::ChessGame;

// ─── Piece Values (centipawns) ──────────────────────────

const PAWN_VALUE: i32 = 100;
const KNIGHT_VALUE: i32 = 320;
const BISHOP_VALUE: i32 = 330;
const ROOK_VALUE: i32 = 500;
const QUEEN_VALUE: i32 = 900;
const KING_VALUE: i32 = 20_000;

// ─── Piece-Square Tables (White perspective, row 0 = rank 1) ─

#[rustfmt::skip]
const PAWN_PST: [[i32; 8]; 8] = [
    [ 0,  0,  0,  0,  0,  0,  0,  0],
    [50, 50, 50, 50, 50, 50, 50, 50],
    [10, 10, 20, 30, 30, 20, 10, 10],
    [ 5,  5, 10, 25, 25, 10,  5,  5],
    [ 0,  0,  0, 20, 20,  0,  0,  0],
    [ 5, -5,-10,  0,  0,-10, -5,  5],
    [ 5, 10, 10,-20,-20, 10, 10,  5],
    [ 0,  0,  0,  0,  0,  0,  0,  0],
];

#[rustfmt::skip]
const KNIGHT_PST: [[i32; 8]; 8] = [
    [-50,-40,-30,-30,-30,-30,-40,-50],
    [-40,-20,  0,  0,  0,  0,-20,-40],
    [-30,  0, 10, 15, 15, 10,  0,-30],
    [-30,  5, 15, 20, 20, 15,  5,-30],
    [-30,  0, 15, 20, 20, 15,  0,-30],
    [-30,  5, 10, 15, 15, 10,  5,-30],
    [-40,-20,  0,  5,  5,  0,-20,-40],
    [-50,-40,-30,-30,-30,-30,-40,-50],
];

#[rustfmt::skip]
const BISHOP_PST: [[i32; 8]; 8] = [
    [-20,-10,-10,-10,-10,-10,-10,-20],
    [-10,  0,  0,  0,  0,  0,  0,-10],
    [-10,  0,  5, 10, 10,  5,  0,-10],
    [-10,  5,  5, 10, 10,  5,  5,-10],
    [-10,  0, 10, 10, 10, 10,  0,-10],
    [-10, 10, 10, 10, 10, 10, 10,-10],
    [-10,  5,  0,  0,  0,  0,  5,-10],
    [-20,-10,-10,-10,-10,-10,-10,-20],
];

#[rustfmt::skip]
const ROOK_PST: [[i32; 8]; 8] = [
    [  0,  0,  0,  0,  0,  0,  0,  0],
    [  5, 10, 10, 10, 10, 10, 10,  5],
    [ -5,  0,  0,  0,  0,  0,  0, -5],
    [ -5,  0,  0,  0,  0,  0,  0, -5],
    [ -5,  0,  0,  0,  0,  0,  0, -5],
    [ -5,  0,  0,  0,  0,  0,  0, -5],
    [ -5,  0,  0,  0,  0,  0,  0, -5],
    [  0,  0,  0,  5,  5,  0,  0,  0],
];

#[rustfmt::skip]
const QUEEN_PST: [[i32; 8]; 8] = [
    [-20,-10,-10, -5, -5,-10,-10,-20],
    [-10,  0,  0,  0,  0,  0,  0,-10],
    [-10,  0,  5,  5,  5,  5,  0,-10],
    [ -5,  0,  5,  5,  5,  5,  0, -5],
    [  0,  0,  5,  5,  5,  5,  0, -5],
    [-10,  5,  5,  5,  5,  5,  0,-10],
    [-10,  0,  5,  0,  0,  0,  0,-10],
    [-20,-10,-10, -5, -5,-10,-10,-20],
];

#[rustfmt::skip]
const KING_MIDDLEGAME_PST: [[i32; 8]; 8] = [
    [-30,-40,-40,-50,-50,-40,-40,-30],
    [-30,-40,-40,-50,-50,-40,-40,-30],
    [-30,-40,-40,-50,-50,-40,-40,-30],
    [-30,-40,-40,-50,-50,-40,-40,-30],
    [-20,-30,-30,-40,-40,-30,-30,-20],
    [-10,-20,-20,-20,-20,-20,-20,-10],
    [ 20, 20,  0,  0,  0,  0, 20, 20],
    [ 20, 30, 10,  0,  0, 10, 30, 20],
];

// ─── Public Engine Struct ───────────────────────────────

pub struct LudusEngine {
    /// Search depth (half-moves / plies). Default: 4.
    pub max_depth: u8,
}

impl LudusEngine {
    pub fn new(depth: u8) -> Self {
        Self { max_depth: depth }
    }

    /// Find the best move using Alpha-Beta pruning.
    /// Returns `None` only if there are no legal moves (game over).
    pub fn find_best_move(&self, game: &ChessGame) -> Option<ChessMove> {
        let moves = game.legal_moves();
        if moves.is_empty() {
            return None;
        }

        let maximizing = game.turn() == Color::White;
        let mut best_move = moves[0].clone();
        let mut best_score = if maximizing { i32::MIN } else { i32::MAX };

        for mv in &moves {
            let mut branch = game.clone();
            let _ = branch.make_move(mv);
            let score = alpha_beta(&branch, self.max_depth - 1, i32::MIN, i32::MAX, !maximizing);

            if maximizing && score > best_score {
                best_score = score;
                best_move = mv.clone();
            } else if !maximizing && score < best_score {
                best_score = score;
                best_move = mv.clone();
            }
        }

        Some(best_move)
    }

    /// Static evaluation of the current position (from White's perspective).
    pub fn evaluate(&self, game: &ChessGame) -> i32 {
        evaluate_board(&game.board)
    }
}

impl Default for LudusEngine {
    fn default() -> Self {
        Self::new(4)
    }
}

// ─── Core Functions (pub for WASM engine use) ───────────

/// Alpha-Beta pruning search.
pub fn alpha_beta(
    game: &ChessGame,
    depth: u8,
    mut alpha: i32,
    mut beta: i32,
    maximizing: bool,
) -> i32 {
    if depth == 0 || game.status.is_terminal() {
        return evaluate_board(&game.board);
    }

    let moves = game.legal_moves();
    if moves.is_empty() {
        return evaluate_board(&game.board);
    }

    if maximizing {
        let mut max_eval = i32::MIN;
        for mv in moves {
            let mut branch = game.clone();
            let _ = branch.make_move(&mv);
            let eval = alpha_beta(&branch, depth - 1, alpha, beta, false);
            max_eval = max_eval.max(eval);
            alpha = alpha.max(eval);
            if beta <= alpha {
                break; // β-cutoff
            }
        }
        max_eval
    } else {
        let mut min_eval = i32::MAX;
        for mv in moves {
            let mut branch = game.clone();
            let _ = branch.make_move(&mv);
            let eval = alpha_beta(&branch, depth - 1, alpha, beta, true);
            min_eval = min_eval.min(eval);
            beta = beta.min(eval);
            if beta <= alpha {
                break; // α-cutoff
            }
        }
        min_eval
    }
}

/// Evaluate a board position from White's perspective in centipawns.
pub fn evaluate_board(board: &Board) -> i32 {
    let mut score = 0i32;

    for row in 0..8usize {
        for col in 0..8usize {
            if let Some(piece) = board.squares[row][col] {
                // PST index: White sees row 0 = rank 1 (own back rank).
                // Black's PST is flipped vertically.
                let pst_row = if piece.color == Color::White {
                    row
                } else {
                    7 - row
                };

                let piece_val = match piece.piece_type {
                    PieceType::Pawn => PAWN_VALUE + PAWN_PST[pst_row][col],
                    PieceType::Knight => KNIGHT_VALUE + KNIGHT_PST[pst_row][col],
                    PieceType::Bishop => BISHOP_VALUE + BISHOP_PST[pst_row][col],
                    PieceType::Rook => ROOK_VALUE + ROOK_PST[pst_row][col],
                    PieceType::Queen => QUEEN_VALUE + QUEEN_PST[pst_row][col],
                    PieceType::King => KING_VALUE + KING_MIDDLEGAME_PST[pst_row][col],
                };

                if piece.color == Color::White {
                    score += piece_val;
                } else {
                    score -= piece_val;
                }
            }
        }
    }

    score
}

// ─── Tests ─────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluation_start_position() {
        let game = ChessGame::new();
        let engine = LudusEngine::default();
        // Start position should be roughly equal (zero or near-zero)
        let score = engine.evaluate(&game);
        assert!(
            score.abs() < 50,
            "Start position score should be near 0, got {}",
            score
        );
    }

    #[test]
    fn test_find_best_move_returns_something() {
        let game = ChessGame::new();
        let engine = LudusEngine::new(2); // shallow depth for test speed
        let mv = engine.find_best_move(&game);
        assert!(
            mv.is_some(),
            "Engine should find a move in the start position"
        );
    }

    #[test]
    fn test_engine_takes_free_queen() {
        use super::super::board::{Board, Piece, Square};
        // Set up position where White can take Black's queen for free
        // White Rook on e1, Black Queen on e8, all else empty
        let mut board = Board::empty();
        board.set_piece(
            Square::new(0, 4),
            Some(Piece::new(PieceType::Rook, Color::White)),
        );
        board.set_piece(
            Square::new(7, 4),
            Some(Piece::new(PieceType::Queen, Color::Black)),
        );
        board.set_piece(
            Square::new(0, 7),
            Some(Piece::new(PieceType::King, Color::White)),
        );
        board.set_piece(
            Square::new(7, 7),
            Some(Piece::new(PieceType::King, Color::Black)),
        );
        board.turn = Color::White;

        let game = ChessGame::from_board(board);
        let engine = LudusEngine::new(3);
        let mv = engine.find_best_move(&game).expect("Should find a move");
        // Best move should be Rxe8 (taking the queen)
        assert_eq!(
            mv.to,
            Square::new(7, 4),
            "Engine should take the free queen"
        );
    }
}
