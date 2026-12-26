#!/usr/bin/env python3
"""Collects the licence texts of all crates that end up in the game.
lizenzen.py           writes godot/lizenzen/Rust.txt
lizenzen.py pruefen   only says whether that file still fits Cargo.lock"""
import json, pathlib, re, subprocess, sys

hier = pathlib.Path(__file__).resolve().parent
ziel = hier / "godot/lizenzen/Rust.txt"
# Which file names speak of which licence. The first one of a choice that has a text is taken: the short ones come first.
NAMEN = {"MIT": "MIT", "MIT-0": "MIT", "Zlib": "ZLIB", "BSD-3-Clause": "BSD", "BSD-2-Clause": "BSD", "ISC": "ISC", "Unicode-3.0": "UNICODE", "BSL-1.0": "BOOST|BSL", "Unlicense": "UNLICENSE", "0BSD": "0BSD", "Apache-2.0": "APACHE", "MPL-2.0": "MPL"}


def gewaehlt(ausdruck):
    """Of every OR one licence, of every AND both: [(MIT, ...), (Unicode-3.0, ...)]"""
    ausdruck = re.sub(r"\s+WITH\s+\S+", "", ausdruck.replace("/", " OR "))
    return [[t.strip(" ()") for t in re.split(r"\s+OR\s+", teil)] for teil in re.split(r"\s+AND\s+", ausdruck)]


def texte_von(p):
    ort = pathlib.Path(p["manifest_path"]).parent
    da = sorted(q for q in ort.iterdir() if q.is_file() and q.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE")))
    aus = []
    for wahl in gewaehlt(p["license"] or ""):
        wahl = [l for l in NAMEN if l in wahl]
        treffer = next((q for l in wahl for q in da if re.search(NAMEN[l], q.name.upper())), None)
        # A single file without a name of its own holds what the crate declares.
        treffer = treffer or (da[0] if len(da) == 1 else None) or next((q for l in wahl if (q := hier / f"lizenztexte/{l}.txt").exists()), None)
        if treffer is None:
            sys.exit(f'{p["name"]} {p["version"]}: kein Text für „{p["license"]}“, bitte unter lizenztexte/ ablegen')
        t = "\n".join(z.rstrip() for z in treffer.read_text(errors="replace").strip().splitlines())
        if t not in aus:
            aus.append(t)
    return "\n\n".join(aus)


m = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=hier))
pakete = {p["id"]: p for p in m["packages"]}
netz = {n["id"]: n for n in m["resolve"]["nodes"]}
offen, da = [next(i for i, p in pakete.items() if p["name"] == "bild")], set()
while offen:
    i = offen.pop()
    if i not in da:
        da.add(i)
        offen += [d["pkg"] for d in netz[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
texte = {}
for p in (pakete[i] for i in da):
    if p["source"] is not None:
        # Whoever passes on MPL code has to say where its source lies.
        quelle = f'\n  Quelltext: {p["repository"]}' if "MPL" in p["license"] else ""
        texte.setdefault(texte_von(p), []).append(f'{p["name"]} {p["version"]} ({p["license"]}){quelle}')
gruppen = sorted((sorted(n), t) for t, n in texte.items())
neu = "\n\n".join("\n".join(n) + "\n\n" + t + "\n" for n, t in gruppen)
if sys.argv[1:] == ["pruefen"]:
    if not ziel.exists() or ziel.read_text() != neu:
        sys.exit("godot/lizenzen/Rust.txt passt nicht zu Cargo.lock: lizenzen.py laufen lassen")
else:
    ziel.write_text(neu)
print(sum(len(n) for n, _ in gruppen), "Pakete", file=sys.stderr)
