# Feature parity matrix

All rows start at **Not Started** with no target parity evidence. See MIGRATION_STATUS.md for incremental results. Unless specified, test Windows x64 first, then macOS arm64/x64 and Linux x64. Paths relative to reference/. Each final column is a required check.

|UI and source entry|Input, behavior and persistent state|Dependency and replacement|Regression gate|
|---|---|---|---|
|Chrome, shell/WindowControls.tsx, FullScreenPlayer.tsx|clicks → maximize toggle, minimize, close and distinct OS fullscreen|main.ts BrowserWindow → Tauri main window|drag, toggle twice, Esc, resize|
|Settings Desktop, desktop/src/tray.ts|closeToTray defaults true, persists, hides to tray|Electron Tray → native tray|restore, quit, toggle, restart, popup controls|
|Sidebar, app/src/routes.tsx|path → lazy route, scroll and theme|reuse React router and web storage|all routes, back, reload, screenshots|
|Home/Search/Library, app/src/data/music|queries, continuation → shelves per account|extension/lib/ytFetch.ts → scoped client|fixture pages, switch channel, logout|
|Account, desktop/src/windows.ts|sign-in → cookie-backed selection|session → isolated login windows and vault|cancel, reconnect, disconnect|
|Player, playback/youtube/engine.ts|track → resolver, Shaka, history and recovery|session rules → controlled media transport|seek, fallback, video, restore|
|Up Next, playback/queue/timeline.ts|context, user and radio → ordered entries|retain TS, port playbackStore.ts|jump, repeat, previous, shuffle restoration|
|Playback settings, playback/equalPowerFade.ts|duration → deck gains|retain Web Audio|pause, seek, skip at midpoint|
|Automix, playback/automix/index.ts|audio → grid, mix, cached analysis|retain workers, ONNX, Web Audio|drift, handoff, fallback, cancellation|
|Karaoke, playback/karaoke/session.ts|attenuation → samples|retain worker/worklet|vectors, bypass and latency|
|Hidden bit-perfect, desktop/src/exclusiveAudio.ts|device and stream → output clock|Windows WASAPI C++ → verified native path|DAC removal, processing bypass|
|Add-ons, app/src/addons/upgrade.ts|ordered sources, recording and gain → stream|desktop/src/addons.ts → vault and request policy|96 kbps boundary, lossless, expiry, 15 s direct fallback|
|Downloads, playback/download.ts|quality → file, tags, lyrics and artwork|downloads.ts, mediaTags.ts → confined writes|cancel, offline replay, reveal, traversal|
|Lyrics panel, lyrics/repository.ts|provider order and offset → synced text|retain am-lyrics, port grants|LRC, TTML, seek, translation|
|Artwork, shell/MeshBackdrop.tsx|palette, Canvas, motion preference → background|retain React and caches|reduce motion, release resources|
|Spotify, app/src/data/spotify|library → matched playable items|dispatch.ts → scoped service|pagination and unmatched items|
|Discord, playback/discordPresence.ts|track and preferences → presence|extension/lib/discord.ts → compliant integration pending review|pause clears, reconnect|
|Connect, desktop/src/connect/manager.ts|discovery and pairing → queue transfer|Node sockets → Rust mDNS and link|Android pair, forget, reconnect|
|Listen Together, party/partySync.ts|invite and clock → shared queue|existing server and WebSocket|two clients, latency and restrictions|
|Updates, desktop/src/updates.ts|release → progress and install|signed updater required|reject tampering, cancel|
|Media controls, desktop/src/thumbar.ts|player state ↔ buttons|native toolbar and OS media session|Windows taskbar, background keys|
|Settings and resume, desktop/src/appPaths.ts|config and last position → restore|Node files → atomic native store|corrupt primary, newer fallback, account isolation|
