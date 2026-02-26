use serde::{Deserialize, Serialize};
use std::fmt;

/// Ludo is played with 2-4 players. For Ludus duels: 2 players.
/// Each player has 4 tokens. The board has a cross-shaped path.

/// Player color in Ludo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LudoColor {
    Red,    // Player 1
    Blue,   // Player 2
    Green,  // Player 3 (future)
    Yellow, // Player 4 (future)
}

impl LudoColor {
    pub fn opposite(&self) -> Self {
        match self {
            LudoColor::Red => LudoColor::Blue,
            LudoColor::Blue => LudoColor::Red,
            LudoColor::Green => LudoColor::Yellow,
            LudoColor::Yellow => LudoColor::Green,
        }
    }

    /// Starting position on the shared track (0-51).
    /// Each player enters at a different point on the 52-square track.
    /// Clockwise order: Red(0) → Green(13) → Yellow(26) → Blue(39)
    pub fn start_position(&self) -> u8 {
        match self {
            LudoColor::Red => 0,
            LudoColor::Blue => 39,
            LudoColor::Green => 13,
            LudoColor::Yellow => 26,
        }
    }

    /// The position just before entering the home stretch.
    /// After completing a full lap, a token enters its home column.
    pub fn home_entry(&self) -> u8 {
        match self {
            LudoColor::Red => 50,
            LudoColor::Blue => 37,
            LudoColor::Green => 11,
            LudoColor::Yellow => 24,
        }
    }
}

impl fmt::Display for LudoColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LudoColor::Red => write!(f, "Red"),
            LudoColor::Blue => write!(f, "Blue"),
            LudoColor::Green => write!(f, "Green"),
            LudoColor::Yellow => write!(f, "Yellow"),
        }
    }
}

/// Position of a token on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenPosition {
    /// Token is in the starting yard (not yet on the board).
    Yard,
    /// Token is on the shared track (position 0-51).
    Track(u8),
    /// Token is on its home stretch (position 0-5, where 5 = home).
    HomeStretch(u8),
    /// Token has reached home (finished).
    Home,
}

impl TokenPosition {
    pub fn is_on_board(&self) -> bool {
        matches!(
            self,
            TokenPosition::Track(_) | TokenPosition::HomeStretch(_)
        )
    }

    pub fn is_home(&self) -> bool {
        matches!(self, TokenPosition::Home)
    }

    pub fn is_in_yard(&self) -> bool {
        matches!(self, TokenPosition::Yard)
    }
}

impl fmt::Display for TokenPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenPosition::Yard => write!(f, "Yard"),
            TokenPosition::Track(pos) => write!(f, "T{}", pos),
            TokenPosition::HomeStretch(pos) => write!(f, "H{}", pos),
            TokenPosition::Home => write!(f, "Home"),
        }
    }
}

/// A player's set of 4 tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LudoPlayer {
    pub color: LudoColor,
    pub tokens: [TokenPosition; 4],
}

impl LudoPlayer {
    pub fn new(color: LudoColor) -> Self {
        Self {
            color,
            tokens: [TokenPosition::Yard; 4],
        }
    }

    /// Count how many tokens are home.
    pub fn tokens_home(&self) -> usize {
        self.tokens.iter().filter(|t| t.is_home()).count()
    }

    /// Check if all tokens are home (player wins).
    pub fn all_home(&self) -> bool {
        self.tokens_home() == 4
    }

    /// Count tokens on the board (track or home stretch).
    pub fn tokens_on_board(&self) -> usize {
        self.tokens.iter().filter(|t| t.is_on_board()).count()
    }

    /// Count tokens still in the yard.
    pub fn tokens_in_yard(&self) -> usize {
        self.tokens.iter().filter(|t| t.is_in_yard()).count()
    }
}

/// A Ludo move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LudoMove {
    /// Which token to move (0-3).
    pub token_index: usize,
    /// The dice roll this move uses.
    pub dice_value: u8,
}

impl LudoMove {
    pub fn new(token_index: usize, dice_value: u8) -> Self {
        Self {
            token_index,
            dice_value,
        }
    }

    pub fn to_notation(&self) -> String {
        format!("T{}+{}", self.token_index + 1, self.dice_value)
    }
}

impl fmt::Display for LudoMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_notation())
    }
}

/// Safe squares where tokens cannot be captured.
pub const SAFE_SQUARES: [u8; 8] = [0, 8, 13, 21, 26, 34, 39, 47];

pub fn is_safe_square(pos: u8) -> bool {
    SAFE_SQUARES.contains(&pos)
}
