use async_trait::async_trait;

use crate::domain::active_game::ActiveGame;
use crate::shared::errors::LudusResult;
use crate::shared::types::GameId;

/// Port trait for caching live game state (Redis adapter).
#[async_trait]
pub trait GameCacheStore: Send + Sync {
    /// Store the live game engine state (board, moves, etc.).
    async fn store(&self, game_id: &GameId, game: &ActiveGame) -> LudusResult<()>;

    /// Retrieve the live game engine state.
    async fn get(&self, game_id: &GameId) -> LudusResult<Option<ActiveGame>>;

    /// Remove a game from the cache (when finished).
    async fn remove(&self, game_id: &GameId) -> LudusResult<()>;
}
