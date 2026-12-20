# Limitations of the Windows development shell

- The original menus and pages can render before their services exist. The bridge negotiates version 1 and advertises no music service capabilities. Calls to unavailable services return unsupported. Home can remain on its loading skeleton because useYouTubeReady requires yt before making the first request. Settings is accessible from the sidebar.
- YouTube Music, authenticated requests, Spotify, Discord, add-ons, lyrics providers, streaming, downloads, Connect and Listen Together lack verified native replacements. Do not enter credentials or rely on this build for playback.
- Remote navigation and popups are blocked. Login windows, external browser routing and service-specific request policies still need a secure implementation.
- The tray has Open and Quit. The media popup, taskbar, hardware keys and first-close notification remain pending. Windows-only exclusive audio stays hidden and unimplemented.
- Only the tray preference has a native store. There is no Electron data import, signed updater, platform installer validation or macOS/Linux build yet.
- The original DSP, workers and ONNX assets remain in the frontend. Hardware output, WebView codecs, cache migration, animations, typography and screenshot parity require separate validation.
