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
    if (url.origin === 'https://www.youtube.com' && url.pathname.startsWith('/embed/')) {
      // Exercise the cross-origin controls offline. The Windows job checks real service responses.
      return route.fulfill({ contentType: 'text/html', body: `<script>
        const send = (event, info) => parent.postMessage(JSON.stringify({ event, info }), 'https://tauri.localhost');
        window.addEventListener('message', e => {
          const m = JSON.parse(e.data);
          if (m.event === 'listening') send('onReady');
          if (m.func === 'playVideo') send('onStateChange', 1);
          if (m.func === 'pauseVideo') send('onStateChange', 2);
        });
        </script>` });
    }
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
    await tracks.first().click();
    const frame = page.locator('iframe[title="YouTube playback"]');
    await frame.waitFor();
    assert.match(await frame.getAttribute('src'), /^https:\/\/www\.youtube\.com\/embed\/[a-zA-Z0-9_-]{11}\?/);
    const pause = page.locator('button[aria-label="Pause"][aria-busy="false"]').first();
    await pause.click();
    await page.locator('button[aria-label="Play"][aria-busy="false"]').first().click();
    await pause.waitFor();
    await page.getByRole('button', { name: 'Close YouTube player' }).click();
    await frame.waitFor({state:'detached'});
    assert.equal(await page.evaluate(() => window.openedTrack), undefined);
    console.log('In-app player recovery, pause, resume and close passed');
    assert.deepEqual(errors, []);
  } catch (error) {
    console.error(errors, (await page.locator('body').innerText()).slice(0, 450));
    throw error;
  }
} finally {
  await browser.close();
}
