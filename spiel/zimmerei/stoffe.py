# /// script
# dependencies = ["numpy", "pillow", "scipy"]
# ///
"""uv run stoffe.py"""
from pathlib import Path
import numpy as np
from scipy.ndimage import gaussian_filter, map_coordinates
from PIL import Image

aus = Path(__file__).resolve().parent.parent / "godot" / "stoffe"
los = np.random.default_rng(815)
n = 1024
v, u = np.mgrid[:n, :n] / n
tau = np.pi * 2

def feld(x, y):
    p = los.normal(size=(y,x))
    a = map_coordinates(p,[v*y,u*x],mode="grid-wrap",order=3)
    return (a-a.mean())/a.std()

def weich(a, s):
    return gaussian_filter(a, s, mode="wrap")

def stufe(abstand, breite):
    return np.clip(.5+abstand/breite,0,1)

def malen(name, wert, relief, rau, farbe=(1.03,1,.96)):
    wert = 155 + wert - wert.mean()
    hoehe = weich(relief, 1.25)
    dx,dy = [(np.roll(hoehe,1,i)-np.roll(hoehe,-1,i))*.5 for i in [1,0]]
    normal = np.stack((dx,-dy,np.ones_like(dx)),axis=-1)
    normal /= np.linalg.norm(normal,axis=-1,keepdims=True)
    for ende, bild in [("",wert[:,:,None]*farbe),("_n",127.5+127.5*normal),("_r",rau+wert*.09)]:
        Image.fromarray(np.uint8(np.clip(bild+.5,0,255))).save(aus/(name+ende+".png"))

# Curved growth rings and knots in quarter-sawn timber.
for name in ["balken","brett"]:
    bogen = feld(3,8)
    y = v + .005*bogen + .0013*feld(5,34)
    ast = 0
    for _ in range(13):
        x0,y0 = los.random(2)
        x = ((u-x0+.5)%1-.5)*los.uniform(10,18)
        t = ((v-y0+.5)%1-.5)*los.uniform(29,51)
        r = np.hypot(x,t)
        y += .054*t*np.exp(-r*r*1.1)
        ast += (50+26*np.cos(20*r))*np.exp(-r*r*5)
    ring = np.sin(tau*(44*y+.38*feld(2,14)))
    ader = map_coordinates(feld(4,153),[y*n,u*n],mode="grid-wrap")
    w = 12*feld(4,15)+6*feld(13,87)+9*ring-22*stufe(ring-.79,.18)+9*ader-ast
    w -= 34*stufe(ader-1.6,.2)
    if name=="brett":
        rand = np.abs(((v+.001*feld(4,19))*9+.5)%1-.5)
        w += 26*stufe(.045-rand,.014)-76*stufe(.019-rand,.012)
    malen(name,w,w*.019,193,(1.08,.99,.9))

# Hand-dressed blocks, each course offset independently.
def mauer():
    x,y = u+.009*feld(4,6)+.002*feld(25,27),v+.006*feld(5,4)+.0016*feld(29,35)
    k = (np.floor(7*y).astype(int))%7
    a = x*4+los.random(7)[k]
    i = np.floor(a).astype(int)%4
    a += .14*feld(3,6)
    i = np.floor(a).astype(int)%4
    breite = np.abs(a%1-.5)*2
    hoehe = np.abs(y*7%1-.5)*2
    d = 1-(breite**6+hoehe**6)**(1/6)
    f = feld(17,25)
    schlag = 5*feld(44,55)+4*f+6*np.round(feld(10,12))
    grund = los.uniform(-22,22,(7,4))[k,i]
    kante = stufe(d-.077,.038)
    relief = 4*stufe(d-.1,.22)+1.2*stufe(d-.06,.06)+schlag*.045
    licht = -6*np.gradient(weich(relief,2),axis=0)*9
    w = schlag+licht+(grund+45)*kante + 18*np.exp(-((d-.15)/.06)**2)
    malen("bruchstein",w,relief,204,(1.025,1,.96))
mauer()

# Soft lime wash with a few chipped patches.
fleck = feld(9,8)+.3*feld(23,28)+.2*feld(43,51)
putz = 6*feld(4,4)+3*fleck+3*np.round(feld(31,35))-25*stufe(fleck-2.1,.2)
malen("putz",putz,.07*putz,212,(1.026,1,.955))
for name in ["ziegel","schindel"]:
    f = feld(6,5)+.6*feld(18,16)
    w = 7*np.round(f)+4*feld(49,39)
    if name=="schindel":
        w += 8*feld(109,5)+6*feld(24,3)
    else:
        w += 5*feld(24,6)
    malen(name,w,w*.032,185)
w = 6*feld(6,7)+4*feld(17,16)+4*np.sin(u*tau*101)*np.sin(v*tau*98)
malen("tuch",w,w*.035,209)
w = 9*feld(5,4)+6*np.round(feld(24,21))+5*feld(41,49)
for _ in range(95):
    x,y = los.random(2)
    a = ((u-x+.5)%1-.5)*los.uniform(54,130)
    b = ((v-y+.5)%1-.5)*los.uniform(90,180)
    w += (19-25*b)*stufe(1-a*a-b*b,.5)
malen("erde",w,w*.035,211,(1.075,1,.91))

# Split reed, from the ridge to the eaves along U. All noise is periodic.
def reet():
    y = v + 0.0038*feld(3,8) + 0.0014*feld(6,23)
    buendel = map_coordinates(feld(3,13),[y*n,u*n],mode="grid-wrap")
    stroh = map_coordinates(feld(4,148),[y*n,u*n],mode="grid-wrap")
    phase = tau*(y*162 + 0.17*feld(3,26))
    halm = 0.5+0.5*np.cos(phase)
    kerbe = stufe(halm-.81,.21)
    bruch = stufe(feld(8,124)-1.0,.22)
    glanz = stufe(np.sin(phase)-.74,.26)
    w = 14*buendel+13*stroh+8*feld(5,38)+13*glanz-33*kerbe-19*bruch
    relief = 1.14*buendel+0.44*stroh-1.6*halm-0.31*bruch
    malen("stroh",w,relief,213,(1.084,1.008,.873))
reet()

with (aus/"HERKUNFT.md").open("w") as datei:
    print("# Oberflächen für Auenwacht\n",file=datei)
    print("Alle Bilder sind eigene Entwürfe unter MIT. [Das Skript](../../zimmerei/stoffe.py) zeichnet sie ohne Bildvorlagen mit fester Saat. Eine Kachel misst 2 m, bei Ziegeln und Schindeln 1 m.\n",file=datei)
    for name in ["balken","brett","putz","bruchstein","ziegel","schindel","tuch","erde","stroh"]:
        for end,text in [("","Farbe in sRGB"),("_n","Normalen aus dem Höhenfeld, OpenGL +Y"),("_r","Rauheit in Graustufen")]:
            bild=name+end+".png"
            print(f"- [{bild}]({bild}) – {name.capitalize()}, {text}. Eigene prozedurale Zeichnung mit `stoffe.py`.",file=datei)
    print("- [ding.png](ding.png) und [ding_n.png](ding_n.png) – 21 Lagen zu 256 px für Waren und Geräte (Holz, Leinen, Geflecht, Eisen, Kohl, Brotkruste, Wolle und mehr), Farbe durch den Mittelwert geteilt, Normalen mit Rauheit im Blaukanal. Eigene prozedurale Zeichnung mit `bewegung/oberflaeche.py`.",file=datei)
