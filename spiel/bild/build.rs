fn main() {
    // The tools (src/live.rs) are only in the quick build, never in the one that is delivered.
    println!("cargo:rustc-check-cfg=cfg(werkzeug)");
    if std::env::var("OUT_DIR").is_ok_and(|o| o.split('/').any(|t| t == "schnell")) {
        println!("cargo:rustc-cfg=werkzeug");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/libauenwacht.dylib");
    }
}
