# Migration status

|Phase|State|Evidence and next gate|
|---|---|---|
|0 Audit|Partially Implemented|494 files pinned, 25 routes and fallback indexed, 22 subsystem groups mapped. Finish service-by-service review, fixture coverage and baseline screenshots.|
|1 Rust shell|Partially Implemented|Original app/dist, native window and tray lifecycle. Check visual behavior, focus, fullscreen, multi-monitor bounds and WebView2 on physical PCs.|
|2 IPC|Partially Implemented|settings_v1, window_v1 and runtime_v1 restricted to main. Only closeToTray is persisted. Bridge ping returns runtime version and zero service capabilities. Test remaining calls and events against the reference.|
|3–8 Services through release|Not Started|No privileged service parity, real playback verification, import or production signing yet.|

The original React, CSS, router, processing workers and tests remain in the submodule. Only the Windows replacement shell builds here. Keep the original desktop implementation available for golden tests.
