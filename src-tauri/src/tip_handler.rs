use std::collections::HashMap;
use tracing::info;

use crate::models::*;

/// Aggregates TIP-level alerts and flushes them in batches.
pub struct TipHandler {
    /// Map: env -> (service_name -> Vec<LogInfoDTO>)
    pro_tips: HashMap<String, HashMap<String, Vec<LogInfoDTO>>>,
    pre_tips: HashMap<String, HashMap<String, Vec<LogInfoDTO>>>,
}

impl TipHandler {
    pub fn new() -> Self {
        Self {
            pro_tips: HashMap::new(),
            pre_tips: HashMap::new(),
        }
    }

    /// Add a TIP-level log info to the handler, bucketed by env and service.
    pub fn add_tip(&mut self, env: &str, service_name: &str, tip: LogInfoDTO) {
        let map = match env {
            "pro" | "prod" | "production" => &mut self.pro_tips,
            _ => &mut self.pre_tips,
        };

        let service_map = map.entry(env.to_string()).or_default();
        let tips = service_map.entry(service_name.to_string()).or_default();
        tips.push(tip);

        info!(
            "TIP added: env={}, service={}, total_pro={}, total_pre={}",
            env,
            service_name,
            self.pro_tips
                .values()
                .map(|m| m.values().map(|v| v.len()).sum::<usize>())
                .sum::<usize>(),
            self.pre_tips
                .values()
                .map(|m| m.values().map(|v| v.len()).sum::<usize>())
                .sum::<usize>(),
        );
    }

    /// Drain all accumulated TIPs, returning (pro_tips, pre_tips).
    ///
    /// Each map key is `env`, each value is `service_name -> Vec<LogInfoDTO>`.
    pub fn take_all(
        &mut self,
    ) -> (
        HashMap<String, HashMap<String, Vec<LogInfoDTO>>>,
        HashMap<String, HashMap<String, Vec<LogInfoDTO>>>,
    ) {
        let pro = std::mem::take(&mut self.pro_tips);
        let pre = std::mem::take(&mut self.pre_tips);
        (pro, pre)
    }
}
