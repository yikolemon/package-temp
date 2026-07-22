export async function mockTauriApi(page) {
  await page.addInitScript(() => {
    const state = {
      aiPaused: false,
      config: {
        kunpen: {
          login_url: 'http://log.ppdaicorp.com/login',
          query_url: 'http://log.ppdaicorp.com/v1/query/logList',
          username: 'duanfuqiang',
          password: 'secret-password',
        },
        dify: {
          api_url: 'http://gpts.ppdaicorp.com/v1/workflows/run',
          main_token: 'app-main-token',
          tip_token: 'app-tip-token',
        },
        log: {
          sites: [
            'app-server.creocreditapi.mx',
            'audit-center.creocreditapi.mx',
            'backend.creocreditapi.mx',
          ],
          query_filter: 'NOT Body:"??" AND NOT Body:"diting"',
          poll_interval_secs: 60,
          background_lookback_minutes: 30,
          db_path: './error_logs_sqlite.db',
        },
        ai_paused: false,
      },
      logs: [
        {
          id: 'log-1',
          host_ip: '10.0.1.5',
          timestamp: Date.now() - 30_000,
          body: 'java.lang.NullPointerException: Cannot invoke "String.length()" because user is null\n\tat com.mexico.service.OrderService.process(OrderService.java:85)\n\tat com.mexico.controller.OrderController.create(OrderController.java:42)',
          service_name: 'app-server.creocreditapi.mx',
          unique_key: 'u-1',
          env: 'pro',
          ai_level: 'CRITICAL',
          ai_content: '空指针异常',
          ai_desc: 'user 为空导致 String.length 调用失败',
        },
        {
          id: 'log-2',
          host_ip: '10.0.1.6',
          timestamp: Date.now() - 120_000,
          body: 'Dify API returned HTTP 429: rate limited',
          service_name: 'backend.creocreditapi.mx',
          unique_key: 'u-2',
          env: 'pre',
          ai_level: 'WARNING',
          ai_content: 'Dify 接口限流',
          ai_desc: '需要降低调用频率或暂停 AI 分析',
        },
        {
          id: 'log-3',
          host_ip: '10.0.1.5',
          timestamp: Date.now() - 300_000,
          body: '业务提示: TrackAppList eventValue missing',
          service_name: 'audit-center.creocreditapi.mx',
          unique_key: 'u-3',
          env: 'pro',
          ai_level: 'TIP',
          ai_content: '业务提示',
          ai_desc: '缺少 eventValue，可作为提示聚合',
        },
      ],
      calls: [],
    };

    window.__MEX_TEST_STATE__ = state;
    window.__TAURI_INTERNALS__ = window.__TAURI_INTERNALS__ || {};
    window.__TAURI_INTERNALS__.metadata = {
      currentWindow: { label: 'main' },
      currentWebview: { label: 'main' },
    };
    window.__TAURI_INTERNALS__.transformCallback = (callback) => {
      const id = Math.floor(Math.random() * 1_000_000);
      window[`_${id}`] = callback;
      return id;
    };
    window.__TAURI_INTERNALS__.unregisterCallback = (id) => {
      delete window[`_${id}`];
    };
    window.__TAURI_INTERNALS__.invoke = async (cmd, args = {}) => {
      state.calls.push({ cmd, args });

      switch (cmd) {
        case 'get_ai_pause_status':
          return state.aiPaused;
        case 'toggle_ai_pause':
          state.aiPaused = Boolean(args.paused);
          state.config.ai_paused = state.aiPaused;
          return null;
        case 'get_config':
          return structuredClone(state.config);
        case 'save_config':
          state.config = structuredClone(args.config);
          state.aiPaused = Boolean(args.config.ai_paused);
          return null;
        case 'get_stats':
          {
            const serviceStatsMinutes = args.service_stats_minutes || args.serviceStatsMinutes || 720;
            const cutoff = Date.now() - serviceStatsMinutes * 60 * 1000;
          return {
            total_logs: state.logs.length,
            monitored_sites_count: state.config.log.sites.length,
            services: Object.values(
              state.logs.filter((log) => log.timestamp >= cutoff).reduce((acc, log) => {
                acc[log.service_name] ||= { service_name: log.service_name, count: 0 };
                acc[log.service_name].count += 1;
                return acc;
              }, {})
            ),
            ai_paused: state.aiPaused,
            run_status: 'running',
          };
          }
        case 'fetch_logs_manual':
          return `Fetched ${state.logs.length} new log entries from KunPen`;
        case 'get_logs': {
          const keyword = (args.keyword || '').toLowerCase();
          const serviceName = args.service_name || args.serviceName || '';
          const startTimestamp = args.start_timestamp || args.startTimestamp || null;
          const page = args.page || 1;
          const size = args.size || 20;
          const filtered = state.logs.filter((log) => {
            const keywordMatch = !keyword || log.body.toLowerCase().includes(keyword) || log.service_name.toLowerCase().includes(keyword);
            const serviceMatch = !serviceName || log.service_name === serviceName;
            const timeMatch = !startTimestamp || log.timestamp >= startTimestamp;
            return keywordMatch && serviceMatch && timeMatch;
          });
          return {
            logs: filtered.slice((page - 1) * size, page * size),
            total: filtered.length,
            page,
            size,
          };
        }
        case 'get_log_detail':
          return structuredClone(state.logs.find((log) => log.id === args.id) || null);
        default:
          throw new Error(`Unhandled mock command: ${cmd}`);
      }
    };
  });
}
