# Wie Auenwacht gebaut ist

## Ab 0.7: Godot und Rust (entschieden am 24.12.2026)

```
spiel/regeln    Rust ohne Bild: Tal, Leute, Waren, Bauten, Zeit. Rechnet in festen Schritten.
spiel/zimmerei  Rust ohne Bild: Häuser aus einzelnen Hölzern, in der Reihenfolge, in der man sie baut.
spiel/bild      Rust in Godot (gdext): zeichnet den Zustand, nimmt Klicks entgegen, schickt Befehle.
spiel/godot     Das Godot-Projekt: Shader, Bilder, Formen.
```

Die Regeln kennen Godot nicht. Das Bild ändert den Zustand nie selbst, es schickt Befehle.

**Warum Godot:** Dieselbe Dorfszene lief auf einem MacBook Air M2 am Netzteil in 2940 × 1846 Punkten:

| Bilder je Sekunde | weit | Dorf | Gasse | Leute | Burg abends | See | Nacht |
|---|---|---|---|---|---|---|---|
| Bevy 0.20 | 27,6 | 22,4 | 28,4 | 27,0 | 20,5 | 23,4 | 23,6 |
| Godot 4.8 | 31,2 | 32,3 | 37,9 | 42,9 | 15,9 | 19,1 | 18,1 |

- Tagsüber ist Godot schneller und gleichmäßiger: Im Dorf brauchen 99 von 100 Bildern unter 31 ms, bei Bevy unter 84 ms.
- Der Prozessor hat bei Godot je Bild rund 3 ms Arbeit, bei Bevy 12 ms.
- Oberfläche, Ton, Teilchen und Bewegungen bringt Godot fertig mit.
- **Dagegen spricht:** Abends und nachts ist Godot langsamer, weil 90 Lampen einzeln gerechnet werden. Der Start dauert zu lang. Beides ist noch offen.

Was bisher half: Das Gelände und die feinen Formen werfen keinen Schatten mehr, grobe Formen übernehmen das. Auf dem Entwicklungsrechner sank die Zeit je Bild im Dorf von 68 auf 59 ms, an der Burg von 131 auf 106 ms.

---

# Version 0.6 (alte Fassung, wird entfernt)


```
 pointer, keys ──► src/input.ts ──► src/app.ts ──► command ──► crates/engine
                                        ▲                          │
        src/world (picture) ◄───────────┴──── state (JSON) ◄───────┘
        src/ui (panels)
```

The engine is a Rust library that runs ten steps per game second. It runs as WebAssembly in the browser and in the desktop app alike, and in a duel only on the host's machine. The client never changes the state. It sends a `Command` and draws whatever comes back.

## From a click to a house

1. The player picks a house. `src/lots.ts` asks the engine for every place where it could stand (`survey` in `lots.rs`) and marks them on the ground.
2. While the pointer moves, `estimate` in `src/engine.ts` runs the order on a private copy (`forecast`). It returns the price, the path to the store and anything it would block.
3. The click sends `Command::Build`. `Game::command` checks everything again, takes the goods and starts the site.
4. `Game::step` walks the builders there, fetches material and counts down.
5. The next state reaches `World.update`. `masons.ts` and `rising.ts` show the scaffolding, later `houses.ts` the finished house.

## The engine

| File | Contents |
| --- | --- |
| `lib.rs` | `Game`, `Command`, saving, checking and stepping |
| `rules.rs` | goods, prices, recipes, soldiers. Start here for balance. |
| `town.rs` | buildings, workers, stores, deliveries |
| `terrain.rs`, `march.rs`, `wilds.rs` | the ground, the first march, and every march after it from a seed |
| `navigation.rs` | path search for carts, patrols and hosts |
| `battle.rs`, `watch.rs`, `ring.rs` | companies, archers on walls, the town wall |
| `realm/` | the long game: food, favour, titles, feuds, plots, guilds, court, weather |
| `realm/tide.rs` | how hard the valley is just now. All numbers that depend on it are asked for there. |
| `realm/steward.rs` | what the steward does without being told. He uses ordinary commands. |

## The picture

`src/world/world.ts` owns the scene. Most models are built in code from the bricks in `kit.ts`. Only people and larger animals come from files, made by the scripts in `scripts/people` and `scripts/beasts`.

three.js keeps the scene graph and the mathematics. The drawing itself is ours and lives in `src/gpu`: `renderer.ts` turns visible objects into render passes, `buffers.ts` and `textures.ts` keep what lies on the card, `program.ts` builds pipelines. Materials are written in GLSL and become WGSL on the first start (`crates/shader`, cached afterwards). Work for the whole picture and for thousands of blades at once is written in WGSL directly and runs through `kernel.ts`.

| Topic | Files |
| --- | --- |
| light, fog, sky | `air.ts`, `sunlight.ts`, `shade.ts` (shadows), `climate.ts` |
| final image | `passes.ts` (strokes, gathering and tone in WGSL), `composite.ts` (glow, colour, sunbeams), `temporal.ts` (a small picture gathered over several frames) |
| ground and plants | `land.ts`, `surface.ts`, `turf.ts`, `nature.ts`, `canopy.ts` |
| houses | `houses.ts`, `gable.ts`, `church.ts`, `castle.ts`, `quarters.ts` (merges far districts) |
| people and animals | `people.ts` and `crowd/` (scenes by topic), `human*.ts`, `headwear.ts`, `beasts.ts`, `pastures.ts` |
| working day | `routine.ts` (steps, walking between them, the hours of the day), `labours.ts` (postures and the round of every trade as data), `implements.ts` (tools), `fieldyear.ts` (the farm field through the year, shared with the meadow shader), `crowd/daily.ts` (draws them) |
| fights | `combat.ts` (who meets whom, and when a blow lands, from the engine's strikes), `combatPose.ts` (key poses of each weapon), `combatGore.ts` (blood, severed parts, splinters, ravens), drawn by `crowd/troops.ts` |
| weather | `weather.ts`, `snowfield.ts`, `water.ts` |
| grades | `quality.ts` (what each grade draws), `device.ts` (which one fits) |

All shaders share one set of uniforms, `air.uniforms`. Wind, wetness, snow and the season are therefore the same everywhere.

## The panels

`src/ui/hud.ts` redraws the frame when the state changes. Every panel is a function from the app to a string of HTML. Buttons carry their order in `data-do`, and `App.act` in `src/app.ts` carries it out. Text that comes from a player goes through `escape`.

## Saves

A game is one JSON text. The browser keeps it in local storage, the desktop also writes a file, and `.auen` files are the same text with a name. `Game::restore` checks every number, because a save may come from anywhere.

## The desktop app

`desktop/` is a thin Electron shell around the same `dist/`. `main.mjs` serves the pages from `app://auenwacht` with the strict CSP, blocks navigation and new windows, and answers a short list of commands from `preload.cjs` (`window.auenwacht.invoke`): saves under `io.github.mxzinke.auenwacht/Chroniken`, full screen, quitting, the herald and the local host. `src/engine.ts` checks for that bridge and nothing else.

For a duel the app starts the bundled `auenwacht-lan --json --seiten web`. The host prints one line with its addresses and stays up until its standard input closes, so it ends with the app. It serves the very same `web` folder, so the game ships once. Guests in the same house play on the game's https page and reach the host over a WebRTC data channel (`src/gate.ts`, `crates/lan/src/direct.rs`), because WebGPU needs a secure origin. `update.mjs` and `minisign.mjs` read `latest.json`, check the minisign signature and the signed version, and swap the `.app` or install the `.deb`, as the Tauri updater did. `build.mjs` assembles the packages for Linux, Mac and Windows from Linux.
