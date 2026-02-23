use serde::{Deserialize, Serialize};
use std::fmt;

/// Chess piece color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(&self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }

    /// Direction of pawn movement: +1 for White (up), -1 for Black (down).
    pub fn pawn_direction(&self) -> i8 {
        match self {
            Color::White => 1,
            Color::Black => -1,
        }
    }

    /// Starting row for pawns.
    pub fn pawn_start_row(&self) -> u8 {
        match self {
            Color::White => 1,
            Color::Black => 6,
        }
    }

    /// Promotion row for pawns.
    pub fn promotion_row(&self) -> u8 {
        match self {
            Color::White => 7,
            Color::Black => 0,
        }
    }

    /// Row index of the king at game start.
    pub fn back_rank(&self) -> u8 {
        match self {
            Color::White => 0,
            Color::Black => 7,
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Color::White => write!(f, "White"),
            Color::Black => write!(f, "Black"),
        }
    }
}

/// Chess piece type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl PieceType {
    /// Character for algebraic notation.
    pub fn notation(&self) -> &str {
        match self {
            PieceType::Pawn => "",
            PieceType::Knight => "N",
            PieceType::Bishop => "B",
            PieceType::Rook => "R",
            PieceType::Queen => "Q",
            PieceType::King => "K",
        }
    }
}

impl fmt::Display for PieceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self {
            PieceType::Pawn => "♟",
            PieceType::Knight => "♞",
            PieceType::Bishop => "♝",
            PieceType::Rook => "♜",
            PieceType::Queen => "♛",
            PieceType::King => "♚",
        };
        write!(f, "{}", symbol)
    }
}

/// A chess piece with its color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Piece {
    pub piece_type: PieceType,
    pub color: Color,
}

impl Piece {
    pub fn new(piece_type: PieceType, color: Color) -> Self {
        Self { piece_type, color }
    }
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match (self.color, self.piece_type) {
            (Color::White, PieceType::King) => '♔',
            (Color::White, PieceType::Queen) => '♕',
            (Color::White, PieceType::Rook) => '♖',
            (Color::White, PieceType::Bishop) => '♗',
            (Color::White, PieceType::Knight) => '♘',
            (Color::White, PieceType::Pawn) => '♙',
            (Color::Black, PieceType::King) => '♚',
            (Color::Black, PieceType::Queen) => '♛',
            (Color::Black, PieceType::Rook) => '♜',
            (Color::Black, PieceType::Bishop) => '♝',
            (Color::Black, PieceType::Knight) => '♞',
            (Color::Black, PieceType::Pawn) => '♟',
        };
        write!(f, "{}", c)
    }
}

/// A position on the chess board (0-indexed: row 0..8, col 0..8).
/// Row 0 = rank 1 (white side), Row 7 = rank 8 (black side).
/// Col 0 = file 'a', Col 7 = file 'h'.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Square {
    pub row: u8,
    pub col: u8,
}

impl Square {
    pub fn new(row: u8, col: u8) -> Self {
        Self { row, col }
    }

    /// Create a square from algebraic notation (e.g., "e4").
    pub fn from_algebraic(s: &str) -> Option<Self> {
        let bytes = s.as_bytes();
        if bytes.len() != 2 {
            return None;
        }
        let col = bytes[0].checked_sub(b'a')?;
        let row = bytes[1].checked_sub(b'1')?;
        if col < 8 && row < 8 {
            Some(Self { row, col })
        } else {
            None
        }
    }

    /// Convert to algebraic notation (e.g., "e4").
    pub fn to_algebraic(&self) -> String {
        let file = (b'a' + self.col) as char;
        let rank = (b'1' + self.row) as char;
        format!("{}{}", file, rank)
    }

    /// Check if this square is on the board.
    pub fn is_valid(&self) -> bool {
        self.row < 8 && self.col < 8
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_algebraic())
    }
}

/// A chess move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChessMove {
    pub from: Square,
    pub to: Square,
    pub promotion: Option<PieceType>,
}

impl ChessMove {
    pub fn new(from: Square, to: Square) -> Self {
        Self {
            from,
            to,
            promotion: None,
        }
    }

    pub fn with_promotion(from: Square, to: Square, promotion: PieceType) -> Self {
        Self {
            from,
            to,
            promotion: Some(promotion),
        }
    }

    /// Parse from string format "e2e4" or "e7e8q" (with promotion).
    pub fn from_uci(s: &str) -> Option<Self> {
        if s.len() < 4 || s.len() > 5 {
            return None;
        }
        let from = Square::from_algebraic(&s[0..2])?;
        let to = Square::from_algebraic(&s[2..4])?;
        let promotion = if s.len() == 5 {
            match s.as_bytes()[4] {
                b'q' | b'Q' => Some(PieceType::Queen),
                b'r' | b'R' => Some(PieceType::Rook),
                b'b' | b'B' => Some(PieceType::Bishop),
                b'n' | b'N' => Some(PieceType::Knight),
                _ => return None,
            }
        } else {
            None
        };
        Some(Self {
            from,
            to,
            promotion,
        })
    }

    /// Convert to UCI string format.
    pub fn to_uci(&self) -> String {
        let mut s = format!("{}{}", self.from.to_algebraic(), self.to.to_algebraic());
        if let Some(promo) = &self.promotion {
            let c = match promo {
                PieceType::Queen => 'q',
                PieceType::Rook => 'r',
                PieceType::Bishop => 'b',
                PieceType::Knight => 'n',
                _ => 'q',
            };
            s.push(c);
        }
        s
    }
}

impl fmt::Display for ChessMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_uci())
    }
}

/// Castling rights tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastlingRights {
    pub white_kingside: bool,
    pub white_queenside: bool,
    pub black_kingside: bool,
    pub black_queenside: bool,
}

impl CastlingRights {
    pub fn all() -> Self {
        Self {
            white_kingside: true,
            white_queenside: true,
            black_kingside: true,
            black_queenside: true,
        }
    }

    pub fn none() -> Self {
        Self {
            white_kingside: false,
            white_queenside: false,
            black_kingside: false,
            black_queenside: false,
        }
    }
}

/// The chess board state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    /// 8x8 grid: squares[row][col], None = empty.
    pub squares: [[Option<Piece>; 8]; 8],
    pub turn: Color,
    pub castling: CastlingRights,
    pub en_passant: Option<Square>,
    pub halfmove_clock: u32,
    pub fullmove_number: u32,
}

impl Board {
    /// Create a new board with the standard starting position.
    pub fn new() -> Self {
        let mut squares = [[None; 8]; 8];

        // Place pawns
        for col in 0..8 {
            squares[1][col] = Some(Piece::new(PieceType::Pawn, Color::White));
            squares[6][col] = Some(Piece::new(PieceType::Pawn, Color::Black));
        }

        // Place back rank pieces
        let back_rank_pieces = [
            PieceType::Rook,
            PieceType::Knight,
            PieceType::Bishop,
            PieceType::Queen,
            PieceType::King,
            PieceType::Bishop,
            PieceType::Knight,
            PieceType::Rook,
        ];

        for (col, &piece_type) in back_rank_pieces.iter().enumerate() {
            squares[0][col] = Some(Piece::new(piece_type, Color::White));
            squares[7][col] = Some(Piece::new(piece_type, Color::Black));
        }

        Self {
            squares,
            turn: Color::White,
            castling: CastlingRights::all(),
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
        }
    }

    /// Create an empty board (for testing).
    pub fn empty() -> Self {
        Self {
            squares: [[None; 8]; 8],
            turn: Color::White,
            castling: CastlingRights::none(),
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
        }
    }

    /// Get the piece at a given square.
    pub fn piece_at(&self, sq: Square) -> Option<Piece> {
        if sq.is_valid() {
            self.squares[sq.row as usize][sq.col as usize]
        } else {
            None
        }
    }

    /// Set a piece at a given square.
    pub fn set_piece(&mut self, sq: Square, piece: Option<Piece>) {
        if sq.is_valid() {
            self.squares[sq.row as usize][sq.col as usize] = piece;
        }
    }

    /// Find the king's position for a given color.
    pub fn find_king(&self, color: Color) -> Option<Square> {
        for row in 0..8 {
            for col in 0..8 {
                if let Some(piece) = self.squares[row][col] {
                    if piece.piece_type == PieceType::King && piece.color == color {
                        return Some(Square::new(row as u8, col as u8));
                    }
                }
            }
        }
        None
    }

    /// Check if a square is empty.
    pub fn is_empty(&self, sq: Square) -> bool {
        self.piece_at(sq).is_none()
    }

    /// Check if a square has an enemy piece.
    pub fn has_enemy(&self, sq: Square, color: Color) -> bool {
        matches!(self.piece_at(sq), Some(p) if p.color != color)
    }

    /// Check if a square has a friendly piece.
    pub fn has_friendly(&self, sq: Square, color: Color) -> bool {
        matches!(self.piece_at(sq), Some(p) if p.color == color)
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  a b c d e f g h")?;
        writeln!(f, " ┌─┬─┬─┬─┬─┬─┬─┬─┐")?;
        for row in (0..8).rev() {
            write!(f, "{}│", row + 1)?;
            for col in 0..8 {
                match self.squares[row][col] {
                    Some(piece) => write!(f, "{}│", piece)?,
                    None => write!(f, " │")?,
                }
            }
            writeln!(f, "{}", row + 1)?;
            if row > 0 {
                writeln!(f, " ├─┼─┼─┼─┼─┼─┼─┼─┤")?;
            }
        }
        writeln!(f, " └─┴─┴─┴─┴─┴─┴─┴─┘")?;
        writeln!(f, "  a b c d e f g h")?;
        write!(f, "Turn: {}", self.turn)
    }
}
