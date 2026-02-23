use std::sync::Arc;

use crate::application::ports::game_cache::GameCacheStore;
use crate::application::ports::game_repository::GameRepository;
use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::{GameId, GameResult, GameStatus, PlayerId};

/// Use case: A player resigns from a game.
pub struct ResignGame {
    game_repo: Arc<dyn GameRepository>,
    game_cache: Arc<dyn GameCacheStore>,
}

impl ResignGame {
    pub fn new(game_repo: Arc<dyn GameRepository>, game_cache: Arc<dyn GameCacheStore>) -> Self {
        Self {
            game_repo,
            game_cache,
        }
    }

    /// Execute the use case: player resigns.
    pub async fn execute(&self, game_id: &GameId, player_id: &PlayerId) -> LudusResult<GameResult> {
        // Get the game
        let mut game = self
            .game_repo
            .find_by_id(game_id)
            .await?
            .ok_or_else(|| LudusError::GameNotFound(game_id.to_string()))?;

        if !game.has_player(player_id) {
            return Err(LudusError::PlayerNotInGame);
        }

        if game.status.is_terminal() {
            return Err(LudusError::GameAlreadyFinished);
        }

        // Determine winner (the other player)
        let winner = if game.player_white == *player_id {
            game.player_black
                .ok_or_else(|| LudusError::InvalidGameState("No opponent".to_string()))?
        } else {
            game.player_white
        };

        let result = GameResult::Forfeit {
            winner,
            loser: *player_id,
        };

        // Update and save
        game.finish(result.clone(), GameStatus::Resigned);
        self.game_repo.save(&game).await?;
        self.game_cache.remove(game_id).await?;

        tracing::info!(game_id = %game_id, resigned = %player_id, "Player resigned");

        Ok(result)
    }
}
