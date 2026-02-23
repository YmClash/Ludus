use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared::types::{DuelMode, GameId, GameResult, GameStatus, GameType, PlayerId, Stake};

/// Represents a game/duel on the Ludus platform.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: GameId,
    pub game_type: GameType,
    pub duel_mode: DuelMode,
    pub status: GameStatus,
    pub player_white: PlayerId,
    pub player_black: Option<PlayerId>,
    pub stake: Stake,
    pub result: Option<GameResult>,
    pub move_history: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Game {
    /// Create a new game waiting for an opponent.
    pub fn new(
        game_type: GameType,
        duel_mode: DuelMode,
        player_white: PlayerId,
        stake: Stake,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: GameId::new_v4(),
            game_type,
            duel_mode,
            status: GameStatus::WaitingForPlayers,
            player_white,
            player_black: None,
            stake,
            result: None,
            move_history: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// A second player joins the game.
    pub fn join(&mut self, player_black: PlayerId) -> Result<(), String> {
        if self.player_black.is_some() {
            return Err("Game already has two players".to_string());
        }
        if player_black == self.player_white {
            return Err("Cannot play against yourself".to_string());
        }
        self.player_black = Some(player_black);
        self.status = GameStatus::InProgress;
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Check if a player is part of this game.
    pub fn has_player(&self, player_id: &PlayerId) -> bool {
        self.player_white == *player_id || self.player_black.as_ref() == Some(player_id)
    }

    /// Record a move in the history.
    pub fn record_move(&mut self, notation: String) {
        self.move_history.push(notation);
        self.updated_at = Utc::now();
    }

    /// Finish the game with a result.
    pub fn finish(&mut self, result: GameResult, status: GameStatus) {
        self.result = Some(result);
        self.status = status;
        self.updated_at = Utc::now();
    }

    /// Get the total number of moves played.
    pub fn move_count(&self) -> usize {
        self.move_history.len()
    }
}
