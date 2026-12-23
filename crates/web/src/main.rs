//! Build-time helper only. Both halves of wasm-bindgen come from Cargo.lock.
//! No platform-dependent executable is downloaded by an npm install hook.
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Stdio};
use wasm_bindgen_cli_support::Bindgen;

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let engine = library(&root, "auenwacht-engine")?;
    let shader = library(&root, "auenwacht-shader")?;
    let output = root.join("src/wasm");
    std::fs::create_dir_all(&output)?;
    Bindgen::new()
        .input_path(engine)
        .out_name("engine")
        .web(true)?
        // Function names are a third of the module. Players download and
        // keep them for nothing, the release profile strips symbols anyway.
        .remove_name_section(true)
        .typescript(true)
        .omit_default_module_path(false)
        .generate(&output)?;
    // Three plain functions, no bindings needed.
    std::fs::copy(shader, output.join("shader.wasm"))?;
    Ok(())
}

/// Build a library for the browser and say where it lies.
fn library(root: &Path, package: &str) -> Result<String> {
    let build = Command::new(env!("CARGO"))
        .current_dir(root)
        .args([
            "build",
            "--locked",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--package",
            package,
            "--lib",
            "--message-format",
            "json-render-diagnostics",
        ])
        .stderr(Stdio::inherit())
        .output()
        .context("Cargo konnte die Werkstatt nicht öffnen.")?;
    ensure!(
        build.status.success(),
        "{package} konnte nicht gebaut werden."
    );

    // Ask Cargo for the actual path. This also handles CARGO_TARGET_DIR and
    // custom build directories without a second copy of the engine.
    let name = package.replace('-', "_");
    for line in build
        .stdout
        .split(|&byte| byte == b'\n')
        .filter(|l| !l.is_empty())
    {
        let message: Value = serde_json::from_slice(line)?;
        if message["reason"] == "compiler-artifact" && message["target"]["name"] == name.as_str() {
            let files = message["filenames"].as_array();
            let wasm = files.and_then(|files| {
                files
                    .iter()
                    .filter_map(Value::as_str)
                    .find(|f| f.ends_with(".wasm"))
            });
            if let Some(file) = wasm {
                return Ok(file.to_owned());
            }
        }
    }
    anyhow::bail!("{package} fehlt in der Webausgabe.")
}
