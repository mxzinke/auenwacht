//! Translate every `name.vert` with its `name.frag` in a folder and count.
use std::{collections::BTreeMap, fs, path::Path, time::Instant};
fn main() {
    let dir = std::env::args().nth(1).expect("folder");
    let out = std::env::args().nth(2);
    let (mut good, mut bad) = (0, BTreeMap::<String, Vec<String>>::new());
    let start = Instant::now();
    let mut names: Vec<_> = fs::read_dir(&dir)
        .expect("folder")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "vert"))
        .collect();
    names.sort();
    for p in names {
        let read = |p: &Path| fs::read_to_string(p).expect("text");
        let name = p.file_stem().expect("name").to_string_lossy().to_string();
        match auenwacht_shader::translate(&read(&p), &read(&p.with_extension("frag"))) {
            Ok(program) => {
                good += 1;
                if let Some(out) = &out {
                    let text = serde_json::to_string(&program).expect("json");
                    fs::write(Path::new(out).join(name + ".json"), text).expect("write");
                }
            }
            Err(e) => {
                let first = e
                    .lines()
                    .take(
                        std::env::var("LINES")
                            .ok()
                            .and_then(|n| n.parse().ok())
                            .unwrap_or(6),
                    )
                    .collect::<Vec<_>>()
                    .join("\n");
                bad.entry(first).or_default().push(name)
            }
        }
    }
    println!("{good} good in {:?}", start.elapsed());
    for (e, n) in bad {
        println!("--- {} × {}\n{e}", n.len(), n[0]);
    }
}
