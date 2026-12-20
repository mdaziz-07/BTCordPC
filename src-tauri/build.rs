fn main() {
    let commands =
        tauri_build::AppManifest::new().commands(&["window_v1", "settings_v1", "runtime_v1"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)).unwrap();
}
