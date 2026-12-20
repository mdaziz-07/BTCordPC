# Feature parity matrix

Seven groups are partially implemented. The other 15 await migration. Zero rows have passed the full parity gate. See MIGRATION_STATUS.md for incremental results. Unless specified, test Windows x64 first, then macOS arm64/x64 and Linux x64. Paths relative to reference/. The regression gates are required checks.

|UI and source entry|Input, behavior and persistent state|Dependency and replacement|Regression gate| State |
|---|---|---|---| --- |
|Chrome, shell/WindowControls.tsx, FullScreenPlayer.tsx|clicks → maximize toggle, minimize, close and distinct OS fullscreen|main.ts BrowserWindow → Tauri main window|drag, toggle twice, Esc, resize| Partially Implemented |
|Settings Desktop, desktop/src/tray.ts|closeToTray defaults true, persists, hides to tray|Electron Tray → native tray|restore, quit, toggle, restart, popup controls| Partially Implemented |
|Sidebar, app/src/routes.tsx|path → lazy route, scroll and theme|reuse React router and web storage|all routes, back, reload, screenshots| Partially Implemented |
|Home/Search/Library, app/src/data/music|queries, continuation → shelves per account|extension/lib/ytFetch.ts → scoped client|fixture pages, switch channel, logout| Partially Implemented |
|Account, desktop/src/windows.ts|sign-in → cookie-backed selection|session → isolated login windows and vault|cancel, reconnect, disconnect| Not Started |
|Player, playback/youtube/engine.ts|track → resolver, Shaka, history and recovery|session rules → controlled media transport|seek, fallback, video, restore| Partially Implemented |
|Up Next, playback/queue/timeline.ts|context, user and radio → ordered entries|retain TS, port playbackStore.ts|jump, repeat, previous, shuffle restoration| Not Started |
|Playback settings, playback/equalPowerFade.ts|duration → deck gains|retain Web Audio|pause, seek, skip at midpoint| Not Started |
|Automix, playback/automix/index.ts|audio → grid, mix, cached analysis|retain workers, ONNX, Web Audio|drift, handoff, fallback, cancellation| Not Started |
|Karaoke, playback/karaoke/session.ts|attenuation → samples|retain worker/worklet|vectors, bypass and latency| Not Started |
|Hidden bit-perfect, desktop/src/exclusiveAudio.ts|device and stream → output clock|Windows WASAPI C++ → verified native path|DAC removal, processing bypass| Not Started |
|Add-ons, app/src/addons/upgrade.ts|ordered sources, recording and gain → stream|desktop/src/addons.ts → vault and request policy|96 kbps boundary, lossless, expiry, 15 s direct fallback| Not Started |
|Downloads, playback/download.ts|quality → file, tags, lyrics and artwork|downloads.ts, mediaTags.ts → confined writes|cancel, offline replay, reveal, traversal| Partially Implemented |
|Lyrics panel, lyrics/repository.ts|provider order and offset → synced text|retain am-lyrics, port grants|LRC, TTML, seek, translation| Not Started |
|Artwork, shell/MeshBackdrop.tsx|palette, Canvas, motion preference → background|retain React and caches|reduce motion, release resources| Not Started |
|Spotify, app/src/data/spotify|library → matched playable items|dispatch.ts → scoped service|pagination and unmatched items| Not Started |
|Discord, playback/discordPresence.ts|track and preferences → presence|extension/lib/discord.ts → compliant integration pending review|pause clears, reconnect| Not Started |
|Connect, desktop/src/connect/manager.ts|discovery and pairing → queue transfer|Node sockets → Rust mDNS and link|Android pair, forget, reconnect| Not Started |
|Listen Together, party/partySync.ts|invite and clock → shared queue|existing server and WebSocket|two clients, latency and restrictions| Not Started |
|Updates, desktop/src/updates.ts|release → progress and install|signed updater required|reject tampering, cancel| Not Started |
|Media controls, desktop/src/thumbar.ts|player state ↔ buttons|native toolbar and OS media session|Windows taskbar, background keys| Not Started |
|Settings and resume, desktop/src/appPaths.ts|config and last position → restore|Node files → atomic native store|corrupt primary, newer fallback, account isolation| Partially Implemented |
