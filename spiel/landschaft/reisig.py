"""Branch cards. Red is coverage, green light, blue frost, alpha a dither tile."""
from math import cos, sin, pi
from pathlib import Path
from random import Random

import numpy as np
from PIL import Image, ImageDraw

ordner = Path(__file__).resolve().parents[1] / "godot/natur"
r = Random(93482).uniform


def laubholz(art):
    bild = Image.new("RGB", (512, 512))
    stift = ImageDraw.Draw(bild)

    def ast(x, y, a, lang, dick, n):
        schritte = 4
        for i in range(schritte):
            a += r(-1, 1) * [.14, .39, .09][art]
            a += .16 * (1 if a > 0 else -1) if art == 2 and n < 3 else -.05 * a
            w = lang / schritte
            u, v = x + sin(a)*w, y - cos(a)*w
            if min(u, v, 512-u, 512-v) < 6:
                break
            b = max(1, round(dick * (1-i*.11)))
            k = int(r(100, 145)+12*(4-n))
            stift.line((x,y,u,v), (255,k,25), b)
            stift.line((x,y-b*.28,u,v-b*.28), (255,k+32,int(r(130,255))), max(1,b//3))
            if n > 0 and i > 0:
                s = (-1)**i
                if art == 2:
                    winkel = (1 if a > 0 else -1)*r(2.44,3.01) if n < 4 else s*r(.8,1.3)
                else:
                    winkel = a + s * r(.36, 1.15)
                ast(u,v,winkel,lang*r(.39,.66),dick*.48,n-1)
            x, y = u, v
        if n > 0:
            ast(x,y,a+r(-.31,.31),lang*.54,dick*.52,n-1)
        elif art != 2:
            stift.ellipse((x-1.6,y-2,x+1.6,y+2),(255,167,90))

    ast(256,510,0,248,14,4)
    for s in (-1,1):
        ast(256,490,s*.52,203,9,3)
    return bild


def nadeln():
    bild = Image.new("RGB", (512,512))
    stift = ImageDraw.Draw(bild)

    def trieb(x,y,a,l,k):
        for i in range(24):
            f = i/24
            p,q = x+sin(a)*l*f,y-cos(a)*l*f
            for s in (-1,1):
                b = a+s*r(.23,1.35)*(1-f*.63)
                h = r(10,23)*(1-f*.46)
                licht = min(255,round(k*r(.74,1.25)*(.79+.49*f)))
                stift.line((p,q,p+sin(b)*h,q-cos(b)*h),(255,licht,licht),round(3-f*1.7))

    stift.line((256,510,256,40),(255,61,24),12)
    for j in range(7):
        for s in (-1,1):
            t = (j+r(-.23,.23))/7
            l = r(150,221)*(1-.68*t)
            a = s*r(.56,1.10)
            k = r(113,169)*(1+.29*t)
            for i in range(10):
                f = i/10
                x,y = 256+sin(a)*l*f,488-383*t-cos(a)*l*f
                trieb(x,y,a+(-1)**i*.69,r(27,58)*(1-.47*t),k*(.76+.42*f))
            trieb(x,y,a,42,k*1.27)
    trieb(256,119,0,89,217)
    return bild


def blau():
    # Place the next sample in the largest remaining void on the torus.
    n = 64
    zufall = np.random.default_rng(954)
    y,x = np.indices((n,n))
    kern = np.exp(-(np.minimum(x,n-x)**2+np.minimum(y,n-y)**2)/3.2)
    dichte = zufall.random((n,n))*.001
    muster = np.empty((n,n),np.uint8)
    for i in range(n*n):
        p = np.unravel_index(dichte.argmin(), dichte.shape)
        muster[p] = i//16
        dichte[p] = np.inf
        dichte += np.roll(kern,p,(0,1))
    return Image.fromarray(np.tile(muster,(16,16)))


atlas = Image.new("RGB", (1024,1024))
for i in range(4):
    atlas.paste(laubholz(i) if i<3 else nadeln(), (512*(i%2),512*(i//2)))
atlas.putalpha(blau())
atlas.save(ordner/"reisig.png")
