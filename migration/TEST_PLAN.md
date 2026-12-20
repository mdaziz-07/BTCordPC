# Acceptance sequence

1. Check the pinned workspace with frozen pnpm install, typecheck and all upstream Vitest suites. Keep service fixtures anonymous.
2. Test protocol origin, version, correlation, unsupported calls and cleanup. Test Rust settings persistence, invalid data and window policy. Build on Windows and smoke test the embedded React app.
3. Compare Electron and Tauri on identical machines using UI_PARITY_SPEC.md. Record screenshots, logs without credentials, cold launch to first usable frame, idle RSS/CPU, package bytes and audio underruns.
4. Exercise every matrix row, including negative and offline cases, with disposable accounts and copied data. Record expected and actual results, revision and OS. Require license, security, signing and installer review before shipping.
