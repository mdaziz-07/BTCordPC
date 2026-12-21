# Windows development limitations

- The online catalog is anonymous. Provider changes, network policy, sign-in requirements, geography and rights restrictions may prevent live requests or streaming. Only selected read-only endpoints are supported. The desktop does not grant arbitrary proxies or permission to evaluate remote scripts. Embedded playback requires YouTube to allow the video. Advanced mixing and audio processing are limited to the original deck. The separate YouTube Music window has its own controls and does not sync the queue.
- The Rust library service reads files under Music/BitChord/songs. It does not yet write or delete downloads, read tag art or migrate Electron profiles. Filenames supply title and artist. Format support depends on the WebView runtime. Full non-range requests above 64 MiB are refused.
- Integrated login, Spotify, Discord, authenticated add-ons, full lyric provider support, Connect, Listen Together, hardware audio and signed updates are incomplete.
- The tray offers Open and Quit. The media popup, taskbar controls, first-close notification, physical hardware tests and installer lifecycle tests remain open.
- The original frontend, DSP, workers and ONNX assets remain. macOS, Linux, screenshot equivalence, license review and production signing remain open.
