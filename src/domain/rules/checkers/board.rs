use serde::{Deserialize, Serialize};
use std::fmt;

/// Checkers piece color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CheckersColor {
    Red,
    Black,
}

impl CheckersColor {
    pub fn opposite(&self) -> Self {
        match self {
            CheckersColor::Red => CheckersColor::Black,
            CheckersColor::Black => CheckersColor::Red,
        }
    }

    /// Forward direction: Red moves up (+1 row), Black moves down (-1 row).
    pub fn forward_direction(&self) -> i8 {
        match self {
            CheckersColor::Red => 1,
            CheckersColor::Black => -1,
        }
    }
}

impl fmt::Display for CheckersColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckersColor::Red => write!(f, "Red"),
            CheckersColor::Black => write!(f, "Black"),
        }
    }
}

/// A checkers piece — either a regular man or a king.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckersPiece {
    pub color: CheckersColor,
    pub is_king: bool,
}

impl CheckersPiece {
    pub fn man(color: CheckersColor) -> Self {
        Self {
            color,
            is_king: false,
        }
    }

    pub fn king(color: CheckersColor) -> Self {
        Self {
            color,
            is_king: true,
        }
    }
}

impl fmt::Display for CheckersPiece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match (self.color, self.is_king) {
            (CheckersColor::Red, false) => 'r',
            (CheckersColor::Red, true) => 'R',
            (CheckersColor::Black, false) => 'b',
            (CheckersColor::Black, true) => 'B',
        };
        write!(f, "{}", c)
    }
}

/// A position on the 8×8 checkers board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CheckersSquare {
    pub row: u8,
    pub col: u8,
}

impl CheckersSquare {
    pub fn new(row: u8, col: u8) -> Self {
        Self { row, col }
    }

    pub fn is_valid(&self) -> bool {
        self.row < 8 && self.col < 8
    }

    /// Checkers is played on dark squares only.
    pub fn is_dark_square(&self) -> bool {
        (self.row + self.col) % 2 == 1
    }

    pub fn to_notation(&self) -> String {
        let file = (b'a' + self.col) as char;
        let rank = self.row + 1;
        format!("{}{}", file, rank)
    }

    pub fn from_notation(s: &str) -> Option<Self> {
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
}

impl fmt::Display for CheckersSquare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_notation())
    }
}

/// A checkers move — simple move or capture (can be multi-jump).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckersMove {
    /// Sequence of squares: [from, to] for simple, [from, mid1, mid2..., to] for multi-jump.
    pub path: Vec<CheckersSquare>,
}

impl CheckersMove {
    /// Simple move from one square to another.
    pub fn simple(from: CheckersSquare, to: CheckersSquare) -> Self {
        Self {
            path: vec![from, to],
        }
    }

    /// Create a move with a full jump path.
    pub fn jump(path: Vec<CheckersSquare>) -> Self {
        Self { path }
    }

    pub fn from(&self) -> CheckersSquare {
        self.path[0]
    }

    pub fn to(&self) -> CheckersSquare {
        *self.path.last().unwrap()
    }

    pub fn is_jump(&self) -> bool {
        if self.path.len() < 2 {
            return false;
        }
        let dr = (self.path[1].row as i8 - self.path[0].row as i8).abs();
        dr == 2
    }

    pub fn to_notation(&self) -> String {
        let sep = if self.is_jump() { "x" } else { "-" };
        self.path
            .iter()
            .map(|sq| sq.to_notation())
            .collect::<Vec<_>>()
            .join(sep)
    }

    /// Parse from UCI-like format: "c3-d4" or "c3xd5" or "c3xe5xg3" for multi-jump.
    pub fn from_notation(s: &str) -> Option<Self> {
        let parts: Vec<&str> = if s.contains('x') {
            s.split('x').collect()
        } else {
            s.split('-').collect()
        };

        if parts.len() < 2 {
            return None;
        }

        let path: Option<Vec<CheckersSquare>> = parts
            .iter()
            .map(|p| CheckersSquare::from_notation(p))
            .collect();

        path.map(|p| Self { path: p })
    }
}

impl fmt::Display for CheckersMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_notation())
    }
}

/// The 8×8 checkers board.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckersBoard {
    pub squares: [[Option<CheckersPiece>; 8]; 8],
    pub turn: CheckersColor,
}

impl CheckersBoard {
    /// Standard starting position: 12 pieces per side on dark squares.
    pub fn new() -> Self {
        let mut squares = [[None; 8]; 8];

        // Red pieces on rows 0, 1, 2 (bottom)
        for row in 0..3u8 {
            for col in 0..8u8 {
                if (row + col) % 2 == 1 {
                    squares[row as usize][col as usize] =
                        Some(CheckersPiece::man(CheckersColor::Red));
                }
            }
        }

        // Black pieces on rows 5, 6, 7 (top)
        for row in 5..8u8 {
            for col in 0..8u8 {
                if (row + col) % 2 == 1 {
                    squares[row as usize][col as usize] =
                        Some(CheckersPiece::man(CheckersColor::Black));
                }
            }
        }

        Self {
            squares,
            turn: CheckersColor::Red,
        }
    }

    pub fn empty() -> Self {
        Self {
            squares: [[None; 8]; 8],
            turn: CheckersColor::Red,
        }
    }

    pub fn piece_at(&self, sq: CheckersSquare) -> Option<CheckersPiece> {
        if sq.is_valid() {
            self.squares[sq.row as usize][sq.col as usize]
        } else {
            None
        }
    }

    pub fn set_piece(&mut self, sq: CheckersSquare, piece: Option<CheckersPiece>) {
        if sq.is_valid() {
            self.squares[sq.row as usize][sq.col as usize] = piece;
        }
    }

    pub fn is_empty(&self, sq: CheckersSquare) -> bool {
        self.piece_at(sq).is_none()
    }

    /// Count pieces of a given color.
    pub fn count_pieces(&self, color: CheckersColor) -> usize {
        self.squares
            .iter()
            .flatten()
            .filter(|p| matches!(p, Some(piece) if piece.color == color))
            .count()
    }
}

impl Default for CheckersBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for CheckersBoard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  a b c d e f g h")?;
        writeln!(f, " ┌─┬─┬─┬─┬─┬─┬─┬─┐")?;
        for row in (0..8).rev() {
            write!(f, "{}│", row + 1)?;
            for col in 0..8 {
                match self.squares[row][col] {
                    Some(piece) => write!(f, "{}│", piece)?,
                    None => {
                        if (row + col) % 2 == 1 {
                            write!(f, "·│")?; // Dark square
                        } else {
                            write!(f, " │")?; // Light square
                        }
                    }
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
