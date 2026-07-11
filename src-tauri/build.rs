fn main() {
    // Only run tauri_build when the tauri-app feature is enabled
    if std::env::var("CARGO_FEATURE_TAURI_APP").is_ok() {
        tauri_build::build();
    }
}
