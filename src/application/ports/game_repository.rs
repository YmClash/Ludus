use async_trait::async_trait;

use crate::domain::entities::game::Game;
use crate::shared::errors::LudusResult;
use crate::shared::types::GameId;

/// Port trait for persisting game data (PostgreSQL adapter).
#[async_trait]
pub trait GameRepository: Send + Sync {
    /// Save a game (insert or update).
    async fn save(&self, game: &Game) -> LudusResult<()>;

    /// Find a game by its ID.
    async fn find_by_id(&self, id: &GameId) -> LudusResult<Option<Game>>;

    /// List recent games (for lobby display).
    async fn list_recent(&self, limit: usize) -> LudusResult<Vec<Game>>;

    /// List games waiting for a second player.
    async fn list_open_games(&self, limit: usize) -> LudusResult<Vec<Game>>;
}
