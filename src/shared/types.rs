use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for a player.
pub type PlayerId = Uuid;

/// Unique identifier for a game/duel.
pub type GameId = Uuid;

/// Represents a monetary stake in a duel.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stake {
    /// Amount in the smallest currency unit (e.g., cents)
    pub amount: u64,
}

impl Stake {
    pub fn new(amount: u64) -> Self {
        Self { amount }
    }

    pub fn zero() -> Self {
        Self { amount: 0 }
    }

    pub fn is_zero(&self) -> bool {
        self.amount == 0
    }
}

/// The type of game being played.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameType {
    Chess,
    Checkers,
    Ludo,
}

impl std::fmt::Display for GameType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameType::Chess => write!(f, "Chess"),
            GameType::Checkers => write!(f, "Checkers"),
            GameType::Ludo => write!(f, "Ludo"),
        }
    }
}

/// The mode of duel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DuelMode {
    HumanVsHuman,
    BotVsBot,
    HumanVsBot,
}

/// Result of a completed game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GameResult {
    Win { winner: PlayerId, loser: PlayerId },
    Draw,
    Forfeit { winner: PlayerId, loser: PlayerId },
}

/// Status of a game in progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameStatus {
    WaitingForPlayers,
    InProgress,
    Check,
    Checkmate,
    Stalemate,
    Draw,
    Resigned,
    TimedOut,
}

impl GameStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            GameStatus::Checkmate
                | GameStatus::Stalemate
                | GameStatus::Draw
                | GameStatus::Resigned
                | GameStatus::TimedOut
        )
    }
}
