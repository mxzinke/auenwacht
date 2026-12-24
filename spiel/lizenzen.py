#!/usr/bin/env python3
"""Collects the licence texts of all crates that end up in the game: lizenzen.py > godot/lizenzen/Rust.txt"""
import json, pathlib, subprocess, sys

m = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=pathlib.Path(__file__).parent))
pakete = {p["id"]: p for p in m["packages"]}
netz = {n["id"]: n for n in m["resolve"]["nodes"]}
offen, da = [next(i for i, p in pakete.items() if p["name"] == "bild")], set()
while offen:
    i = offen.pop()
    if i in da:
        continue
    da.add(i)
    for d in netz[i]["deps"]:
        if any(k["kind"] is None for k in d["dep_kinds"]):
            offen.append(d["pkg"])
texte = {}
for i in da:
    p = pakete[i]
    if p["source"] is None:
        continue
    ort = pathlib.Path(p["manifest_path"]).parent
    f = sorted(q for q in ort.iterdir() if q.is_file() and q.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE")))
    # With a choice, the MIT text is the short one.
    f = [q for q in f if "MIT" in q.name.upper()] or f
    t = f[0].read_text(errors="replace").strip() if f else p["license"] or ""
    texte.setdefault(t, []).append(f'{p["name"]} {p["version"]} ({p["license"]})')
for t, n in sorted(texte.items(), key=lambda x: x[1]):
    print("\n".join(sorted(n)), "\n\n" + t + "\n", sep="\n")
print(len(da), "Pakete", file=sys.stderr)
