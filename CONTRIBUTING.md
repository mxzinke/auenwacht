# Contributing to Auenwacht

Issues and pull requests are welcome in English or German. All text a player sees is German. Comments in the code are English, names in the code are German.

## Up and running

You need Linux or a Mac with Apple Silicon, a stable [Rust toolchain](https://rustup.rs) and [Godot 4.8](https://godotengine.org/download) (the standard build, no .NET).

```sh
git clone https://github.com/mxzinke/auenwacht && cd auenwacht/spiel
cargo build --release -p bild
mkdir -p godot/bin
cp target/release/libbild.so godot/bin/libauenwacht.so          # Mac: libbild.dylib → libauenwacht.dylib
GODOT=/path/to/godot godot/einlesen.sh                          # imports pictures, sounds and models once
/path/to/godot --path godot
```

`spiel/packen.sh` builds the packages for Mac, Linux and Windows. Before each release `spiel/werkzeug/fassung N` sets the version to 0.0.1-Build.N.

## Where things live

| Folder in `spiel/` | What it does |
| --- | --- |
| `regeln` | All rules: land, people, goods, houses, trade, fights. No pictures, no input. |
| `bild` | The game as Godot sees it: draws the state, takes clicks, sends orders, plays sounds. |
| `zimmerei` | Houses, castle, fences and carts, timber by timber, in the order they are built. |
| `landschaft` | Ground, trees, water, light, weather. |
| `bewegung` | Python that computes bodies and movements of people and animals. |
| `klangwerk` | Python that cuts the sounds and plays the music. |
| `godot` | The Godot project: shaders, pictures, imported files. |

[docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md) explains how they fit together, [docs/SPIELKONZEPT.md](docs/SPIELKONZEPT.md) what the game wants to be.

## Three rules that keep the game together

1. **Nothing is conjured.** Every good is always in exactly one place, and somebody carries it. A test counts them all.
2. **The rules decide.** The picture shows the state and sends orders. If it needs to know whether something is allowed, it asks.
3. **Same start, same orders, same game.** The rules have no clock and no chance of their own. A saved game continues exactly as if it had never been closed.

## Before you open a pull request

```sh
cargo fmt --all
cargo test --release -p regeln
cargo run --release -p regeln --example lauf -- 40 1     # forty days with a stand-in player
```

If something drawn changes, add a picture before and after. `./bild.sh out.png --tag 20 --stunde 17` takes one without a window; it needs Linux, `xvfb-run` and a Vulkan driver.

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
