import { invoke } from '@tauri-apps/api/core';

/**
 * @typedef {Object} KunPenConfig
 * @property {string} login_url
 * @property {string} query_url
 * @property {string} username
 * @property {string} password
 */

/**
 * @typedef {Object} DifyConfig
 * @property {string} api_url
 * @property {string} main_token
 * @property {string} tip_token
 */

/**
 * @typedef {Object} LogConfig
 * @property {string[]} sites
 * @property {string} query_filter
 * @property {number} poll_interval_secs
 * @property {number} background_lookback_minutes
 * @property {string} db_path
 */

/**
 * @typedef {Object} AppConfig
 * @property {KunPenConfig} kunpen
 * @property {DifyConfig} dify
 * @property {LogConfig} log
 * @property {boolean} ai_paused
 */

/**
 * @typedef {Object} LogEntity
 * @property {number} id
 * @property {string} host_ip
 * @property {number} timestamp
 * @property {string} body
 * @property {string} service_name
 * @property {string} unique_key
 * @property {string} env
 * @property {string} ai_level
 * @property {string} ai_content
 * @property {string} ai_desc
 */

/**
 * @typedef {Object} LogPage
 * @property {LogEntity[]} logs
 * @property {number} total
 * @property {number} page
 * @property {number} size
 */

/**
 * @typedef {Object} ServiceStat
 * @property {string} service_name
 * @property {number} count
 */

/**
 * @typedef {Object} AppStats
 * @property {number} total_logs
 * @property {ServiceStat[]} services
 * @property {boolean} ai_paused
 * @property {string} run_status
 */

/**
 * Get application configuration.
 * @returns {Promise<AppConfig>}
 */
export async function getConfig() {
  try {
    return await invoke('get_config');
  } catch (err) {
    console.error('get_config failed:', err);
    throw err;
  }
}

/**
 * Save application configuration.
 * @param {AppConfig} config
 * @returns {Promise<void>}
 */
export async function saveConfig(config) {
  try {
    return await invoke('save_config', { config });
  } catch (err) {
    console.error('save_config failed:', err);
    throw err;
  }
}

/**
 * Query logs with filters and pagination.
 * @param {{ keyword?: string, service_name?: string, serviceName?: string, start_timestamp?: number, startTimestamp?: number, page?: number, size?: number }} params
 * @returns {Promise<LogPage>}
 */
export async function getLogs({ keyword = '', service_name = '', serviceName = '', start_timestamp, startTimestamp, page = 1, size = 20 } = {}) {
  try {
    return await invoke('get_logs', {
      keyword,
      serviceName: serviceName || service_name,
      startTimestamp: startTimestamp ?? start_timestamp ?? null,
      page,
      size,
    });
  } catch (err) {
    console.error('get_logs failed:', err);
    throw err;
  }
}

/**
 * Get full log detail by ID.
 * @param {number} id
 * @returns {Promise<LogEntity|null>}
 */
export async function getLogDetail(id) {
  try {
    return await invoke('get_log_detail', { id });
  } catch (err) {
    console.error('get_log_detail failed:', err);
    throw err;
  }
}

/**
 * Get application statistics.
 * @param {{ service_stats_minutes?: number, serviceStatsMinutes?: number }} params
 * @returns {Promise<AppStats>}
 */
export async function getStats({ service_stats_minutes, serviceStatsMinutes } = {}) {
  try {
    return await invoke('get_stats', {
      serviceStatsMinutes: serviceStatsMinutes ?? service_stats_minutes ?? null,
    });
  } catch (err) {
    console.error('get_stats failed:', err);
    throw err;
  }
}

/**
 * Manually fetch logs for the last N minutes.
 * @param {number} minutes
 * @returns {Promise<string>}
 */
export async function fetchLogsManual(minutes = 15) {
  try {
    return await invoke('fetch_logs_manual', { minutes });
  } catch (err) {
    console.error('fetch_logs_manual failed:', err);
    throw err;
  }
}

/**
 * Toggle AI pause state.
 * @param {boolean} paused
 * @returns {Promise<void>}
 */
export async function toggleAIPause(paused) {
  try {
    return await invoke('toggle_ai_pause', { paused });
  } catch (err) {
    console.error('toggle_ai_pause failed:', err);
    throw err;
  }
}

/**
 * Get current AI pause status.
 * @returns {Promise<boolean>}
 */
export async function getAIPauseStatus() {
  try {
    return await invoke('get_ai_pause_status');
  } catch (err) {
    console.error('get_ai_pause_status failed:', err);
    throw err;
  }
}
