use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn};

use crate::db;
use crate::dify_client::DifyClient;
use crate::models::*;
use crate::tip_handler::TipHandler;

pub struct LogHandler {
    dify_client: DifyClient,
    tip_handler: Arc<Mutex<TipHandler>>,
    ai_paused_rx: Arc<tokio::sync::watch::Receiver<bool>>,
}

impl LogHandler {
    pub fn new(
        dify_client: DifyClient,
        tip_handler: Arc<Mutex<TipHandler>>,
        ai_paused_rx: Arc<tokio::sync::watch::Receiver<bool>>,
    ) -> Self {
        Self {
            dify_client,
            tip_handler,
            ai_paused_rx,
        }
    }

    pub async fn handle_log(
        &self,
        db: &tokio::sync::Mutex<rusqlite::Connection>,
        log: &LogEntity,
        dify_config: &DifyConfig,
    ) {
        // Save raw log (sync, conn dropped before await)
        {
            let conn = db.lock().await;
            if let Err(e) = db::save_logs(&conn, &[log.clone()]) {
                warn!("Failed to save log {}: {}", log.id, e);
                return;
            }
        }

        // Check AI pause status
        if *self.ai_paused_rx.borrow() {
            return;
        }

        if dify_config.main_token.is_empty() || dify_config.api_url.is_empty() {
            return;
        }

        info!(
            "Analyzing log {} (service={}, env={})",
            log.id, log.service_name, log.env
        );

        // Dify analysis (await, no conn held)
        match self
            .dify_client
            .analyze_log(&dify_config.api_url, &dify_config.main_token, log)
            .await
        {
            Ok(mut log_info) => {
                let conn = db.lock().await;
                if let Err(e) = db::update_ai_result(
                    &conn,
                    &log.id,
                    &log_info.level,
                    &log_info.content,
                    &log_info.desc,
                ) {
                    warn!("Failed to update AI result for {}: {}", log.id, e);
                }

                if log_info.level.to_uppercase() == "TIP" {
                    let env = if log.env.is_empty() { "unknown" } else { &log.env };
                    let service = if log.service_name.is_empty() { "unknown" } else { &log.service_name };
                    if log_info.service_name.as_deref().unwrap_or("").is_empty() {
                        log_info.service_name = Some(service.to_string());
                    }
                    if log_info.env.as_deref().unwrap_or("").is_empty() {
                        log_info.env = Some(env.to_string());
                    }
                    drop(conn);
                    let mut handler = self.tip_handler.lock().await;
                    handler.add_tip(env, service, log_info);
                }
            }
            Err(e) => {
                warn!("Dify analysis failed for log {}: {}", log.id, e);
            }
        }
    }
}
