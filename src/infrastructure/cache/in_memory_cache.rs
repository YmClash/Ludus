use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::game_cache::GameCacheStore;
use crate::domain::active_game::ActiveGame;
use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::GameId;

/// In-memory implementation of GameCacheStore for development/testing.
/// Will be replaced by Redis in production.
pub struct InMemoryGameCache {
    cache: Mutex<HashMap<GameId, ActiveGame>>,
}

impl InMemoryGameCache {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl GameCacheStore for InMemoryGameCache {
    async fn store(&self, game_id: &GameId, game: &ActiveGame) -> LudusResult<()> {
        let mut cache = self
            .cache
            .lock()
            .map_err(|e| LudusError::Internal(format!("Lock error: {}", e)))?;
        cache.insert(*game_id, game.clone());
        Ok(())
    }

    async fn get(&self, game_id: &GameId) -> LudusResult<Option<ActiveGame>> {
        let cache = self
            .cache
            .lock()
            .map_err(|e| LudusError::Internal(format!("Lock error: {}", e)))?;
        Ok(cache.get(game_id).cloned())
    }

    async fn remove(&self, game_id: &GameId) -> LudusResult<()> {
        let mut cache = self
            .cache
            .lock()
            .map_err(|e| LudusError::Internal(format!("Lock error: {}", e)))?;
        cache.remove(game_id);
        Ok(())
    }
}
