import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import { BRIDGE_CHANNEL, BRIDGE_PROTOCOL, isBridgeResponse } from '../reference/shared/src/bridge/protocol.ts';

const preload = readFileSync('src-tauri/src/preload.js', 'utf8');
const origin = 'https://tauri.localhost';

function boot(url = origin, frame = false) {
  const events = new Map();
  const calls = [];
  const replies = [];
  const window = {
    __TAURI__: { core: { invoke: async (command, args) => {
      calls.push({ command, args });
      if (command === 'runtime_v1') return '0.1.0';
      return { fullscreen: args?.action?.fullscreen ?? false, maximized: false };
    } } },
    addEventListener: (name, fn) => events.set(name, fn),
    removeEventListener: (name, fn) => events.get(name) === fn && events.delete(name),
    postMessage: (reply, target) => {
      assert.equal(target, origin);
      replies.push(reply);
    },
  };
  window.top = frame ? {} : window;
  runInNewContext(preload, { window, location: { origin: url, href: url }, console, Request, Response, URL, atob, btoa });
  const request = { id: '1', method: 'ping', channel: BRIDGE_CHANNEL, protocol: BRIDGE_PROTOCOL, direction: 'to-extension', params: {} };
  const send = (data = {}, overrides = {}) => events.get('message')({ source: window, origin, data: { ...request, ...data }, ...overrides });
  return { window, api: window.bitchordDesktop, calls, replies, send, events };
}

test('no preload in other origins or frames', () => {
  assert.equal(boot('https://example.com').api, undefined);
  assert.equal(boot(origin, true).api, undefined);
});

test('the pinned bridge recognizes the correlated handshake', async () => {
  const { send, replies } = boot();
  await send();
  assert.ok(isBridgeResponse(replies[0]));
  assert.equal(replies[0].id, '1');
  assert.equal(replies[0].result.version, '0.1.0');
  assert.equal(replies[0].result.capabilities.join(','), 'yt');
});

test('foreign, malformed or unavailable requests cannot dispatch IPC', async () => {
  const { send, replies, calls } = boot();
  await send({}, { source: {} });
  await send({}, { origin: 'https://example.com' });
  await send({ id: 1 });
  await send({ direction: 'to-page' });
  await send({ protocol: 0 });
  await send({ method: 'settings_v1' });
  assert.deepEqual(replies.map(r => r.error.code), ['protocol', 'unsupported']);
  assert.equal(calls.length, 0);
});

test('window API translates actions and disposes resize listeners', async () => {
  const { api, events, calls } = boot();
  assert.equal(await api.window.setFullScreen(true), true);
  api.windowControls.maximize();
  assert.equal(calls.at(-1).args.action, 'maximize');
  const off = api.window.onStateChange(() => assert.fail('callback after unsubscribe'));
  events.get('resize')();
  off();
  assert.equal(events.has('resize'), false);
  await api.settings.set({ closeToTray: false });
  assert.equal(calls.at(-1).args.change.closeToTray, false);
});

test('anonymous browse passes the original JSON and excludes caller credentials', async () => {
  const { window } = boot();
  const url = 'https://music.youtube.com/youtubei/v1/browse';
  const body = JSON.stringify({ browseId: 'FEmusic_home' });
  window.__TAURI__.core.invoke = async (command, { request }) => {
    assert.equal(command, 'music_v1');
    assert.deepEqual({ ...request }, { url, body, method: 'POST', range: null });
    return { status: 200, headers: {}, body: readFileSync('reference/fixtures/innertube/browse-home.json', 'utf8') };
  };
  const result = await window.fetch(url, { method: 'POST', headers: { authorization: 'not forwarded' }, body });
  const feed = await result.json();
  assert.ok(feed.contents.singleColumnBrowseResultsRenderer.tabs.length);
});

test('media byte ranges and failures survive the transport', async () => {
  const { window } = boot();
  const url = 'https://rr1.googlevideo.com/videoplayback';
  window.__TAURI__.core.invoke = async (_, { request }) => {
    assert.equal(request.range, 'bytes=10-12');
    return { status: 206, headers: { 'content-range': 'bytes 10-12/60' }, binary: true, body: 'AP8B' };
  };
  const result = await window.fetch(url, { headers: { Range: 'bytes=10-12' } });
  assert.equal(result.status, 206);
  assert.equal(result.url, url);
  assert.equal(result.headers.get('content-range'), 'bytes 10-12/60');
  assert.deepEqual([...new Uint8Array(await result.arrayBuffer())], [0, 255, 1]);
  window.__TAURI__.core.invoke = async () => ({ status: 403, body: 'denied', headers: {} });
  assert.equal((await window.fetch(url)).status, 403);
});

test('abort discards an outstanding native media response', async () => {
  const { window } = boot();
  const controller = new AbortController();
  window.__TAURI__.core.invoke = () => new Promise(() => {});
  const pending = window.fetch('https://r.googlevideo.com/videoplayback', { signal: controller.signal });
  controller.abort();
  await assert.rejects(pending, { name: 'AbortError' });
});

test('direct stream resolver dispatches stream_v1 with videoId and codec preference', async () => {
  const { api, calls } = boot();
  await api.stream('abc_DEF-123');
  assert.deepEqual({ command: calls.at(-1).command, args: { ...calls.at(-1).args } }, { command: 'stream_v1', args: { videoId: 'abc_DEF-123', preferOpus: true } });
  await api.stream('abc_DEF-123', false);
  assert.deepEqual({ command: calls.at(-1).command, args: { ...calls.at(-1).args } }, { command: 'stream_v1', args: { videoId: 'abc_DEF-123', preferOpus: false } });
});
