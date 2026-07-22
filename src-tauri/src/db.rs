use rusqlite::{params, Connection, Result as SqlResult};

use crate::models::*;

/// Initialize the database: create tables and indexes.
pub fn init_db(db_path: &str) -> SqlResult<Connection> {
    let conn = Connection::open(db_path)?;

    conn.execute_batch("PRAGMA journal_mode=WAL;")?;
    conn.execute_batch("PRAGMA foreign_keys=ON;")?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS error_logs (
            id          TEXT PRIMARY KEY,
            host_ip     TEXT,
            timestamp   INTEGER,
            body        TEXT,
            service_name TEXT,
            unique_key  TEXT UNIQUE,
            env         TEXT,
            ai_level    TEXT,
            ai_content  TEXT,
            ai_desc     TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_unique_key ON error_logs(unique_key);
        CREATE INDEX IF NOT EXISTS idx_host_ip    ON error_logs(host_ip);
        CREATE INDEX IF NOT EXISTS idx_timestamp  ON error_logs(timestamp);
        CREATE INDEX IF NOT EXISTS idx_service    ON error_logs(service_name);

        CREATE TABLE IF NOT EXISTS app_config (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        ",
    )?;

    Ok(conn)
}

pub fn normalize_service_names(conn: &Connection) -> SqlResult<usize> {
    conn.execute(
        "UPDATE error_logs
         SET service_name = REPLACE(REPLACE(service_name, '@highlight-start@', ''), '@highlight-end@', '')
         WHERE service_name LIKE '%@highlight-start@%'
            OR service_name LIKE '%@highlight-end@%'",
        [],
    )
}

// ──────────────────────────────────────────────
// Config persistence
// ──────────────────────────────────────────────

const CONFIG_KEY: &str = "app_config";

pub fn save_config(conn: &Connection, config: &AppConfig) -> SqlResult<()> {
    let json = serde_json::to_string(config)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    conn.execute(
        "INSERT INTO app_config (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![CONFIG_KEY, json],
    )?;
    Ok(())
}

pub fn load_config(conn: &Connection) -> AppConfig {
    let result: Result<String, _> = conn.query_row(
        "SELECT value FROM app_config WHERE key = ?1",
        params![CONFIG_KEY],
        |row| row.get(0),
    );
    match result {
        Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

// ──────────────────────────────────────────────
// Log persistence
// ──────────────────────────────────────────────

pub fn log_exists(conn: &Connection, unique_key: &str) -> bool {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM error_logs WHERE unique_key = ?1",
            params![unique_key],
            |row| row.get(0),
        )
        .unwrap_or(0);
    count > 0
}

pub fn save_logs(conn: &Connection, logs: &[LogEntity]) -> SqlResult<usize> {
    let mut saved = 0;
    for log in logs {
        let result = conn.execute(
            "INSERT OR IGNORE INTO error_logs
             (id, host_ip, timestamp, body, service_name, unique_key, env, ai_level, ai_content, ai_desc)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                log.id,
                log.host_ip,
                log.timestamp,
                log.body,
                log.service_name,
                log.unique_key,
                log.env,
                log.ai_level,
                log.ai_content,
                log.ai_desc,
            ],
        )?;
        if result > 0 {
            saved += 1;
        }
    }
    Ok(saved)
}

pub fn query_logs(
    conn: &Connection,
    keyword: &str,
    service_name: &str,
    start_timestamp: Option<i64>,
    page: i64,
    size: i64,
) -> LogPage {
    let offset = (page - 1).max(0) * size;

    // Build WHERE clauses
    let mut conditions = Vec::new();
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if !keyword.is_empty() {
        conditions.push(format!("body LIKE ?{}", param_values.len() + 1));
        param_values.push(Box::new(format!("%{}%", keyword)));
    }
    if !service_name.is_empty() {
        conditions.push(format!("service_name = ?{}", param_values.len() + 1));
        param_values.push(Box::new(service_name.to_string()));
    }
    if let Some(start_ts) = start_timestamp {
        conditions.push(format!("timestamp >= ?{}", param_values.len() + 1));
        param_values.push(Box::new(start_ts));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    // Count total
    let count_sql = format!("SELECT COUNT(*) FROM error_logs {}", where_clause);
    let params_refs: Vec<&dyn rusqlite::types::ToSql> =
        param_values.iter().map(|p| p.as_ref()).collect();
    let total: i64 = conn
        .query_row(&count_sql, params_refs.as_slice(), |row| row.get(0))
        .unwrap_or(0);

    // Query page
    let query_sql = format!(
        "SELECT id, host_ip, timestamp, body, service_name, unique_key, env,
                ai_level, ai_content, ai_desc
         FROM error_logs {}
         ORDER BY timestamp DESC
         LIMIT ?{} OFFSET ?{}",
        where_clause,
        param_values.len() + 1,
        param_values.len() + 2,
    );

    let mut all_params: Vec<Box<dyn rusqlite::types::ToSql>> = param_values;
    all_params.push(Box::new(size));
    all_params.push(Box::new(offset));
    let params_refs: Vec<&dyn rusqlite::types::ToSql> =
        all_params.iter().map(|p| p.as_ref()).collect();

    let mut stmt = conn.prepare(&query_sql).unwrap();
    let logs: Vec<LogEntity> = stmt
        .query_map(params_refs.as_slice(), |row| {
            Ok(LogEntity {
                id: row.get(0)?,
                host_ip: row.get(1)?,
                timestamp: row.get(2)?,
                body: row.get(3)?,
                service_name: row.get(4)?,
                unique_key: row.get(5)?,
                env: row.get(6)?,
                ai_level: row.get(7)?,
                ai_content: row.get(8)?,
                ai_desc: row.get(9)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    LogPage {
        total,
        page,
        size,
        logs,
    }
}

pub fn get_log_by_id(conn: &Connection, id: &str) -> Option<LogEntity> {
    let mut stmt = conn
        .prepare(
            "SELECT id, host_ip, timestamp, body, service_name, unique_key, env,
                    ai_level, ai_content, ai_desc
             FROM error_logs WHERE id = ?1",
        )
        .ok()?;
    stmt.query_row(params![id], |row| {
        Ok(LogEntity {
            id: row.get(0)?,
            host_ip: row.get(1)?,
            timestamp: row.get(2)?,
            body: row.get(3)?,
            service_name: row.get(4)?,
            unique_key: row.get(5)?,
            env: row.get(6)?,
            ai_level: row.get(7)?,
            ai_content: row.get(8)?,
            ai_desc: row.get(9)?,
        })
    })
    .ok()
}

pub fn get_total_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM error_logs", [], |row| row.get(0))
        .unwrap_or(0)
}

pub fn update_ai_result(
    conn: &Connection,
    id: &str,
    level: &str,
    content: &str,
    desc: &str,
) -> SqlResult<()> {
    conn.execute(
        "UPDATE error_logs SET ai_level = ?1, ai_content = ?2, ai_desc = ?3 WHERE id = ?4",
        params![level, content, desc, id],
    )?;
    Ok(())
}

pub fn get_service_stats(conn: &Connection, start_timestamp: Option<i64>) -> Vec<ServiceStat> {
    let (sql, params): (&str, Vec<i64>) = if let Some(start_ts) = start_timestamp {
        (
            "SELECT service_name, COUNT(*) as cnt
             FROM error_logs
             WHERE timestamp >= ?1
             GROUP BY service_name
             ORDER BY cnt DESC",
            vec![start_ts],
        )
    } else {
        (
            "SELECT service_name, COUNT(*) as cnt
             FROM error_logs
             GROUP BY service_name
             ORDER BY cnt DESC",
            vec![],
        )
    };

    let mut stmt = conn.prepare(sql).unwrap();
    stmt.query_map(rusqlite::params_from_iter(params.iter()), |row| {
        Ok(ServiceStat {
            service_name: row.get(0)?,
            count: row.get(1)?,
        })
    })
    .unwrap()
    .filter_map(|r| r.ok())
    .collect()
}
