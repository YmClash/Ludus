use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};
use uuid::Uuid;

/// A broadcast channel message sent to all connected players in a game.
#[derive(Clone, Debug)]
pub struct BroadcastMsg {
    pub json: String,
}

/// Manages broadcast channels for active game WebSocket sessions.
/// Each game_id maps to a broadcast::Sender that fans out messages
/// to all connected players.
#[derive(Clone)]
pub struct GameSessions {
    rooms: Arc<Mutex<HashMap<Uuid, broadcast::Sender<BroadcastMsg>>>>,
}

impl GameSessions {
    pub fn new() -> Self {
        Self {
            rooms: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Get or create a broadcast channel for a game.
    /// Returns a Sender (for broadcasting) and a Receiver (for this new connection).
    pub async fn join(
        &self,
        game_id: Uuid,
    ) -> (
        broadcast::Sender<BroadcastMsg>,
        broadcast::Receiver<BroadcastMsg>,
    ) {
        let mut rooms = self.rooms.lock().await;
        let tx = rooms
            .entry(game_id)
            .or_insert_with(|| {
                let (tx, _) = broadcast::channel(64);
                tx
            })
            .clone();
        let rx = tx.subscribe();
        (tx, rx)
    }

    /// Remove a game room (when no more players are connected).
    pub async fn cleanup(&self, game_id: &Uuid) {
        let mut rooms = self.rooms.lock().await;
        if let Some(tx) = rooms.get(game_id) {
            if tx.receiver_count() == 0 {
                rooms.remove(game_id);
            }
        }
    }
}
