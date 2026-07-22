use crate::models::AppConfig;

impl AppConfig {
    /// Validate required configuration fields.
    ///
    /// Returns `Ok(())` if all required fields are present, or `Err` with
    /// a list of human-readable error messages.
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors: Vec<String> = Vec::new();

        // KunPen
        if self.kunpen.login_url.is_empty() {
            errors.push("KunPen login URL is required".to_string());
        }
        if self.kunpen.query_url.is_empty() {
            errors.push("KunPen query URL is required".to_string());
        }
        if self.kunpen.username.is_empty() {
            errors.push("KunPen username is required".to_string());
        }
        if self.kunpen.password.is_empty() {
            errors.push("KunPen password is required".to_string());
        }

        // Dify
        if self.dify.api_url.is_empty() {
            errors.push("Dify API URL is required".to_string());
        }
        if self.dify.main_token.is_empty() {
            errors.push("Dify main token is required".to_string());
        }

        // Log
        if self.log.sites.is_empty() {
            errors.push("At least one log site must be configured".to_string());
        }
        if self.log.poll_interval_secs < 10 {
            errors.push("Poll interval must be at least 10 seconds".to_string());
        }
        if self.log.background_lookback_minutes < 1 {
            errors.push("Background lookback minutes must be at least 1 minute".to_string());
        }
        if self.log.db_path.is_empty() {
            errors.push("Database path is required".to_string());
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
