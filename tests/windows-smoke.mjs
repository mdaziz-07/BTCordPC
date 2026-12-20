// Only the ephemeral runner process receives the WebView2 debugging flag.
import { spawn } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';
import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';

const app = spawn('src-tauri/target/release/bitchord.exe', [], {
  env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=9765' },
  stdio: 'inherit',
});
let browser;
try {
  for (let i = 0; i < 60; i++) {
    assert.equal(app.exitCode, null, 'BitChord exited during startup');
    const response = await fetch('http://127.0.0.1:9765/json/list').catch(() => null);
    if (response?.ok && (await response.json()).some(t => t.url.startsWith('https://tauri.localhost/'))) break;
    await delay(500);
  }
  browser = await chromium.connectOverCDP('http://127.0.0.1:9765', { timeout: 10000 });
  const page = browser.contexts().flatMap(c => c.pages()).find(p => p.url().startsWith('https://tauri.localhost/'));
  assert.ok(page, 'No local BitChord WebView');
  page.on('pageerror', e => console.error(e.message));
  await page.waitForURL('https://tauri.localhost/home', { waitUntil: 'domcontentloaded' });
  await page.locator('[aria-label="Maximize"]').waitFor();
  await page.locator('[aria-label="Settings"]').first().click();
  await page.locator('a[href="/settings/desktop"]').click();
  await page.getByText('Keep in System Tray When Closed', { exact: true }).waitFor();
  assert.equal(await page.evaluate(async () => (await window.bitchordDesktop.settings.get()).closeToTray), true);
  assert.equal(await page.evaluate(async () => (await window.bitchordDesktop.window.state()).fullscreen), false);
  console.log('Home, window controls, Desktop settings and native IPC passed');
} finally {
  await browser?.close();
  app.kill();
}
