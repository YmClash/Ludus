use super::board::{Board, ChessMove, Color, Piece, PieceType, Square};

/// Generate all pseudo-legal moves for a piece at a given square.
/// These moves don't account for pins or leaving the king in check.
pub fn pseudo_legal_moves(board: &Board, sq: Square) -> Vec<ChessMove> {
    let piece = match board.piece_at(sq) {
        Some(p) => p,
        None => return vec![],
    };

    match piece.piece_type {
        PieceType::Pawn => pawn_moves(board, sq, piece.color),
        PieceType::Knight => knight_moves(board, sq, piece.color),
        PieceType::Bishop => bishop_moves(board, sq, piece.color),
        PieceType::Rook => rook_moves(board, sq, piece.color),
        PieceType::Queen => queen_moves(board, sq, piece.color),
        PieceType::King => king_moves(board, sq, piece.color),
    }
}

/// Generate all legal moves for the current player.
pub fn all_legal_moves(board: &Board) -> Vec<ChessMove> {
    let color = board.turn;
    let mut legal = Vec::new();

    for row in 0..8u8 {
        for col in 0..8u8 {
            let sq = Square::new(row, col);
            if let Some(piece) = board.piece_at(sq) {
                if piece.color == color {
                    let pseudo = pseudo_legal_moves(board, sq);
                    for mv in pseudo {
                        if is_legal_move(board, &mv, color) {
                            legal.push(mv);
                        }
                    }
                }
            }
        }
    }

    // Add castling moves
    legal.extend(castling_moves(board, color));

    legal
}

/// Check if a move is legal (doesn't leave the king in check).
pub fn is_legal_move(board: &Board, mv: &ChessMove, color: Color) -> bool {
    let mut test_board = board.clone();
    apply_move_unchecked(&mut test_board, mv);
    !is_square_attacked(
        &test_board,
        test_board.find_king(color).unwrap(),
        color.opposite(),
    )
}

/// Apply a move without any validation (for testing positions).
pub fn apply_move_unchecked(board: &mut Board, mv: &ChessMove) {
    let piece = match board.piece_at(mv.from) {
        Some(p) => p,
        None => return,
    };

    // Handle en passant capture
    if piece.piece_type == PieceType::Pawn {
        if let Some(ep_sq) = board.en_passant {
            if mv.to == ep_sq {
                // Remove the captured pawn
                let captured_row = mv.from.row; // Same row as the moving pawn
                board.set_piece(Square::new(captured_row, mv.to.col), None);
            }
        }
    }

    // Move the piece
    board.set_piece(mv.from, None);

    // Handle promotion
    if let Some(promo_type) = mv.promotion {
        board.set_piece(mv.to, Some(Piece::new(promo_type, piece.color)));
    } else {
        board.set_piece(mv.to, Some(piece));
    }

    // Handle castling rook movement
    if piece.piece_type == PieceType::King {
        let col_diff = mv.to.col as i8 - mv.from.col as i8;
        if col_diff.abs() == 2 {
            // Castling
            if col_diff > 0 {
                // Kingside
                let rook = board.piece_at(Square::new(mv.from.row, 7));
                board.set_piece(Square::new(mv.from.row, 7), None);
                board.set_piece(Square::new(mv.from.row, 5), rook);
            } else {
                // Queenside
                let rook = board.piece_at(Square::new(mv.from.row, 0));
                board.set_piece(Square::new(mv.from.row, 0), None);
                board.set_piece(Square::new(mv.from.row, 3), rook);
            }
        }
    }

    // Update en passant square
    board.en_passant = None;
    if piece.piece_type == PieceType::Pawn {
        let row_diff = (mv.to.row as i8 - mv.from.row as i8).abs();
        if row_diff == 2 {
            let ep_row = (mv.from.row as i8 + piece.color.pawn_direction()) as u8;
            board.en_passant = Some(Square::new(ep_row, mv.from.col));
        }
    }

    // Update castling rights
    update_castling_rights(board, &mv, &piece);

    // Update halfmove clock
    if piece.piece_type == PieceType::Pawn || board.piece_at(mv.to).is_some() {
        board.halfmove_clock = 0;
    } else {
        board.halfmove_clock += 1;
    }

    // Update fullmove number
    if board.turn == Color::Black {
        board.fullmove_number += 1;
    }

    // Switch turn
    board.turn = board.turn.opposite();
}

/// Update castling rights after a move.
fn update_castling_rights(board: &mut Board, mv: &ChessMove, piece: &Piece) {
    match piece.piece_type {
        PieceType::King => match piece.color {
            Color::White => {
                board.castling.white_kingside = false;
                board.castling.white_queenside = false;
            }
            Color::Black => {
                board.castling.black_kingside = false;
                board.castling.black_queenside = false;
            }
        },
        PieceType::Rook => {
            if mv.from.row == 0 && mv.from.col == 0 {
                board.castling.white_queenside = false;
            } else if mv.from.row == 0 && mv.from.col == 7 {
                board.castling.white_kingside = false;
            } else if mv.from.row == 7 && mv.from.col == 0 {
                board.castling.black_queenside = false;
            } else if mv.from.row == 7 && mv.from.col == 7 {
                board.castling.black_kingside = false;
            }
        }
        _ => {}
    }

    // If a rook is captured, remove castling rights
    if mv.to.row == 0 && mv.to.col == 0 {
        board.castling.white_queenside = false;
    } else if mv.to.row == 0 && mv.to.col == 7 {
        board.castling.white_kingside = false;
    } else if mv.to.row == 7 && mv.to.col == 0 {
        board.castling.black_queenside = false;
    } else if mv.to.row == 7 && mv.to.col == 7 {
        board.castling.black_kingside = false;
    }
}

/// Check if a square is attacked by any piece of the given color.
pub fn is_square_attacked(board: &Board, sq: Square, by_color: Color) -> bool {
    // Check for pawn attacks
    let pawn_dir = by_color.opposite().pawn_direction(); // Opposite because we check FROM the target
    for &dcol in &[-1i8, 1i8] {
        let r = sq.row as i8 + pawn_dir;
        let c = sq.col as i8 + dcol;
        if r >= 0 && r < 8 && c >= 0 && c < 8 {
            let attack_sq = Square::new(r as u8, c as u8);
            if let Some(p) = board.piece_at(attack_sq) {
                if p.color == by_color && p.piece_type == PieceType::Pawn {
                    return true;
                }
            }
        }
    }

    // Check for knight attacks
    let knight_offsets: [(i8, i8); 8] = [
        (-2, -1),
        (-2, 1),
        (-1, -2),
        (-1, 2),
        (1, -2),
        (1, 2),
        (2, -1),
        (2, 1),
    ];
    for &(dr, dc) in &knight_offsets {
        let r = sq.row as i8 + dr;
        let c = sq.col as i8 + dc;
        if r >= 0 && r < 8 && c >= 0 && c < 8 {
            let attack_sq = Square::new(r as u8, c as u8);
            if let Some(p) = board.piece_at(attack_sq) {
                if p.color == by_color && p.piece_type == PieceType::Knight {
                    return true;
                }
            }
        }
    }

    // Check for king attacks (adjacent squares)
    for dr in -1..=1i8 {
        for dc in -1..=1i8 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let r = sq.row as i8 + dr;
            let c = sq.col as i8 + dc;
            if r >= 0 && r < 8 && c >= 0 && c < 8 {
                let attack_sq = Square::new(r as u8, c as u8);
                if let Some(p) = board.piece_at(attack_sq) {
                    if p.color == by_color && p.piece_type == PieceType::King {
                        return true;
                    }
                }
            }
        }
    }

    // Check sliding pieces (bishop, rook, queen)
    // Diagonal directions (bishop, queen)
    let diag_dirs: [(i8, i8); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
    for &(dr, dc) in &diag_dirs {
        if check_sliding_attack(
            board,
            sq,
            dr,
            dc,
            by_color,
            &[PieceType::Bishop, PieceType::Queen],
        ) {
            return true;
        }
    }

    // Straight directions (rook, queen)
    let straight_dirs: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    for &(dr, dc) in &straight_dirs {
        if check_sliding_attack(
            board,
            sq,
            dr,
            dc,
            by_color,
            &[PieceType::Rook, PieceType::Queen],
        ) {
            return true;
        }
    }

    false
}

/// Check if there's a sliding piece attack along a direction.
fn check_sliding_attack(
    board: &Board,
    from: Square,
    dr: i8,
    dc: i8,
    by_color: Color,
    piece_types: &[PieceType],
) -> bool {
    let mut r = from.row as i8 + dr;
    let mut c = from.col as i8 + dc;

    while r >= 0 && r < 8 && c >= 0 && c < 8 {
        let sq = Square::new(r as u8, c as u8);
        if let Some(p) = board.piece_at(sq) {
            if p.color == by_color && piece_types.contains(&p.piece_type) {
                return true;
            }
            return false; // Blocked by a piece
        }
        r += dr;
        c += dc;
    }

    false
}

// ─────────────────────────────────────────────
// Piece-specific move generators
// ─────────────────────────────────────────────

fn pawn_moves(board: &Board, sq: Square, color: Color) -> Vec<ChessMove> {
    let mut moves = Vec::new();
    let dir = color.pawn_direction();
    let start_row = color.pawn_start_row();
    let promo_row = color.promotion_row();

    // Single push
    let forward_row = sq.row as i8 + dir;
    if forward_row >= 0 && forward_row < 8 {
        let forward = Square::new(forward_row as u8, sq.col);
        if board.is_empty(forward) {
            if forward.row == promo_row {
                // Promotion
                for &promo in &[
                    PieceType::Queen,
                    PieceType::Rook,
                    PieceType::Bishop,
                    PieceType::Knight,
                ] {
                    moves.push(ChessMove::with_promotion(sq, forward, promo));
                }
            } else {
                moves.push(ChessMove::new(sq, forward));

                // Double push from starting position
                if sq.row == start_row {
                    let double = Square::new((sq.row as i8 + 2 * dir) as u8, sq.col);
                    if board.is_empty(double) {
                        moves.push(ChessMove::new(sq, double));
                    }
                }
            }
        }
    }

    // Captures (diagonal)
    for &dcol in &[-1i8, 1i8] {
        let r = sq.row as i8 + dir;
        let c = sq.col as i8 + dcol;
        if r >= 0 && r < 8 && c >= 0 && c < 8 {
            let target = Square::new(r as u8, c as u8);

            // Normal capture
            if board.has_enemy(target, color) {
                if target.row == promo_row {
                    for &promo in &[
                        PieceType::Queen,
                        PieceType::Rook,
                        PieceType::Bishop,
                        PieceType::Knight,
                    ] {
                        moves.push(ChessMove::with_promotion(sq, target, promo));
                    }
                } else {
                    moves.push(ChessMove::new(sq, target));
                }
            }

            // En passant
            if let Some(ep_sq) = board.en_passant {
                if target == ep_sq {
                    moves.push(ChessMove::new(sq, target));
                }
            }
        }
    }

    moves
}

fn knight_moves(board: &Board, sq: Square, color: Color) -> Vec<ChessMove> {
    let mut moves = Vec::new();
    let offsets: [(i8, i8); 8] = [
        (-2, -1),
        (-2, 1),
        (-1, -2),
        (-1, 2),
        (1, -2),
        (1, 2),
        (2, -1),
        (2, 1),
    ];

    for &(dr, dc) in &offsets {
        let r = sq.row as i8 + dr;
        let c = sq.col as i8 + dc;
        if r >= 0 && r < 8 && c >= 0 && c < 8 {
            let target = Square::new(r as u8, c as u8);
            if !board.has_friendly(target, color) {
                moves.push(ChessMove::new(sq, target));
            }
        }
    }

    moves
}

fn sliding_moves(
    board: &Board,
    sq: Square,
    color: Color,
    directions: &[(i8, i8)],
) -> Vec<ChessMove> {
    let mut moves = Vec::new();

    for &(dr, dc) in directions {
        let mut r = sq.row as i8 + dr;
        let mut c = sq.col as i8 + dc;

        while r >= 0 && r < 8 && c >= 0 && c < 8 {
            let target = Square::new(r as u8, c as u8);
            if board.has_friendly(target, color) {
                break; // Blocked by friendly piece
            }
            moves.push(ChessMove::new(sq, target));
            if board.has_enemy(target, color) {
                break; // Can capture but can't go further
            }
            r += dr;
            c += dc;
        }
    }

    moves
}

fn bishop_moves(board: &Board, sq: Square, color: Color) -> Vec<ChessMove> {
    let diag: [(i8, i8); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
    sliding_moves(board, sq, color, &diag)
}

fn rook_moves(board: &Board, sq: Square, color: Color) -> Vec<ChessMove> {
    let straight: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    sliding_moves(board, sq, color, &straight)
}

fn queen_moves(board: &Board, sq: Square, color: Color) -> Vec<ChessMove> {
    let all_dirs: [(i8, i8); 8] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];
    sliding_moves(board, sq, color, &all_dirs)
}

fn king_moves(board: &Board, sq: Square, color: Color) -> Vec<ChessMove> {
    let mut moves = Vec::new();

    for dr in -1..=1i8 {
        for dc in -1..=1i8 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let r = sq.row as i8 + dr;
            let c = sq.col as i8 + dc;
            if r >= 0 && r < 8 && c >= 0 && c < 8 {
                let target = Square::new(r as u8, c as u8);
                if !board.has_friendly(target, color) {
                    moves.push(ChessMove::new(sq, target));
                }
            }
        }
    }

    // Note: castling is handled separately in castling_moves()
    moves
}

/// Generate castling moves for the current player.
fn castling_moves(board: &Board, color: Color) -> Vec<ChessMove> {
    let mut moves = Vec::new();
    let king_sq = match board.find_king(color) {
        Some(sq) => sq,
        None => return moves,
    };

    // Can't castle if in check
    if is_square_attacked(board, king_sq, color.opposite()) {
        return moves;
    }

    let back_rank = color.back_rank();

    // Kingside castling
    let can_kingside = match color {
        Color::White => board.castling.white_kingside,
        Color::Black => board.castling.black_kingside,
    };
    if can_kingside {
        let f_sq = Square::new(back_rank, 5);
        let g_sq = Square::new(back_rank, 6);
        if board.is_empty(f_sq) && board.is_empty(g_sq) {
            // King can't pass through or land on an attacked square
            if !is_square_attacked(board, f_sq, color.opposite())
                && !is_square_attacked(board, g_sq, color.opposite())
            {
                moves.push(ChessMove::new(king_sq, g_sq));
            }
        }
    }

    // Queenside castling
    let can_queenside = match color {
        Color::White => board.castling.white_queenside,
        Color::Black => board.castling.black_queenside,
    };
    if can_queenside {
        let d_sq = Square::new(back_rank, 3);
        let c_sq = Square::new(back_rank, 2);
        let b_sq = Square::new(back_rank, 1);
        if board.is_empty(d_sq) && board.is_empty(c_sq) && board.is_empty(b_sq) {
            if !is_square_attacked(board, d_sq, color.opposite())
                && !is_square_attacked(board, c_sq, color.opposite())
            {
                moves.push(ChessMove::new(king_sq, c_sq));
            }
        }
    }

    moves
}

/// Generate the algebraic notation for a move.
pub fn move_to_notation(board: &Board, mv: &ChessMove) -> String {
    let piece = match board.piece_at(mv.from) {
        Some(p) => p,
        None => return mv.to_uci(),
    };

    // Castling notation
    if piece.piece_type == PieceType::King {
        let col_diff = mv.to.col as i8 - mv.from.col as i8;
        if col_diff == 2 {
            return "O-O".to_string();
        }
        if col_diff == -2 {
            return "O-O-O".to_string();
        }
    }

    let mut notation = String::new();

    // Piece letter
    notation.push_str(piece.piece_type.notation());

    // Disambiguation for non-pawn pieces
    if piece.piece_type != PieceType::Pawn {
        // Check if another piece of the same type can move to the same square
        let mut same_pieces = Vec::new();
        for row in 0..8u8 {
            for col in 0..8u8 {
                let sq = Square::new(row, col);
                if sq == mv.from {
                    continue;
                }
                if let Some(p) = board.piece_at(sq) {
                    if p.piece_type == piece.piece_type && p.color == piece.color {
                        let moves = pseudo_legal_moves(board, sq);
                        if moves.iter().any(|m| m.to == mv.to) {
                            same_pieces.push(sq);
                        }
                    }
                }
            }
        }

        if !same_pieces.is_empty() {
            let same_col = same_pieces.iter().any(|s| s.col == mv.from.col);
            let same_row = same_pieces.iter().any(|s| s.row == mv.from.row);

            if !same_col {
                notation.push((b'a' + mv.from.col) as char);
            } else if !same_row {
                notation.push((b'1' + mv.from.row) as char);
            } else {
                notation.push((b'a' + mv.from.col) as char);
                notation.push((b'1' + mv.from.row) as char);
            }
        }
    }

    // Capture indicator
    let is_capture = board.has_enemy(mv.to, piece.color)
        || (piece.piece_type == PieceType::Pawn && board.en_passant == Some(mv.to));

    if is_capture {
        if piece.piece_type == PieceType::Pawn {
            notation.push((b'a' + mv.from.col) as char);
        }
        notation.push('x');
    }

    // Destination square
    notation.push_str(&mv.to.to_algebraic());

    // Promotion
    if let Some(promo) = &mv.promotion {
        notation.push('=');
        notation.push_str(promo.notation());
    }

    // Check / checkmate detection
    let mut test_board = board.clone();
    apply_move_unchecked(&mut test_board, mv);
    let opponent = piece.color.opposite();
    if let Some(king_sq) = test_board.find_king(opponent) {
        if is_square_attacked(&test_board, king_sq, piece.color) {
            // Check if it's checkmate
            let legal = all_legal_moves(&test_board);
            if legal.is_empty() {
                notation.push('#');
            } else {
                notation.push('+');
            }
        }
    }

    notation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_starting_position_move_count() {
        let board = Board::new();
        let moves = all_legal_moves(&board);
        // White has 20 possible first moves: 16 pawn + 4 knight
        assert_eq!(moves.len(), 20);
    }

    #[test]
    fn test_knight_moves_from_corner() {
        let mut board = Board::empty();
        board.set_piece(
            Square::new(0, 0),
            Some(Piece::new(PieceType::Knight, Color::White)),
        );
        let moves = pseudo_legal_moves(&board, Square::new(0, 0));
        assert_eq!(moves.len(), 2); // b3 and c2
    }

    #[test]
    fn test_pawn_double_push() {
        let board = Board::new();
        let sq = Square::new(1, 4); // e2
        let moves = pseudo_legal_moves(&board, sq);
        assert_eq!(moves.len(), 2); // e3 and e4
    }

    #[test]
    fn test_en_passant() {
        let mut board = Board::empty();
        board.turn = Color::White;
        // White pawn on e5, black pawn just moved to d5 (en passant target d6)
        board.set_piece(
            Square::new(4, 4),
            Some(Piece::new(PieceType::Pawn, Color::White)),
        );
        board.set_piece(
            Square::new(4, 3),
            Some(Piece::new(PieceType::Pawn, Color::Black)),
        );
        board.en_passant = Some(Square::new(5, 3)); // d6

        let moves = pseudo_legal_moves(&board, Square::new(4, 4));
        assert!(moves.iter().any(|m| m.to == Square::new(5, 3))); // En passant capture
    }

    #[test]
    fn test_move_from_uci() {
        let mv = ChessMove::from_uci("e2e4").unwrap();
        assert_eq!(mv.from, Square::new(1, 4));
        assert_eq!(mv.to, Square::new(3, 4));
        assert_eq!(mv.promotion, None);
    }

    #[test]
    fn test_promotion_uci() {
        let mv = ChessMove::from_uci("e7e8q").unwrap();
        assert_eq!(mv.promotion, Some(PieceType::Queen));
    }
}
