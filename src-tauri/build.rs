fn main() {
    // Only renderer assets are bundled. Local config, cache and source stay off the webview.
    let root = std::path::Path::new("..");
    let dist = root.join("dist");
    std::fs::create_dir_all(&dist).expect("create web assets directory");
    for file in [
        "display.html",
        "display.js",
        "controls.html",
        "controls.js",
        "core.js",
        "board.js",
        "visuals.js",
    ] {
        println!("cargo:rerun-if-changed=../{file}");
        std::fs::copy(root.join(file), dist.join(file)).expect("copy renderer asset");
    }
    tauri_build::build();
}
