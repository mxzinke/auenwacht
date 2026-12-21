//! Baut die Bibliothek neu, sobald sich die gebündelte Webseite ändert.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../dist");
}
