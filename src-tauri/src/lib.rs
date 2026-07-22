pub mod commands;
pub mod config;
pub mod db;
pub mod dify_client;
pub mod kunpen_client;
pub mod log_handler;
pub mod models;
pub mod state;
pub mod tip_handler;

use std::sync::Arc;
use std::time::Duration;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    Manager,
};
use tokio::sync::Mutex;
use tracing::{info, warn};

use dify_client::DifyClient;
use kunpen_client::{KunPenClient, kunpen_log_to_entity};
use log_handler::LogHandler;
use models::{KunPenLabel, *};
use state::AppState;
use tip_handler::TipHandler;

// ──────────────────────────────────────────────
// Application entry point
// ──────────────────────────────────────────────

pub fn run() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    info!("Starting Mex AI Assistant...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // ── Database ──────────────────────────────────
            let app_data_dir = app.path().app_data_dir().map_err(|e| {
                Box::new(std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
            })?;
            std::fs::create_dir_all(&app_data_dir)?;
            let db_path = app_data_dir.join("error_logs_sqlite.db");
            info!("Database path: {:?}", db_path);

            let conn = db::init_db(
                db_path
                    .to_str()
                    .ok_or_else(|| {
                        Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Invalid DB path",
                        ))
                    })?,
            )
            .map_err(|e| {
                Box::new(std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
            })?;

            let normalized_rows = db::normalize_service_names(&conn).map_err(|e| {
                Box::new(std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
            })?;
            if normalized_rows > 0 {
                info!("Normalized {} service_name values in SQLite", normalized_rows);
            }

            // ── Application State ─────────────────────────
            let state = Arc::new(AppState::new(conn));
            app.manage(state.clone());

            // ── Create handlers ───────────────────────────
            let dify_client = DifyClient::new();
            let tip_handler = Arc::new(Mutex::new(TipHandler::new()));

            let log_handler = LogHandler::new(
                dify_client.clone(),
                tip_handler.clone(),
                state.ai_paused_rx.clone(),
            );

            // ── Background: Fetch Job ─────────────────────
            let fetch_state = state.clone();
            let fetch_handler = log_handler;
            tauri::async_runtime::spawn(async move {
                fetch_job_loop(fetch_state, fetch_handler).await;
            });

            // ── Background: TIP Flush ─────────────────────
            let tip_state = state.clone();
            let tip_handler_clone = tip_handler.clone();
            let dify_tip = dify_client.clone();
            tauri::async_runtime::spawn(async move {
                tip_flush_loop(tip_state, tip_handler_clone, dify_tip).await;
            });

            // ── System Tray ───────────────────────────────
            setup_tray(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::get_logs,
            commands::get_log_detail,
            commands::get_stats,
            commands::fetch_logs_manual,
            commands::toggle_ai_pause,
            commands::get_ai_pause_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// ──────────────────────────────────────────────
// System Tray Setup
// ──────────────────────────────────────────────

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
    let toggle = MenuItem::with_id(app, "toggle_ai", "Pause AI", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &toggle, &quit])?;

    TrayIconBuilder::new()
        .menu(&menu)
        .on_menu_event(|app_handle, event| {
            match event.id().as_ref() {
                "show" => {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "toggle_ai" => {
                    let state: tauri::State<'_, Arc<AppState>> =
                        app_handle.state::<Arc<AppState>>();
                    // blocking_lock is safe because this is a synchronous callback
                    let mut config = state.config.blocking_lock();
                    let new_paused = !config.ai_paused;
                    config.ai_paused = new_paused;
                    let _ = state.ai_paused_tx.send(new_paused);
                    info!("AI analysis toggled via tray: paused={}", new_paused);

                    // Save to DB
                    if let Ok(conn) = state.db.try_lock() {
                        let _ = db::save_config(&*conn, &config);
                    };

                    // Update menu item text (skipped in Tauri v2: TrayIcon has no menu() getter)
                }
                "quit" => {
                    app_handle.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                ..
            } = event
            {
                let app_handle = tray.app_handle();
                if let Some(window) = app_handle.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}

// ──────────────────────────────────────────────
// Background: Fetch Job Loop
// ──────────────────────────────────────────────

async fn fetch_job_loop(state: Arc<AppState>, log_handler: LogHandler) {
    // Brief delay on startup to let the app render
    tokio::time::sleep(Duration::from_secs(5)).await;

    loop {
        // Read config at the START of each cycle
        let config = state.config.lock().await.clone();
        let interval = config.log.poll_interval_secs.max(10);
        let relative_minutes = -(config.log.background_lookback_minutes.max(1) as i64);

        // Sleep first (don't fetch immediately)
        tokio::time::sleep(Duration::from_secs(interval)).await;

        // Update status
        {
            let mut status = state.run_status.lock().await;
            *status = "fetching".to_string();
        }

        info!(
            "Fetch job starting (interval={}s, window={}min)",
            interval, relative_minutes
        );

        // Fetch and process
        if let Err(e) = fetch_and_analyze_logs(&*state, &config, &log_handler, relative_minutes as i64).await
        {
            warn!("Fetch job cycle failed: {}", e);
        }

        info!("Fetch job cycle complete");

        // Reset status
        {
            let mut status = state.run_status.lock().await;
            *status = "idle".to_string();
        }
    }
}

/// Fetch logs from KunPen, save new ones, and run AI analysis.
async fn fetch_and_analyze_logs(
    state: &AppState,
    config: &AppConfig,
    log_handler: &LogHandler,
    relative_minutes: i64,
) -> Result<(), String> {
    let client = KunPenClient::new();

    // 1. Get token
    let token = client
        .get_token(
            &config.kunpen.login_url,
            &config.kunpen.username,
            &config.kunpen.password,
        )
        .await?;

    let mut page_num: i32 = 1;
    let page_size: i32 = 20;
    let mut processed = 0i64;
    let mut total: Option<i64> = None;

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

    loop {
        let query = if config.log.query_filter.is_empty() {
            None
        } else {
            Some(config.log.query_filter.clone())
        };

        let req = KunPenLogReq {
            page_size,
            page_num,
            relative_minutes,
            labels: labels.clone(),
            query,
        };

        let detail = client
            .get_logs(&config.kunpen.query_url, &token, &req)
            .await?;

        if total.is_none() {
            total = detail.total;
        }

        let logs_data = detail
            .data
            .and_then(|d| d.logs)
            .unwrap_or_default();

        if logs_data.is_empty() {
            break;
        }

        // Convert to entities and find new ones
        let mut new_entities = Vec::new();
        for data in &logs_data {
            if let Some(entity) = kunpen_log_to_entity(data) {
                let db = state.db.lock().await;
                let exists = db::log_exists(&*db, &entity.unique_key);
                drop(db);
                if !exists {
                    new_entities.push(entity);
                }
            }
        }

        // Save new logs to DB
        if !new_entities.is_empty() {
            let db = state.db.lock().await;
            let saved = db::save_logs(&*db, &new_entities).map_err(|e| {
                format!("DB save failed: {}", e)
            })?;
            drop(db);
            processed += saved as i64;

            info!(
                "Page {}: {} new logs (total processed: {})",
                page_num, saved, processed
            );

            // AI analysis on each new log (sequentially to be gentle on API)
            let dify_config = &config.dify;
            for entity in &new_entities {
                log_handler
                    .handle_log(&state.db, entity, dify_config)
                    .await;
            }
        }

        // Determine if we should fetch more pages
        let total_val = total.unwrap_or(0);
        if total_val > 0 && processed >= total_val {
            break;
        }
        if logs_data.len() < page_size as usize {
            break;
        }
        page_num += 1;
    }

    info!("Fetched and processed {} new log entries", processed);
    Ok(())
}

// ──────────────────────────────────────────────
// Background: TIP Flush Loop
// ──────────────────────────────────────────────

/// Every 180 seconds, drain accumulated TIPs and push them to Dify.
async fn tip_flush_loop(
    state: Arc<AppState>,
    tip_handler: Arc<Mutex<TipHandler>>,
    dify_client: DifyClient,
) {
    // Wait a bit before first flush to let tips accumulate
    tokio::time::sleep(Duration::from_secs(60)).await;

    loop {
        tokio::time::sleep(Duration::from_secs(180)).await;

        let config = state.config.lock().await.clone();

        // Skip if no tip token configured
        if config.dify.tip_token.is_empty() || config.dify.api_url.is_empty() {
            continue;
        }

        // Drain all accumulated tips
        let (pro_tips, pre_tips) = {
            let mut handler = tip_handler.lock().await;
            handler.take_all()
        };

        let pro_count: usize = pro_tips.values().map(|m| m.values().map(|v| v.len()).sum::<usize>()).sum();
        let pre_count: usize = pre_tips.values().map(|m| m.values().map(|v| v.len()).sum::<usize>()).sum();

        if pro_count == 0 && pre_count == 0 {
            continue;
        }

        info!(
            "Flushing {} PRO tips and {} PRE tips to Dify",
            pro_count, pre_count
        );

        // Push PRO tips
        for (env, services) in &pro_tips {
            for (service, tips) in services {
                let count = tips.len() as i32;
                if let Some(tip) = tips.first() {
                    if let Err(e) = dify_client
                        .push_tip(&config.dify.api_url, &config.dify.tip_token, tip, count)
                        .await
                    {
                        warn!("Failed to push PRO TIP ({}/{}): {}", env, service, e);
                    }
                }
            }
        }

        // Push PRE tips
        for (env, services) in &pre_tips {
            for (service, tips) in services {
                let count = tips.len() as i32;
                if let Some(tip) = tips.first() {
                    if let Err(e) = dify_client
                        .push_tip(&config.dify.api_url, &config.dify.tip_token, tip, count)
                        .await
                    {
                        warn!("Failed to push PRE TIP ({}/{}): {}", env, service, e);
                    }
                }
            }
        }

        info!("TIP flush complete ({} PRO, {} PRE)", pro_count, pre_count);
    }
}
