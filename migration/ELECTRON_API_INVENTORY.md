# Preload migration map

desktop/src/preload.ts → main.ts (main frame and origin guard) → service. Consumers under app/src. Subscription methods return cleanup functions. These are design targets, not claims of support.

|bitchordDesktop members|Caller or consumer|Target|
|---|---|---|
|platform, deviceHeading|desktop.ts|OS identity and log heading|
|settings.get/set|DesktopSettingsPage, desktop.ts|typed patch store and tray synchronization|
|paths.root|desktop.ts|Music root resolver|
|downloads.save/saveLyrics/readLyrics/saveAnimatedArt/findAnimatedArt/exists/list/remove/reveal|playback/download.ts, DownloadsPage|validated paths, sidecar lookup and atomic writes|
|config.get/set|desktopConfigSync.ts|section merge with fallback file|
|playback.get/set/saveNow|desktopPlaybackSync.ts|account-aware checkpoint and shutdown flush|
|playback.updateThumbar/onThumbarAction/updateTray/onTrayAction/onTrayRpc/sendTrayRpcResult|shell player and desktop playback sync|state snapshots, actions and correlated playlist replies|
|connect.snapshot/set/pair/cancelPairing/forget/rescan/send/onEvent|connect/session.ts|native discovery, link and events|
|updates.snapshot/check/download/cancel/install/openRelease/notes/onChange|shell/UpdateDialog.tsx|signed release state machine|
|windowControls.minimize/maximize/close/setVisible|WindowControls.tsx|native commands, macOS traffic light visibility|
|window.state/setFullScreen/onStateChange|FullScreenPlayer.tsx, WindowControls.tsx|query, set and observe both flags|
|openExternal|desktop links|windows.ts scheme checks and separate auth windows|
|exclusiveAudio.supported/capabilities/listDevices/state/start/pause/resume/seek/stop/onStateChange|playback/exclusiveTransport.ts|Windows only, hidden, verify physical output|
