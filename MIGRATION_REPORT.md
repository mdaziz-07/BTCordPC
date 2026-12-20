# Windows music integration

Reference [36bc8d4](https://github.com/TeamBitChord/BitChord-PC/tree/36bc8d4d158772dfaee53840d02e828d2913e8a2) is the unmodified 1.11.0 desktop workspace. The [source audit](migration/SOURCE_INVENTORY.md) and [API mapping](migration/ELECTRON_API_INVENTORY.md) cover architecture and entry points. Detailed line-by-line service audits remain open.

The [matrix](migration/FEATURE_PARITY_MATRIX.md) identifies 22 groups. Seven are partially implemented and 15 have yet to start. No group meets full parity. The original [25 pages and fallback](migration/UI_PARITY_SPEC.md) are included through Vite. The smoke tests exercise Home, a local track and Settings → Desktop.

- Rust main.rs manages a restricted WebView2 window, native tray and versioned commands. settings.rs atomically saves closeToTray in the development profile.
- preload.js adapts original window controls and handles the [protocol v1 handshake](migration/BRIDGE_CONTRACT.md). It does not advertise unsupported services.
- React, TypeScript playback logic, workers, Web Audio DSP and associated assets remain upstream. The target executable does not launch Electron or Node. The original Windows C++ audio module is available only in the reference.
- Next gates include window and tray interaction tests, service and credential boundaries, data migration and side-by-side screenshots. The [known limitations](KNOWN_LIMITATIONS.md), [license review](LICENSE_AUDIT.md) and [platform scope](PLATFORM_SUPPORT.md) apply to all artifacts.

See [test results and build revision](TEST_RESULTS.md), [build instructions](BUILD_AND_RELEASE.md) and the [performance protocol](PERFORMANCE_COMPARISON.md).

## Music services in 0.2

The original interface stays in React. Rust music.rs implements restricted anonymous network transport. library.rs handles file discovery, path checks and seekable byte ranges. The frontend integration patch separates browsing from player startup, adds local songs to Home, and offers the service’s own player when a requested stream fails. See [transport design](migration/MUSIC_TRANSPORT.md). Remote service availability, playback coverage across recordings, accounts and physical audio hardware require further verification.
