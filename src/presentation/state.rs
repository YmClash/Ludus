use std::sync::Arc;

use crate::application::ports::bot_executor::BotExecutor;
use crate::application::ports::game_cache::GameCacheStore;
use crate::application::ports::game_repository::GameRepository;
use crate::application::ports::user_repository::UserRepository;
use crate::presentation::ws::sessions::GameSessions;

/// Shared application state passed to all Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub game_repo: Arc<dyn GameRepository>,
    pub game_cache: Arc<dyn GameCacheStore>,
    pub user_repo: Option<Arc<dyn UserRepository>>,
    pub bot_executor: Arc<dyn BotExecutor>,
    pub sessions: GameSessions,
}
