# Bridge v1

Preserve shared/src/bridge/protocol.ts and client.ts. Accept only the main page's own window and origin, channel bitchord-bridge and direction to-extension. Correlate to-page replies by id. Reject incompatible versions with protocol, missing methods with unsupported. Never forward arbitrary method names into native IPC. Push events use direction event and typed payloads.

|Dispatch family|Methods|Native boundary|
|---|---|---|
|ping|version, protocol, browser, capabilities|actual runtime availability|
|yt|fetch, authState, selectChannel, setConnected|scoped requests, isolated cookies and channel changes|
|addon|fetch, checkAuth, loadSources, saveSources|native credential storage and destination validation|
|lyrics|fetch, permissions, requestPermissions|per-origin user grants|
|spotify|authState, setConnected, signIn, playlists, tracks, playlist, searchTracks, canvas|login and paginated account client|
|discord|state, connect, disconnect, setEnabled, presence|authorized gateway and state events|

The original main.ts routes add-ons separately from extension/lib/dispatch.ts. Keep this separation. No desktop capability implies authorization for another.
