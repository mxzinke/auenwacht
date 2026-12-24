from math import sin, cos, sqrt
import numpy as np

E = np.eye(3)


def norm(v):
    return sqrt(v @ v)


def einheit(v):
    return v / norm(v)


def rahmen(v, p):
    z = einheit(v)
    y = einheit(p - z * (z @ p))
    a, b, c = z
    d, e, f = y
    return np.column_stack(([e * c - f * b, f * a - d * c, d * b - e * a], y, z))


def rx(t):
    c, s = cos(t), sin(t)
    return np.array([[1.0, 0, 0], [0, c, -s], [0, s, c]])


def ry(t):
    c, s = cos(t), sin(t)
    return np.array([[c, 0, s], [0, 1.0, 0], [-s, 0, c]])


def rz(t):
    c, s = cos(t), sin(t)
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1.0]])


def weich(t):
    t = min(1, max(0, t))
    return t * t * (3 - 2 * t)


def kurve(t, *punkte):
    for (a, x), (b, y) in zip(punkte, punkte[1:]):
        if t <= b:
            return x + (y - x) * weich((t - a) / (b - a))
    return punkte[-1][1]


def griff(f, h):
    s = 1 if h == 10 else -1
    basis = rahmen(f.lokal[h + 1], np.array([0.0, 0.74, 0.66]))
    ort = basis @ np.array([-0.019 * s, 0.0, 0.109]) * norm(f.lokal[h + 1]) / 0.156
    return ort, basis


