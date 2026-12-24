# Security

Please report a weakness privately through [Security → Report a vulnerability](https://github.com/mxzinke/auenwacht/security/advisories/new) and not in a public issue.

The game opens no network connections. The part worth a close look are saved games from strangers, read in `spiel/bild/src/lib.rs` and `spiel/regeln`.

Only the latest release gets fixes.
