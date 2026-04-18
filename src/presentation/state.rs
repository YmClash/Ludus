use std::collections::HashSet;
use std::sync::Arc;

use crate::application::ports::bot_executor::BotExecutor;
use crate::application::ports::game_cache::GameCacheStore;
use crate::application::ports::game_repository::GameRepository;
use crate::application::ports::user_repository::UserRepository;
use crate::infrastructure::sandbox::MatchOrchestrator;
use crate::presentation::ws::sessions::GameSessions;

/// Shared application state passed to all Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub game_repo:    Arc<dyn GameRepository>,
    pub game_cache:   Arc<dyn GameCacheStore>,
    pub user_repo:    Option<Arc<dyn UserRepository>>,
    /// Stateless fallback executor (used for isolated one-shot calls if needed).
    pub bot_executor: Arc<dyn BotExecutor>,
    /// Smart executor: module cache + warm sessions per game/player.
    /// Primary path for all `try_bot_move` calls.
    pub orchestrator: Arc<MatchOrchestrator>,
    pub sessions:     GameSessions,
    /// Tracks game IDs that currently have an active BotVsBot loop running.
    /// Prevents duplicate loops when multiple clients connect to the same game.
    pub active_bot_games: Arc<std::sync::Mutex<HashSet<uuid::Uuid>>>,
}
