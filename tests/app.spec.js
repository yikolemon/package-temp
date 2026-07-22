import { expect, test } from '@playwright/test';
import { mockTauriApi } from './fixtures/mock-tauri.js';

test.beforeEach(async ({ page }) => {
  await mockTauriApi(page);
});

test('dashboard loads stats and toggles AI pause', async ({ page }) => {
  await page.goto('/#/');

  await expect(page.locator('main').getByRole('heading', { name: '仪表盘' })).toBeVisible();
  await expect(page.getByText('总日志数')).toBeVisible();
  await expect(page.getByText('总日志数').locator('..').getByText('3')).toBeVisible();
  await expect(page.getByText('服务日志统计')).toBeVisible();
  await expect(page.getByRole('cell', { name: 'app-server.creocreditapi.mx' })).toBeVisible();

  await expect(page.getByRole('banner').getByText('AI 已启用')).toBeVisible();
  await page.getByRole('button', { name: /AI 运行中/ }).click();
  await expect(page.getByRole('banner').getByText('AI 已暂停')).toBeVisible();
  await expect(page.getByRole('button', { name: 'AI 已暂停' })).toBeVisible();

  const calls = await page.evaluate(() => window.__MEX_TEST_STATE__.calls);
  expect(calls.some((call) => call.cmd === 'toggle_ai_pause' && call.args.paused === true)).toBeTruthy();
});

test('manual fetch button calls backend and shows result', async ({ page }) => {
  await page.goto('/#/');

  await page.getByRole('button', { name: /拉取最近 15 分钟日志/ }).click();
  await expect(page.getByText(/Fetched 3 new log entries from KunPen/)).toBeVisible();

  const calls = await page.evaluate(() => window.__MEX_TEST_STATE__.calls);
  expect(calls.some((call) => call.cmd === 'fetch_logs_manual' && call.args.minutes === 15)).toBeTruthy();
});

test('log viewer searches, filters, paginates and opens detail modal', async ({ page }) => {
  await page.goto('/#/logs');

  await expect(page.locator('main').getByRole('heading', { name: '日志查看' })).toBeVisible();
  await expect(page.getByRole('cell', { name: 'app-server.creocreditapi.mx' })).toBeVisible();
  await expect(page.getByText('CRITICAL')).toBeVisible();

  await page.getByPlaceholder('搜索关键词...').fill('rate limited');
  await page.getByRole('button', { name: /搜索/ }).click();
  await expect(page.getByRole('cell', { name: 'backend.creocreditapi.mx' })).toBeVisible();
  await expect(page.getByRole('cell', { name: 'app-server.creocreditapi.mx' })).not.toBeVisible();

  await page.getByRole('button', { name: '重置' }).click();
  await page.locator('select').first().selectOption('app-server.creocreditapi.mx');
  await page.getByRole('button', { name: /搜索/ }).click();
  await expect(page.getByRole('cell', { name: 'app-server.creocreditapi.mx' })).toBeVisible();
  await expect(page.getByRole('cell', { name: 'audit-center.creocreditapi.mx' })).not.toBeVisible();
  await expect(page.getByRole('cell', { name: 'backend.creocreditapi.mx' })).not.toBeVisible();

  await page.getByRole('button', { name: '查看详情' }).first().click();
  await expect(page.getByRole('heading', { name: '日志详情' })).toBeVisible();
  await expect(page.getByText('空指针异常')).toBeVisible();
  await expect(page.getByText('user 为空导致 String.length 调用失败')).toBeVisible();
  await page.getByRole('button', { name: '关闭' }).click();
  await expect(page.getByRole('heading', { name: '日志详情' })).not.toBeVisible();
});

test('settings loads config, validates sites and saves updated config', async ({ page }) => {
  await page.goto('/#/settings');

  await expect(page.locator('main h2', { hasText: '客户端配置' })).toBeVisible();
  await expect(page.locator('input').first()).toHaveValue('http://log.ppdaicorp.com/login');
  await expect(page.getByText('app-server.creocreditapi.mx')).toBeVisible();

  await page.getByPlaceholder('输入站点名称，回车添加').fill('vendor-api.creocreditapi.mx');
  await page.getByRole('button', { name: '添加' }).click();
  await expect(page.getByText('vendor-api.creocreditapi.mx')).toBeVisible();

  await page.locator('input').nth(2).fill('qa-user');
  await page.getByRole('button', { name: '保存设置' }).first().click();
  await expect(page.getByText('设置已保存')).toBeVisible();

  const state = await page.evaluate(() => window.__MEX_TEST_STATE__);
  expect(state.config.kunpen.username).toBe('qa-user');
  expect(state.config.log.sites).toContain('vendor-api.creocreditapi.mx');
  expect(state.calls.some((call) => call.cmd === 'save_config')).toBeTruthy();
});
