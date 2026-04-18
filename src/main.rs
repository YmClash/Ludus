use std::sync::Arc;

use ludus::application::ports::game_cache::GameCacheStore;
use ludus::application::ports::game_repository::GameRepository;
use ludus::application::ports::user_repository::UserRepository;
use ludus::config::settings::Settings;
use ludus::infrastructure::cache::in_memory_cache::InMemoryGameCache;
use ludus::infrastructure::cache::redis_game_cache::RedisGameCache;
use ludus::infrastructure::persistence::in_memory_game_repo::InMemoryGameRepo;
use ludus::infrastructure::persistence::pg_game_repo::PgGameRepo;
use ludus::infrastructure::persistence::pg_user_repo::PgUserRepo;
use ludus::infrastructure::sandbox::{MatchOrchestrator, WasmSandbox};
use ludus::presentation::routes::create_router;
use ludus::presentation::state::AppState;
use ludus::presentation::ws::sessions::GameSessions;

use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    // Load configuration
    let settings = Settings::from_env().expect("Failed to load settings");

    tracing::info!("🏛️ Ludus — Le Colisée de la Logique");
    tracing::info!("⚔️  Starting server on {}", settings.server_addr());

    // ─── Connect PostgreSQL ────────────────────────────────
    let (game_repo, user_repo): (Arc<dyn GameRepository>, Option<Arc<dyn UserRepository>>) =
        match sqlx::PgPool::connect(&settings.database_url).await {
            Ok(pool) => {
                let game_repo = PgGameRepo::new(pool.clone());
                let user_repo = PgUserRepo::new(pool);

                // Run migrations
                let mut pg_ok = true;
                if let Err(e) = game_repo.migrate().await {
                    tracing::warn!("⚠️  Games migration failed: {}", e);
                    pg_ok = false;
                }
                if let Err(e) = user_repo.migrate().await {
                    tracing::warn!("⚠️  Users migration failed: {}", e);
                    pg_ok = false;
                }

                if pg_ok {
                    tracing::info!("✅ PostgreSQL connected (games + users)");
                    (
                        Arc::new(game_repo),
                        Some(Arc::new(user_repo) as Arc<dyn UserRepository>),
                    )
                } else {
                    tracing::warn!("⚠️  Using in-memory game repo (migration failed)");
                    (
                        Arc::new(InMemoryGameRepo::new()) as Arc<dyn GameRepository>,
                        None,
                    )
                }
            }
            Err(e) => {
                tracing::warn!(
                    "⚠️  PostgreSQL unavailable: {}. Using in-memory repo (auth disabled).",
                    e
                );
                (Arc::new(InMemoryGameRepo::new()), None)
            }
        };

    // ─── Connect Redis ─────────────────────────────────────
    let game_cache: Arc<dyn GameCacheStore> = match redis::Client::open(settings.redis_url.as_str())
    {
        Ok(client) => {
            let cache = RedisGameCache::new(client);
            match cache.ping().await {
                Ok(()) => {
                    tracing::info!("✅ Redis connected");
                    Arc::new(cache)
                }
                Err(e) => {
                    tracing::warn!("⚠️  Redis unavailable: {}. Using in-memory cache.", e);
                    Arc::new(InMemoryGameCache::new())
                }
            }
        }
        Err(e) => {
            tracing::warn!("⚠️  Redis client error: {}. Using in-memory cache.", e);
            Arc::new(InMemoryGameCache::new())
        }
    };

    // ─── WASM Bot Sandbox ──────────────────────────────────
    let bot_executor = Arc::new(WasmSandbox::new().unwrap_or_else(|e| {
        tracing::warn!("⚠️  WasmSandbox init failed: {}. Using default.", e);
        WasmSandbox::default()
    }));
    // ─── MatchOrchestrator (module cache + warm sessions) ────────────────
    let orchestrator = Arc::new(MatchOrchestrator::new().unwrap_or_else(|e| {
        tracing::warn!("MatchOrchestrator init failed: {}", e);
        MatchOrchestrator::default()
    }));
    // Background: evict stale WASM sessions every 10 minutes
    {
        let orc = Arc::clone(&orchestrator);
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_secs(600));
            loop {
                tick.tick().await;
                orc.evict_stale();
                let (m, s) = orc.stats();
                tracing::debug!(modules = m, sessions = s, "WASM eviction pass");
            }
        });
    }

    let state = AppState {
        game_repo,
        game_cache,
        user_repo,
        bot_executor,
        orchestrator,
        sessions: GameSessions::new(),
        active_bot_games: std::sync::Arc::new(std::sync::Mutex::new(
            std::collections::HashSet::new(),
        )),
    };

    // CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build router
    let app = create_router(state).layer(cors);

    // Start server
    let listener = tokio::net::TcpListener::bind(settings.server_addr())
        .await
        .expect("Failed to bind to address");

    tracing::info!("🏛️ Ludus is ready for battle!");
    tracing::info!(
        "   REST API:    http://{}/api/games",
        settings.server_addr()
    );
    tracing::info!(
        "   Auth API:    http://{}/api/auth/signup | login | me",
        settings.server_addr()
    );
    tracing::info!(
        "   Leaderboard: http://{}/api/leaderboard",
        settings.server_addr()
    );
    tracing::info!(
        "   WebSocket:   ws://{}/ws/game/{{id}}",
        settings.server_addr()
    );
    tracing::info!("   Health:      http://{}/health", settings.server_addr());

    axum::serve(listener, app).await.expect("Server failed");
}
