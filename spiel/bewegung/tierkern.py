"""The slow loops of tierform.py in a file of their own, so that they are compiled only once."""

import os

import numpy as np
from numba import njit, prange, set_num_threads

set_num_threads(int(os.environ.get("FAEDEN", 3)))
TAFEL = 96


@njit(fastmath=True, inline="always")
def _einzeln(px, py, pz, typ, a, r, m, tafel):
    dx, dy, dz = px - a[0], py - a[1], pz - a[2]
    x = dx * r[0, 0] + dy * r[1, 0] + dz * r[2, 0]
    y = dx * r[0, 1] + dy * r[1, 1] + dz * r[2, 1]
    z = dx * r[0, 2] + dy * r[1, 2] + dz * r[2, 2]
    if typ == 0:
        l, r1, r2, su, sv = m[0], m[1], m[2], m[3], m[4]
        qx, qy = x / su, y / sv
        q = np.sqrt(qx * qx + qy * qy)
        s = np.sqrt(x * x + y * y) / q if q > 1e-9 else min(su, sv)
        b = (r1 - r2) / max(l, 1e-6)
        if abs(b) >= 0.999:
            d1 = np.sqrt(q * q + z * z) - r1
            d2 = np.sqrt(q * q + (z - l) ** 2) - r2
            return min(d1, d2) * min(1.0, s)
        c = np.sqrt(1 - b * b)
        k = -b * q + c * z
        if k < 0:
            d = np.sqrt(q * q + z * z) - r1
        elif k > c * l:
            d = np.sqrt(q * q + (z - l) ** 2) - r2
        else:
            d = q * c + z * b - r1
        if d > 0:
            # Beyond the end of a flat cone this factor turns about the axis: levelled out there, or the skin cracks along it.
            w = min(q / (0.5 * max(r1, r2)), 1.0)
            w = w * w * (3 - 2 * w)
            return d * (min(1.0, s) * w + min(1.0, 0.5 * (su + sv)) * (1 - w))
        return d * s
    l, e = m[0], m[1]
    t = z / l
    ausser = 0.0
    if t < 0:
        ausser = -z
        t = 0.0
    elif t > 1:
        ausser = z - l
        t = 1.0
    f = t * (TAFEL - 1)
    i = min(int(f), TAFEL - 2)
    f -= i
    oben = tafel[i, 0] * (1 - f) + tafel[i + 1, 0] * f
    unten = tafel[i, 1] * (1 - f) + tafel[i + 1, 1] * f
    breit = tafel[i, 2] * (1 - f) + tafel[i + 1, 2] * f
    mitte = tafel[i, 3] * (1 - f) + tafel[i + 1, 3] * f
    h = max(oben - mitte if y > mitte else mitte - unten, 1e-4)
    breit = max(breit, 1e-4)
    u, v = abs(x) / breit, abs(y - mitte) / h
    q = (u**e + v**e) ** (1 / e)
    lang = np.sqrt(x * x + (y - mitte) ** 2)
    if q > 1e-6:
        d = lang * (1 - 1 / q) if q > 0.05 else -min(breit, h)
    else:
        d = -min(breit, h)
    # Along a slanting wall the true distance is shorter.
    steil = 0.80 if ausser == 0 else 1.0
    d *= steil
    if ausser > 0:
        return np.sqrt(max(d, 0) ** 2 + ausser**2)
    return max(d, -0.9 * min(z, l - z) - 1e-4) if d < 0 else d


@njit(fastmath=True, inline="always")
def _smin(a, b, k):
    if k <= 0:
        return min(a, b)
    h = max(k - abs(a - b), 0.0) / k
    return min(a, b) - h * h * k * 0.25


@njit(parallel=True, fastmath=True, cache=True)
def _feld(p, typ, a, r, m, tafeln, k, vz, gruppe, huelle, d0, d1):
    for n in prange(len(p)):
        x = [1e3, 1e3]
        for i in range(len(typ)):
            g = gruppe[i]
            # Too far off to matter.
            weit = np.sqrt((p[n, 0] - huelle[i, 0]) ** 2 + (p[n, 1] - huelle[i, 1]) ** 2 + (p[n, 2] - huelle[i, 2]) ** 2) - huelle[i, 3]
            if weit * 0.75 > (x[g] + k[i] if vz[i] > 0 else k[i] - x[g]):
                continue
            d = _einzeln(p[n, 0], p[n, 1], p[n, 2], typ[i], a[i], r[i], m[i], tafeln[i])
            x[g] = _smin(x[g], d, k[i]) if vz[i] > 0 else -_smin(-x[g], d, k[i])
        d0[n], d1[n] = x[0], x[1]


@njit(parallel=True, fastmath=True, cache=True)
def _alle(p, typ, a, r, m, tafeln, aus, laengs):
    for n in prange(len(p)):
        for i in range(len(typ)):
            aus[n, i] = _einzeln(p[n, 0], p[n, 1], p[n, 2], typ[i], a[i], r[i], m[i], tafeln[i])
            z = 0.0
            for j in range(3):
                z += (p[n, j] - a[i, j]) * r[i, j, 2]
            laengs[n, i] = z / max(m[i, 0], 1e-6)


@njit(inline="always")
def _wuerfel(i, j, k, saat):
    h = (i * 374761393 + j * 668265263 + k * 1274126177 + saat * 144665) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFF) / 65535.0


@njit(inline="always")
def _rausch(x, y, z, saat):
    i, j, k = int(np.floor(x)), int(np.floor(y)), int(np.floor(z))
    fx, fy, fz = x - i, y - j, z - k
    fx, fy, fz = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy), fz * fz * (3 - 2 * fz)
    s = 0.0
    for a in range(2):
        for b in range(2):
            for c in range(2):
                w = (fx if a else 1 - fx) * (fy if b else 1 - fy) * (fz if c else 1 - fz)
                s += w * _wuerfel(i + a, j + b, k + c, saat)
    return s


@njit(parallel=True, cache=True)
def rauschen(p, f, saat=0, okt=3):
    """Soft noise in space, 0 to 1 with a mean of a half."""
    aus = np.empty(len(p))
    for n in prange(len(p)):
        s, g, w, q = 0.0, 0.0, 1.0, f
        for o in range(okt):
            s += w * _rausch(p[n, 0] * q + 91.7, p[n, 1] * q + 47.3, p[n, 2] * q + 13.9, saat + o)
            g += w
            w *= 0.5
            q *= 2.03
        aus[n] = s / g
    return aus


@njit(parallel=True, cache=True)
def striche(p, fluss, f, lang, saat=0):
    """Noise drawn out along the lie of the hair, 0 to 1."""
    aus = np.empty(len(p))
    n = 9
    for i in prange(len(p)):
        s = 0.0
        for j in range(-n, n + 1):
            t = j * lang / n
            s += _rausch(p[i, 0] * f + fluss[i, 0] * t * f + 57.1, p[i, 1] * f + fluss[i, 1] * t * f + 31.7, p[i, 2] * f + fluss[i, 2] * t * f + 77.3, saat)
        aus[i] = min(1.0, max(0.0, (s / (2 * n + 1) - 0.5) * 2.6 + 0.5))
    return aus


@njit(parallel=True, cache=True)
def _zotten(p, n, nb, s, sn, sf, lang, breit, art, los, aus):
    """The uppermost lock or feather over each point: number, along, across, height."""
    for i in prange(len(p)):
        best, bx, by, bh, bn = -1.0, 0.0, 0.0, 0.0, -1
        for q in range(nb.shape[1]):
            j = nb[i, q]
            if j >= len(s):
                continue
            if n[i, 0] * sn[j, 0] + n[i, 1] * sn[j, 1] + n[i, 2] * sn[j, 2] < 0.1:
                continue
            x = y = 0.0
            sx = sn[j, 1] * sf[j, 2] - sn[j, 2] * sf[j, 1]
            sy = sn[j, 2] * sf[j, 0] - sn[j, 0] * sf[j, 2]
            sz = sn[j, 0] * sf[j, 1] - sn[j, 1] * sf[j, 0]
            dx, dy, dz = p[i, 0] - s[j, 0], p[i, 1] - s[j, 1], p[i, 2] - s[j, 2]
            x = (dx * sf[j, 0] + dy * sf[j, 1] + dz * sf[j, 2]) / lang[j]
            y = (dx * sx + dy * sy + dz * sz) / breit[j]
            if x < 0 or x > 1:
                continue
            if art == 0:  # a wisp of hair, bent a little, pointed
                y += (los[j] - 0.5) * 0.7 * x * x
                w = np.sqrt(max(0.0, 1 - x)) * min(1.0, 0.45 + 2.2 * x)
            else:  # a feather with a round tip
                w = min(1.0, 0.5 + 1.1 * x) if x < 0.62 else np.sqrt(max(0.0, 1 - ((x - 0.62) / 0.38) ** 2))
            v = abs(y) / max(w, 1e-3)
            if v >= 1:
                continue
            rang = x + 0.12 * los[j]
            if rang > best:
                best, bx, by, bn = rang, x, y, j
                rund = 1 - v * v
                bh = (0.35 + 0.65 * x) * (0.45 + 0.55 * np.sqrt(rund)) * min(1.0, (1 - x) * 9 + 0.35)
        aus[i, 0], aus[i, 1], aus[i, 2], aus[i, 3] = bn, bx, by, bh


@njit(parallel=True, cache=True)
def _locken(p, nb, s, sn, sf, weit, los, aus):
    """Curled wool: number of the curl, distance from its middle, height."""
    for i in prange(len(p)):
        best, bn, bh, br = -1e9, -1, 0.0, 1.0
        for q in range(nb.shape[1]):
            j = nb[i, q]
            if j >= len(s):
                continue
            dx, dy, dz = p[i, 0] - s[j, 0], p[i, 1] - s[j, 1], p[i, 2] - s[j, 2]
            h = dx * sn[j, 0] + dy * sn[j, 1] + dz * sn[j, 2]
            dx, dy, dz = dx - h * sn[j, 0], dy - h * sn[j, 1], dz - h * sn[j, 2]
            r = np.sqrt(dx * dx + dy * dy + dz * dz) / (weit * (0.75 + 0.5 * los[j]))
            if r > 1:
                continue
            k = np.sqrt(1 - r * r) + 0.35 * los[j]
            if k > best:
                sx = sn[j, 1] * sf[j, 2] - sn[j, 2] * sf[j, 1]
                sy = sn[j, 2] * sf[j, 0] - sn[j, 0] * sf[j, 2]
                sz = sn[j, 0] * sf[j, 1] - sn[j, 1] * sf[j, 0]
                w = np.arctan2(dx * sx + dy * sy + dz * sz, dx * sf[j, 0] + dy * sf[j, 1] + dz * sf[j, 2])
                dreh = 1 if (int(los[j] * 977) & 1) else -1
                rille = 0.5 + 0.5 * np.cos(dreh * w + los[j] * 40 + r * 11.5)
                best, bn, br = k, j, r
                bh = np.sqrt(1 - r * r) * 0.62 + 0.38 * rille * min(1.0, r * 3)
        aus[i, 0], aus[i, 1], aus[i, 2] = bn, br, bh


@njit(cache=True)
def _streuen(p, r, zellen, dims, reihen):
    da = np.zeros(len(p), np.bool_)
    kopf = -np.ones(dims[0] * dims[1] * dims[2], np.int64)
    kette = -np.ones(len(p), np.int64)
    for i in range(len(p)):
        c = zellen[i]
        frei = True
        for a in range(max(c[0] - 1, 0), min(c[0] + 2, dims[0])):
            for b in range(max(c[1] - 1, 0), min(c[1] + 2, dims[1])):
                for e in range(max(c[2] - 1, 0), min(c[2] + 2, dims[2])):
                    j = kopf[(a * dims[1] + b) * dims[2] + e]
                    while j >= 0 and frei:
                        if (p[i, 0] - p[j, 0]) ** 2 + (p[i, 1] - p[j, 1]) ** 2 + (p[i, 2] - p[j, 2]) ** 2 < r[i] * r[i]:
                            frei = False
                        j = kette[j]
        if frei:
            da[i] = True
            q = (c[0] * dims[1] + c[1]) * dims[2] + c[2]
            kette[i] = kopf[q]
            kopf[q] = i
    return da


@njit(cache=True)
def _rastern(q, tri, nr, ab):
    h, b = nr.shape
    for runde in range(2):
        rand = 0.0 if runde == 0 else 0.75
        for t in range(len(tri)):
            ax, ay = q[tri[t, 0]]
            bx, by = q[tri[t, 1]]
            cx, cy = q[tri[t, 2]]
            det = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
            if abs(det) < 1e-9:
                continue
            for y in range(max(0, int(min(ay, by, cy) - 1.5)), min(h, int(max(ay, by, cy) + 2.5))):
                for x in range(max(0, int(min(ax, bx, cx) - 1.5)), min(b, int(max(ax, bx, cx) + 2.5))):
                    if nr[y, x] >= 0:
                        continue
                    px, py = x + 0.5 - ax, y + 0.5 - ay
                    u = (px * (cy - ay) - (cx - ax) * py) / det
                    v = ((bx - ax) * py - px * (by - ay)) / det
                    ra = rand * np.sqrt((cx - ax) ** 2 + (cy - ay) ** 2) / abs(det)
                    rb = rand * np.sqrt((bx - ax) ** 2 + (by - ay) ** 2) / abs(det)
                    rc = rand * np.sqrt((bx - cx) ** 2 + (by - cy) ** 2) / abs(det)
                    if u >= -ra and v >= -rb and u + v <= 1 + rc:
                        nr[y, x] = t
                        ab[y, x, 0], ab[y, x, 1] = u, v


@njit(cache=True)
def _reihen(k, breit, hoch):
    """Places boxes along a skyline, big ones first."""
    aus = np.full((len(k), 2), -1, np.int64)
    dach = np.zeros(breit, np.int64)
    for i in np.argsort(-(k[:, 1] * 4 + k[:, 0])):
        b, h = k[i]
        if b > breit:
            aus[0, 0] = -1
            return aus
        best, bx = 1 << 40, -1
        x = 0
        while x + b <= breit:
            m = 0
            j = x + b - 1
            while j >= x:
                if dach[j] > m:
                    m = dach[j]
                    if m >= best:
                        break
                j -= 1
            if m < best:
                best, bx = m, x
                x += 2
            else:
                # Nothing fits before this roof is passed.
                x = max(x + 2, j + 1)
        if best + h > hoch:
            aus[:] = -1
            return aus
        dach[bx : bx + b] = best + h
        aus[i, 0], aus[i, 1] = bx, best
    return aus
