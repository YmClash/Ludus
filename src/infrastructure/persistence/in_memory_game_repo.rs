use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::game_repository::GameRepository;
use crate::domain::entities::game::Game;
use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::{GameId, GameStatus};

/// In-memory implementation of GameRepository for development/testing.
/// Will be replaced by PostgreSQL in production.
pub struct InMemoryGameRepo {
    games: Mutex<HashMap<GameId, Game>>,
}

impl InMemoryGameRepo {
    pub fn new() -> Self {
        Self {
            games: Mutex::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl GameRepository for InMemoryGameRepo {
    async fn save(&self, game: &Game) -> LudusResult<()> {
        let mut games = self
            .games
            .lock()
            .map_err(|e| LudusError::Internal(format!("Lock error: {}", e)))?;
        games.insert(game.id, game.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: &GameId) -> LudusResult<Option<Game>> {
        let games = self
            .games
            .lock()
            .map_err(|e| LudusError::Internal(format!("Lock error: {}", e)))?;
        Ok(games.get(id).cloned())
    }

    async fn list_recent(&self, limit: usize) -> LudusResult<Vec<Game>> {
        let games = self
            .games
            .lock()
            .map_err(|e| LudusError::Internal(format!("Lock error: {}", e)))?;
        let mut list: Vec<Game> = games.values().cloned().collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list.truncate(limit);
        Ok(list)
    }

    async fn list_open_games(&self, limit: usize) -> LudusResult<Vec<Game>> {
        let games = self
            .games
            .lock()
            .map_err(|e| LudusError::Internal(format!("Lock error: {}", e)))?;
        let mut list: Vec<Game> = games
            .values()
            .filter(|g| g.status == GameStatus::WaitingForPlayers)
            .cloned()
            .collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list.truncate(limit);
        Ok(list)
    }
}
