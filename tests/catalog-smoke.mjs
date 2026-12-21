// Browser regression test using the pinned real anonymous Home capture.
// The Windows job tests the real Rust IPC and file reader separately.
import { chromium } from 'playwright-core';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { wave, verifyPlayback } from './audio-fixture.mjs';

const browser = await chromium.launch({ executablePath: process.env.CHROME_PATH });
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 820 } });
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  await page.route('**/*', route => {
    const url = new URL(route.request().url());
    if (url.origin === 'https://song.localhost') {
      return route.fulfill({ body: wave(), contentType: 'audio/wav', headers: { 'access-control-allow-origin': 'https://tauri.localhost' } });
    }
    if (url.origin !== 'https://tauri.localhost') return route.abort();
    const path = 'reference/app/dist' + (url.pathname === '/' ? '/index.html' : url.pathname);
    return route.fulfill({ path }).catch(() => route.abort());
  });
  await page.addInitScript({ path: 'src-tauri/src/preload.js' });
  await page.addInitScript(({ home, playlist }) => {
    window.__TAURI__ = { core: { invoke: async (cmd, args) => {
      if (cmd === 'open_music_v1') { window.openedTrack = args.videoId; return; }
      if (cmd === 'runtime_v1') return '0.2.0';
      if (cmd === 'songs_v1') return [{ fileName: 'Playback Check.wav', stem: 'Playback Check', ext: 'wav', path: 'Playback Check.wav', sizeBytes: 529244, mtimeMs: 1 }];
      if (cmd === 'song_exists_v1') return true;
      if (cmd === 'music_v1') {
        const { url, body } = args.request;
        if (new URL(url).pathname === '/youtubei/v1/browse' && JSON.parse(body).browseId === 'FEmusic_home') {
          return { status: 200, body: home, headers: { 'content-type': 'application/json' } };
        }
        if (new URL(url).pathname === '/youtubei/v1/browse' && JSON.parse(body).browseId?.startsWith('VL')) {
          return { status: 200, body: playlist, headers: { 'content-type': 'application/json' } };
        }
        return { status: 503, body: '', headers: {} };
      }
      return { closeToTray: true, fullscreen: false, maximized: false };
    } } };
  }, {
    home: readFileSync('reference/fixtures/innertube/browse-home.json', 'utf8'),
    playlist: readFileSync('reference/fixtures/innertube/browse-playlist.json', 'utf8'),
  });
  await page.goto('https://tauri.localhost/');
  page.setDefaultTimeout(10000);
  await page.waitForURL('https://tauri.localhost/home');
  try {
    const shelves = page.locator('section[aria-label]:not([aria-label="Downloads"]) ul li');
    await shelves.first().waitFor();
    console.log('Home items from recorded response:', await shelves.count());
    assert.ok(await shelves.count() > 10);
    const tracks = shelves.locator('button[aria-label^="Play "]');
    await tracks.first().waitFor();
    assert.ok(await tracks.count() > 1);
    console.log('Directly playable song rows:', await tracks.count());
    await verifyPlayback(page);
    console.log('Playable Home download passed');
    // The fixture transport refuses player initialization. It must produce a
    // visible error and a provider action instead of hanging on an IDB lock.
    await tracks.first().click();
    await page.getByRole('button', { name: 'Open in browser', exact: true }).click();
    assert.match(await page.evaluate(() => window.openedTrack), /^[a-zA-Z0-9_-]{11}$/);
    console.log('Online playback refusal surfaced');
    assert.deepEqual(errors, []);
  } catch (error) {
    console.error(errors, (await page.locator('body').innerText()).slice(0, 450));
    throw error;
  }
} finally {
  await browser.close();
}
