# BitChord PC · Windows development build

This is the first Windows x64 Tauri 2 build of [BitChord PC](https://github.com/TeamBitChord/BitChord-PC). It embeds the pinned React interface. It is an early shell for testing desktop navigation and window behavior. **Music playback, login, downloads and service integrations are not ready.** Keep your existing app installed.

## Download without installing Rust

1. Open [Windows development build](https://github.com/mdaziz-07/BTCordPC/actions/workflows/windows.yml) and select a successful run containing the **windows** job.
2. Under **Artifacts**, download **BitChord-Dev-Windows-x64** for the standalone executable or **BitChord-Dev-Installer-x64** for the NSIS installer. Extract the ZIP before running. The intermediate react-dist artifact is for CI only.
3. Windows needs the Microsoft Edge WebView2 Runtime. These development builds are unsigned. Verify the repository, run and artifact digest before testing.

For a fresh build, select **Run workflow** on main. GitHub installs all build tools on hosted runners. No Rust, Node, Electron or compiler installation is required on the user's PC.

## Try the shell

Open Settings → Desktop. With **Keep in System Tray When Closed** enabled, closing hides the window. Use the tray menu to restore or quit. The preference is stored in a development profile. No Electron profile import runs.

See [build details](BUILD_AND_RELEASE.md), [test results](TEST_RESULTS.md), [limitations](KNOWN_LIMITATIONS.md) and the [migration report](MIGRATION_REPORT.md). The upstream git submodule is pinned. To inspect its source locally use `git submodule update --init reference`.
