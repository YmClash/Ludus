use std::sync::Arc;

use crate::application::ports::game_cache::GameCacheStore;
use crate::application::ports::game_repository::GameRepository;
use crate::domain::active_game::ActiveGame;
use crate::domain::entities::game::Game;
use crate::domain::rules::checkers::rules::CheckersGame;
use crate::domain::rules::chess::rules::ChessGame;
use crate::domain::rules::ludo::rules::LudoGame;
use crate::shared::errors::LudusResult;
use crate::shared::types::{DuelMode, GameId, GameType, PlayerId, Stake};

/// Use case: Create a new duel/game.
pub struct StartDuel {
    game_repo: Arc<dyn GameRepository>,
    game_cache: Arc<dyn GameCacheStore>,
}

impl StartDuel {
    pub fn new(game_repo: Arc<dyn GameRepository>, game_cache: Arc<dyn GameCacheStore>) -> Self {
        Self {
            game_repo,
            game_cache,
        }
    }

    /// Execute the use case: create a game and wait for opponent.
    pub async fn execute(
        &self,
        game_type: GameType,
        duel_mode: DuelMode,
        player_id: PlayerId,
        stake: Stake,
    ) -> LudusResult<GameId> {
        // Create the game entity
        let game = Game::new(game_type, duel_mode, player_id, stake);
        let game_id = game.id;

        // Persist the game metadata
        self.game_repo.save(&game).await?;

        // Initialize the correct game engine based on type and cache it
        let active_game = match game_type {
            GameType::Chess => ActiveGame::Chess(ChessGame::new()),
            GameType::Checkers => ActiveGame::Checkers(CheckersGame::new()),
            GameType::Ludo => ActiveGame::Ludo(LudoGame::new()),
        };
        self.game_cache.store(&game_id, &active_game).await?;

        tracing::info!(game_id = %game_id, game_type = %game_type, player = %player_id, "New duel created");

        Ok(game_id)
    }
}
