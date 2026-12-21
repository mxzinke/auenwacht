fn main() {
    // cargo-portable 0.9.1's small cross-SDK omits OSAKit. The updater
    // uses two public error constants via objc2-osa-kit. This text-only
    // import description is never copied into the app. A Mac uses its SDK.
    println!("cargo:rerun-if-env-changed=AUENWACHT_PORTABLE");
    if std::env::var_os("AUENWACHT_PORTABLE").is_some()
        && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && !cfg!(target_os = "macos")
    {
        println!("cargo:rerun-if-changed=../scripts/portable/OSAKit.framework/OSAKit.tbd");
        println!(
            "cargo:rustc-link-search=framework={}/../scripts/portable",
            env!("CARGO_MANIFEST_DIR")
        );
    }
    tauri_build::build()
}
