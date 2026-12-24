#!/usr/bin/env python3
"""Brightness and colour of shadow, middle and light, to hold our pictures against the references:
   lichtmass.py PICTURE…"""
import sys
import numpy as np
from PIL import Image
print(f"{'Bild':26} {'p2':>4} {'p10':>4} {'p25':>4} {'p50':>4} {'p75':>4} {'p90':>4} {'p98':>4}  Schatten rgb      Mitte rgb        Licht rgb        Sätt")
for f in sys.argv[1:]:
    a = np.asarray(Image.open(f).convert("RGB").resize((480, 300)), float)
    y = a @ [0.2126, 0.7152, 0.0722]
    p = np.percentile(y, [2, 10, 25, 50, 75, 90, 98])
    m = [a[(y >= u) & (y <= o)].mean(0) for u, o in ((p[0], p[2]), (p[2], p[4]), (p[4], p[6]))]
    s = (a.max(2) - a.min(2)) / np.maximum(a.max(2), 1)
    print(f"{f[-26:]:26} " + " ".join(f"{v:4.0f}" for v in p) + "  " + "  ".join("(" + " ".join(f"{v:4.0f}" for v in c) + ")" for c in m) + f"  {s.mean():.2f}")
