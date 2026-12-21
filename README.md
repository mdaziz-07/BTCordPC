# BitChord PC · Windows x64

[Download the Windows setup.exe from Releases](https://github.com/mdaziz-07/BTCordPC/releases). Choose the newest development build. No Rust, Node or Electron installation is needed. Windows requires the Microsoft Edge WebView2 Runtime. The installer is unsigned. Compare its SHA-256 with the adjacent checksum before running.

## Music

- Home requests live, anonymous YouTube Music shelves. When the first page only offers collections, Home also shows tracks from its first recommended playlist. New, artist pages, playlists and search use the same native transport. Availability depends on the service, location and network.
- Click a song to play audio directly inside BitChord. The Rust backend resolves unciphered audio streams using the anonymous `VISIONOS` InnerTube client (preferring Opus in WebM with AAC fallback, matching BitChord-PC-Custom) and streams byte ranges through `stream://` (`https://stream.localhost/`) with automatic HTTP 403 URL refresh. Tracks that require sign-in (such as age-restricted or Premium-only releases) still offer a separate YouTube Music window action.
- The Home and Downloads pages also discover existing files in the Windows Music folder under `BitChord\songs`. Use `Artist - Title.mp3` naming for artist and title display. Files are read in place. Playback depends on WebView2 codec support.
- Settings → Desktop controls whether closing hides the app to the tray. The tray menu restores or quits BitChord.

The Rust Tauri backend handles the network policy, catalog and media transport, local music discovery and byte ranges, settings, tray and window lifecycle. The pinned [BitChord PC](https://github.com/TeamBitChord/BitChord-PC) React UI, TypeScript player, Web Audio and workers are retained. See [limitations](KNOWN_LIMITATIONS.md).

## Build without installing Rust

On [Windows development build](https://github.com/mdaziz-07/BTCordPC/actions/workflows/windows.yml), select **Run workflow** on main. Successful main builds publish a prerelease with the setup executable and checksum. Pull requests only build and test. The standalone executable is also retained as an Actions artifact.

See [build details](BUILD_AND_RELEASE.md), [test results](TEST_RESULTS.md), and the [migration report](MIGRATION_REPORT.md). The reference gitlink is pinned. Use `git submodule update --init reference` to inspect it.
