use async_trait::async_trait;
use sqlx::PgPool;

use crate::application::ports::user_repository::UserRepository;
use crate::domain::entities::player::Player;
use crate::shared::errors::{LudusError, LudusResult};
use crate::shared::types::PlayerId;

/// PostgreSQL implementation of UserRepository.
pub struct PgUserRepo {
    pool: PgPool,
}

impl PgUserRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Run the users migration.
    pub async fn migrate(&self) -> Result<(), sqlx::Error> {
        let sql = include_str!("../../../migrations/002_create_users.sql");
        for statement in sql.split(';') {
            let trimmed = statement.trim();
            if !trimmed.is_empty() {
                sqlx::query(trimmed).execute(&self.pool).await?;
            }
        }
        tracing::info!("📦 Users migration applied");
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: uuid::Uuid,
    username: String,
    password_hash: String,
    elo_rating: i32,
    balance: i64,
    games_played: i32,
    games_won: i32,
    games_lost: i32,
    games_drawn: i32,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl UserRow {
    fn into_player(self) -> Player {
        Player {
            id: self.id,
            username: self.username,
            password_hash: self.password_hash,
            elo_rating: self.elo_rating,
            balance: self.balance as u64,
            games_played: self.games_played as u32,
            games_won: self.games_won as u32,
            games_lost: self.games_lost as u32,
            games_drawn: self.games_drawn as u32,
            created_at: self.created_at,
        }
    }
}

#[async_trait]
impl UserRepository for PgUserRepo {
    async fn save(&self, player: &Player) -> LudusResult<()> {
        sqlx::query(
            r#"
            INSERT INTO users (id, username, password_hash, elo_rating, balance,
                               games_played, games_won, games_lost, games_drawn, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (id) DO UPDATE SET
                elo_rating = EXCLUDED.elo_rating,
                balance = EXCLUDED.balance,
                games_played = EXCLUDED.games_played,
                games_won = EXCLUDED.games_won,
                games_lost = EXCLUDED.games_lost,
                games_drawn = EXCLUDED.games_drawn
            "#,
        )
        .bind(player.id)
        .bind(&player.username)
        .bind(&player.password_hash)
        .bind(player.elo_rating)
        .bind(player.balance as i64)
        .bind(player.games_played as i32)
        .bind(player.games_won as i32)
        .bind(player.games_lost as i32)
        .bind(player.games_drawn as i32)
        .bind(player.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| LudusError::Internal(format!("DB save user error: {}", e)))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &PlayerId) -> LudusResult<Option<Player>> {
        let row: Option<UserRow> = sqlx::query_as(
            "SELECT id, username, password_hash, elo_rating, balance,
                    games_played, games_won, games_lost, games_drawn, created_at
             FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| LudusError::Internal(format!("DB query error: {}", e)))?;

        Ok(row.map(|r| r.into_player()))
    }

    async fn find_by_username(&self, username: &str) -> LudusResult<Option<Player>> {
        let row: Option<UserRow> = sqlx::query_as(
            "SELECT id, username, password_hash, elo_rating, balance,
                    games_played, games_won, games_lost, games_drawn, created_at
             FROM users WHERE username = $1",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| LudusError::Internal(format!("DB query error: {}", e)))?;

        Ok(row.map(|r| r.into_player()))
    }

    async fn leaderboard(&self, limit: usize) -> LudusResult<Vec<Player>> {
        let rows: Vec<UserRow> = sqlx::query_as(
            "SELECT id, username, password_hash, elo_rating, balance,
                    games_played, games_won, games_lost, games_drawn, created_at
             FROM users ORDER BY elo_rating DESC LIMIT $1",
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| LudusError::Internal(format!("DB query error: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into_player()).collect())
    }
}
