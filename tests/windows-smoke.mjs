// Only the ephemeral runner process receives the WebView2 debugging flag.
import { mkdirSync, writeFileSync, unlinkSync } from 'node:fs';
import { join } from 'node:path';
import { verifyPlayback, wave } from './audio-fixture.mjs';
import { spawn } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';
import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';

assert.ok(process.env.CI_MUSIC, 'Run with CI_MUSIC set to the ephemeral runner Music directory');
const dir = join(process.env.CI_MUSIC, 'BitChord', 'songs');
mkdirSync(dir, { recursive: true });
const fixture = join(dir, 'Playback Check.wav');
writeFileSync(fixture, wave(), { flag: 'wx' });

const app = spawn(process.env.BC_INSTALLED || 'src-tauri/target/release/bitchord.exe', [], {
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
  if (process.env.BC_INSTALLED) await (await import('./release/observe.mjs')).observe(page);
  const files = await page.evaluate(() => window.bitchordDesktop.downloads.list());
  assert.ok(files.some(file => file.fileName === 'Playback Check.wav'), 'Native music library did not find the WAV');
  try {
    await verifyPlayback(page);
  } catch (error) {
    const state = await page.evaluate(() => ({
      route: location.pathname,
      shelf: Boolean(document.querySelector('section[aria-label="Downloads"]')),
      audio: window.testAudio && [window.testAudio.readyState, window.testAudio.currentTime, window.testAudio.error?.code],
    }));
    console.error('::error::Windows playback failed ' + JSON.stringify(state));
    throw error;
  }
  console.log('::notice::Native file scan, WebView2 audio progression and pause passed');
  // Hosted networks may be declined by the provider. Distinguish that from the deterministic tests.
  const feed = page.locator('section[aria-label]:not([aria-label="Downloads"]) ul li');
  await feed.first().waitFor({ timeout: 25000 }).catch(() => {});
  const count = await feed.count();
  if (count) console.log('::notice::Live Home returned ' + count + ' shelf items');
  else console.log('::warning::No live YouTube Music shelf returned on this runner');
  // An optional service probe. No accounts, hard-coded media or test replies.
  const song = feed.locator('button[aria-label^="Play "]').first();
  await song.waitFor({ timeout: 15000 }).catch(() => {});
  if (await song.count()) {
    console.log('::notice::Live Home returned song rows with play buttons');
    await page.evaluate(() => {
      const play = HTMLMediaElement.prototype.play;
      HTMLMediaElement.prototype.play = function (...args) {
        if (this instanceof HTMLAudioElement && !this.src.startsWith('https://song.localhost/')) {
          window.onlineAudio = this;
        }
        return play.apply(this, args);
      };
    });
    await song.click({ timeout: 5000 });
    const result = await page.waitForFunction(() => {
      if (window.onlineAudio?.currentTime > 0.5 && !window.onlineAudio.paused) return 'playing';
      if (document.querySelector('[role="status"] button')?.textContent === 'Open YouTube Music') return 'fallback';
    }, null, { timeout: 30000 }).then(value => value.jsonValue()).catch(() => 'timeout');
    if (result === 'playing') console.log('::notice::Live online audio advanced on the BitChord deck');
    else if (result === 'fallback') {
      console.log('::warning::In-player streaming unavailable on this runner. Checking the provider window.');
      await page.getByRole('button', { name: 'Open YouTube Music', exact: true }).click({ timeout: 5000 });
      // A separate incognito WebView2 environment may not expose its page on
      // the runner's debugging port. Do not infer playback from a window alone.
      await delay(3500);
      const provider = browser.contexts().flatMap(c => c.pages()).find(p => p.url().startsWith('https://music.youtube.com/'));
      if (provider) {
        const playing = await provider.waitForFunction(() =>
          Array.from(document.querySelectorAll('video,audio')).some(el => !el.paused && el.currentTime > 0.5),
          null, { timeout: 12000 }).then(() => true).catch(() => false);
        if (playing) console.log('::notice::YouTube Music fallback media clock advanced');
        else console.log('::warning::Playback in the provider window was not confirmed');
      } else console.log('::warning::Separate provider window could not be inspected');
    } else console.log('::warning::No confirmed online playback before timeout');
  } else console.log('::warning::No directly playable Home song row returned');
  await page.locator('[aria-label="Settings"]').first().click();
  await page.locator('a[href="/settings/desktop"]').click();
  await page.getByText('Keep in System Tray When Closed', { exact: true }).waitFor();
  assert.equal(await page.evaluate(async () => (await window.bitchordDesktop.settings.get()).closeToTray), true);
  assert.equal(await page.evaluate(async () => (await window.bitchordDesktop.window.state()).fullscreen), false);
  console.log('Home, window controls, Desktop settings and native IPC passed');
} catch (error) {
  console.error('::error::' + String(error).split('\n')[0].slice(0, 210));
  throw error;
} finally {
  await browser?.close();
  app.kill();
  unlinkSync(fixture);
}
