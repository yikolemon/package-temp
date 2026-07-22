use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ──────────────────────────────────────────────
// App Configuration
// ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub kunpen: KunpenConfig,
    pub dify: DifyConfig,
    pub log: LogConfig,
    pub ai_paused: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            kunpen: KunpenConfig {
                login_url: "http://log.ppdaicorp.com/login".to_string(),
                query_url: "http://log.ppdaicorp.com/v1/query/logList".to_string(),
                username: "duanfuqiang".to_string(),
                password: String::new(),
            },
            dify: DifyConfig {
                api_url: "http://gpts.ppdaicorp.com/v1/workflows/run".to_string(),
                main_token: String::new(),
                tip_token: String::new(),
            },
            log: LogConfig::default(),
            ai_paused: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunpenConfig {
    pub login_url: String,
    pub query_url: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DifyConfig {
    pub api_url: String,
    pub main_token: String,
    pub tip_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LogConfig {
    pub sites: Vec<String>,
    pub query_filter: String,
    pub poll_interval_secs: u64,
    pub background_lookback_minutes: u64,
    pub db_path: String,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            sites: vec![
                "app-server.creocreditapi.mx".to_string(),
                "audit-center.creocreditapi.mx".to_string(),
                "capsule-box.creocreditapi.mx".to_string(),
                "backend-user.creocreditapi.mx".to_string(),
                "backend.creocreditapi.mx".to_string(),
                "flow-engine.creocreditapi.mx".to_string(),
                "loan-biz-service.creocreditapi.mx".to_string(),
                "track-center.creocreditapi.mx".to_string(),
                "vendor-api.creocreditapi.mx".to_string(),
                "vendor-biz.creocreditapi.mx".to_string(),
                "event-center.creocreditapi.mx".to_string(),
            ],
            query_filter: "NOT Body:\"??\" AND NOT Body:\"diting\"".to_string(),
            poll_interval_secs: 60,
            background_lookback_minutes: 30,
            db_path: "./error_logs_sqlite.db".to_string(),
        }
    }
}

// ──────────────────────────────────────────────
// Domain Entities
// ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntity {
    pub id: String,
    pub host_ip: String,
    pub timestamp: i64,
    pub body: String,
    pub service_name: String,
    pub unique_key: String,
    pub env: String,
    pub ai_level: Option<String>,
    pub ai_content: Option<String>,
    pub ai_desc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogPage {
    pub logs: Vec<LogEntity>,
    pub total: i64,
    pub page: i64,
    pub size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStats {
    pub total_logs: i64,
    pub monitored_sites_count: i64,
    pub services: Vec<ServiceStat>,
    pub ai_paused: bool,
    pub run_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceStat {
    pub service_name: String,
    pub count: i64,
}

// ──────────────────────────────────────────────
// Dify API DTOs
// ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DifyRequest {
    #[serde(rename = "response_mode")]
    pub response_mode: String,
    pub inputs: HashMap<String, serde_json::Value>,
    pub user: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DifyResponse {
    pub data: Option<DifyData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DifyData {
    pub outputs: Option<DifyOutputs>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DifyOutputs {
    #[serde(rename = "errorInfo")]
    pub error_info: Option<String>,
}

/// Parsed analysis result from Dify `errorInfo` JSON string.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogInfoDTO {
    pub level: String,
    pub content: String,
    #[serde(rename = "desc")]
    pub desc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<String>,
}

/// Payload for pushing TIP-level alerts back to Dify.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TipPushDTO {
    #[serde(rename = "serviceName")]
    pub service_name: String,
    pub env: String,
    pub level: String,
    pub content: String,
    #[serde(rename = "desc")]
    pub desc: String,
    pub count: i32,
}

// ──────────────────────────────────────────────
// KunPen API DTOs
// ──────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunPenTokenReq {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunPenBaseResp<T> {
    pub code: Option<i32>,
    pub message: Option<String>,
    pub detail: Option<T>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunPenToken {
    pub token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KunPenLogReq {
    pub page_size: i32,
    pub page_num: i32,
    pub relative_minutes: i64,
    pub labels: Vec<KunPenLabel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunPenLabel {
    pub name: String,
    pub operational: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunPenLogDetail {
    pub page_size: Option<i32>,
    pub page_num: Option<i32>,
    pub total: Option<i64>,
    pub data: Option<KunPenLogDataList>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunPenLogDataList {
    pub logs: Option<Vec<KunPenLogData>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunPenLogData {
    #[serde(rename = "HostIp")]
    pub host_ip: Option<String>,
    #[serde(rename = "Timestamp")]
    pub timestamp: Option<String>,
    #[serde(rename = "Body")]
    pub body: Option<String>,
    #[serde(rename = "ServiceName")]
    pub service_name: Option<String>,
    #[serde(rename = "LogAttributes")]
    pub log_attributes: Option<KunPenLogAttributes>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KunPenLogAttributes {
    pub env: Option<String>,
}
