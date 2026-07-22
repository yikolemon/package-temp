use reqwest::Client;
use std::collections::HashMap;
use tracing::{info, warn};

use crate::models::*;

#[derive(Clone)]
pub struct DifyClient {
    client: Client,
}

impl DifyClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .expect("Failed to create reqwest Client");
        Self { client }
    }

    /// Send a single error log to Dify for AI analysis.
    ///
    /// Returns a [`LogInfoDTO`] with level, content, and description.
    pub async fn analyze_log(
        &self,
        api_url: &str,
        token: &str,
        log_entity: &LogEntity,
    ) -> Result<LogInfoDTO, String> {
        // Build the input payload from the log entity.
        // Some Dify workflows require a variable named `input`, while older
        // flows in this project used `errorInfo`. Send both for compatibility.
        let payload = serde_json::json!({
            "serviceName": log_entity.service_name,
            "hostIp": log_entity.host_ip,
            "timestamp": log_entity.timestamp,
            "env": log_entity.env,
            "body": extract_body_preview(&log_entity.body, 10),
        });
        let input_text = serde_json::to_string(&payload)
            .map_err(|e| format!("Failed to serialize Dify input payload: {}", e))?;
        let mut inputs = HashMap::new();
        inputs.insert("input".to_string(), serde_json::Value::String(input_text));
        inputs.insert("errorInfo".to_string(), payload);

        let request = DifyRequest {
            response_mode: "blocking".to_string(),
            inputs,
            user: "mex-ai-assistant".to_string(),
        };

        let request_body = serde_json::to_string(&request)
            .map_err(|e| format!("Failed to serialize Dify analyze request: {}", e))?;

        info!(
            "Dify analyze request: url={}, service={}, env={}, body={}",
            api_url, log_entity.service_name, log_entity.env, request_body
        );

        let resp = self
            .client
            .post(api_url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("Dify API request failed: {}", e))?;

        let status = resp.status();
        let response_body = resp
            .text()
            .await
            .unwrap_or_else(|_| "<read error>".to_string());

        info!(
            "Dify analyze response: url={}, service={}, env={}, status={}, body={}",
            api_url, log_entity.service_name, log_entity.env, status, response_body
        );

        if !status.is_success() {
            return Err(format!("Dify API returned HTTP {}: {}", status, response_body));
        }

        let dify_resp: DifyResponse = serde_json::from_str(&response_body)
            .map_err(|e| format!("Failed to parse Dify response: {}", e))?;

        // Walk the nested structure to extract errorInfo JSON string
        let error_info_json = dify_resp
            .data
            .and_then(|d| d.outputs)
            .and_then(|o| o.error_info)
            .ok_or_else(|| "Dify response missing outputs.errorInfo".to_string())?;

        // Parse the error_info JSON string into LogInfoDTO
        let log_info: LogInfoDTO = serde_json::from_str(&error_info_json).map_err(|e| {
            format!(
                "Failed to parse Dify errorInfo JSON '{}': {}",
                &error_info_json, e
            )
        })?;

        Ok(log_info)
    }

    /// Push a batch of TIP-level alerts back to Dify.
    pub async fn push_tip(
        &self,
        api_url: &str,
        token: &str,
        tip: &LogInfoDTO,
        count: i32,
    ) -> Result<(), String> {
        let payload = serde_json::json!({
            "serviceName": tip.service_name.as_deref().unwrap_or("unknown"),
            "env": tip.env.as_deref().unwrap_or("unknown"),
            "level": tip.level,
            "content": tip.content,
            "desc": tip.desc,
            "count": count,
        });
        let input_text = serde_json::to_string(&payload)
            .map_err(|e| format!("Failed to serialize Dify tip payload: {}", e))?;
        let mut inputs = HashMap::new();
        inputs.insert("input".to_string(), serde_json::Value::String(input_text));
        inputs.insert("tipInfo".to_string(), payload);

        let request = DifyRequest {
            response_mode: "blocking".to_string(),
            inputs,
            user: "mex-ai-assistant".to_string(),
        };

        let request_body = serde_json::to_string(&request)
            .map_err(|e| format!("Failed to serialize Dify tip request: {}", e))?;

        info!(
            "Dify tip request: url={}, service={}, env={}, level={}, count={}, body={}",
            api_url,
            tip.service_name.as_deref().unwrap_or("unknown"),
            tip.env.as_deref().unwrap_or("unknown"),
            tip.level,
            count,
            request_body
        );

        let resp = self
            .client
            .post(api_url)
            .header("Authorization", format!("Bearer {}", token))
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("Dify tip push request failed: {}", e))?;

        let status = resp.status();
        let response_body = resp
            .text()
            .await
            .unwrap_or_else(|_| "<read error>".to_string());

        info!(
            "Dify tip response: url={}, service={}, env={}, level={}, count={}, status={}, body={}",
            api_url,
            tip.service_name.as_deref().unwrap_or("unknown"),
            tip.env.as_deref().unwrap_or("unknown"),
            tip.level,
            count,
            status,
            response_body
        );

        if !status.is_success() {
            warn!("Dify tip push returned HTTP {}: {}", status, response_body);
            return Err(format!("Dify tip push returned HTTP {}: {}", status, response_body));
        }

        info!("TIP pushed to Dify: {}x {} / {}", count, tip.level, tip.content);
        Ok(())
    }
}

/// Extract the first N lines from a log body for the Dify AI prompt.
fn extract_body_preview(body: &str, max_lines: usize) -> String {
    body.lines()
        .take(max_lines)
        .collect::<Vec<&str>>()
        .join("\n")
}
