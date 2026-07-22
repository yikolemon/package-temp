use std::sync::Arc;

use tauri::State;
use tracing::info;

use crate::db;
use crate::kunpen_client::{self, KunPenClient};
use crate::models::{KunPenLabel, *};
use crate::state::AppState;

/// Return the current full configuration.
#[tauri::command]
pub async fn get_config(state: State<'_, Arc<AppState>>) -> Result<AppConfig, String> {
    let config = state.config.lock().await.clone();
    Ok(config)
}

/// Persist a new configuration and update the in-memory state immediately.
#[tauri::command]
pub async fn save_config(
    state: State<'_, Arc<AppState>>,
    config: AppConfig,
) -> Result<(), String> {
    // Validate
    config.validate().map_err(|errors| errors.join("; "))?;

    // Save to DB
    let db = state.db.lock().await;
    db::save_config(&db, &config).map_err(|e| format!("Failed to save config: {}", e))?;
    drop(db);

    // Update in-memory state (including ai_paused watch channel)
    {
        let mut current = state.config.lock().await;
        *current = config.clone();
    }
    let _ = state.ai_paused_tx.send(config.ai_paused);

    info!("Configuration saved and updated in memory");
    Ok(())
}

/// Query paginated logs with optional keyword and service_name filters.
#[tauri::command]
pub async fn get_logs(
    state: State<'_, Arc<AppState>>,
    keyword: String,
    service_name: String,
    start_timestamp: Option<i64>,
    page: i64,
    size: i64,
) -> Result<LogPage, String> {
    let db = state.db.lock().await;
    let result = db::query_logs(&db, &keyword, &service_name, start_timestamp, page, size);
    Ok(result)
}

/// Get a single log entry by its ID.
#[tauri::command]
pub async fn get_log_detail(
    state: State<'_, Arc<AppState>>,
    id: String,
) -> Result<Option<LogEntity>, String> {
    let db = state.db.lock().await;
    Ok(db::get_log_by_id(&db, &id))
}

/// Return dashboard statistics.
#[tauri::command]
pub async fn get_stats(
    state: State<'_, Arc<AppState>>,
    service_stats_minutes: Option<i64>,
) -> Result<AppStats, String> {
    let db = state.db.lock().await;
    let total_logs = db::get_total_count(&db);
    let start_timestamp = service_stats_minutes
        .filter(|minutes| *minutes > 0)
        .map(|minutes| chrono::Utc::now().timestamp_millis() - minutes * 60 * 1000);
    let services = db::get_service_stats(&db, start_timestamp);
    drop(db);
    let monitored_sites_count = state.config.lock().await.log.sites.len() as i64;
    let ai_paused = *state.ai_paused_rx.borrow();
    let run_status = state.run_status.lock().await.clone();
    Ok(AppStats {
        total_logs,
        monitored_sites_count,
        services,
        ai_paused,
        run_status,
    })
}

/// Manually trigger a fetch of error logs from KunPen for the last N minutes.
#[tauri::command]
pub async fn fetch_logs_manual(
    state: State<'_, Arc<AppState>>,
    minutes: i64,
) -> Result<String, String> {
    let config = state.config.lock().await.clone();

    // Update status
    {
        let mut status = state.run_status.lock().await;
        *status = "fetching (manual)".to_string();
    }

    let minutes = if minutes <= 0 { 10 } else { minutes };
    let result = fetch_and_process_batch_inner(
        &state.db,
        &state.run_status,
        &config,
        -minutes,
    )
    .await;

    // Reset status
    {
        let mut status = state.run_status.lock().await;
        *status = "idle".to_string();
    }

    result
}

/// Toggle AI analysis pause state.
#[tauri::command]
pub async fn toggle_ai_pause(
    state: State<'_, Arc<AppState>>,
    paused: bool,
) -> Result<(), String> {
    // Update in-memory config
    {
        let mut config = state.config.lock().await;
        config.ai_paused = paused;
    }
    // Broadcast through watch channel
    let _ = state.ai_paused_tx.send(paused);
    info!("AI analysis paused: {}", paused);
    Ok(())
}

/// Get current AI pause status.
#[tauri::command]
pub async fn get_ai_pause_status(state: State<'_, Arc<AppState>>) -> Result<bool, String> {
    Ok(*state.ai_paused_rx.borrow())
}

// ──────────────────────────────────────────────
// Internal: fetch and process a batch of logs
// ──────────────────────────────────────────────

/// Fetch one page of logs from KunPen and process them (raw import, no AI).
pub(super) async fn fetch_and_process_batch_inner(
    db: &tokio::sync::Mutex<rusqlite::Connection>,
    _run_status: &tokio::sync::Mutex<String>,
    config: &AppConfig,
    relative_minutes: i64,
) -> Result<String, String> {
    let client = KunPenClient::new();

    // 1. Get token
    let token = client
        .get_token(
            &config.kunpen.login_url,
            &config.kunpen.username,
            &config.kunpen.password,
        )
        .await?;
    info!("KunPen token acquired");

    let mut total_processed: i64 = 0;
    let mut page_num: i32 = 1;
    let page_size: i32 = 20;
    let mut has_more = true;

    // Build labels from configured sites
    let mut labels: Vec<KunPenLabel> = config
        .log
        .sites
        .iter()
        .map(|site| KunPenLabel {
            name: "ServiceName".to_string(),
            operational: "=".to_string(),
            value: site.clone(),
        })
        .collect();
    labels.push(KunPenLabel {
        name: "SeverityText".to_string(),
        operational: "=".to_string(),
        value: "Error".to_string(),
    });

    while has_more {
        let query_filter = if config.log.query_filter.is_empty() {
            None
        } else {
            Some(config.log.query_filter.clone())
        };

        let req = KunPenLogReq {
            page_size,
            page_num,
            relative_minutes,
            labels: labels.clone(),
            query: query_filter,
        };

        let detail = client
            .get_logs(&config.kunpen.query_url, &token, &req)
            .await?;

        let logs_data = detail
            .data
            .and_then(|d| d.logs)
            .unwrap_or_default();

        let total = detail.total.unwrap_or(0);

        if logs_data.is_empty() {
            break;
        }

        // Convert KunPen data to domain entities
        let db_lock = db.lock().await;
        let mut entities = Vec::new();
        for data in &logs_data {
            if let Some(entity) = kunpen_client::kunpen_log_to_entity(data) {
                entities.push(entity);
            }
        }

        // Save to DB
        let saved = db::save_logs(&db_lock, &entities).map_err(|e| {
            format!("Failed to save logs: {}", e)
        })?;

        total_processed += saved as i64;
        info!(
            "Page {}: received {}, saved {} new (total={})",
            page_num,
            logs_data.len(),
            saved,
            total
        );

        drop(db_lock);

        // Check if we've processed all
        if total > 0 && total_processed >= total {
            has_more = false;
        } else if logs_data.len() < page_size as usize {
            has_more = false;
        } else {
            page_num += 1;
        }

        // Note: AI analysis is handled by the background fetch_job loop.
        // Manual fetch only imports raw logs.
    }

    Ok(format!(
        "Fetched {} new log entries from KunPen",
        total_processed
    ))
}
