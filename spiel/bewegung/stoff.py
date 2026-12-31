"""Paint in flat pattern space, then derive the tangent-space relief."""

import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy.ndimage import gaussian_filter

Y, X = np.mgrid[:512, :512].astype("f")
sin, cos, exp = np.sin, np.cos, np.exp


def fleck(x, y, a, b):
    return exp(-(((X - x) / a) ** 2 + ((Y - y) / b) ** 2))


def mischen(bild, maske, farbe):
    bild += np.clip(maske, 0, 1)[:, :, None] * (farbe - bild)


def linien(bild, punkte, farbe, dicke):
    stift = ImageDraw.Draw(bild)
    stift.line(punkte, fill=farbe, width=dicke, joint="curve")


def naht(bild, punkte, gold=False):
    linien(bild, punkte, "#513622", 6)
    linien(bild, punkte, "#dfb25b" if gold else "#c9ab7f", 3)
    for a, b in zip(punkte, punkte[1:]):
        n = max(1, int(np.linalg.norm(np.subtract(a, b)) / 6))
        for p, q in zip(np.linspace(a, b, n + 1), np.linspace(a, b, n + 1)[1:]):
            linien(bild, [tuple(p), tuple((p + q) / 2)], "#ffedbb", 1)


def glatt(punkte, schritte=8):
    """A soft curve through these points."""
    p = np.array([punkte[0], *punkte, punkte[-1]], dtype="f")
    t = np.linspace(0, 1, schritte, endpoint=False)[:, None]
    aus = [0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3) for a, b, c, d in zip(p, p[1:], p[2:], p[3:])]
    return [tuple(q) for q in np.concatenate([*aus, p[-1:]])]


def gesicht(n, korn):
    frau, kind = 8 <= n < 16, n >= 16
    # The last two are strangers with a mask and with spectacles.
    jung = kind and n < 22
    i = n % 8
    alt = (i in (2,4,7) if frau else i in (3,4,7)) and not kind
    # Brow tilt, lid depth, smile, asymmetry, gaze.
    neig, lid, lach, schief, blick = [
        (8, 8, 19, 9, -4), (-9, 0, -6, -2, 6), (-4, 7, 27, -8, 0), (1, 8, 10, 4, -2),
        (-7, 3, -9, 2, 5), (7, 10, 30, 2, 0), (12, 4, 3, -10, -5), (2, 11, 34, 3, 0),
        (2, 7, 15, 8, 2), (7, 8, 30, -2, -3), (-7, 5, 5, -9, 0), (1, 7, -3, 3, -7),
        (4, 11, 28, -5, 0), (14, 6, 8, -9, 3), (0, 3, 20, -3, 4), (7, 6, 18, 5, 2),
        (-1, 5, 26, 6, 3), (-11, 0, 3, -3, -6), (0, 4, 13, -5, 3), (6, 9, 28, -4, 1),
        (16, 2, -15, 2, -2), (1, 7, 11, 9, 8), (9, 3, 14, 2, -3), (0, 5, -6, -3, 4),
    ][n]
    # Most villagers mean well. Only two of them sulk, and a child that sulks is no villain.
    if n==20:
        neig,schief=8,0
    elif neig > 3 and n!=13:
        neig = 3 + (neig - 3) * .25
    bild = np.full((512,512,3),[218,153,110],dtype="f")
    bild += korn[:,:,None]*3
    mischen(bild,fleck(256,210,157,179)*.66,[255,204,147])
    mischen(bild,np.clip((Y-345)/135,0,.1 if jung else .54),[102,51,39])
    for s in (-1,1):
        mischen(bild,fleck(256+s*78,262,38,32)*.5 if jung else fleck(256+s*83,252,51,38)*(.64 if kind else .48),[224,92,66] if jung else [209,72,48])
        mischen(bild,fleck(256+s*61,184,48,30)*(.42 if jung else .68),[107,57,39])
        mischen(bild,fleck(256+s*24,246,12,42)*.34,[121,55,37])
    mischen(bild,fleck(256,264,31,24)*.73,[186,70,47])
    mischen(bild,fleck(254,248,14,24)*.8,[255,216,155])
    if alt:
        # A cool shadow below the lids, warm light on the cheek underneath it.
        for s in (-1, 1):
            mischen(bild, fleck(256+s*62,226,39,14)*.45, [102,59,53])
            mischen(bild, fleck(256+s*68,240,29,9)*.35, [248,193,142])
        # Caps and coifs replace the hair mesh. Leave the silver roots on the skin beneath them.
        x = X-256
        rand = 86 + 8*sin(x*.047+i) + 10*cos(x*.021) + .002*x*x
        locke = abs(x) - (120 + 8*sin(Y*.037+i) + 3*sin(Y*.16))
        kante = np.maximum(rand-Y, np.minimum(locke, 211+11*sin(x*.1)-Y))
        strich = sin(x*.42+Y*.24+i)*11 + cos(x*.23+Y*.11)*14 + korn*4
        silber = np.array([202,197,182]) + (strich-32*np.clip((14-kante)/15,0,1))[:,:,None]
        mischen(bild, (kante+2*sin(x*.57+Y*.13)+3)/6, silber)
    if jung:
        # Freckles, thick over the nose and thinner out to the cheeks. Whoever has red hair has more of them.
        zufall=np.random.default_rng(n)
        for _ in range(64 if n in (20,16) else 34):
            x,y=zufall.normal(256,58),zufall.normal(247,13)
            mischen(bild,fleck(x,y,2.6,3.2)*zufall.uniform(.35,.75),[166,84,44])
    bild=Image.fromarray(bild.clip(0,255).astype('B'))
    stift=ImageDraw.Draw(bild)
    if alt:
        for j in (0, 1):
            falte = [(256+x, 111+16*j+4*sin(x*.04+i)+.001*x*x) for x in range(-58+j*9,59-j*6)]
            linien(bild, [(x,y+4) for x,y in falte], "#ffd59e", 4)
            linien(bild, falte, "#b77353", 4)
    for s in (-1,1):
        x=256+s*60
        def bogen(p,f,d):
            linien(bild,[(x+s*a,b) for a,b in p],f,d)
        h=156+s*schief
        if jung:
            # Short, soft and high up: a child has more forehead below the hair than brow.
            h-=6
            bogen(glatt([(-27,h+neig+2),(-12,h-4+neig*.5),(8,h-7-neig*.4),(29,h+1-neig*.7)]),"#8a5230" if n in (16,20) else "#5d3520",9)
        else:
            bogen([(-39,h+neig+6),(-25,h+neig),(8,h-5),(28,h+2-neig),(43,h+13-neig)],"#82766a" if alt else "#4a2719",8 if kind else 11 if frau else 17)
            bogen([(-32,h+neig),(4,h-8),(23,h-neig-3)],"#ded5bd" if alt else "#bc8055",5 if alt else 3)
        # Large, clear eyes: they must still be seen from ten metres away.
        r=23 if jung else 21 if kind else 18
        ober=184+lid*.55
        stift.ellipse((x-32,202-r,x+32,202+r),"#fff3dc")
        stift.ellipse((x+blick-r,202-r,x+blick+r,202+r),"#2f1d18")
        stift.ellipse((x+blick-r+4,206-r,x+blick+r-4,200+r),["#6b4526","#3f6f86","#5b7238","#7a5230","#4a7c8c"][n%5])
        stift.ellipse((x+blick-9,193,x+blick+9,212),"#140d10")
        bogen([(-36,193),(-18,ober-9),(12,ober-9),(32,190)],"#b56a45",12)
        bogen([(-38,205),(-20,ober+2),(0,ober-1),(25,ober+2),(39,198)],"#3a1d18",8)
        stift.ellipse((x+blick-11,ober+5,x+blick-2,ober+14),"#ffffff")
        bogen([(-19,219),(6,218),(29,211)],"#b36c4c",4)
        if alt:
            bogen([(29,204),(56,193)],"#854934",5)
            bogen([(32,209),(54,215)],"#97553c",5)
            bogen([(-25,224),(-10,231),(13,231),(38,218)],"#9d5940",5)
            bogen([(-22,231),(-5,237),(14,236)],"#ffd89c",4)
            bogen([(-27,274),(-6,292),(2,310),(0,332)],"#a55940",6)
            bogen([(-19,274),(1,292),(8,311)],"#f6bb85",4)
        bogen([(-51,275),(-42,270),(-35,274)],"#8d402c",6)
    if n==22:
        stift.polygon([(117,172),(236,174),(256,190),(281,172),(394,172),(354,234),(290,236),(256,215),(218,237),(154,229)],"#332322")
        for x in (196,316):
            stift.ellipse((x-29,192,x+29,211),"#eed1a1")
            stift.ellipse((x-10,191,x+10,211),"#25181a")
    if n==17:
        stift.ellipse((239,303,273,339),"#a5503d")
        stift.ellipse((243,308,269,335),"#5a221c")
    else:
        # The corners go up or down, the middle stays where the mouth opens when one talks.
        w,hub=(39 if jung else 35 if kind else 43 if frau else 47),min(lach,20)*(.72 if jung else .55)
        t=np.linspace(-1,1,25)
        oben=313+hub*.25-hub*abs(t)**1.7+schief*t*.8
        lippe="#b8483f" if frau else "#a5503d" if kind else "#94472f"
        # Lips closed, however merry: teeth bared all day are a grimace. They open when one talks.
        voll=8 if frau else 6 if kind else 4.5
        rund=np.clip(1-t**2,0,1)**.8
        bogen=voll*rund*(1-.35*exp(-(t*5)**2))
        # The model bulges below the painted lips. Lit from the side that ridge would read as a row of teeth.
        maske=Image.new("L",bild.size)
        ImageDraw.Draw(maske).ellipse((256-w*.95,321,256+w*.95,346),200)
        bild.paste(bild.point(lambda v:int(v*.62)),mask=maske.filter(ImageFilter.GaussianBlur(5)))
        for schicht,farbe in ((1,lippe),(.55,"#d98a72" if frau else "#c67a5c")):
            unten=oben+voll*1.7*rund
            x=256+t*w*(.92 if schicht==1 else .45)
            stift.polygon([*zip(x,oben-bogen*(schicht==1)),*zip(x[::-1],(oben+(unten-oben)*(1 if schicht==1 else .85))[::-1])],farbe)
        linien(bild,list(zip(256+t*w,oben)),"#5c231d",4)
        for s in (-1,1):
            # A little dimple at each corner.
            q=0 if s<0 else -1
            linien(bild,glatt([(256+s*(w+3),oben[q]-5),(256+s*(w+6),oben[q]),(256+s*(w+3),oben[q]+5)]),"#b8694a",3)
    if n==23:
        for x in (196,316):
            stift.ellipse((x-39,166,x+39,241),outline="#4e311c",width=7)
        linien(bild,[(235,199),(258,185),(277,199)],"#59331d",5)
    return bild


def koepfe(n,korn):
    bild=Image.new("RGB",(512,512))
    for j in range(6):
        kopf=gesicht((n-12)*6+j,korn)
        bild.paste(kopf.resize((170,256),Image.Resampling.LANCZOS),(j%3*170,j//3*256))
    return np.asarray(bild),korn*.04


def falten():
    # Tension lines radiate from a tucked seam or a bent joint.
    relief=np.zeros_like(X)
    for x,dx,breite in [(24,-18,11),(89,24,14),(171,-29,12),(211,-15,8),(286,26,15),(335,38,10),(438,-18,14),(472,21,9)]:
        t=np.clip((Y-188)/300,0,1)
        d=(X-x-t*dx-4*sin(5*t+x))/(breite*(.48+t))
        relief+=(1.2*exp(-((d-1)**2))-2.8*exp(-d*d))*np.clip(t*9,0,1)
    for s in (-1,1):
        for x,y,dx,dy in [(83,98,-.84,42),(88,119,-.6,32),(51,170,-.29,53),(79,160,.24,39),(36,192,.39,37)]:
            u=(X-256)*s-x
            d=(Y-y-dx*u)/6
            relief+=(1.9*exp(-((d-1.6)**2))-3.2*exp(-d*d))*exp(-((u/dy)**2))
    return relief


def bahn(n, zufall):
    korn = zufall.standard_normal(X.shape, dtype="f")
    wolken = gaussian_filter(korn, 8) * 28
    strich = gaussian_filter(korn, (5, 1)) * 7
    faden = sin(X * 2.7 + 0.28 * strich) * cos(Y * 2.3) + 0.4 * sin((X + Y) * 1.6)
    if n >= 12:
        return koepfe(n, korn)
    u, v = X - 256, Y - 190
    a = X + 4 * sin(Y * 0.036 + X * 0.067) + 1.6 * wolken
    falte = sin(a * 0.21) + 0.55 * sin(a * 0.41 + 1.6)
    welle = Y + 8 * cos(X * 0.034) + 13 * sin(X * 0.015 + Y * 0.018)
    relief = falten()
    hell = 204 + 13*relief + 4*wolken + 2*strich + 5*korn + 7*faden
    if n < 8:
        hell -= 60 * exp(-((v / 15) ** 2)) + 52 * fleck(256, 24, 64, 34)
        for x in (132, 380):
            hell -= 60 * fleck(x, 87, 30, 56)
        if n == 4:
            # Everything repeats after 440, where the back closes.
            k = np.pi / 220
            a = X + 4 * sin(Y * 0.036 + X * 5 * k) + 1.6 * wolken
            welle = Y + 8 * cos(X * 2 * k) + 13 * sin(X * k + Y * 0.018)
            relief = 1.8 * abs(sin((a + welle) * 7.5 * k) * sin((a - welle) * 7.5 * k))
            hell = 134 + 43 * relief + 7 * korn
    if n == 8:
        relief = (2 * sin(welle * 0.14) + sin(welle * 0.31))*exp(-((Y-325)/52)**2)
        hell = 195 + 6 * relief + 6 * wolken + 6 * faden + 5 * korn
    if n == 9:
        a = X + 7 * sin(Y * 0.043 + X * 0.02) + 2.1 * wolken + 4 * sin(Y * 0.023)
        relief = 2 * sin(a * 0.23) + sin(a * 0.71) + 0.5 * sin(a * 1.72)
        hell = 169 + 9 * relief + 7 * korn + 6 * strich
    if n == 10:
        relief = 1.6 * sin(Y * 0.07 + sin(X * 0.04)) + 0.3 * wolken
        hell = 179 + 12 * relief + 8 * korn + 13 * wolken
    if n == 11:
        relief = sin(Y * 0.72 + sin(X * 0.14)) + sin((Y + X * 0.5) * 1.13)
        hell = 194 + 21 * relief + 11 * korn
    bild = hell[:, :, None] * np.array([1.04, 1, 0.93])
    bild = Image.fromarray(bild.clip(0, 255).astype("B"))
    stift = ImageDraw.Draw(bild)
    if n < 8:
        for x in (126, 386):
            naht(bild, [(x, 0), (x - 4, 165), (x + 2, 335), (x, 512)])
        for y in (22, 474, 484):
            naht(bild, [(0, y), (511, y)], n in (4, 6))
        naht(bild, [(211, 0), (235, 39), (256, 47), (284, 36), (303, 0)], True)
        if n in (0, 3, 5, 6, 7):
            stift.polygon([(240, 42), (273, 42), (256, 117)], "#462a20")
            for i in range(5):
                y = 52 + i * 12
                for s in (-1, 1):
                    linien(
                        bild, [(256 + s * (15 - i * 2), y), (256 - s * (13 - i * 2), y + 11)], "#e2b474", 3
                    )
        if n in (1, 2):
            for x in (215, 297):
                linien(bild, [(x, 0), (x, 97)], "#93694d", 15)
                naht(bild, [(x - 5, 0), (x - 5, 94)])
            for s in (-1, 1):
                naht(bild, [(256 + s * 53, 78), (256 + s * 68, 182), (256 + s * 85, 407)])
                stift.ellipse((251 + 41 * s, 82, 261 + 41 * s, 92), "#efc464", "#542e17", 2)
            for y in (77, 407):
                naht(bild, [(202 if y == 77 else 171, y), (310 if y == 77 else 341, y)])
        if n in (3, 6):
            for s in (-1, 1):
                naht(bild, [(256 + s * 52, 4), (256 + s * 13, 135), (256 + s * 12, 185)], True)
                naht(bild, [(256 + s * 12, 200), (256 + s * 34, 488)], True)
        if n == 4:
            for x in (36, 256, 476):
                stift.polygon([(x - 39, 69), (x + 39, 69), (x + 34, 131), (x, 155), (x - 34, 131)], "#f0d7a1")
                stift.polygon(
                    [
                        (x, 79),
                        (x + 10, 102),
                        (x + 31, 106),
                        (x + 9, 115),
                        (x, 140),
                        (x - 9, 115),
                        (x - 31, 106),
                        (x - 10, 102),
                    ],
                    "#8e3927",
                )
        if n == 5:
            for x, y in ((166, 105), (306, 277), (64, 161), (373, 416)):
                p = [(x, y), (x + 39, y - 4), (x + 49, y + 43), (x + 7, y + 44)]
                stift.polygon(p, "#8c7361")
                naht(bild, p + p[:1])
    if n == 10:
        for y in (29, 70):
            naht(bild, [(0, y), (512, y)])
        for x in range(14, 512, 22):
            stift.ellipse((x - 2, 46, x + 2, 52), "#502e22")
        for w, c in ((10, "#462814"), (7, "#da9a38"), (3, "#ffe2a2")):
            stift.rounded_rectangle((236, 24, 276, 75), 8, outline=c, width=w)
        linien(bild, [(232, 50), (261, 50)], "#ffd779", 4)
        for y in (146, 162, 421):
            naht(bild, [(0, y), (511, y)])
    farbe = np.asarray(bild).astype("f")
    if n in (1, 2, 3, 7):
        leder = n in (1, 3)
        muster = (abs(u) < 53 + np.clip((Y - 78) * 0.10, 0, 32)) & (Y >= 78) & (Y <= 407)
        if n == 3:
            muster = (abs(u) > np.maximum(12, 52 - Y * 0.3)) & (Y < 186)
        if n == 7:
            muster = Y > 194
        if leder:
            farbe[muster] *= [0.76, 0.48, 0.32]
            farbe[muster] += (wolken[muster] * 9)[:, None]
        else:
            farbe[~muster] *= [0.86, 0.84, 0.8]
        if n in (1, 2):
            staub = fleck(240, 166, 64, 71) + fleck(294, 260, 41, 81) + fleck(207, 334, 47, 38)
            mischen(
                farbe,
                staub * (0.46 + 0.14 * wolken + 0.08 * korn),
                [48, 29, 25] if leder else [255, 250, 231],
            )
    return farbe, relief + 0.12 * korn + 0.17 * faden + gaussian_filter(farbe.mean(2), 1.2) * 0.018


def malen(ziel):
    zufall = np.random.default_rng(1326)
    farbe = np.empty((2048, 2048, 3), dtype="B")
    normal = np.empty_like(farbe)
    for i in range(16):
        rgb, hoch = bahn(i, zufall)
        y, x = np.gradient(gaussian_filter(hoch, 0.75))
        v = np.stack([-x, y, np.full_like(y, 3.2)], axis=2)
        ort = np.s_[i // 4 * 512 : i // 4 * 512 + 512, i % 4 * 512 : i % 4 * 512 + 512]
        farbe[ort] = rgb.clip(0, 255)
        normal[ort] = 127.5 + 127.5 * v / np.linalg.norm(v, axis=2, keepdims=True)
    for name, bild in (("tracht", farbe), ("tracht_n", normal)):
        Image.fromarray(bild).save(ziel / (name + ".png"))
