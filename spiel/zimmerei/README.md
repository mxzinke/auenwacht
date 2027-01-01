# Zimmerei

Für ein Gebäude rufst du [baue](src/lib.rs) mit der Gebäudeart und einer Saat auf. Für die Ausstattung gibt es [ziere](src/zier.rs). In `Art::ALLE` und `Zier::ALLE` findest du die verfügbaren Formen. Mit derselben Saat kannst du eine Variante nach einer Änderung wieder ansehen.

Alle Maße sind Meter. Die Höhe wächst entlang +Y, die Vorderseite zeigt nach +Z. Prüfe bei einem neuen Haus auch die Plätze für Waren und Geräte. Die Leute müssen mit ihrer Last bis dorthin kommen.

Im Ordner `spiel/zimmerei` prüft `cargo test --release` die Modelle. Im Spiel kannst du das Haus [von mehreren Seiten ansehen](../elemente/README.md).
