use rusqlite::Connection;
use std::sync::Arc;
use tokio::sync::{watch, Mutex};

use crate::models::AppConfig;

/// Global application state shared across Tauri commands and background tasks.
pub struct AppState {
    pub config: Arc<Mutex<AppConfig>>,
    pub db: Arc<Mutex<Connection>>,
    /// Sender side: update from commands / config save.
    pub ai_paused_tx: watch::Sender<bool>,
    /// Receiver side: observed by the fetch loop.
    pub ai_paused_rx: Arc<watch::Receiver<bool>>,
    pub run_status: Arc<Mutex<String>>,
}

impl AppState {
    pub fn new(conn: Connection) -> Self {
        let config = crate::db::load_config(&conn);
        let ai_paused = config.ai_paused;

        let (tx, rx) = watch::channel(ai_paused);

        Self {
            config: Arc::new(Mutex::new(config)),
            db: Arc::new(Mutex::new(conn)),
            ai_paused_tx: tx,
            ai_paused_rx: Arc::new(rx),
            run_status: Arc::new(Mutex::new("idle".to_string())),
        }
    }
}
