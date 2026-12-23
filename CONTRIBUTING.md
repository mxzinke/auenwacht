# Contributing to Auenwacht

Thanks for looking behind the curtain. Issues and pull requests are welcome in English or German. All text a player sees is German. Code and code comments are English.

*Auf Deutsch geht es genauso. Fragen, Fehler und Vorschläge gern als Issue.*

## Up and running

You need Git, a stable [Rust toolchain](https://rustup.rs) (edition 2024), Node.js 24 and a browser with WebGPU (Chrome or Edge, Safari 26, a recent Firefox).

```sh
git clone https://github.com/mxzinke/auenwacht && cd auenwacht
rustup target add wasm32-unknown-unknown
npm ci
npm run dev
```

Open the printed address and the valley is there. After a change in `src/`, the page reloads on its own. After a change in `crates/engine`, run `npm run wasm` once more.

The desktop app is a small Electron shell around the same build; `npm run desktop` opens `dist/` in it. Packaging and releases are described in [docs/AUSGABEN.md](docs/AUSGABEN.md). Most changes never need it, because browser and desktop share all of their code.

## Where things live

| Folder | What it does |
| --- | --- |
| `crates/engine` | All rules: economy, paths, battles, feuds, weather. No pictures, no input. |
| `crates/lan` | The small server for duels in a home network. |
| `crates/shader` | Turns the GLSL of the materials into WGSL, in the browser. |
| `crates/web` | Builds the WebAssembly package into `src/wasm`. |
| `src/gpu` | The WebGPU renderer: buffers, textures, pipelines, passes. |
| `src/world` | Everything drawn: terrain, houses, people, light, water. |
| `src/ui` | Panels, letters, maps and the steward's words. |
| `src/folk` | The people you can click on, and their lines. |
| `src/app.ts` | Ties the three together: input, commands, saving. |
| `desktop` | The Electron window, save files, the local host and updates. |
| `tests` | Playwright tests that play the built game. |
| `scripts` | Pictures, measurements, sound, models and packaging. |

[docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md) explains how a click becomes a house, and which file to open for what.

## Three rules that keep the game together

1. **The engine decides.** The client only shows state and sends commands. If the screen needs to know whether something is allowed, ask the engine (`forecast`, `survey`) instead of copying the rule to TypeScript.
2. **The same commands give the same game.** The simulation has no clock and no random numbers of its own. Two machines that apply the same commands must end up with an identical save.
3. **Old saves keep working.** New fields in the state get `#[serde(default)]`. A value from a save file is checked in `Game::restore` before it is trusted.

## Before you open a pull request

Run what fits your change. The first block takes a few minutes.

```sh
npm run format && cargo fmt --all
npm run check
cargo test --release -p auenwacht-engine
```

| You changed | Also run |
| --- | --- |
| rules or balance | `cargo test --release -p auenwacht-engine --test balance table -- --ignored --nocapture` prints how a sensible player fares over 90 minutes |
| panels or controls | `npm run build && npx playwright test tests/realm.spec.ts` |
| anything drawn | `npx playwright test tests/render.spec.ts` and a picture before and after |
| duels or the server | `scripts/test-duel.sh` (Linux) |

The full run is `npm run build && npm run test:web`. The first time it needs `npx playwright install chromium`. On a slow machine, `PATIENCE=4` stretches the time limits.

Pictures of fixed views come from the studio, while `npm run dev -- --port 5201` is running:

```sh
node scripts/studio.mjs /tmp/before- village market winter
```

Frame times matter as much as looks. The game has to stay smooth on an old laptop with integrated graphics. The current numbers and how to take your own are in [docs/LEISTUNG.md](docs/LEISTUNG.md).

## Good places to start

* **A line for a villager.** They live in [src/folk/lines.json](src/folk/lines.json) and [src/folk](src/folk). Dry humour, one or two short sentences, a word nobody has to look up.
* **A verdict for the court.** `CASES` in [court.rs](crates/engine/src/realm/court.rs): two answers, both defensible, both with a price.
* **A prop for a yard.** Small models are built from code in [src/world/props.ts](src/world/props.ts).
* **A performance report** from hardware we don't have. The game has a button for it under *Einstellungen → Bild messen*.

Issues marked [good first issue](https://github.com/mxzinke/auenwacht/issues?q=is%3Aopen+label%3A%22good+first+issue%22) are small and self-contained. For anything larger, open an issue first, so nobody builds a castle on somebody else's plot.

## Style

* Prettier and rustfmt settle all questions of layout.
* Comments say why, not what. One or two lines are enough.
* Little text on screen: a symbol, a number or a bar first, a sentence only on demand.
* The look is painted realism. No bare plastic colours, no floating or clipping parts.
* New pictures, sounds and models need a source and a free licence. Add them to [docs/ASSETS.md](docs/ASSETS.md).

By contributing you agree that your work is published under the [MIT licence](LICENSE).
