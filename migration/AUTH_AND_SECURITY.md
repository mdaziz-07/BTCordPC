# Trust boundaries

Restrict native IPC to local main content. Deny remote navigation and popup creation until windows.ts sign-in policy is ported. Never grant blanket filesystem, shell or network proxy permissions. Service work requires isolated sessions, OS-backed credential storage, redirect and resolved-address checks, and logout invalidation. Reassess provider terms before enabling undocumented interfaces. Never ship tokens in Vite variables. Require signed update verification before install.

The 0.2 release uses anonymous HTTPS with system trust, restricted host, path and method combinations, and disabled redirects. The fallback opens YouTube Music in the Windows default browser. Credentials stay in the browser. It accepts a validated video identifier or Home, never an arbitrary navigation URL. User media stays under the BitChord music folder and cannot be opened from the remote player.
