"""Pack built beasts into public/beasts/<group>.bin.gz plus a shared atlas
(<group>.webp colour with the tuft cut-outs in alpha, <group>_n.webp
normals x and y with the coat mask in blue).

    python3 scripts/beasts/pack.py /var/tmp/beasts hof cow wolf ...

Format BST1: magic, u32 header length, JSON header, then per beast
positions (i16 x4, scaled to min/max), normals (i8 x3 and the tag), atlas
UVs (u16 x2), joints (u8 x4), weights (u8 x4, sum 255) and the index lists
of every level (u16), each chunk padded to 4 bytes."""

import importlib
import gzip
import json
import os
import subprocess
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
ROOT = os.path.dirname(os.path.dirname(HERE))
from paint import STRIP  # noqa: E402


def pad4(b):
    return b + b"\0" * (-len(b) % 4)


def pack(work, group, names):
    cell = 512
    side = 2 if len(names) > 1 else 1
    atlas = Image.new("RGBA", (cell * side, cell * side))
    normals = Image.new("RGB", (cell * side, cell * side), (128, 128, 255))
    chunks = []
    beasts = []
    offset = 0
    for i, name in enumerate(names):
        spec = importlib.import_module(name).SPEC
        d = np.load(f"{work}/{name}.npz")
        s = spec["scale"]
        V = d["V"] * s
        cx, cy = i % side, i // side
        coat = Image.open(f"{work}/{name}.png")
        r, g, _ = Image.open(f"{work}/{name}_n.png").split()
        # the coat mask rides in the blue of the normals (z is rebuilt); the
        # alpha of the colour cuts out the tuft cards along the bottom
        mask = np.asarray(coat.split()[3])
        # above them the young ones' markings: alpha 1 none .. 0.55 full
        m = f"{work}/{name}_m.png"
        marks = np.asarray(Image.open(m), np.float32) / 255 if os.path.exists(m) else np.zeros(mask.shape)
        cut = np.round(255 - 115 * marks).astype(np.uint8)
        cut[-STRIP:] = mask[-STRIP:]
        atlas.paste(Image.merge("RGBA", (*coat.convert("RGB").split(), Image.fromarray(cut))),
                    (cx * cell, (side - 1 - cy) * cell))
        normals.paste(Image.merge("RGB", (r, g, coat.split()[3])), (cx * cell, (side - 1 - cy) * cell))
        uv = (d["uv"] + [cx, cy]) / side
        F = d["F"].astype(np.uint32)
        stem = f"{work}/{name}"
        V.astype(np.float32).tofile(stem + ".pos")
        d["N"].astype(np.float32).tofile(stem + ".nrm")
        # the coarse levels without the tuft cards
        F[~np.isin(d["tag"][F[:, 0]], (5, 8))].tofile(stem + ".idx")
        levels = spec.get("levels", (1500, 400))
        print(subprocess.run(["node", f"{HERE}/lods.mjs", stem, *map(str, levels)], cwd=ROOT, check=True,
                             capture_output=True, text=True).stdout.strip())
        lists = [F.ravel()] + [np.fromfile(f"{stem}.{t}.idx", np.uint32) for t in levels]
        lo, hi = V.min(0), V.max(0)
        q = np.round((V - lo) / (hi - lo) * 65535 - 32768).astype(np.int16)
        pos = np.zeros((len(V), 4), np.int16)
        pos[:, :3] = q
        n = np.zeros((len(V), 4), np.int8)
        n[:, :3] = np.round(d["N"] * 127).astype(np.int8)
        n[:, 3] = d["tag"].astype(np.int8)
        u = np.round(np.clip(uv, 0, 1) * 65535).astype(np.uint16)
        parts = [pos.tobytes(), n.tobytes(), u.tobytes(), d["joints"].tobytes(), d["weights"].tobytes()]
        sizes = []
        for p in parts:
            chunks.append(pad4(p))
            sizes.append(len(chunks[-1]))
        lods = []
        for L in lists:
            b = pad4(L.astype(np.uint16).tobytes())
            lods.append({"count": int(len(L)), "size": len(b)})
            chunks.append(b)
        bones = eval(str(d["bones"][0]))
        for b in bones:
            b["head"] = [round(v * s, 5) for v in b["head"]]
        size = sum(sizes) + sum(L["size"] for L in lods)
        # the tip of the tail: the farthest point of the tail from its root
        t1 = np.array(bones[11]["head"])
        on = np.isin(d["joints"][:, 0], (12, 13)) & np.isin(d["tag"], (0, 5, 8))
        tip = V[on][np.argmax(np.linalg.norm(V[on] - t1, axis=1))] if on.any() else t1
        beasts.append({
            "name": name,
            "vertices": int(len(V)),
            "min": [float(x) for x in lo],
            "max": [float(x) for x in hi],
            "offset": offset,
            "sizes": sizes,
            "lods": lods,
            "bones": bones,
            "nose": [v * s for v in spec["nose"]],
            "feet": {k: [x * s for x in v] for k, v in spec["feet"].items()},
            "height": spec["height"] * s,
            "tail": [round(float(x), 5) for x in tip],
        })
        offset += size
        print(name, len(V), "vertices", [L["count"] // 3 for L in lods], "tris", size // 1024, "kB")
    header = json.dumps({"beasts": beasts}, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    out = f"{ROOT}/public/beasts"
    os.makedirs(out, exist_ok=True)
    # gzipped: about a third smaller; the game unpacks it while loading
    with open(f"{out}/{group}.bin.gz", "wb") as raw, gzip.GzipFile(fileobj=raw, mode="wb", compresslevel=9, mtime=0) as f:
        f.write(b"BST1")
        f.write(np.uint32(len(header)).tobytes())
        f.write(header)
        for c in chunks:
            f.write(c)
    atlas.save(f"{out}/{group}.webp", quality=80, method=6, alpha_quality=100)
    normals.save(f"{out}/{group}_n.webp", quality=72, method=6, use_sharp_yuv=True)
    for e in ("bin.gz", "webp"):
        print(group, e, os.path.getsize(f"{out}/{group}.{e}") // 1024, "kB")
    print(group, "_n.webp", os.path.getsize(f"{out}/{group}_n.webp") // 1024, "kB")


if __name__ == "__main__":
    pack(sys.argv[1], sys.argv[2], sys.argv[3:])
