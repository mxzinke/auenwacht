# Contributing to Auenwacht

Issues and pull requests are welcome in English or German. All text a player sees is German. Use German names and English comments in Rust.

## Up and running

Use stable [Rust](https://rustup.rs) and the standard [Godot 4.8 editor](https://godotengine.org/download). From the repository root, set `GODOT` to the absolute path of the executable. On macOS this is usually `/Applications/Godot.app/Contents/MacOS/Godot`.

```sh
cd spiel
export GODOT=/path/to/godot
cargo build --release -p bild
mkdir -p godot/bin
out="${CARGO_TARGET_DIR:-target}/release"
case "$(uname -s)" in
  Linux) cp "$out/libbild.so" godot/bin/libauenwacht.so ;;
  Darwin) cp "$out/libbild.dylib" godot/bin/libauenwacht.dylib ;;
esac
"$GODOT" --headless --path godot --import
"$GODOT" --path godot
```

These instructions cover Linux x86_64 and Apple Silicon Macs. On Linux you can use `godot/einlesen.sh` for the import step. It also enables mipmaps for selected textures and imports them again. After changing Rust code, rebuild and copy the library again.

## Where things live

The [documentation index](docs/README.md) links to the [architecture guide](docs/ARCHITEKTUR.md), the [current rules](docs/HEUTE-IM-SPIEL.md), [plans](docs/SPIELLOGIK.md) and the [development tools](spiel/WERKZEUGE.md).

## Three rules that keep the game together

1. **Nothing is conjured.** Every good is always in exactly one place, and somebody carries it. The balance checks account for production and consumption.
2. **The rules decide.** The picture shows the state and sends orders. If it needs to know whether something is allowed, it asks.
3. **Same start, same orders, same game.** Keep the simulation deterministic. Use the game’s seeded random generator and test that loading a save preserves the outcome.

## Before you open a pull request

```sh
cargo fmt --all --check
python3 lizenzen.py pruefen
cargo test --release -p regeln
cargo test --release -p bild --lib
cargo run --release -p regeln --example lauf -- 40 1     # forty days with a stand-in player
```

See the [workflow](.github/workflows/pruefen.yml) for the separate building and landscape tests.

If something drawn changes, add a picture before and after. `./bild.sh "$PWD/out.png" --stand "$PWD/godot/titel.json" --stunde 17` takes one without a window. It needs Linux, `xvfb-run` and a Vulkan driver.

## Good places to start

* **A line for a villager** in [texte.rs](spiel/bild/src/texte.rs). Dry humour, one short sentence, a word nobody has to look up.
* **A prop for a yard** in [zier.rs](spiel/zimmerei/src/zier.rs).
* **A report** from hardware we don't have.

## Style

* rustfmt settles the layout. Comments say why, not what.
* Little text on screen: a symbol, a number or a bar first, a sentence only on demand.
* The look is drawn, warm and detailed. No bare plastic colours, nothing that floats or pokes through.
* New pictures, sounds and models need a source and a free licence. Add them to [docs/ASSETS.md](docs/ASSETS.md).

By contributing you agree that your work is published under the [MIT licence](LICENSE).
