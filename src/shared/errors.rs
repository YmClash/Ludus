use thiserror::Error;

/// Domain-level errors for the Ludus platform.
#[derive(Debug, Error)]
pub enum LudusError {
    // Domain errors
    #[error("Invalid move: {0}")]
    InvalidMove(String),

    #[error("Game not found: {0}")]
    GameNotFound(String),

    #[error("Not your turn")]
    NotYourTurn,

    #[error("Game already finished")]
    GameAlreadyFinished,

    #[error("Player not in this game")]
    PlayerNotInGame,

    #[error("Invalid game state: {0}")]
    InvalidGameState(String),

    // Infrastructure errors
    #[error("Database error: {0}")]
    Database(String),

    #[error("Cache error: {0}")]
    Cache(String),

    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

/// Result type alias for Ludus operations.
pub type LudusResult<T> = Result<T, LudusError>;
