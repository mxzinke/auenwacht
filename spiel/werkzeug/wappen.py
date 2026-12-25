#!/usr/bin/env python3
"""Malt die Wappen der drei Herren nach godot/tafel/grund/wappen0 bis 2: Eber, Pantoffel, Krug. Braucht chromium und magick."""
import subprocess, tempfile
from pathlib import Path

ZIEL = Path(__file__).resolve().parent.parent / "godot/tafel/grund"
SCHILD = "M40 34 C90 44 128 30 128 22 C128 30 166 44 216 34 C222 120 214 190 128 240 C42 190 34 120 40 34 Z"
INNEN = "M53 50 C92 58 124 46 128 38 C132 46 164 58 203 50 C207 122 198 180 128 224 C58 180 49 122 53 50 Z"
EBER = """
<path d="M66 128 C58 124 56 136 60 143 C66 148 76 148 84 150 C90 158 96 162 100 163 L98 188 L108 188 L112 166 C122 169 134 169 144 166 L146 188 L156 188 L160 164 L166 188 L176 188 L178 154
C186 144 186 128 180 116 C186 112 192 104 188 98 C192 108 180 108 176 110 C164 98 140 92 120 98 C114 98 110 92 104 88 C104 96 102 100 100 102 C88 106 78 116 66 128 Z" fill="url(#g)" stroke="#3a1a06" stroke-width="4" stroke-linejoin="round"/>
<path d="M104 97 L108 84 L114 93 L120 81 L126 91 L134 80 L139 91 L148 82 L152 93 L162 87 L165 99" fill="none" stroke="#3a1a06" stroke-width="6" stroke-linejoin="round"/>
<path d="M76 146 C72 138 74 130 80 127 C80 134 82 140 86 144 Z" fill="#fff6dc" stroke="#3a1a06" stroke-width="2.5"/>
<circle cx="94" cy="121" r="4" fill="#2a1204"/><path d="M86 112 L99 115" stroke="#2a1204" stroke-width="4" stroke-linecap="round"/>
<path d="M120 112 C140 104 160 110 170 122" fill="none" stroke="#fff0b0" stroke-width="5" stroke-linecap="round" opacity=".55"/>"""
PANTOFFEL = """
<path d="M62 158 C58 140 58 124 66 112 C62 124 72 132 86 128 C98 118 112 112 122 112 C132 114 136 126 136 138 C152 146 174 146 192 136 C200 146 200 160 196 168 L170 168 L170 180 L190 180 L192 168" fill="#5a2c10"/>
<path d="M62 160 C56 140 58 122 68 108 C68 122 76 128 88 124 C100 112 116 106 126 108 C136 114 138 128 138 138 C154 146 176 144 192 132 C200 144 200 156 196 164 C150 172 100 172 62 160 Z" fill="url(#w)" stroke="#3a1a06" stroke-width="4" stroke-linejoin="round"/>
<path d="M126 110 C138 116 140 128 139 139 C156 146 176 143 191 133 C182 122 150 110 126 110 Z" fill="#7a2016" stroke="#3a1a06" stroke-width="3"/>
<path d="M60 160 C100 173 150 173 197 164 L196 172 L174 174 L174 186 L194 186 L196 170 C150 180 98 180 60 168 Z" fill="url(#g)" stroke="#3a1a06" stroke-width="3.5" stroke-linejoin="round"/>
<g stroke="#3a1a06" stroke-width="2.5"><circle cx="112" cy="106" r="13" fill="#c8331f"/><circle cx="100" cy="112" r="8" fill="#e2563a"/><circle cx="122" cy="110" r="8" fill="#e2563a"/></g>
<circle cx="111" cy="106" r="5" fill="#ffd76a"/><circle cx="68" cy="105" r="6" fill="#ffd76a" stroke="#3a1a06" stroke-width="2.5"/>"""
KRUG = """
<path d="M156 118 C196 108 200 166 158 164" fill="none" stroke="#3a1a06" stroke-width="22"/><path d="M156 118 C196 108 200 166 158 164" fill="none" stroke="url(#g)" stroke-width="13"/>
<path d="M82 104 L160 104 L164 188 C140 196 104 196 78 188 Z" fill="url(#g)" stroke="#3a1a06" stroke-width="4" stroke-linejoin="round"/>
<path d="M100 112 L98 186 M121 112 L121 190 M142 112 L144 186" stroke="#8a4c12" stroke-width="4"/>
<path d="M79 172 C104 180 140 180 163 172 M80 126 C104 133 140 133 162 126" fill="none" stroke="#6b3a12" stroke-width="7"/>
<path d="M74 108 C62 96 74 80 88 86 C92 70 114 68 120 80 C130 68 150 74 150 86 C166 82 176 98 164 108 C158 114 150 110 146 114 C146 128 134 128 134 114 C120 118 108 116 104 112 C104 138 90 138 90 114 C84 114 78 112 74 108 Z" fill="url(#w)" stroke="#3a1a06" stroke-width="4" stroke-linejoin="round"/>
<circle cx="98" cy="94" r="5" fill="#fff"/><circle cx="132" cy="90" r="6" fill="#fff"/>"""
FARBEN = [("#c03322", "#6d120c", EBER), ("#8a4aa6", "#3f1656", PANTOFFEL), ("#3f7f38", "#153d17", KRUG)]

for nr, (hell, dunkel, figur) in enumerate(FARBEN):
    svg = f"""<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256"><defs>
<linearGradient id="g" x1="0" y1="0" x2=".3" y2="1"><stop offset="0" stop-color="#ffe28a"/><stop offset=".5" stop-color="#e0a12e"/><stop offset="1" stop-color="#9a5a12"/></linearGradient>
<linearGradient id="w" x1="0" y1="0" x2=".2" y2="1"><stop offset="0" stop-color="#fffaf0"/><stop offset="1" stop-color="#d3b98c"/></linearGradient>
<radialGradient id="f" cx=".36" cy=".26" r=".9"><stop offset="0" stop-color="{hell}"/><stop offset="1" stop-color="{dunkel}"/></radialGradient></defs>
<path d="{SCHILD}" fill="url(#g)" stroke="#2c1408" stroke-width="6" stroke-linejoin="round"/>
<path d="{INNEN}" fill="url(#f)" stroke="#4a2408" stroke-width="4" stroke-linejoin="round"/>
<path d="M62 60 C62 120 70 160 100 192" fill="none" stroke="#fff" stroke-opacity=".22" stroke-width="7" stroke-linecap="round"/>
<g transform="translate(128 134) scale(.86) translate(-128 -134)">{figur}</g>
<g fill="#ffe9a8" stroke="#5a3208" stroke-width="2"><circle cx="47" cy="44" r="4.5"/><circle cx="209" cy="44" r="4.5"/><circle cx="128" cy="231" r="4.5"/><circle cx="50" cy="126" r="4"/><circle cx="206" cy="126" r="4"/></g></svg>"""
    with tempfile.TemporaryDirectory(dir=Path.home() / ".cache") as t:
        d, roh = Path(t) / "w.html", Path(t) / "w.png"
        d.write_text(f"<body style='margin:0;overflow:hidden'>{svg}</body>")
        subprocess.run(["chromium", "--headless", "--disable-gpu", "--no-sandbox", f"--user-data-dir={t}/p", "--hide-scrollbars", "--default-background-color=00000000", "--force-device-scale-factor=1", "--window-size=256,256", f"--screenshot={roh}", d.as_uri()], check=True, stderr=subprocess.DEVNULL)
        # A little grain, so that it does not look freshly printed beside the painted ones.
        korn = ["(", "-size", "256x256", "xc:gray50", "-seed", str(nr + 3), "-attenuate", "0.9", "+noise", "Gaussian", "-blur", "0x0.8", "-colorspace", "Gray", ")"]
        subprocess.run(["magick", str(roh), "-write", "mpr:roh", "-alpha", "off", *korn, "-compose", "SoftLight", "-composite", "mpr:roh", "-compose", "CopyAlpha", "-composite", "-strip", str(ZIEL / f"wappen{nr}.png")], check=True)
