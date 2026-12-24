"""Branch cards. Red is coverage, green light, blue frost, alpha canopy and blue noise."""
from math import cos, sin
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

    def trieb(x,y,dx,dy,hell,breite):
        # Needles run along the rachis. Leave gaps between neighbouring twigs.
        l=(dx*dx+dy*dy)**.5
        u,v=dx/l,dy/l
        stift.line((x,y,x+dx,y+dy),(255,73,55),max(2,round(breite*.51)))
        n=round(l*.46)
        for i in range(n):
            t=i/n
            p,q=x+dx*t,y+dy*t
            k=hell*(.69+.67*t)
            for s in (-1,1):
                lang=breite*r(.84,1.56)*(1-.67*t**3)
                quer=s*lang*r(.58,.93)
                licht=min(255,int(k*r(.76,1.19)))
                stift.line((p,q,p+u*lang-v*quer,q+v*lang+u*quer),
                           (255,licht,min(255,int(licht*r(.76,1.31)))),3)


    for j in range(13):
        for s in (-1,1):
            t=(j+r(-.20,.20))/13
            l=(1.-t)**.75*r(174,217)
            p=256+10*sin(t*4.3)
            q=493-427*t
            trieb(p,q,l*s,-l*r(.71,.93),r(118,179),14*(1.-t*.32))
    for j in range(4):
        t=j/4
        trieb(256+10*sin(t*4.3),509-117*j,10*(sin((t+.25)*4.3)-sin(t*4.3)),-121,105+29*j,14-j)
    return bild


def blau():
    # Void-and-cluster ranks, starting from a relaxed sparse seed on a torus.
    n = 64
    zufall = np.random.default_rng(954)
    y,x = np.indices((n,n))
    kern = np.exp(-(np.minimum(x,n-x)**2+np.minimum(y,n-y)**2)/4.3)
    dichte = np.zeros_like(kern)
    auswahl = np.zeros_like(kern,bool)
    muster = np.empty((n,n),np.uint8)

    def setze(i,an):
        p = divmod(i,n)
        auswahl[p] = an
        dichte[:] += np.roll(kern,p,(0,1)) * (1 if an else -1)

    def eng():
        return np.where(auswahl,dichte,-np.inf).argmax()

    def frei():
        return np.where(auswahl,np.inf,dichte).argmin()

    m = n*n//10
    for i in zufall.choice(n*n,m,replace=False):
        setze(i,True)
    while True:
        i = eng()
        setze(i,False)
        j = frei()
        setze(j,True)
        if i==j:
            break
    anfang = auswahl.copy(),dichte.copy()
    for k in reversed(range(m)):
        i = eng()
        muster.flat[i] = k//16
        setze(i,False)
    auswahl,dichte = anfang
    for k in range(m,n*n):
        i = frei()
        muster.flat[i] = k//16
        setze(i,True)
    return Image.fromarray(muster)


def schatten():
    # A soft-edged perforated canopy. Reserve the top left tile for dithering.
    rng = np.random.default_rng(517)
    y,x = np.indices((1024,1024))/512.-1.
    def korn(n):
        bild = Image.fromarray(rng.standard_normal((n,n)).astype(np.float32))
        return np.asarray(bild.resize((1024,1024),Image.Resampling.BICUBIC))

    r = np.hypot(x,y)
    winkel = np.arctan2(y,x)
    form = .79+.061*np.sin(7*winkel)+.057*np.sin(11*winkel+1.35)-r
    dicht = np.minimum(.194,form*1.18)+.067*korn(12)+.079*korn(36)+.097*korn(91)+.119*korn(210)
    bild = Image.fromarray(np.uint8(255*np.clip(.5+2.17*dicht,0,1)))
    bild.paste(blau(),(0,0))
    return bild


atlas = Image.new("RGB", (1024,1024))
for i in range(4):
    atlas.paste(laubholz(i) if i<3 else nadeln(), (512*(i%2),512*(i//2)))
atlas.putalpha(schatten())
atlas.save(ordner/"reisig.png")
