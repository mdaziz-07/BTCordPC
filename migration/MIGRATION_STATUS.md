# Migration status

|Phase|State|Evidence and next gate|
|---|---|---|
|0 Audit|Partially Implemented|494 files pinned, 25 routes and fallback indexed, 22 subsystem groups mapped. Finish service-by-service review, fixture coverage and baseline screenshots.|
|1 Rust shell|Partially Implemented|Original app/dist, native window and tray lifecycle. Check visual behavior, focus, fullscreen, multi-monitor bounds and WebView2 on physical PCs.|
|2 IPC|Partially Implemented|settings_v1, window_v1 and runtime_v1 restricted to main. Only closeToTray is persisted. Bridge ping reports the runtime version and yt for anonymous browsing and playback transport. No signed-in capability is advertised. Test remaining calls and events against the reference.|
|3 Services|Partially Implemented|music_v1 handles read-only catalog and media requests. No integrated account or credential support.|
|4 Playback|Partially Implemented|The upstream player can use the native transport and local files. Streaming depends on the provider and WebView support.|
|5–6 Advanced audio and integrations|Not Started|Reference code retained for comparison.|
|7 Desktop and downloads|Partially Implemented|Read-only song discovery and range requests. No writes, deletion or import.|
|8 Release|Partially Implemented|The main workflow publishes an unsigned NSIS prerelease after successful tests. Signing and production acceptance remain open.|

The original React, CSS, router, processing workers and tests remain in the submodule. The Windows workflow applies patches/desktop-music.patch before compilation. Keep the original desktop implementation available for golden tests.
