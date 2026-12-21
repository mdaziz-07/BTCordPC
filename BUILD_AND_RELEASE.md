# Building on GitHub

[windows.yml](.github/workflows/windows.yml) runs on pushes to main, pull requests and manual dispatch. It needs read access to the repository and public dependency registries. The release job alone receives contents write access to publish a Windows prerelease on main.

1. Ubuntu checks out the gitlink, installs Node 24 and the pinned pnpm version, performs a frozen install, applies patches/desktop-music.patch inside reference/ and runs the upstream type checks and tests. Vite builds the React workspace once. A browser test checks the recorded Home response and actual PCM playback.
2. The workflow passes app/dist to the Windows runner. It runs npm ci from the root lockfile, tests the initialization script, installs stable Rust and rustfmt, checks formatting and executes the Rust tests in release mode using Cargo.lock.
3. Tauri embeds those assets and creates the executable and NSIS package. The runner launches the executable with a process-specific WebView2 debugging flag. Playwright connects on loopback, checks the Home redirect, opens Desktop settings and reads native state and verifies play and pause of a temporary WAV via the scanned Music folder. The flag is absent in normal launches.
4. Successful Windows runs upload separate ZIP artifacts for the executable and installer. GitHub retains them according to repository policy. Rebuild if they expire. The gated release job unpacks the NSIS artifact, checks for one nonempty executable, and attaches it and its checksum to a commit-specific prerelease.
5. A separate Windows runner downloads the published installer and checksum, verifies the digest, installs silently and runs the WebView2 test against the installed application. Live streaming failures appear as warnings.

The upstream Vite config requires VITE_PARTY_SERVER_URL. For development CI we use the upstream checks.yml reserved example address unless the repository variable of the same name is set. No private values belong there. A working endpoint and compatibility tests are required for Listen Together. Add-on verification needs a separate native service configuration in a future phase.

## Release gates

Development prereleases are unsigned. No automatic update or production release job is enabled. Before distributing a release, review licenses and model rights, provide corresponding source and notices, establish signing and update verification, complete migration and platform tests, and validate installation, upgrades and uninstall on clean machines.
