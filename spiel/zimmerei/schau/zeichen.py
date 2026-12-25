#!/usr/bin/env python3
"""Macht aus aus/NAME-zeichen.png ein Bauzeichen für die Tafel: zeichen.py NAME …  (erst bild.sh --zeichen NAME …)"""
import sys
from pathlib import Path
from PIL import Image, ImageChops, ImageEnhance, ImageFilter

HIER = Path(__file__).parent
for name in sys.argv[1:]:
    b = Image.open(HIER / f"aus/{name}-zeichen.png").convert("RGBA")
    b = b.crop(b.getchannel("A").getbbox())
    k = 236 * 3 / max(b.size)
    b = b.resize((round(b.width * k), round(b.height * k)), Image.LANCZOS)
    g = Image.new("RGBA", (768, 768))
    g.paste(b, ((768 - b.width) // 2, (768 - b.height) // 2))
    a = g.getchannel("A")
    # Painted look: flat patches, strong colours, a dark rim like the other signs.
    f = g.convert("RGB").filter(ImageFilter.ModeFilter(7)).filter(ImageFilter.SMOOTH)
    f = ImageEnhance.Contrast(ImageEnhance.Brightness(ImageEnhance.Color(f).enhance(1.6)).enhance(0.84)).enhance(1.22)
    rand = a.filter(ImageFilter.MaxFilter(13)).filter(ImageFilter.GaussianBlur(1.2))
    z = Image.new("RGBA", g.size, (46, 26, 16, 255))
    z.putalpha(rand)
    f.putalpha(a)
    z = Image.alpha_composite(z, f).resize((256, 256), Image.LANCZOS)
    z.save(HIER / f"../../godot/tafel/bau/{name.lower()}.png")
