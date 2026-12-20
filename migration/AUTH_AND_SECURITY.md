# Trust boundaries

Restrict native IPC to local main content. Deny remote navigation and popup creation until windows.ts sign-in policy is ported. Never grant blanket filesystem, shell or network proxy permissions. Service work requires isolated sessions, OS-backed credential storage, redirect and resolved-address checks, and logout invalidation. Reassess provider terms before enabling undocumented interfaces. Never ship tokens in Vite variables. Require signed update verification before install.
