"""Reproducible orders for the hand.json village, never edits the saved game."""

import json
import os
import subprocess
import sys
from math import atan2, cos, pi, sin
from pathlib import Path

aus = Path(__file__).parent / "ausgabe" / "dorf"
aus.mkdir(parents=True, exist_ok=True)
for gruppe in (
    "nacht",
    "ertrag",
    "geschichten",
    "umarmung",
    "arbeit",
    "leute",
    "fest",
    "kampf",
    "spiess",
    "handel",
    "probe",
    "vogel",
    "wache",
    "holz",
    "brett",
):
    welt = json.loads(Path(sys.argv[1]).read_text())
    leute = {m["id"]: m for m in welt["leute"]}
    bauten = {b["id"]: b for b in welt["bauten"]}

    def stelle(n, was, x, z, blick=0, zeit=120, **werte):
        m = leute[n]
        m.update(
            ort=[x, z],
            blick=blick,
            tagwerk=dict(
                tag=int(welt["zeit"] / 1080) + 1, auf=True, arbeit=True, mittag=True, pause=False, abend=False
            ),
            haltung=was,
            seit=0,
            tempo=0,
            drin=None,
            traegt=None,
            fuhre="Hand",
            krank=False,
            gegner=None,
            plan=[{"Tu": [was, zeit, "Nichts"]}],
            pfad=[],
            arbeit=None,
            gefasst=False,
            hand=None,
            eimer=False,
        )
        m.update(werte)
        return m

    # Keep the market lane free for the staged pair or group.
    for n, m in leute.items():
        if abs(m["ort"][0] + 30.47) < 4 and abs(m["ort"][1] - 32) < 6 and not m["drin"]:
            stelle(n, "Stehen", -25.0 + 0.32 * (n % 5), 29.0 + 0.31 * (n % 13))
    if gruppe == "ertrag":
        b = bauten[643]
        a = b["dreh"]
        b.update(reif=1)
        stelle(
            228,
            "Scheren",
            b["ort"][0] + 0.68 * sin(a),
            b["ort"][1] + 0.68 * cos(a),
            a - pi,
            arbeit=643,
            seit=10.0,
            plan=[{"Tu": ["Scheren", 14, {"Feld": 643}]}],
        )
        b = bauten[601]
        a = b["dreh"]
        stelle(
            175,
            "Angeln",
            b["ort"][0] + 0.62 * cos(a) + 3.151 * sin(a),
            b["ort"][1] - 0.62 * sin(a) + 3.151 * cos(a),
            a,
            arbeit=601,
            plan=[{"Tu": ["Angeln", 0.7, "Nichts"]}, {"Tu": ["Fang", 2.5, {"Fang": 601}]}],
        )
        b = bauten[302]
        a = b["dreh"]
        stelle(
            24,
            "Schmieden",
            b["ort"][0] + 1.2 * sin(a),
            b["ort"][1] + 1.2 * cos(a),
            a - pi,
            arbeit=302,
            plan=[{"Tu": ["Schmieden", 3.2, "Nichts"]}, {"Tu": ["Stehen", 30, "Nichts"]}],
        )
        for nr, fach, ware, kaeufer in [(271, 10, "Bier", 231), (272, 6, "Brot", 33)]:
            b = next(s for s in welt["staende"] if s["wer"] == nr)
            x, z = b["platz"]
            a = atan2(b["blick"][0] - x, b["blick"][1] - z)
            bauten[340]["lager"][fach] = 4
            stelle(nr, "Verkaufen", x, z, a)
            stelle(
                kaeufer,
                "Kaufen",
                x + 1.5 * sin(a),
                z + 1.5 * cos(a),
                a - pi,
                plan=[
                    {"Tu": ["Kaufen", 5.6, {"Nimm": [{"Bau": 340}, ware, 1]}]},
                    {"Tu": ["Stehen", 20, "Nichts"]},
                ],
            )
    if gruppe == "nacht":
        ziel = [-30.47, 35.6]
        stelle(
            126,
            "Schlafwandeln",
            -30.47,
            30,
            tempo=0.6,
            schlaf=True,
            pfad=[ziel],
            plan=[{"Geh": ziel}, {"Tu": ["Stehen", 8, "Nichts"]}],
        )
        stelle(18, "Suchen", -28.78, 31, pi)
        stelle(29, "Staunen", -28.78, 34, 0.0, 120)
        stelle(128, "Weinen", -30.47, 37, pi)
        stelle(
            228,
            "Nickerchen",
            -30.4,
            31,
            0.0,
            plan=[
                {"Tu": ["Nickerchen", 3, "Nichts"]},
                {"Tu": ["Aufschrecken", 1.2, "Nichts"]},
                {"Tu": ["Stehen", 30, "Nichts"]},
            ],
        )
    if gruppe == "geschichten":
        # Suppress random incidents until the scripted one starts.
        welt.update(vorfaelle=[[0, 900], [0, 900]], vorfall=None)
    if gruppe == "umarmung":
        stelle(18, "Umarmen", -30.47, 32.2, 0.0, 3.0)
        stelle(128, "Umarmen", -30.47, 32.73, pi, 3.0)
    if gruppe == "arbeit":
        b = bauten[38]
        a = b["dreh"]
        stelle(
            179,
            "Hacken",
            b["ort"][0] + 0.3 * cos(a) + 0.6 * sin(a),
            b["ort"][1] - 0.3 * sin(a) + 0.6 * cos(a),
            a - pi,
            arbeit=38,
        )
    if gruppe == "arbeit":
        b = bauten[40]
        a = b["dreh"]
        stelle(18, "Saegen", b["ort"][0] + 0.2 * sin(a), b["ort"][1] + 0.2 * cos(a), a - pi, arbeit=40)
        stelle(24, "Haemmern", -30.5, 28.95, pi)
        for nr, n, tat, wuchs, x, z in [
            (164, 126, "Jaeten", 0.35, 40.21, -6.14),
            (257, 29, "Sicheln", 0.7, 43.54, -18.50),
            (166, 33, "Saeen", 0.15, 20.71, 23.71),
        ]:
            b = bauten[nr]
            b.update(wuchs=wuchs, reif=int(wuchs == 1))
            stelle(n, tat, x, z, arbeit=nr)
        m = stelle(490, "Ablegen", -30.5, 33.2, 0, 1.2, traegt=["Brennholz", 2])
        m["plan"] = [
            {"Tu": ["Ablegen", 1.2, {"Gib": [{"Bau": 340}, "Brennholz", 2]}]},
            {"Tu": ["Stehen", 30, "Nichts"]},
        ]
    if gruppe == "leute":
        for i, (n, tat) in enumerate(
            [
                (18, "Essen"),
                (122, "Trinken"),
                (25, "Liegen"),
                (24, "Strecken"),
                (126, "Winken"),
                (29, "Trauern"),
                (228, "Frieren"),
            ]
        ):
            stelle(n, tat, -30.4, 29.9 + 1.12 * i, -1.57)
        stelle(203, "Sitzen", -53.29, -92.13, -2.78)
        stelle(202, "Essen", -52.51, -92.66, -2.31)
    if gruppe == "fest":
        for i, n in enumerate([18, 25, 24, 31, 34, 29]):
            a = i * pi / 3
            stelle(n, "Tanzen", -30.2 + 1.48 * sin(a), 32.5 + 1.48 * cos(a), a + pi)
        stelle(33, "Musizieren", -30.2, 30.2)
        stelle(126, "Jubeln", -30.2, 34.9, pi)
        stelle(128, "Spielen", -32.2, 31.8, 0.0)
        stelle(21, "Spielen", -32.2, 33.1, pi)
    if gruppe in ("kampf", "spiess", "wache"):
        a = 35 if gruppe == "spiess" else 18
        b = 24
        stelle(
            a,
            "Stehen",
            -30.47,
            31.6,
            0.0,
            gegner=b,
            schlag=-1.52,
            rolle={"Raeuber": 1} if gruppe == "spiess" else "Dorf",
        )
        stelle(b, "Stehen", -30.47, 32.95, pi, gegner=a, schlag=-9.0, leben=0.18)
        if gruppe == "wache":
            leute[a]["arbeit"] = 425
    if gruppe in ("holz", "brett"):
        ware, dauer, fach = ("Stamm", 1.8, 0) if gruppe == "holz" else ("Bretter", 1.2, 2)
        bauten[340]["lager"][fach] = 3
        stelle(
            126,
            "Heben",
            -30.47,
            32.4,
            plan=[
                {"Tu": ["Heben", dauer, {"Nimm": [{"Bau": 340}, ware, 1]}]},
                {"Tu": ["Stehen", 0.92, "Nichts"]},
                {"Tu": ["Ablegen", dauer, {"Gib": [{"Bau": 340}, ware, 1]}]},
                {"Tu": ["Stehen", 30, "Nichts"]},
            ],
        )
    if gruppe == "handel":
        stelle(799, "Verkaufen", -35.792, 42.500, 2.12)
        stelle(231, "Kaufen", -34.513, 41.717, -1.02)
        stelle(18, "Reden", -30.5, 31.7)
        stelle(25, "Reden", -30.5, 32.98, pi)
    if gruppe == "probe":
        stelle(272, "Verkaufen", -35.824684, 36.70137, 1.05289)
        stelle(231, "Kaufen", -34.593, 37.403, -2.0887)
        b = bauten[302]
        a = b["dreh"]
        stelle(24, "Schmieden", b["ort"][0] + 1.2 * sin(a), b["ort"][1] + 1.2 * cos(a), a - pi, arbeit=302)
        a = 0.4
        stelle(18, "Schoepfen", -1 + 1.53 * sin(a), -5 + 1.53 * cos(a), a - pi)
        stelle(29, "Tanzen", -30.4, 32.2, 0.0)
        stelle(34, "Tanzen", -30.4, 33.05, pi)
        stelle(128, "Spielen", -30.4, 30.05, 0.0)
        stelle(21, "Spielen", -30.4, 31.25, pi)
        stelle(228, "Liegen", -30.4, 34.8, -1.57)
    if gruppe == "vogel":
        ziel = [-52.4, 74.55]
        stelle(18, "Gehen", -58.0, 74.55, 1.57, tempo=1.2, pfad=[ziel], plan=[{"Geh": ziel}])
    (aus / (gruppe + ".json")).write_text(json.dumps(welt))

# Name, clip, neighbourhood, azimuth, elevation, distance, frames, height, optional x/z offset.
proben = {
    "schur": ["ertrag", [["schaf", "frau_scheren", -58, 6, -0.27, 0.46, 3.54, 104, 0.58]]],
    "fang": ["ertrag", [["fang", "mann_angeln", 62.5, 0.51, 1.51, 0.27, 5.08, 81, 1.11, 0, 0.71]]],
    "krugnah": ["ertrag", [["kauf", "frau_verkaufen", -26, 37, -1.62, 0.27, 1.96, 46, 1.24, -0.66, 0.41]]],
    "bier": ["ertrag", [["bier", "frau_verkaufen", -26, 37, 0.52, 0.45, 4.23, 74, 0.98, -0.636, 0.39]]],
    "brot": ["ertrag", [["brot", "frau_verkaufen", -36, 37, 2.61, 0.62, 3.54, 43, 1, 0.62, 0.35]]],
    "schmiede": ["ertrag", [["eisen", "mann_schmieden", -36.5, -20.4, 1.45, 0.29, 4.08, 51, 0.97, 0, 0.49]]],
    "tanz": ["probe", [["paar", "mann_paartanz", -30.4, 32.2, -1.47, 0.26, 4.15, 44, 0.88, 0, 0.42]]],
    "ruf": ["nacht", [["ruf", "mann_suchen", -28, 31, -2.27, 0.27, 3.93, 52, 0.93]]],
    "beil": ["arbeit", [["klotz", "frau_hacken", 3.46, -20.18, 1.48, 0.29, 4.52, 49, 0.92, -0.1, -0.41]]],
    "nacht": [
        "nacht",
        [
            ["gang", "frau_schlafwandeln", -30, 30, 0.97, 0.29, 4.28, 45, 0.871],
            ["suchen", "mann_suchen", -28, 31, -2.27, 0.29, 4.13, 54, 0.893],
            ["weinen", "kind_weinen", -30, 37, -2.14, 0.42, 3.06, 38, 0.416],
        ],
    ],
    "traum": ["nacht", [["wach", "frau_nickerchen", -32, 31, 0.91, 0.29, 4.12, 59, 0.823]]],
    "fund": ["nacht", [["fund", "mann_staunen", -29, 34, -1.12, 0.33, 4.3, 34, 0.91]]],
    "umarmung": [
        "umarmung",
        [["umarmen", "mann_umarmen", -30.47, 32.2, 1.49, 0.31, 3.8, 39, 0.84, 0, 0.265]],
    ],
    "griff": ["holz", [["stamm", "frau_heben_schulter", -30.47, 32.4, 1.17, 0.39, 4.78, 62, 0.91]]],
    "wache": ["wache", [["stoss", "mann_kampf_stehen", -30.47, 31.6, -1.61, 0.3, 4.81, 43, 0.85, 0, 0.68]]],
    "holz": ["holz", [["stamm", "frau_heben_schulter", -30.47, 32.4, -1.1, 0.29, 4.74, 62, 0.91]]],
    "brett": ["brett", [["brett", "frau_heben_bretter", -30.47, 32.4, -1.26, 0.28, 4.43, 45, 0.85]]],
    "weg": [
        "hand",
        [
            ["bretter", "frau_gehen_bretter", -31, 29, 0.83, 0.28, 4.4, 105, 0.86],
            ["stamm", "frau_gehen_schulter", 12, -41, 0.42, 0.3, 4.28, 27, 0.91],
            ["ochse", "frau_fuehren", -39, -4, -1.15, 0.42, 5.27, 32, 0.84, 0, -0.8],
        ],
    ],
    "hieb": ["stand1", [["faellen", "frau_faellen", 71.58, -19.85, 0.13, 0.29, 4.12, 47, 0.88, 0.51, 0]]],
    "wald": [
        "stand1",
        [
            ["faellen", "frau_faellen", 71.58, -19.85, 0.29, 0.26, 4.35, 47, 0.88, 0.51, 0],
            ["graben", "frau_graben", 38.73, -35.75, 1.9, 0.26, 4, 44, 0.82, 0, -0.27],
            ["ablegen", "frau_gehen_arme", -5, -32, 0.29, 0.32, 4, 47, 0.82],
        ],
    ],
    "hafen": [
        "hand",
        [
            ["fuehren", "frau_fuehren", -38.73, -4.91, -0.6, 0.24, 5.25, 28, 0.89, -0.62, -0.52],
            ["hacken", "mann_hacken", -31.89, -42.8, 2.51, 0.34, 4.75, 48, 0.94, -0.35, -0.32],
            ["angeln", "mann_angeln", 62.54, 0.55, 1.58, 0.22, 5.84, 75, 1.26, 0, 0.81],
            ["trinken", "mann_trinken", -51, -100, 1.73, 0.24, 3.98, 39, 0.94],
            ["sitzen", "mann_sitzen*", -52, -94, -1.7, 0.28, 3.65, 46, 0.78],
        ],
    ],
    "hof": [
        "stand2",
        [
            ["schoepfen", "mann_schoepfen", 0.5, -4, 2.77, 0.33, 4, 35, 0.86, -0.36, -0.26],
            ["hund", "hund_*", 0, 0, -1.3, 0.54, 3.05, 35, 0.38],
            ["katze", "katze_*", 0, 0, -1.36, 0.51, 3.05, 35, 0.25],
            ["henne", "huhn_picken", 0, 0, -0.8, 0.46, 3.03, 30, 0.19],
        ],
    ],
    "feld": [
        "arbeit",
        [
            ["jaeten", "frau_jaeten", 40, -6, -2.14, 0.86, 3.2, 38, 0.51, 0, 0.24],
            ["sicheln", "mann_sicheln", 43, -18.5, -1.82, 0.7, 3.72, 36, 0.74, 0, 0.22],
            ["saeen", "mann_saeen", 20, 24, -0.94, 0.52, 4.02, 36, 0.89],
        ],
    ],
    "arbeit": ["arbeit", [["ablegen", "mann_ablegen", -30.5, 33.2, -1.23, 0.29, 4.2, 19, 0.83, 0, 0.2]]],
    "werk": [
        "arbeit",
        [
            ["saegen", "mann_saegen", 3, -27, -0.32, 0.27, 3.8, 31, 0.97, -0.45, 0],
            ["hacken", "frau_hacken", 3.46, -20.18, 1.48, 0.29, 4.52, 49, 0.92, -0.1, -0.41],
            ["hammer", "mann_haemmern", -30.5, 28.95, 1.35, 0.27, 4.16, 30, 0.97, 0, -0.31],
        ],
    ],
    "bank": [
        "leute",
        [
            ["essen", "mann_essen", -52, -93, -1.66, 0.25, 3.81, 45, 0.85],
            ["sitzen", "mann_sitzen", -53, -92, -1.68, 0.22, 4.2, 46, 0.84],
            ["liegen", "frau_liegen", -30, 32, 0.16, 0.53, 3.67, 62, 0.27],
        ],
    ],
    "fest": [
        "fest",
        [
            ["kreis", "mann_tanzen", -30, 34, -1.27, 0.59, 5.9, 36, 0.84, 0, -1.48],
            ["paar", "frau_tanzen_2", -28.9, 33.2, -1.94, 0.28, 4.5, 36, 0.94, -0.36, -0.29],
            ["jubeln", "frau_jubeln", -30.2, 34.9, -2.14, 0.3, 4.51, 30, 0.97],
            ["musik", "mann_musizieren", -30, 30, -1, 0.26, 3.6, 48, 1.07],
            ["kinder", "kind_spielen", -32, 32, 1.44, 0.37, 4.75, 28, 0.65, 0, 0.62],
        ],
    ],
    "leute": [
        "leute",
        [
            ["essen", "mann_essen", -53, -96, -1.34, 0.26, 3.54, 44, 0.78],
            ["kind", "kind_trinken", -30, 31, -1.01, 0.26, 3.25, 41, 0.63],
            ["frieren", "frau_frieren", -30, 32, -1.94, 0.26, 4, 35, 0.88],
            ["strecken", "mann_strecken", -30, 33.2, -1.2, 0.27, 4.35, 47, 0.91],
            ["winken", "frau_winken", -30, 34.4, -1.89, 0.22, 4, 30, 0.89],
            ["trauern", "mann_trauern", -30, 35.6, -1.39, 0.21, 4, 41, 0.84],
            ["liegen", "frau_liegen", -30, 36.6, -0.26, 0.59, 3.61, 64, 0.28],
        ],
    ],
    "probe": [
        "probe",
        [
            ["brunnen", "mann_schoepfen", -0.4, -3.6, 1.97, 0.45, 4.35, 51, 0.93, -0.33, -0.74],
            ["schmiede", "mann_schmieden", -36.5, -20.4, 1.45, 0.29, 4.08, 37, 0.97, 0, 0.49],
            ["kauf", "frau_verkaufen", -35.82, 36.7, -0.59, 0.41, 3.98, 44, 1, 0.62, 0.35],
            ["paar", "mann_paartanz", -30.4, 32.2, -1.47, 0.26, 4.15, 33, 0.88, 0, 0.42],
            ["kinder", "kind_fangen", -30.4, 31.25, -1.48, 0.29, 3.62, 24, 0.7, 0, -0.61],
            ["schlaf", "frau_liegen", -30.4, 34.8, 0.17, 0.81, 3.5, 62, 0.26],
        ],
    ],
    "markt2": [
        "handel",
        [
            ["uebergabe", "frau_verkaufen", -35.79, 42.5, -2.69, 0.34, 4.25, 46, 0.99, 0.642, -0.398],
            ["reden", "mann_reden", -30.5, 31.7, -1.33, 0.25, 4.2, 49, 0.96, 0, 0.64],
        ],
    ],
    "gefecht": [
        "kampf",
        [["schlag", "mann_kampf_stehen", -30.47, 31.6, -1.47, 0.31, 4.8, 120, 0.85, 0, 0.67]],
    ],
    "spiess2": [
        "spiess",
        [["stoss", "mann_kampf_stehen", -30.47, 31.6, -1.61, 0.33, 4.93, 57, 0.83, 0, 0.67]],
    ],
    "verkauf": ["probe", [["handel", "frau_verkaufen", -35.82, 36.7, 2.61, 0.62, 3.54, 44, 1, 0.62, 0.35]]],
    "flug": ["vogel", [["kraehe", "kraehe_*", -34, 34, 1.1, 0.19, 4.92, 53, 0.81]]],
    "vogel": [
        "vogel",
        [
            ["flug", "kraehe_*", -34, 34, 1.12, 0.43, 3.25, 52, 0.56],
            ["hund", "hund_liegen", -14, 13, 1.3, 0.59, 3.15, 31, 0.27],
            ["katze", "katze_liegen", -11, 26, 2.67, 0.66, 3.1, 34, 0.21],
        ],
    ],
    "flug2": [
        "hand",
        [
            ["kraehe", "kraehe_sitzen", -34, 34, -1, 0.32, 3.1, 39, 0.2],
            ["sitzen", "hund_sitzen", -34, 34, -1, 0.37, 3.14, 40, 0.34],
            ["liegen", "hund_liegen", -34, 34, -1.7, 0.51, 3.24, 36, 0.26],
            ["katze", "katze_liegen", -34, 34, -0.6, 0.46, 3.1, 39, 0.22],
            ["flattern", "huhn_flattern", -34, 34, -0.6, 0.37, 3.13, 18, 0.26],
        ],
    ],
}
for gast in ("spielmann", "bader", "soldat", "gauner", "pilger"):
    proben[gast] = ["geschichten", [[gast, "mann_verbeugen", -3, -29, -1.34, 0.33, 3.8, 33, 0.86]]]
proben["kind"] = ["geschichten", [["kind", "kind_weinen", -64, 40, -1.3, 0.57, 3.08, 39, 0.45]]]
proben["nickerchen"] = ["geschichten", [["schlaf", "*_nickerchen", 0, 0, 1.48, 0.46, 3.54, 71, 0.51]]]
proben["schlafwandler"] = ["geschichten", [["gang", "*_schlafwandeln", 0, 0, 1.16, 0.27, 4.16, 45, 0.926]]]
for name in sys.argv[2:]:
    quelle, bilder = proben["spiess2" if name == "blutfrei" else name]
    ordner = Path(sys.argv[1]).resolve().parent if quelle in ("stand1", "stand2", "hand") else aus
    umgebung = dict(os.environ, FPS="12")
    if name == "blutfrei":
        daten = aus / "ohne"
        (daten / "Auenwacht").mkdir(exist_ok=True, parents=True)
        (daten / "Auenwacht" / "einstellungen.cfg").write_text("[bild]\nblut=0.0\n")
        umgebung["XDG_DATA_HOME"] = str(daten.resolve())
    spur = []
    if quelle == "geschichten":
        pfad = aus / (name + ".spur")
        figur = "zweiter" if name == "kind" else "erzaehler"
        pfad.write_text(f"geschichte {name}\n{figur}\nbild {aus.resolve()}/{name}-anfang.png\n")
        spur = [pfad]
    subprocess.run(
        [aus.parents[2] / "dorf.sh", ordner / (quelle + ".json"), name, json.dumps(bilder), *spur],
        env=umgebung,
        check=True,
    )
