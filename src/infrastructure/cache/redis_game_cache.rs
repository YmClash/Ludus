use async_trait::async_trait;
use redis::AsyncCommands;

use crate::application::ports::game_cache::GameCacheStore;
use crate::domain::active_game::ActiveGame;
use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::GameId;

/// Redis implementation of GameCacheStore.
/// Stores the live game engine state as JSON strings.
pub struct RedisGameCache {
    client: redis::Client,
}

impl RedisGameCache {
    pub fn new(client: redis::Client) -> Self {
        Self { client }
    }

    /// Test the connection.
    pub async fn ping(&self) -> Result<(), redis::RedisError> {
        let mut conn = self.client.get_multiplexed_async_connection().await?;
        redis::cmd("PING").query_async::<String>(&mut conn).await?;
        Ok(())
    }

    fn key(game_id: &GameId) -> String {
        format!("ludus:game:{}", game_id)
    }
}

#[async_trait]
impl GameCacheStore for RedisGameCache {
    async fn store(&self, game_id: &GameId, game: &ActiveGame) -> LudusResult<()> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| LudusError::Internal(format!("Redis connection error: {}", e)))?;

        let json = serde_json::to_string(game)
            .map_err(|e| LudusError::Internal(format!("Serialize error: {}", e)))?;

        conn.set_ex::<_, _, ()>(Self::key(game_id), json, 86400) // TTL: 24h
            .await
            .map_err(|e| LudusError::Internal(format!("Redis SET error: {}", e)))?;

        Ok(())
    }

    async fn get(&self, game_id: &GameId) -> LudusResult<Option<ActiveGame>> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| LudusError::Internal(format!("Redis connection error: {}", e)))?;

        let json: Option<String> = conn
            .get(Self::key(game_id))
            .await
            .map_err(|e| LudusError::Internal(format!("Redis GET error: {}", e)))?;

        match json {
            Some(data) => {
                let game: ActiveGame = serde_json::from_str(&data)
                    .map_err(|e| LudusError::Internal(format!("Deserialize error: {}", e)))?;
                Ok(Some(game))
            }
            None => Ok(None),
        }
    }

    async fn remove(&self, game_id: &GameId) -> LudusResult<()> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| LudusError::Internal(format!("Redis connection error: {}", e)))?;

        conn.del::<_, ()>(Self::key(game_id))
            .await
            .map_err(|e| LudusError::Internal(format!("Redis DEL error: {}", e)))?;

        Ok(())
    }
}
