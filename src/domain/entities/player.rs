use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared::types::PlayerId;

/// Represents a player on the Ludus platform.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: PlayerId,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub elo_rating: i32,
    pub balance: u64,
    pub games_played: u32,
    pub games_won: u32,
    pub games_lost: u32,
    pub games_drawn: u32,
    pub created_at: DateTime<Utc>,
}

impl Player {
    pub fn new(username: String, password_hash: String) -> Self {
        Self {
            id: PlayerId::new_v4(),
            username,
            password_hash,
            elo_rating: 1200,
            balance: 0,
            games_played: 0,
            games_won: 0,
            games_lost: 0,
            games_drawn: 0,
            created_at: Utc::now(),
        }
    }

    /// Calculate new ELO rating after a game.
    pub fn update_elo(&mut self, opponent_elo: i32, won: Option<bool>) {
        let k: f64 = 32.0;
        let expected = 1.0 / (1.0 + 10.0_f64.powf((opponent_elo - self.elo_rating) as f64 / 400.0));
        let score = match won {
            Some(true) => 1.0,
            Some(false) => 0.0,
            None => 0.5,
        };
        self.elo_rating += (k * (score - expected)) as i32;
    }

    /// Record a game result.
    pub fn record_result(&mut self, won: Option<bool>) {
        self.games_played += 1;
        match won {
            Some(true) => self.games_won += 1,
            Some(false) => self.games_lost += 1,
            None => self.games_drawn += 1,
        }
    }

    /// Win rate as a percentage.
    pub fn win_rate(&self) -> f64 {
        if self.games_played == 0 {
            return 0.0;
        }
        (self.games_won as f64 / self.games_played as f64) * 100.0
    }
}
