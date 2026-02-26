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
    /// Each player enters at the safe square adjacent to their yard.
    /// Clockwise order: Red(47) → Green(8) → Yellow(21) → Blue(34)
    pub fn start_position(&self) -> u8 {
        match self {
            LudoColor::Red => 47,    // [6,1] — just below Red yard (top-left)
            LudoColor::Blue => 34,   // [13,6] — just right of Blue yard (bottom-left)
            LudoColor::Green => 8,   // [1,8] — just left of Green yard (top-right)
            LudoColor::Yellow => 21, // [8,13] — just above Yellow yard (bottom-right)
        }
    }

    /// The position just before entering the home stretch.
    /// After completing a full lap (52 squares), the token enters home stretch.
    /// home_entry = start_position - 1 (mod 52)
    pub fn home_entry(&self) -> u8 {
        match self {
            LudoColor::Red => 46,    // [6,0] — then enters Red home stretch at [7,1]
            LudoColor::Blue => 33,   // [14,6] — then enters Blue home stretch at [13,7]
            LudoColor::Green => 7,   // [0,8] — then enters Green home stretch
            LudoColor::Yellow => 20, // [8,14] — then enters Yellow home stretch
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
