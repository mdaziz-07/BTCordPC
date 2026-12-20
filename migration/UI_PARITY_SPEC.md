# UI baseline

app/src/pageRegistry.tsx registers 25 lazy pages and a wildcard. routes.tsx replaces / with /home. Retain original skeletons, desktop gates, keyboard shortcuts, DM Sans, sidebar, tint, player, dialogs and CSS. Compare at 1280×820 and 760×560 logical pixels at equal DPI, theme, account, media and animation phase. Capture light, dark, system, reduced motion, focus, hover, collapsed sidebar and fullscreen. Mask only documented varying media rectangles. Require ≥98% of unmasked pixels within 8 channel values of the reference and review geometry, glyphs and motion separately. No baseline captures yet.

## Registered routes

All entries are from the pinned pageRegistry.tsx. The fallback is listed last. A route registration alone supplies no visual evidence.

|Path|Component under app/src/pages|Loading state|
|---|---|---|
|`/home`|HomePage.tsx|HomeSkeleton|
|`/new`|NewPage.tsx|NewSkeleton|
|`/search`|SearchPage.tsx|SearchSkeleton|
|`/album/:id`|AlbumPage.tsx|AlbumSkeleton|
|`/artist/:id`|ArtistPage.tsx|ArtistSkeleton|
|`/playlist/:id`|PlaylistPage.tsx|PlaylistSkeleton|
|`/browse/:id`|BrowsePage.tsx|PlainSkeleton|
|`/library/:section`|LibraryPage.tsx|PlainSkeleton|
|`/downloads`|DownloadsPage.tsx|AlbumSkeleton|
|`/spotify`|SpotifyPage.tsx|PlainSkeleton|
|`/spotify/playlist/:id`|SpotifyPlaylistPage.tsx|PlaylistSkeleton|
|`/settings`|SettingsPage.tsx|PlainSkeleton|
|`/settings/account`|AccountSettingsPage.tsx|PlainSkeleton|
|`/settings/downloads`|DownloadsSettingsPage.tsx|PlainSkeleton|
|`/settings/playback`|PlaybackSettingsPage.tsx|PlainSkeleton|
|`/settings/content`|ContentSettingsPage.tsx|PlainSkeleton|
|`/settings/appearance`|AppearanceSettingsPage.tsx|PlainSkeleton|
|`/settings/desktop`|DesktopSettingsPage.tsx|PlainSkeleton|
|`/settings/addons`|AddonsPage.tsx|PlainSkeleton|
|`/settings/discord`|DiscordSettingsPage.tsx|PlainSkeleton|
|`/settings/connect`|ConnectSettingsPage.tsx|PlainSkeleton|
|`/settings/listen-together`|ListenTogetherPage.tsx|PlainSkeleton|
|`/invite/:code`|ListenTogetherPage.tsx|PlainSkeleton|
|`/extension`|ExtensionPage.tsx|PlainSkeleton|
|`/debug`|DebugPage.tsx|PlainSkeleton|
|`*`|NotFoundPage.tsx|PlainSkeleton|
