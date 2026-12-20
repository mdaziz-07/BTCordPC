// Runs before config.ts and desktop.ts snapshot the desktop API.
(() => {
  if (window !== window.top || location.origin !== 'https://tauri.localhost') return;
  const invoke = (command, args) => window.__TAURI__.core.invoke(command, args);
  const control = (action) => invoke('window_v1', { action });
  const report = (error) => console.error('BitChord window command failed', error);
  const state = () => control('state');

  const api = {
    platform: 'win32',
    settings: {
      get: () => invoke('settings_v1', { change: null }),
      set: (change) => invoke('settings_v1', { change }),
    },
    windowControls: {
      minimize: () => void control('minimize').catch(report),
      maximize: () => void control('maximize').catch(report),
      close: () => void control('close').catch(report),
    },
    window: {
      state,
      setFullScreen: async (on) => (await control({ fullscreen: on })).fullscreen,
      onStateChange(callback) {
        let active = true;
        let previous;
        const update = async () => {
          const next = await state();
          if (!active || (previous?.maximized === next.maximized && previous.fullscreen === next.fullscreen)) return;
          previous = next;
          callback(next);
        };
        const resize = () => void update().catch(report);
        window.addEventListener('resize', resize);
        return () => {
          active = false;
          window.removeEventListener('resize', resize);
        };
      },
    },
  };
  Object.defineProperty(window, 'bitchordDesktop', { value: api });

  // React's drag strips use Electron CSS. Only those strips can start a drag.
  window.addEventListener('mousedown', (event) => {
    if (event.button !== 0 || event.target.style?.webkitAppRegion !== 'drag') return;
    event.preventDefault();
    void control(event.detail === 2 ? 'maximize' : 'drag').catch(report);
  });

  // shared/src/bridge/protocol.ts v1. Never use message fields as command names.
  window.addEventListener('message', async ({ source, origin, data }) => {
    if (source !== window || origin !== location.origin ||
        data?.channel !== 'bitchord-bridge' || data.direction !== 'to-extension' ||
        typeof data.id !== 'string' || typeof data.method !== 'string') return;
    const envelope = { channel: data.channel, protocol: 1, direction: 'to-page', id: data.id };
    const send = (reply) => window.postMessage({ ...envelope, ...reply }, origin);
    const fail = (code, message) => send({ ok: false, error: { code, message } });
    if (data.protocol !== 1) return fail('protocol', 'Unsupported protocol version');
    if (data.method !== 'ping') return fail('unsupported', 'Unavailable in this development build');
    try {
      const version = await invoke('runtime_v1');
      send({ ok: true, result: { version, protocol: 1, browser: 'chromium', capabilities: [] } });
    } catch {
      fail('internal', 'Desktop runtime unavailable');
    }
  });
})();
