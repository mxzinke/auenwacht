# Eigenes Godot: weniger Durchgänge

Fork: <https://github.com/unclutter-pro/godot>, Zweig `auenwacht-4.8-zwischen`. Das ist Godot 4.8-stable mit einer kleinen Änderung im Zeichnen, in fünf Dateien unter `servers/rendering/`. Das Spiel braucht sie nicht: Es erkennt selbst, welches Godot es hat. Normalfall ist das unveränderte.

**Warum.** Der Chip im MacBook Air malt in Kacheln. Endet ein Durchgang und der nächste malt weiter, wandert das vierfach geglättete Bild in den Hauptspeicher und zurück.

**Was sich ändert.**

| | Schalter in den Projekteinstellungen | Wirkung |
|---|---|---|
| A | `rendering/anti_aliasing/quality/msaa_3d_resolve_in_pass` | Die Kanten werden am Ende des letzten Durchgangs geglättet statt in einem eigenen danach |
| B | `rendering/renderer/merge_transparent_pass` | Festes, Himmel und Durchsichtiges in einem Durchgang |
| C | `rendering/scaling_3d/calm_before_upscaling` | Vor dem Vergrößern nimmt jeder Punkt etwas von seinen vier Nachbarn, damit Kanten und Glanz bei Kamerafahrt nicht flimmern |

Alle drei sind an. Fehlt C, übernimmt `ruhe.rs` im Spiel dieselbe Arbeit. Im laufenden Spiel schaltet A und B der Spurbefehl `durchgang A B`, etwa `durchgang 0 0` für den Weg von der Stange.

**Wann B aussetzt.** Sobald jemand das Bild zwischendurch braucht: ein Haken nach dem Festen oder vor dem Durchsichtigen, ein Stoff mit `hint_screen_texture` oder `hint_depth_texture`, durchscheinende Haut. Bei uns ist das nur das Wasser. `vorab.rs` hält den Haken davor nur an, solange Wasser im Blick ist, und legt dafür die Textur `render_buffers/color_opaque` an, die Godot dann füllt. Beide Schalter setzen aus bei VR, Bewegungsvektoren (TAA, FSR 2) und getrenntem Glanz.

**Vorlagen holen.** Jeder Push im Fork baut sie für Mac und Linux. `COMMIT` nennt den Stand, der zu diesem Spiel gehört. `hole.sh` lädt genau dessen Vorlagen nach `~/.cache/auenwacht-godot/eigene` und prüft Commit und Prüfsumme. `packen.sh` prüft noch einmal, nimmt sie und sagt es. Liegen keine da, nimmt es die unveränderten, `STANGE=1` erzwingt das.

**Shader im Voraus.** Der Schlüssel jedes übersetzten Shaders enthält auch die Shadertexte von Godot selbst. Unser Fork ändert sie, darum findet er nichts, was der offizielle Editor gebacken hat. Der Ablauf „Shaders“ im Zweig `backen` baut deshalb zuerst den Editor aus dem Fork und backt damit für den Mac. Den Linux-Editor legt er dazu, er gehört als `linux_editor.x86_64` neben die Vorlagen. `SHADER` nennt den Stand der Shadertexte: `git rev-parse COMMIT:servers/rendering/renderer_rd/shaders`. `packen.sh` legt nur bei, was dazu passt.

**Zum Prüfen hier bauen.** Im Klon, über `werkzeug/dran bau`, Ergebnis unter `bin/`:
`uvx --with zstandard scons platform=linuxbsd arch=x86_64 target=template_debug disable_path_overrides=no debug_symbols=no scu_build=yes -j5`
Dieses Godot nehmen `live`, `runde`, `gleich`, `passe` und `durchgaenge` über `GODOT=…`.

**Änderung am Patch oder neue Godot-Fassung.** Im Fork auf dem Zweig, danach `COMMIT` nachziehen, Vorlagen holen, `werkzeug/gleich` und `werkzeug/runde`.

**Lizenz.** Godot steht unter der MIT-Lizenz, unsere Änderung ebenso. Der Hinweis auf Godot im Spiel genügt.

Die [Messungen](../../docs/messungen/README.md) zeigen, wie viel Speicherverkehr die Änderungen sparen.
