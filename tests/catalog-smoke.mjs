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
    if (url.origin === 'https://stream.localhost') {
      const id = url.pathname.slice(1);
      if (!/^[a-zA-Z0-9_-]{11}$/.test(id)) return route.fulfill({ status: 404, body: '' });
      const data = wave();
      return route.fulfill({
        status: 206,
        body: data,
        contentType: 'audio/wav',
        headers: {
          'accept-ranges': 'bytes',
          'content-range': `bytes 0-${data.length - 1}/${data.length}`,
          'access-control-allow-origin': 'https://tauri.localhost',
          'access-control-expose-headers': 'Content-Range, Content-Length, Accept-Ranges',
        },
      });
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
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function (...args) {
      if (this instanceof HTMLAudioElement && this.src.startsWith('https://stream.localhost/')) {
        window.directAudio = this;
      }
      return play.apply(this, args);
    };
    window.__TAURI__ = { core: { invoke: async (cmd, args) => {
      if (cmd === 'open_music_v1') { window.openedTrack = args.videoId; return; }
      if (cmd === 'runtime_v1') return '0.2.0';
      if (cmd === 'stream_v1') {
        window.resolvedStreams = [...(window.resolvedStreams ?? []), args];
        return {
          videoId: args.videoId,
          streamUrl: 'https://stream.localhost/' + args.videoId,
          title: 'Direct Song Check',
          author: 'Test Artist',
          durationSec: 3,
          sizeBytes: 529244,
          mimeType: 'audio/wav',
          codec: 'Opus',
          itag: 251,
          bitrateKbps: 135,
          sampleRateHz: 48000,
          channels: 2,
          loudnessDb: null,
          client: 'VISIONOS',
        };
      }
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
    await page.waitForFunction(() => window.directAudio?.currentTime > 0.2 && !window.directAudio.paused);
    assert.equal(await page.locator('iframe').count(), 0, 'Songs must play directly without a YouTube iframe');
    const resolved = await page.evaluate(() => window.resolvedStreams);
    assert.ok(resolved?.length >= 1 && /^[a-zA-Z0-9_-]{11}$/.test(resolved[0].videoId));
    const pause = page.locator('button[aria-label="Pause"][aria-busy="false"]').first();
    await pause.click();
    await page.waitForFunction(() => window.directAudio?.paused);
    await page.locator('button[aria-label="Play"][aria-busy="false"]').first().click();
    await page.waitForFunction(() => window.directAudio && !window.directAudio.paused);
    assert.equal(await page.evaluate(() => window.openedTrack), undefined);
    console.log('Direct VISIONOS audio playback, pause and resume passed with no iframe');
    assert.deepEqual(errors, []);
  } catch (error) {
    console.error(errors, (await page.locator('body').innerText()).slice(0, 450));
    throw error;
  }
} finally {
  await browser.close();
}
