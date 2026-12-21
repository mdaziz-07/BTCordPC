// Runs before config.ts and desktop.ts snapshot the desktop API.
(() => {
  if (window !== window.top || location.origin !== 'https://tauri.localhost') return;
  const invoke = (command, args) => window.__TAURI__.core.invoke(command, args);
  const control = (action) => invoke('window_v1', { action });
  const report = (error) => console.error('BitChord window command failed', error);
  const state = () => control('state');

  // Only anonymous catalog, session bootstrap and media fetches use the
  // native client. Rust independently validates the URL, method and limits.
  const browserFetch = window.fetch;
  window.fetch = async (input, init) => {
    const url = new URL(input instanceof Request ? input.url : input, location.href);
    const media = url.hostname.endsWith('.googlevideo.com') && url.pathname === '/videoplayback';
    const catalog = ['www.youtube.com', 'music.youtube.com'].includes(url.hostname)
      && (url.pathname.startsWith('/youtubei/v1/') || url.pathname.startsWith('/s/player/')
        || ['/sw.js_data', '/iframe_api'].includes(url.pathname));
    if (!media && !catalog) return browserFetch.call(window, input, init);

    const request = new Request(input, init);
    const { signal, method } = request;
    signal.throwIfAborted();
    let body = null;
    if (request.body && media) {
      const bytes = new Uint8Array(await request.arrayBuffer());
      let binary = '';
      for (let i = 0; i < bytes.length; i += 8192) binary += String.fromCharCode(...bytes.subarray(i, i + 8192));
      body = btoa(binary);
    } else if (request.body) {
      body = await request.text();
    }
    signal.throwIfAborted();
    let abort;
    const cancelled = new Promise((_, reject) => {
      abort = () => reject(signal.reason);
      signal.addEventListener('abort', abort, { once: true });
    });
    try {
      const reply = await Promise.race([cancelled, invoke('music_v1', { request: {
        url: url.href, method, range: request.headers.get('range'), body,
      } })]);
      const empty = method === 'HEAD' || [204, 205, 304].includes(reply.status);
      const data = empty ? null : reply.binary ? Uint8Array.from(atob(reply.body), c => c.charCodeAt(0)) : reply.body;
      const response = new Response(data, { status: reply.status, headers: reply.headers });
      Object.defineProperty(response, 'url', { value: url.href });
      return response;
    } catch (error) {
      if (signal.aborted) throw signal.reason;
      throw new TypeError(String(error));
    } finally {
      signal.removeEventListener('abort', abort);
    }
  };

  const api = {
    platform: 'win32',
    stream: (videoId, preferOpus = true) => invoke('stream_v1', { videoId, preferOpus }),
    openMusic: (videoId = null) => invoke('open_music_v1', { videoId }),
    downloads: {
      localUrl: (name) => 'https://song.localhost/' + encodeURIComponent(name),
      list: () => invoke('songs_v1'),
      exists: (path) => invoke('song_exists_v1', { path }),
    },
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
      send({ ok: true, result: { version, protocol: 1, browser: 'chromium', capabilities: ['yt'] } });
    } catch {
      fail('internal', 'Desktop runtime unavailable');
    }
  });
})();
