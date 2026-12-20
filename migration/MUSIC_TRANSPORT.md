# Music transport and playback

The 0.1 bridge returned a successful ping without yt. app/src/data/music/queries.ts then disabled every anonymous query while HomePage.tsx waited for data. The pinned app also uses direct fetch from playback/youtube/innertube.ts, ShakaPlayerAdapter.ts and Shaka's DASH fetch plugin. An IPC handshake alone cannot replace the Electron session.

Provide a Rust HTTPS client limited to the public session, read-only catalog and playback endpoints used by the pinned frontend. Do not accept cookies, arbitrary headers, credentials, redirections or signed-in requests. Limit parallel requests and bytes, preserve media range responses and expose service failures. Separate catalog startup from player initialization. Preserve the stock query keys, shelf mapping, player and queue. Do not weaken the desktop script policy or fabricate results when a provider refuses a request.

Test endpoint policy, captured shelves, native byte delivery and actual audio progression separately. Service access depends on location and account. Keep recorded fixtures outside the shipping frontend.
