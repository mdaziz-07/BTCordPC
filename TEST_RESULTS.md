# Verification record

## Pinned baseline

- All four workspace type checks passed. The frozen pnpm install and app build succeeded. The Electron main process, preload and tray bundles also built in Linux.
- 553 Vitest tests passed across 95 files in the cloud checkout. This includes 491 app, 58 Electron desktop and 4 shared tests. The extension has no separate test script. Initial Electron download failure was resolved using the environment proxy and system certificate store. A background YouTube DNS failure was logged during the successful suite. These results provide no live service evidence.
- The [initial frontend CI run](https://github.com/mdaziz-07/BTCordPC/actions/runs/50658387279) passed with the upstream development server URL fallback.

## Migration checks

- Four Node tests cover the local origin and frame guard, shared handshake shape, malformed and unsupported calls, native command translation and listener cleanup.
- Windows MSVC target cargo check with tests and custom-protocol passed on the Linux build machine. Rustfmt passed.
- An isolated Chromium test with a test-only IPC harness verified the pinned selectors and navigation to Desktop settings. This is independent of the native WebView2 smoke test.

## Outstanding

No physical Windows 10 or 11 PC, audio device, paired phone, login, media session, installer lifecycle or signed update was tested. No screenshot equivalence or measured performance gain is claimed.

## Windows build a2734e7

[Run 50658755293](https://github.com/mdaziz-07/BTCordPC/actions/runs/50658755293) built commit `a2734e701b121a7698fb5f06b49c831a348752f8` on Windows Server 2022. The four Rust tests cover navigation origin policy, fullscreen payloads, tray preference replacement and invalid settings data. The runner passed the Rust suite, generated NSIS and launched the standalone executable. Playwright connected to the real WebView2 process and verified the Home redirect, maximize button, Settings → Desktop navigation, default close-to-tray preference and native fullscreen state.

GitHub reported these SHA-256 digests for the uploaded ZIP archives. Sign in to GitHub to download them. Artifact links expire per repository retention policy.

|Artifact|Archive bytes|SHA-256|
|---|---:|---|
|[Standalone](https://github.com/mdaziz-07/BTCordPC/actions/runs/50658755293/artifacts/17379820875)|29,861,855|`ba06bf82512e8a1a9b2f5e6655abad9116c1a0b14aec6ceb061092d1131bcc84`|
|[NSIS installer](https://github.com/mdaziz-07/BTCordPC/actions/runs/50658755293/artifacts/17379741748)|29,387,357|`fa50bdc24dfb292168083e597a55b76945071bf4f5179871c3f0d816a5769a62`|

## 0.2 music regression checks

The patched frontend passed the upstream type checks, 553 Vitest cases and production Vite build. Seven bridge tests cover handshake, origin isolation, request forwarding, error status, range bytes and cancellation. A separate Chromium test returned 17 items from the pinned anonymous Home capture while the player bootstrap was deliberately unavailable. Clicking a generated PCM track in the Home Downloads shelf advanced the real media clock and pause stopped it. The capture and temporary WAV are test inputs only.

Online service requests were blocked in the Linux workspace. The Windows workflow reports live catalog availability separately from deterministic test results. A successful installer build does not prove every online recording is playable.

[Windows run 50661847274](https://github.com/mdaziz-07/BTCordPC/actions/runs/50661847274) reported 20 live Home shelf items and passed native song discovery, WebView2 audio progression and pause. Its release step rejected the installer archive. The workflow now moves any restored bundle outside the output directory and stages exactly one fresh setup executable before cache save and upload.

[Run 50662536552](https://github.com/mdaziz-07/BTCordPC/actions/runs/50662536552) published build 4.1. Its downloaded installer matched the SHA-256 file. Windows reported 20 live items, without a confirmed playable song row. The pinned anonymous Home capture also contains only playlists. The updated UI loads the first playlist with the normal playlist query and displays its tracks above those collections. The revised controlled test rendered 17 song rows, played and paused the WAV, then exercised the refusal path for an online item while the player service was deliberately unavailable.

[Installed build 5.1](https://github.com/mdaziz-07/BTCordPC/actions/runs/50663807590) loaded live Home content and played the local WAV. The selected online track returned LOGIN_REQUIRED. A successful HTTP request alone does not verify online playback.
