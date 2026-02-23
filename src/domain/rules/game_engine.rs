use crate::shared::errors::LudusResult;
use crate::shared::types::GameStatus;

/// Trait that all game engines must implement.
/// This is the abstraction that allows us to add new games (Checkers, Ludo)
/// without changing the application layer.
pub trait GameEngine: Send + Sync {
    /// The move type for this specific game.
    type Move: Send + Sync;

    /// Validate whether a move is legal in the current board state.
    fn validate_move(&self, mv: &Self::Move) -> LudusResult<()>;

    /// Apply a move to the board. Returns the algebraic notation of the move.
    fn apply_move(&mut self, mv: &Self::Move) -> LudusResult<String>;

    /// Get the current status of the game.
    fn status(&self) -> GameStatus;

    /// Get whose turn it is (0 = white/player1, 1 = black/player2).
    fn current_turn(&self) -> u8;

    /// Get all legal moves for the current player.
    fn legal_moves(&self) -> Vec<Self::Move>;

    /// Check if the game is over.
    fn is_game_over(&self) -> bool {
        self.status().is_terminal()
    }
}
