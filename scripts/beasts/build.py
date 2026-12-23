"""Build one beast: volumes -> mesh -> attachments -> weights -> UVs ->
painted texture. Writes <out>/<name>.npz and preview images.

    python3 scripts/beasts/build.py cow /var/tmp/beasts [--shape]
"""

import importlib
import sys
import time
import numpy as np

sys.path.insert(0, __file__.rsplit("/", 1)[0])
import mesh as M  # noqa: E402
import preview  # noqa: E402
from rig import NAMES, skeleton  # noqa: E402


def build(name, out, shape_only=False):
    spec = importlib.import_module(name).SPEC
    t = time.time()
    body = spec["body"]()
    V, F = M.surface(body, spec["step"], spec["target"])
    print(name, "surface", len(F), "tris", f"{time.time() - t:.1f}s")
    N = body.gradient(V)
    W = body.influence(V, NAMES, spec["heads"])
    W = M.smooth_weights(W, F, spec.get("smooth", 3))
    tag = np.zeros(len(V))
    pieces = [M.Piece(V, F, W, tag, N)]
    pieces += spec["attachments"](NAMES)
    body.heads = spec["heads"]
    pieces += M.tufts(body, NAMES, spec.get("cards", lambda b: [])(body))
    # one mesh
    Vs, Fs, Ws, Ts, Ns, Us = [], [], [], [], [], []
    o = 0
    for p in pieces:
        Vs.append(p.V)
        Fs.append(p.F + o)
        Ws.append(p.W)
        Ts.append(p.tag)
        Ns.append(p.N if p.N is not None else M.normals(p.V, p.F))
        cu = np.full((len(p.V), 3), np.nan)
        if p.uv is not None:
            cu[:, :2] = p.uv
            cu[:, 2] = p.variant
        Us.append(cu)
        o += len(p.V)
    V, F, W, tag, N = (np.vstack(Vs), np.vstack(Fs), np.vstack(Ws), np.concatenate(Ts), np.vstack(Ns))
    cards = np.vstack(Us)
    print(name, "with attachments", len(F), "tris")
    dom = W.argmax(1)
    rng = np.random.default_rng(3)
    pal = rng.uniform(0.35, 1, (len(NAMES), 3))
    C = pal[dom]
    C[tag == 1] = 0.1
    preview.sheet(f"{out}/{name}-shape.png", V, F, C, N)
    head = np.array(spec["heads"]["head"])
    preview.sheet(f"{out}/{name}-head.png", V, F, np.full((len(V), 3), 0.8), N,
                  views=((1.5708, 0), (0.7, 0.1), (0.0, 0.05), (-0.7, 0.3)), size=(420, 420), zoom=spec.get("headzoom", 650),
                  centre=np.array(spec.get("headat", head + np.array([0, -0.08, 0.15]))))
    np.savez(f"{out}/{name}-mesh.npz", V=V, F=F, W=W, tag=tag, N=N, cards=cards)
    if shape_only:
        return
    import paint

    paint.finish(name, spec, body, V, F, W, tag, N, out, skeleton(spec["heads"]), cards)


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    build(args[0], args[1], "--shape" in sys.argv)
