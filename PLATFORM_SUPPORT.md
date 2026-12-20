# Platform support

|Platform|Current scope|Required follow-up|
|---|---|---|
|Windows x64|GitHub hosted Windows Server 2022 build, WebView2, NSIS|Clean Windows 10/11 installs, DPI, tray, media controls, DAC and uninstall|
|macOS x64 and arm64|Not Started|WKWebView origin policy, traffic lights, menu bar, Keychain and signing|
|Linux x64|Not Started|WebKitGTK origin and codec support, X11 and Wayland, tray, AppImage and deb|

The current bootstrap and navigation allowlist explicitly target Windows WebView2. Other targets require their own validated origins and platform adapters.
