# Source audit and architecture

The reference gitlink pins [TeamBitChord/BitChord-PC main, desktop 1.11.0](https://github.com/TeamBitChord/BitChord-PC/tree/36bc8d4d158772dfaee53840d02e828d2913e8a2). Paths below are relative to reference/. The pin preserves all 494 tracked files including the pnpm 12.11.2 workspace, lyrics patch and 95 Vitest files plus an Automix self-test. Use `git -C reference ls-files` for the exact manifest. Keep upstream unmodified for comparisons.

| Area | Files | Execution boundary |
|---|---:|---|
| app |335|Vite bundles React, workers, models and DSP for the WebView. main.tsx constructs a browser router. config.ts and desktop.ts snapshot the preload at import.|
| desktop |56|main.ts serves assets and sets session rules. browserShim.ts hosts extension code. preload.ts exposes two independent transports. Only the Electron baseline needs Node and the Windows C++ module.|
| extension |33|lib/dispatch.ts dispatches protocol requests. Browser permissions, cookies and header rules need native replacements.|
| shared |9|bridge/client.ts tries external then relay ping. connect/protocol.ts is a separate phone protocol.|
| fixtures |39|Captured anonymous service responses plus karaoke vectors. The unplayable player response is intentional.|
| docs |9|Reference behavior and design notes. Actual code governs conflicts.|
| .github |2|checks.yml validates the workspace. desktop.yml packages Electron and requires deployment configuration for releases.|

## First increment

Build app/dist at the pinned revision. Embed it with Tauri 2 and initialize the local main window before React imports. Translate the original drag strips, window state and desktop settings through a narrow API. Use an isolated profile, default close-to-tray and a real restore/quit menu. Report only available capabilities at handshake. Keep Electron as a comparison target until the replacement passes behavioral checks. This is an initial subsystem audit. Individual service implementations still require caller and fixture review before porting.
