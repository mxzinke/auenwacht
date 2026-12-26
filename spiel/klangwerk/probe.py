"""Check the cuts used by the game and the title mix. Run with python3 klangwerk/probe.py."""
import ast, json, re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KLANG = ROOT / 'godot/klang'
SRC = ROOT / 'bild/src'
book = json.loads((KLANG / 'sounds.json').read_text())
shots = book['shots']
limits = dict(knopf=.15, tafelAuf=.35, tafelZu=.35, biss=.23, kauen=.18, seite=.35, buchAuf=.45,
              buchZu=.35, entrollen=.60, jahresblatt=1.1, bauplatz=.35, taler=.30, fehler=.20)


def names(text):
    return set(re.findall(r'"([a-zA-Z0-9_]+)"', text))


lib, ton, intro, window = ((SRC / f).read_text() for f in ('lib.rs', 'ton.rs', 'auftritt.rs', 'fenster.rs'))
# Direct calls, conditional choices, and the replies returned by the building tools.
used = set()
for path in SRC.rglob('*.rs'):
    for call in re.findall(r'\.(?:klick|bei|ton_bei)\(([^;\n]+)', path.read_text()):
        used.update(names(call))
for expr in re.findall(r'\b(?:laut|auswahl) = ([^;]+);', lib):
    used.update(names(expr))
for body in re.findall(r"fn \w+\([^\n]+\) -> &'static str \{(.*?)\n    \}", lib, re.S):
    used.update(names(body))
# Notification and window timelines. The second field is the gain.
for text in (lib.split('fn neuigkeiten(')[1].split('fn flaechen(')[0], window, intro):
    used.update(re.findall(r'(?:toene\.push\(|Some\(|=> )\("(\w+)", (?:[0-9]+\.|laut\))', text))
# Workplace sounds, blows, birds and ice. The left side of a blow names the animation.
used.update(names(ton.split('fn hoefe(')[1].split('pub fn zeige(')[0]))
for line in ton.split('match s.was {')[1].split('self.bei(was, s.ort')[0].splitlines():
    used.update(names(line.split('=>')[-1]))
used.update(names(ton.split('let ruf = if')[1].split('self.hoefe(')[0]))
# Mixes also use named cuts as source material.
for file in ('auftritt.py', 'bedienung.py'):
    for call in ast.walk(ast.parse(Path(__file__).with_name(file).read_text())):
        if isinstance(call, ast.Call) and ast.unparse(call.func) in ('s.shot', 'clip', 'detail'):
            used.update(n.value for n in ast.walk(call.args[0]) if isinstance(n, ast.Constant) and isinstance(n.value, str))

beds = names(re.search(r'const BETTEN: .*? = (.*?);', ton, re.S)[1])
assert beds <= book['beds'].keys(), beds - book['beds'].keys()
for name in beds:
    assert (KLANG / (name + '.mp3')).is_file(), name

assert not used - shots.keys(), f'Fehlt: {used - shots.keys()}'
assert 'leaf' not in used, 'Alte Harfe wieder in Gebrauch'
assert limits.keys() <= used, limits.keys() - used
assert {k for k, v in shots.items() if v['file'] == 'bedienung'} == limits.keys()
for name in used:
    info = shots[name]
    assert (KLANG / (info['file'] + '.mp3')).is_file(), name
    assert info['cuts'] and all(t >= 0 and length > 0 for t, length in info['cuts']), name
    if name in limits:
        assert 2 <= len(info['cuts']) <= 4, name
        assert all(length < limits[name] for _, length in info['cuts']), name
print(f'{len(used)} Klänge vorhanden, {len(limits)} Bedienklänge mit je 2 bis 4 kurzen Fassungen.')
