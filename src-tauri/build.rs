fn main() {
    let commands = tauri_build::AppManifest::new().commands(&[
        "window_v1",
        "settings_v1",
        "runtime_v1",
        "stream_v1",
        "music_v1",
        "open_music_v1",
        "songs_v1",
        "song_exists_v1",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)).unwrap();
}
