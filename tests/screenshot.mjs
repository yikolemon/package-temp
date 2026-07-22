import { chromium } from 'playwright';

(async () => {
  const browser = await chromium.launch({ headless: true });
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
  });

  const page = await context.newPage();

  // Intercept Tauri IPC calls (they won't be available in browser)
  await page.addInitScript(() => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args) => {
          // Return mock data for frontend rendering
          switch (cmd) {
            case 'get_stats':
              return {
                total_logs: 12345,
                services: [
                  { service_name: 'app-server.creocreditapi.mx', count: 3456 },
                  { service_name: 'audit-center.creocreditapi.mx', count: 2345 },
                  { service_name: 'capsule-box.creocreditapi.mx', count: 1876 },
                  { service_name: 'backend.creocreditapi.mx', count: 1567 },
                  { service_name: 'backend-user.creocreditapi.mx', count: 1234 },
                  { service_name: 'flow-engine.creocreditapi.mx', count: 867 },
                ],
                ai_paused: false,
                run_status: 'running',
              };
            case 'get_ai_pause_status':
              return false;
            case 'get_config':
              return {
                kunpen: { login_url: 'http://log.ppdaicorp.com/login', query_url: 'http://log.ppdaicorp.com/v1/query/logList', username: 'admin', password: '****' },
                dify: { api_url: 'http://gpts.ppdaicorp.com/v1/workflows/run', main_token: 'app-xxxx', tip_token: 'app-xxxx' },
                log: {
                  sites: ['app-server.creocreditapi.mx', 'audit-center.creocreditapi.mx', 'capsule-box.creocreditapi.mx', 'backend.creocreditapi.mx'],
                  query_filter: 'NOT Body:"??"',
                  poll_interval_secs: 60,
                  db_path: './error_logs.db',
                },
                ai_paused: false,
              };
            case 'get_logs':
              return {
                total: 2,
                page: 1,
                size: 20,
                logs: [
                  { id: '1', host_ip: '10.0.1.5', timestamp: Date.now() - 30000, body: 'java.lang.NullPointerException: Cannot invoke "String.length()" because the return value of "com.example.service.getUser()" is null\n\tat com.example.service.processOrder(OrderService.java:85)\n\tat com.example.controller.OrderController.createOrder(OrderController.java:42)', service_name: 'app-server', unique_key: 'hash1', env: 'pro', ai_level: 'CRITICAL', ai_content: '空指针异常', ai_desc: 'getUser() 返回 null，导致 NPE' },
                  { id: '2', host_ip: '10.0.1.6', timestamp: Date.now() - 120000, body: 'WARN  [http-nio-8749-exec-3] c.m.service.LogHandler: Dify API returned HTTP 429', service_name: 'backend', unique_key: 'hash2', env: 'pro', ai_level: 'WARNING', ai_content: 'API 限流', ai_desc: 'Dify API 返回 429 限流' },
                ],
              };
            case 'get_log_detail':
              return {
                id: '1', host_ip: '10.0.1.5', timestamp: Date.now() - 30000,
                body: 'java.lang.NullPointerException: Cannot invoke "String.length()" because the return value of "com.example.service.getUser()" is null\n\tat com.example.service.processOrder(OrderService.java:85)\n\tat com.example.controller.OrderController.createOrder(OrderController.java:42)\n\tat org.springframework.web.method.support.InvocableHandlerMethod.doInvoke(InvocableHandlerMethod.java:255)',
                service_name: 'app-server', unique_key: 'hash1', env: 'pro',
                ai_level: 'CRITICAL', ai_content: 'getUser() 返回 null，导致空指针异常', ai_desc: '检查 getUser() 方法的返回值处理逻辑',
              };
            default:
              return null;
          }
        },
      },
    };
  });

  // Screenshot 1: Dashboard
  await page.goto('http://localhost:1420/#/');
  await page.waitForSelector('.card', { timeout: 5000 });
  await page.waitForTimeout(500);
  await page.screenshot({ path: 'screenshots/dashboard.png', fullPage: false });
  console.log('✓ Dashboard screenshot saved');

  // Screenshot 2: Log Viewer
  await page.goto('http://localhost:1420/#/logs');
  await page.waitForSelector('.card', { timeout: 5000 });
  await page.waitForTimeout(500);
  await page.screenshot({ path: 'screenshots/log-viewer.png', fullPage: false });
  console.log('✓ Log Viewer screenshot saved');

  // Screenshot 3: Settings
  await page.goto('http://localhost:1420/#/settings');
  await page.waitForSelector('.card', { timeout: 5000 });
  await page.waitForTimeout(500);
  await page.screenshot({ path: 'screenshots/settings.png', fullPage: true });
  console.log('✓ Settings screenshot saved');

  // Screenshot 4: Log Detail Modal
  await page.goto('http://localhost:1420/#/logs');
  await page.waitForSelector('.card', { timeout: 5000 });
  await page.waitForTimeout(300);
  // Click on first log row
  const rows = await page.locator('table tbody tr');
  if (await rows.count() > 0) {
    await rows.first().click();
    await page.waitForTimeout(300);
    await page.screenshot({ path: 'screenshots/log-detail.png', fullPage: false });
    console.log('✓ Log Detail screenshot saved');
  }

  await browser.close();
  console.log('\nAll screenshots captured in screenshots/ directory');
})();
