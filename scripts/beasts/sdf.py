"""Signed distance volumes for the beasts: ellipsoids, tapered capsules and
rounded boxes, smoothly united. Every volume belongs to one bone, or blends
along its length from one bone to the next; the weights come from there."""

import numpy as np


def rot(pitch=0.0, yaw=0.0, roll=0.0):
    """Rotation about x (nose down positive), then y, then z."""
    cx, sx = np.cos(pitch), np.sin(pitch)
    cy, sy = np.cos(yaw), np.sin(yaw)
    cz, sz = np.cos(roll), np.sin(roll)
    rx = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    rz = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    return ry @ rx @ rz


def smin(a, b, k):
    if k <= 0:
        return np.minimum(a, b)
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * k * 0.25


def smax(a, b, k):
    return -smin(-a, -b, k)


class Prim:
    """One volume. `bone` is a name or (name_at_a, name_at_b) for capsules.
    `sub` carves instead of adding. `mirror` makes a left and a right copy
    with bones ending in _l and _r."""

    def __init__(self, kind, k, bone, sub=False, **p):
        self.kind, self.k, self.bone, self.sub, self.p = kind, k, bone, sub, p

    def local(self, P):
        c = self.p.get("c")
        R = self.p.get("R")
        Q = P - c
        return Q @ R if R is not None else Q

    def dist(self, P):
        p = self.p
        if self.kind == "ell":
            Q = self.local(P)
            r = p["r"]
            k0 = np.linalg.norm(Q / r, axis=1)
            k1 = np.linalg.norm(Q / (r * r), axis=1)
            return k0 * (k0 - 1) / np.maximum(k1, 1e-9)
        if self.kind == "box":
            Q = self.local(P)
            b, rr = p["b"], p["round"]
            q = np.abs(Q) - (b - rr)
            return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(axis=1), 0) - rr
        if self.kind == "cone":
            return round_cone(P, p["a"], p["b"], p["ra"], p["rb"])
        if self.kind == "plane":
            return (P - p["c"]) @ p["n"]
        raise ValueError(self.kind)

    def along(self, P, heads=None):
        """0 at a, 1 at b: where on a capsule a point lies; other volumes
        blend between the heads of their two bones."""
        if self.kind == "cone":
            a, b = self.p["a"], self.p["b"]
        else:
            a, b = (np.array(heads[n if not n.endswith("_r") else n[:-2] + "_l"], float) for n in self.bone)
            if self.bone[0].endswith("_r"):
                a[0], b[0] = -a[0], -b[0]
        ab = b - a
        return np.clip(((P - a) @ ab) / (ab @ ab), 0, 1)

    def bounds(self):
        p = self.p
        if self.kind == "cone":
            r = max(p["ra"], p["rb"])
            lo = np.minimum(p["a"], p["b"]) - r
            hi = np.maximum(p["a"], p["b"]) + r
        elif self.kind == "plane":
            return None
        else:
            ext = p["r"] if self.kind == "ell" else p["b"]
            R = p.get("R")
            e = np.abs(R) @ ext if R is not None else ext
            lo, hi = p["c"] - e, p["c"] + e
        return lo - self.k - 0.002, hi + self.k + 0.002


def round_cone(P, a, b, r1, r2):
    # Inigo Quilez, exact distance to a capsule with two radii
    ba = b - a
    l2 = ba @ ba
    rr = r1 - r2
    a2 = l2 - rr * rr
    il2 = 1.0 / l2
    pa = P - a
    y = pa @ ba
    z = y - l2
    xv = pa * l2 - np.outer(y, ba)
    x2 = np.einsum("ij,ij->i", xv, xv)
    y2 = y * y * l2
    z2 = z * z * l2
    k = np.sign(rr) * rr * rr * x2
    out = (np.sqrt(x2 * a2 * il2) + y * rr) * il2 - r1
    m1 = np.sign(z) * a2 * z2 > k
    m2 = np.sign(y) * a2 * y2 < k
    out = np.where(m1, np.sqrt(x2 + z2) * il2 - r2, out)
    out = np.where(m2 & ~m1, np.sqrt(x2 + y2) * il2 - r1, out)
    return out


def mirrored(bone):
    if isinstance(bone, tuple):
        return tuple(mirrored(b) for b in bone)
    if bone.endswith("_l"):
        return bone[:-2] + "_r"
    return bone


class Body:
    def __init__(self):
        self.prims = []
        # displacements: f(P) -> offset added to the field (negative grows)
        self.relief = []

    def _add(self, prim, mirror):
        self.prims.append(prim)
        if mirror:
            q = Prim(prim.kind, prim.k, mirrored(prim.bone), prim.sub, **dict(prim.p))
            for key in ("c", "a", "b"):
                if key in q.p:
                    v = np.array(q.p[key], float).copy()
                    v[0] = -v[0]
                    q.p[key] = v
            if "R" in q.p and q.p["R"] is not None:
                M = np.diag([-1.0, 1, 1])
                q.p["R"] = M @ q.p["R"] @ M
            if "n" in q.p:
                n = np.array(q.p["n"], float).copy()
                n[0] = -n[0]
                q.p["n"] = n
            self.prims.append(q)

    def ell(self, c, r, bone, k=0.03, R=None, sub=False, mirror=False):
        self._add(Prim("ell", k, bone, sub, c=np.array(c, float), r=np.array(r, float), R=R), mirror)

    def box(self, c, b, bone, k=0.03, R=None, rnd=0.02, sub=False, mirror=False):
        self._add(Prim("box", k, bone, sub, c=np.array(c, float), b=np.array(b, float), R=R, round=rnd), mirror)

    def cone(self, a, b, ra, rb, bone, k=0.03, sub=False, mirror=False):
        self._add(Prim("cone", k, bone, sub, a=np.array(a, float), b=np.array(b, float), ra=ra, rb=rb), mirror)

    def chain(self, pts, radii, bones, k=0.03, mirror=False):
        """Capsules through a row of points; bones per point (blending)."""
        for i in range(len(pts) - 1):
            b = bones[i] if bones[i] == bones[i + 1] else (bones[i], bones[i + 1])
            self.cone(pts[i], pts[i + 1], radii[i], radii[i + 1], b, k, mirror=mirror)

    def grow(self, bones, centre, k, lift=(0, 0, 0)):
        """Scale the volumes of some bones about a point, and move them."""
        c = np.array(centre, float)
        for p in self.prims:
            names = p.bone if isinstance(p.bone, tuple) else (p.bone,)
            if not all(n in bones for n in names):
                continue
            for key in ("a", "b") if p.kind == "cone" else ("c",):
                p.p[key] = c + (np.array(p.p[key], float) - c) * k + lift
            if p.kind == "ell":
                p.p["r"] = np.array(p.p["r"], float) * k
            elif p.kind == "box":
                p.p["b"] = np.array(p.p["b"], float) * k
                p.p["round"] *= k
            elif p.kind == "cone":
                p.p["ra"] *= k
                p.p["rb"] *= k
            p.k *= k

    def warp(self, f, S):
        """Carry every volume through a change of proportions: f moves
        points, S(p) gives the stretch along x, y, z there."""
        for p in self.prims:
            keys = ("a", "b") if p.kind == "cone" else ("c",)
            mid = np.mean([np.array(p.p[k], float) for k in keys], 0)
            s = np.asarray(S(mid), float)
            for k in keys:
                p.p[k] = np.asarray(f(np.array(p.p[k], float)), float)
            if p.kind == "cone":
                d = p.p["b"] - p.p["a"]
                d = d / (np.linalg.norm(d) + 1e-9)
                e1 = np.cross(d, [0, 0, 1] if abs(d[2]) < 0.9 else [1, 0, 0])
                e1 /= np.linalg.norm(e1)
                e2 = np.cross(d, e1)
                q = 0.5 * (np.linalg.norm(s * e1) + np.linalg.norm(s * e2))
                p.p["ra"] *= q
                p.p["rb"] *= q
                p.k *= q
                continue
            R = p.p.get("R")
            axes = np.eye(3) if R is None else np.asarray(R)
            q = np.array([np.linalg.norm(s * axes[:, i]) for i in range(3)])
            key = "r" if p.kind == "ell" else "b"
            p.p[key] = np.array(p.p[key], float) * q
            if p.kind == "box":
                p.p["round"] *= q.min()
            p.k *= float(np.cbrt(q.prod()))

    def drop(self, *bones):
        """Remove the volumes of these bones (to replace them)."""
        def hit(b):
            names = b if isinstance(b, tuple) else (b,)
            return any(n.startswith(x) for n in names for x in bones)
        self.prims = [p for p in self.prims if not hit(p.bone)]

    def bounds(self):
        lo = np.full(3, 1e9)
        hi = np.full(3, -1e9)
        for p in self.prims:
            if p.sub:
                continue
            b = p.bounds()
            if b is None:
                continue
            lo = np.minimum(lo, b[0])
            hi = np.maximum(hi, b[1])
        return lo, hi

    def field(self, step):
        lo, hi = self.bounds()
        lo -= 3 * step
        hi += 3 * step
        n = np.ceil((hi - lo) / step).astype(int) + 1
        xs = [lo[i] + np.arange(n[i]) * step for i in range(3)]
        F = np.full(n, 1.0, np.float32)
        for p in self.prims:
            b = p.bounds()
            if b is None:
                sl = (slice(0, n[0]), slice(0, n[1]), slice(0, n[2]))
            else:
                i0 = np.clip(np.floor((b[0] - lo) / step).astype(int), 0, n - 1)
                i1 = np.clip(np.ceil((b[1] - lo) / step).astype(int) + 1, 0, n)
                if np.any(i1 <= i0):
                    continue
                sl = tuple(slice(i0[i], i1[i]) for i in range(3))
            X, Y, Z = np.meshgrid(xs[0][sl[0]], xs[1][sl[1]], xs[2][sl[2]], indexing="ij")
            P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
            d = p.dist(P).reshape(X.shape).astype(np.float32)
            F[sl] = smax(F[sl], -d, p.k) if p.sub else smin(F[sl], d, p.k)
        if self.relief:
            X, Y, Z = np.meshgrid(*xs, indexing="ij")
            near = np.abs(F) < 0.05
            P = np.stack([X[near], Y[near], Z[near]], 1)
            off = np.zeros(len(P), np.float32)
            for f in self.relief:
                off += f(P)
            F[near] += off
        return F, lo, step

    def distance(self, P):
        """The united field at arbitrary points (for normals when painting)."""
        F = np.full(len(P), 1.0)
        for p in self.prims:
            b = p.bounds()
            if b is not None:
                m = np.all((P >= b[0]) & (P <= b[1]), axis=1)
                if not m.any():
                    continue
            else:
                m = np.ones(len(P), bool)
            d = p.dist(P[m])
            F[m] = smax(F[m], -d, p.k) if p.sub else smin(F[m], d, p.k)
        for f in self.relief:
            F += f(P)
        return F

    def gradient(self, P, h=0.0015):
        e = np.eye(3) * h
        g = np.stack([self.distance(P + e[i]) - self.distance(P - e[i]) for i in range(3)], 1)
        return g / np.maximum(np.linalg.norm(g, axis=1, keepdims=True), 1e-9)

    def influence(self, P, names, heads):
        """Bone weights from the volumes: each counts by how close it is
        compared to the closest, spread over its bone or its two bones."""
        W = np.zeros((len(P), len(names)))
        D = []
        for p in self.prims:
            if p.sub or p.kind == "plane" or p.bone is None:
                continue
            D.append((p, p.dist(P)))
        dmin = np.min(np.stack([d for _, d in D]), axis=0)
        for p, d in D:
            tau = max(p.k, 0.004) * 0.7
            w = np.exp(-np.maximum(d - dmin, 0) / tau)
            if isinstance(p.bone, tuple):
                t = p.along(P, heads)
                t = t * t * (3 - 2 * t)
                W[:, names.index(p.bone[0])] += w * (1 - t)
                W[:, names.index(p.bone[1])] += w * t
            else:
                W[:, names.index(p.bone)] += w
        return W / W.sum(1, keepdims=True)
