use async_trait::async_trait;

use crate::domain::entities::player::Player;
use crate::shared::errors::LudusResult;
use crate::shared::types::PlayerId;

/// Port trait for persisting user/player data.
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Save a user (insert or update).
    async fn save(&self, player: &Player) -> LudusResult<()>;

    /// Find a user by ID.
    async fn find_by_id(&self, id: &PlayerId) -> LudusResult<Option<Player>>;

    /// Find a user by username.
    async fn find_by_username(&self, username: &str) -> LudusResult<Option<Player>>;

    /// List top players by ELO rating (for leaderboard).
    async fn leaderboard(&self, limit: usize) -> LudusResult<Vec<Player>>;
}
