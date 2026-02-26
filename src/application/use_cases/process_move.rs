use std::sync::Arc;

use crate::application::ports::game_cache::GameCacheStore;
use crate::application::ports::game_repository::GameRepository;
use crate::domain::active_game::{GenericMove, MoveOutcome};
use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::{GameId, PlayerId};

/// Use case: Process a player's move (works for all game types).
pub struct ProcessMove {
    game_repo: Arc<dyn GameRepository>,
    game_cache: Arc<dyn GameCacheStore>,
}

impl ProcessMove {
    pub fn new(game_repo: Arc<dyn GameRepository>, game_cache: Arc<dyn GameCacheStore>) -> Self {
        Self {
            game_repo,
            game_cache,
        }
    }

    /// Execute the use case: validate and apply a move.
    pub async fn execute(
        &self,
        game_id: &GameId,
        player_id: &PlayerId,
        generic_move: &GenericMove,
    ) -> LudusResult<MoveOutcome> {
        // Get the game metadata to verify the player
        let game = self
            .game_repo
            .find_by_id(game_id)
            .await?
            .ok_or_else(|| LudusError::GameNotFound(game_id.to_string()))?;

        if !game.has_player(player_id) {
            return Err(LudusError::PlayerNotInGame);
        }

        // Get the live game state from cache
        let mut active_game =
            self.game_cache.get(game_id).await?.ok_or_else(|| {
                LudusError::GameNotFound(format!("Game {} not in cache", game_id))
            })?;

        // Verify it's the correct player's turn
        let is_correct_player = if active_game.is_first_player_turn() {
            *player_id == game.player_white
        } else {
            game.player_black.as_ref() == Some(player_id)
        };

        if !is_correct_player {
            return Err(LudusError::NotYourTurn);
        }

        // Validate and apply the move
        let notation = active_game
            .apply_move(generic_move)
            .map_err(|e| LudusError::InvalidMove(e))?;

        let status = active_game.status();

        // Build outcome with updated state
        let outcome = MoveOutcome {
            notation: notation.clone(),
            status,
            turn: active_game.turn_display(),
            legal_moves: active_game.legal_moves_strings(),
            move_history: active_game.move_history(),
            board: active_game.board_json(),
        };

        // Update cache with new game state
        self.game_cache.store(game_id, &active_game).await?;

        // If game is over, persist final state and clean cache
        if status.is_terminal() {
            let mut game = game;
            game.status = status;
            game.move_history = active_game.move_history();
            self.game_repo.save(&game).await?;
            self.game_cache.remove(game_id).await?;
            tracing::info!(game_id = %game_id, status = ?status, "Game ended");
        }

        Ok(outcome)
    }
}
