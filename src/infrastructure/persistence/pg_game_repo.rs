use async_trait::async_trait;
use sqlx::PgPool;

use crate::application::ports::game_repository::GameRepository;
use crate::domain::entities::game::Game;
use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::{DuelMode, GameId, GameResult, GameStatus, GameType, Stake};

/// PostgreSQL implementation of GameRepository.
pub struct PgGameRepo {
    pool: PgPool,
}

impl PgGameRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Run the migration SQL to create the games table.
    pub async fn migrate(&self) -> Result<(), sqlx::Error> {
        let sql = include_str!("../../../migrations/001_create_games.sql");
        // sqlx can't execute multiple statements in one prepared query,
        // so we split on semicolons and execute each separately.
        for statement in sql.split(';') {
            let trimmed = statement.trim();
            if !trimmed.is_empty() {
                sqlx::query(trimmed).execute(&self.pool).await?;
            }
        }
        tracing::info!("📦 Database migration applied");
        Ok(())
    }
}

/// Row returned from the database.
#[derive(sqlx::FromRow)]
struct GameRow {
    id: uuid::Uuid,
    game_type: String,
    duel_mode: String,
    status: String,
    player_white: uuid::Uuid,
    player_black: Option<uuid::Uuid>,
    stake_amount: i64,
    result: Option<serde_json::Value>,
    move_history: serde_json::Value,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl GameRow {
    fn into_game(self) -> LudusResult<Game> {
        let game_type = match self.game_type.as_str() {
            "Chess" => GameType::Chess,
            "Checkers" => GameType::Checkers,
            "Ludo" => GameType::Ludo,
            other => {
                return Err(LudusError::Internal(format!(
                    "Unknown game_type: {}",
                    other
                )))
            }
        };

        let duel_mode = match self.duel_mode.as_str() {
            "HumanVsHuman" => DuelMode::HumanVsHuman,
            "BotVsBot" => DuelMode::BotVsBot,
            "HumanVsBot" => DuelMode::HumanVsBot,
            other => {
                return Err(LudusError::Internal(format!(
                    "Unknown duel_mode: {}",
                    other
                )))
            }
        };

        let status = match self.status.as_str() {
            "WaitingForPlayers" => GameStatus::WaitingForPlayers,
            "InProgress" => GameStatus::InProgress,
            "Check" => GameStatus::Check,
            "Checkmate" => GameStatus::Checkmate,
            "Stalemate" => GameStatus::Stalemate,
            "Draw" => GameStatus::Draw,
            "Resigned" => GameStatus::Resigned,
            "TimedOut" => GameStatus::TimedOut,
            other => return Err(LudusError::Internal(format!("Unknown status: {}", other))),
        };

        let result: Option<GameResult> = self
            .result
            .map(|v| serde_json::from_value(v))
            .transpose()
            .map_err(|e| LudusError::Internal(format!("Bad result JSON: {}", e)))?;

        let move_history: Vec<String> = serde_json::from_value(self.move_history)
            .map_err(|e| LudusError::Internal(format!("Bad move_history JSON: {}", e)))?;

        Ok(Game {
            id: self.id,
            game_type,
            duel_mode,
            status,
            player_white: self.player_white,
            player_black: self.player_black,
            stake: Stake::new(self.stake_amount as u64),
            result,
            move_history,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}

#[async_trait]
impl GameRepository for PgGameRepo {
    async fn save(&self, game: &Game) -> LudusResult<()> {
        let result_json = game
            .result
            .as_ref()
            .map(|r| serde_json::to_value(r).unwrap());
        let history_json = serde_json::to_value(&game.move_history).unwrap();

        sqlx::query(
            r#"
            INSERT INTO games (id, game_type, duel_mode, status, player_white, player_black, 
                               stake_amount, result, move_history, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            ON CONFLICT (id) DO UPDATE SET
                status = EXCLUDED.status,
                player_black = EXCLUDED.player_black,
                result = EXCLUDED.result,
                move_history = EXCLUDED.move_history,
                updated_at = EXCLUDED.updated_at
            "#,
        )
        .bind(game.id)
        .bind(format!("{:?}", game.game_type))
        .bind(format!("{:?}", game.duel_mode))
        .bind(format!("{:?}", game.status))
        .bind(game.player_white)
        .bind(game.player_black)
        .bind(game.stake.amount as i64)
        .bind(result_json)
        .bind(history_json)
        .bind(game.created_at)
        .bind(game.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|e| LudusError::Internal(format!("DB save error: {}", e)))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &GameId) -> LudusResult<Option<Game>> {
        let row: Option<GameRow> = sqlx::query_as(
            "SELECT id, game_type, duel_mode, status, player_white, player_black, 
                    stake_amount, result, move_history, created_at, updated_at 
             FROM games WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| LudusError::Internal(format!("DB query error: {}", e)))?;

        match row {
            Some(r) => Ok(Some(r.into_game()?)),
            None => Ok(None),
        }
    }

    async fn list_recent(&self, limit: usize) -> LudusResult<Vec<Game>> {
        let rows: Vec<GameRow> = sqlx::query_as(
            "SELECT id, game_type, duel_mode, status, player_white, player_black, 
                    stake_amount, result, move_history, created_at, updated_at 
             FROM games ORDER BY created_at DESC LIMIT $1",
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| LudusError::Internal(format!("DB query error: {}", e)))?;

        rows.into_iter().map(|r| r.into_game()).collect()
    }

    async fn list_open_games(&self, limit: usize) -> LudusResult<Vec<Game>> {
        let rows: Vec<GameRow> = sqlx::query_as(
            "SELECT id, game_type, duel_mode, status, player_white, player_black, 
                    stake_amount, result, move_history, created_at, updated_at 
             FROM games WHERE status = 'WaitingForPlayers' ORDER BY created_at DESC LIMIT $1",
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| LudusError::Internal(format!("DB query error: {}", e)))?;

        rows.into_iter().map(|r| r.into_game()).collect()
    }
}
