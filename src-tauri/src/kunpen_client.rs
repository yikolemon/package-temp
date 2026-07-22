use reqwest::Client;
use tracing::info;
use chrono::TimeZone;

use crate::models::*;

#[derive(Clone)]
pub struct KunPenClient {
    client: Client,
}

impl KunPenClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to create reqwest Client");
        Self { client }
    }

    /// Authenticate against KunPen and return a bearer token.
    pub async fn get_token(
        &self,
        login_url: &str,
        username: &str,
        password: &str,
    ) -> Result<String, String> {
        let req_body = KunPenTokenReq {
            username: username.to_string(),
            password: password.to_string(),
        };

        let resp = self
            .client
            .post(login_url)
            .json(&req_body)
            .send()
            .await
            .map_err(|e| format!("KunPen login request failed: {}", e))?;

        let status = resp.status();
        let body_text = resp
            .text()
            .await
            .unwrap_or_else(|_| "<read error>".to_string());

        if !status.is_success() {
            return Err(format!(
                "KunPen login returned HTTP {}: {}",
                status, body_text
            ));
        }

        let base_resp: KunPenBaseResp<KunPenToken> =
            serde_json::from_str(&body_text).map_err(|e| {
                format!("Failed to parse KunPen login response: {}", e)
            })?;

        match base_resp.detail {
            Some(detail) => detail.token.ok_or_else(|| {
                "KunPen login response missing token field".to_string()
            }),
            None => {
                let msg = base_resp
                    .message
                    .unwrap_or_else(|| "unknown error".to_string());
                Err(format!("KunPen login failed: {}", msg))
            }
        }
    }

    /// Fetch a page of error logs from KunPen.
    pub async fn get_logs(
        &self,
        query_url: &str,
        token: &str,
        req: &KunPenLogReq,
    ) -> Result<KunPenLogDetail, String> {
        let resp = self
            .client
            .post(query_url)
            .header("Authorization", format!("Bearer {}", token))
            .header("x-log-store-name", "mex_pod_logs")
            .json(req)
            .send()
            .await
            .map_err(|e| format!("KunPen query request failed: {}", e))?;

        let status = resp.status();
        let body_text = resp
            .text()
            .await
            .unwrap_or_else(|_| "<read error>".to_string());

        if !status.is_success() {
            return Err(format!(
                "KunPen query returned HTTP {}: {}",
                status, body_text
            ));
        }

        let base_resp: KunPenBaseResp<KunPenLogDetail> =
            serde_json::from_str(&body_text).map_err(|e| {
                format!("Failed to parse KunPen query response: {}", e)
            })?;

        match base_resp.detail {
            Some(detail) => Ok(detail),
            None => {
                let msg = base_resp
                    .message
                    .unwrap_or_else(|| "unknown error".to_string());
                Err(format!("KunPen query failed: {}", msg))
            }
        }
    }
}

// ──────────────────────────────────────────────
// Helpers to convert KunPen log data → LogEntity
// ──────────────────────────────────────────────

/// Try to parse a KunPen timestamp string into unix epoch milliseconds.
///
/// Supports formats:
///   - RFC 3339 / ISO 8601: `2024-01-01T12:00:00Z`, `2024-01-01T12:00:00.000+08:00`
///   - Simple datetime:  `2024-01-01 12:00:00`
///   - Unix millis literal:  `1704067200000`
pub fn parse_kunpen_timestamp(ts_str: &str) -> i64 {
    // Try unix millis literal first
    if let Ok(millis) = ts_str.parse::<i64>() {
        return millis;
    }

    // Try RFC 3339 with timezone
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(ts_str) {
        return dt.timestamp_millis();
    }

    // Try RFC 3339 without timezone (treat as local time)
    if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(ts_str, "%Y-%m-%dT%H:%M:%S%.f") {
        if let Some(local_dt) = chrono::Local
            .from_local_datetime(&dt)
            .single()
            .or_else(|| chrono::Local.from_local_datetime(&dt).earliest())
        {
            return local_dt.timestamp_millis();
        }
    }

    // Try simple datetime with fractional seconds "2024-01-01 12:00:00.123" (treat as local time)
    if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(ts_str, "%Y-%m-%d %H:%M:%S%.f") {
        if let Some(local_dt) = chrono::Local
            .from_local_datetime(&dt)
            .single()
            .or_else(|| chrono::Local.from_local_datetime(&dt).earliest())
        {
            return local_dt.timestamp_millis();
        }
    }

    // Try simple datetime "2024-01-01 12:00:00" (treat as local time)
    if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(ts_str, "%Y-%m-%d %H:%M:%S") {
        if let Some(local_dt) = chrono::Local
            .from_local_datetime(&dt)
            .single()
            .or_else(|| chrono::Local.from_local_datetime(&dt).earliest())
        {
            return local_dt.timestamp_millis();
        }
    }

    info!("Unable to parse KunPen timestamp '{}', using current time", ts_str);
    chrono::Utc::now().timestamp_millis()
}

/// Compute a unique_key for deduplication from log data.
pub fn compute_unique_key(host_ip: &str, service: &str, ts_millis: i64, body: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    host_ip.hash(&mut hasher);
    service.hash(&mut hasher);
    ts_millis.hash(&mut hasher);
    body.chars().take(200).collect::<String>().hash(&mut hasher);
    format!("{}_{:x}", ts_millis, hasher.finish())
}

pub fn sanitize_service_name(service_name: &str) -> String {
    service_name
        .replace("@highlight-start@", "")
        .replace("@highlight-end@", "")
}

/// Convert a KunPen log data entry into a domain LogEntity.
pub fn kunpen_log_to_entity(data: &KunPenLogData) -> Option<LogEntity> {
    let host_ip = data.host_ip.clone().unwrap_or_default();
    let raw_service_name = data.service_name.clone().unwrap_or_default();
    let service_name = sanitize_service_name(&raw_service_name);
    let body = data.body.clone().unwrap_or_default();
    let ts_str = data.timestamp.as_deref().unwrap_or("");
    let ts_millis = parse_kunpen_timestamp(ts_str);
    let env = data
        .log_attributes
        .as_ref()
        .and_then(|a| a.env.clone())
        .unwrap_or_default();

    if service_name.is_empty() && body.is_empty() {
        return None;
    }

    let unique_key = compute_unique_key(&host_ip, &raw_service_name, ts_millis, &body);
    let id = uuid::Uuid::new_v4().to_string();

    Some(LogEntity {
        id,
        host_ip,
        timestamp: ts_millis,
        body,
        service_name,
        unique_key,
        env,
        ai_level: None,
        ai_content: None,
        ai_desc: None,
    })
}
