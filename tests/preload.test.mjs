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
  runInNewContext(preload, { window, location: { origin: url }, console });
  const request = { id: '1', method: 'ping', channel: BRIDGE_CHANNEL, protocol: BRIDGE_PROTOCOL, direction: 'to-extension', params: {} };
  const send = (data = {}, overrides = {}) => events.get('message')({ source: window, origin, data: { ...request, ...data }, ...overrides });
  return { api: window.bitchordDesktop, calls, replies, send, events };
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
  assert.equal(replies[0].result.capabilities.length, 0);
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
