"""Rebuild the brush sheets with Python, Pillow and numpy."""
from math import sin, cos, pi, tau
from pathlib import Path
from random import Random

import numpy as np
from PIL import Image, ImageDraw

ordner = Path(__file__).resolve().parents[1] / "godot/natur"
rng = Random(3137)
r = rng.uniform
wahl = rng.choice


def ton(c, k):
    return tuple(min(255, max(0, round(a*k))) for a in c)


def blatt(x,y,a,l,b,c):
    u,v = cos(a),sin(a)
    k = (x+l*u,y+l*v)
    def rand(s):
        return [(x+u*l*t-v*s*b*d,y+v*l*t+u*s*b*d) for t,d in [(0.23,0.68),(0.52,1),(0.75,0.63)]]
    stift.polygon([(x,y),*rand(1),k],ton(c,0.76))
    stift.polygon([(x,y),*rand(-1),k],c)
    if l>17:
        stift.line([(x,y),(x+l*u*0.73,y+l*v*0.73)],ton(c,1.22),1)


def zweig():
    # Dense centre and sprays of separate leaves near the outline.
    stift.ellipse((87,87,425,425),(109,157,72))
    for i in range(135):
        a=i*2.4
        d=(1-i/135)**0.5
        x=256+cos(a)*d*179
        y=256+sin(a)*d*179
        k=r(.76,1.13)*(1.08-.19*d)
        for j in range(42):
            t=r(0,tau)
            s=r(2,51)
            c=ton((209,232,144),k*r(.58,1.18)*(.72+.38*j/41))
            blatt(x+s*cos(t),y+s*sin(t)*.84,t+r(-.71,.71),r(15,29),r(5,11),c)


def tanne():
    for seite in [-1,1]:
        for j in range(15):
            f=j/15
            x=256+seite*r(155,191)*(1-f*.41)
            y=435-f*323
            p=(254,22+293*(1-f))
            stift.line([p,(x,y)],(84,123,71),6)
            for i in range(15):
                q=i/14
                xx=p[0]+(x-p[0])*q
                yy=p[1]+(y-p[1])*q
                l=r(33,90)*(1-.4*f)
                k=r(.62,1.19)*(1-.23*q)
                for n in range(20):
                    z=n/20
                    b=xx+seite*z*l*.48
                    h=yy+z*l*(.7+.23*sin(q*8))
                    a=r(-.35,2.4)
                    c=ton((158,205,172),r(.63,1.14)*k*(1.12-.43*z))
                    blatt(b,h,a if seite>0 else pi-a,r(18,33),r(3,6),c)


def gras(n):
    weizen=n==3
    for _ in range([85,39,0,42,38,0,0,32][n]):
        x=r(81,175) if not weizen else r(26,230)
        y=r(220,252)
        h=r(56,213) if n==0 else r(90,212)
        a=(x-128)*r(.63,1.2)+r(-58,58)
        k=r(.49,1.14)
        c=(246,204,97) if weizen else (188,211,85)
        if weizen: a*=.24
        for i in range(8):
            f=i/8
            def punkt(t):
                return (x+t**1.65*a,y-h*t)
            stift.line([punkt(f),punkt(f+.125)],ton(c,k*(.36+.72*f)),max(1,int((1-f)*7)) if not weizen else 3)
        if weizen:
            x,y=punkt(1)
            for j in range(10):
                blatt(x,y-j*2.9,-pi/2+(-1)**j*.51,12,4,ton((255,211,98),r(.7,1.3)))
        if n==4 and rng.random()<.29:
            x,y=punkt(1)
            stift.line([(x,y),(x-a*.09,y-39)],(105,52,22),8)
    if n in (1,7):
        for _ in range(15):
            x,y=r(28,224),r(22,147)
            stift.line([(124,242),(x,y)],(105,128,40),2)
            c=wahl([(255,252,238),(255,241,129)]) if n==1 else wahl([(232,57,27),(181,150,255)])
            for j in range(7):
                blatt(x,y,j*tau/7,13,5,c)
            stift.ellipse((x-5,y-5,x+5,y+5),(255,159,18))
    if n==2:
        for i in range(9):
            a=r(-2.51,-.47)
            l=r(105,214)
            for j in range(20):
                f=j/20
                x=128+cos(a)*l*f
                y=247+sin(a)*l*f
                stift.line([(128,247),(x,y)],(154,182,68),2)
                for s in [-1,1]:
                    blatt(x,y,a+s*.93,32*(1-f**3),5,ton((156,207,80),r(.5,1.2)))
    if n in (5,6):
        for i in range(26):
            a=i*2.4
            blatt(128,128,a,119-i*3.1,45-i*.96,ton((135,191,91),r(.53,1.16)*(.69+i*.02)))
        if n==5:
            for i in range(16):
                blatt(128,128,i*2.4,49-i*2,15,(255,239,232))
            stift.ellipse((121,121,135,135),(249,181,31))


atlas=Image.new("RGBA",(1024,1024))
for i in range(10):
    b=512 if i<2 else 256
    teil=Image.new("RGBA",(b,b))
    stift=ImageDraw.Draw(teil)
    if i==0: zweig()
    elif i==1: tanne()
    else: gras(i-2)
    atlas.paste(teil,(i*512,0) if i<2 else ((i-2)%4*256,512+(i-2)//4*256))
atlas.save(ordner/"blatt.png")

# All fields are periodic. Paint across the seam with a second brush.
N=1024
zufall=np.random.default_rng(433231)
y,x=np.indices((N,N),dtype=np.float32)


def wolke(n,m=None):
    m=m or n
    a=zufall.uniform(-1,1,(m,n)).astype(np.float32)
    u,v=x*n/N,y*m/N
    i,j=u.astype(int),v.astype(int)
    u,v=u-i,v-j
    u,v=u*u*(3-2*u),v*v*(3-2*v)
    return (a[j,i]*(1-u)+a[j,(i+1)%n]*u)*(1-v)+(a[(j+1)%m,i]*(1-u)+a[(j+1)%m,(i+1)%n]*u)*v


def bild(wert):
    return Image.fromarray(np.uint8(np.clip(wert,0,255)))


def rgb(c,k):
    return bild(np.array(c)*k[:,:,None])


def pinsel(d,p,c):
    a,b=p[0]
    for i in [0,-N if a>N/2 else N]:
        for j in [0,-N if b>N/2 else N]:
            if (i and abs(a+i)>40) or (j and abs(b+j)>40): continue
            d.polygon([(x+i,y+j) for x,y in p],c)


fein=wolke(192)*.074+wolke(466)*.056+wolke(1024)*.06
fleck=wolke(8)*.066+wolke(27)*.077+wolke(63)*.095
h=wolke(11)*.5+wolke(26)*.23+wolke(65)*.16+wolke(177)*.09
bild(np.dstack([.51+h,.5+.46*wolke(8)+.17*wolke(26),.5+.23*wolke(24,62)+.22*wolke(45,99)+.18*wolke(82,181),.5+.32*wolke(95)+fein*1.6])*255).save(ordner/"windbild.png")
for art,c,anz in [("wiese",(112,143,51),58500),("erde",(206,158,99),8500),("kies",(153,139,112),28600)]:
    k=1+fleck+fein
    b=rgb(c,k)
    stift=ImageDraw.Draw(b)
    for i in range(anz):
        u,v=r(0,N),r(0,N)
        f=k[int(v),int(u)]
        if art=="wiese":
            l=r(3,14)
            s=r(-11,11)
            farbe=wahl([(174,184,64),(153,180,69),(90,117,43),(83,108,43),(212,201,87)])
            pinsel(stift,[(u,v),(u+3,v+1),(u+s,v-l)],ton(farbe,f*r(.74,1.15)))
        else:
            l=1+9*r(0,1)**4
            s=l*r(.38,.93)
            c1=ton(wahl([(183,156,121),(206,185,158),(155,133,109),(159,143,131)]),f*r(.77,1.19))
            p=[(u-l,v),(u-l*.5,v-s*.7),(u+.38*l,v-s),(u+l,v),(u+.22*l,v+s*.48)]
            pinsel(stift,[(x,y+2) for x,y in p],ton(c1,.48))
            pinsel(stift,p,c1)
            pinsel(stift,p[:3],ton(c1,1.34))
    if art=="wiese":
        for _ in range(215):
            xx,yy=r(0,N),r(0,N)
            for _ in range(9):
                a=r(0,tau)
                u=(xx+cos(a)*r(1,28))%N
                v=(yy+sin(a)*r(1,26))%N
                for j in range(3):
                    t=a+j*tau/3
                    q=u+cos(t)*4
                    h=v+sin(t)*4
                    pinsel(stift,[(u,v),(q+sin(t)*2,h-cos(t)*2),(q+cos(t),h+sin(t)),(q-sin(t)*2,h+cos(t)*2)],ton((122,173,66),r(.63,1.2)))
    b.save(ordner/(art+".png"))

u=x+5*wolke(21)+1.4*wolke(65)
v=y+5*wolke(17)+1.4*wolke(72)
j=np.floor(v/32).astype(int)
u+=32*(j%2)
i=np.floor(u/64).astype(int)
a,b=abs(u%64-32)/32,abs(v%32-16)/16
f=(a**5+b**5)**.2
k=zufall.uniform(.81,1.14,(32,16))[j%32,i%16]+fein+fleck*.54
k*=np.where(f>.957,.43,np.where(f>.82,np.where(v%32<16,1.19,.74),1))
rgb((181,166,145),k).save(ordner/"pflaster.png")
f=wolke(49,6)*.36+wolke(119,11)*.21+wolke(204,19)*.13+fein
f+=np.where(f<-.21,-.18,.0)+np.where((f>-.21)&(f<-.15),.19,.0)
rgb((179,154,127),1+f).save(ordner/"borke.png")

# Four independent masks for blossoms, leaf litter and tracks.
def streu():
    r = Random(84063).uniform
    flaechen = [Image.new("L", (1024, 1024)) for _ in range(4)]
    bluete,laub,farbe,spur = [ImageDraw.Draw(b) for b in flaechen]
    for _ in range(86):
        u,v=r(0,1024),r(0,1024)
        for _ in range(17):
            x,y=(u+r(-64,64))%1024,(v+r(-64,64))%1024
            a=r(0,tau)
            s=r(2.,6.)
            for i in range(5):
                p=x+s*cos(a+i*tau/5)
                q=y+s*sin(a+i*tau/5)
                bluete.ellipse((p-s,q-s,p+s,q+s),int(r(150,255)))
            bluete.ellipse((x-s*.5,y-s*.5,x+s*.5,y+s*.5),108)
    for _ in range(1950):
        x,y,a,s=r(0,1024),r(0,1024),r(0,tau),r(4,17)
        u,v=cos(a)*s,sin(a)*s
        p=[(x+u*i-v*j,y+v*i+u*j) for i,j in [(-1,0),(-.58,.44),(.11,.59),(.74,.27),(1,0),(.18,-.53),(-.57,-.36)]]
        for dx in (0,-1024 if x>512 else 1024):
            for dy in (0,-1024 if y>512 else 1024):
                if not (-18<x+dx<1042 and -18<y+dy<1042): continue
                q=[(a+dx,b+dy) for a,b in p]
                laub.polygon(q,244)
                farbe.polygon(q,int(r(36,238)))
                farbe.line((x+dx-u,y+dy-v,x+dx+u*.72,y+dy+v*.72),255,1)
    for _ in range(15):
        x,y,a=r(0,1024),r(0,1024),r(0,tau)
        for i in range(11):
            a+=r(-.16,.16)
            x,y=(x+cos(a)*59)%1024,(y+sin(a)*59)%1024
            u,v=cos(a),sin(a)
            f=1 if i%2 else -1
            for b,l in [(-8,4),(3,6)]:
                p=x+u*b+v*9*f
                q=y+v*b-u*9*f
                spur.polygon([(p+u*l*cos(t)-v*5*sin(t),q+v*l*cos(t)+u*5*sin(t)) for t in (tau*j/10 for j in range(10))],int(r(160,255)))
    Image.merge("RGBA",flaechen).save(ordner/"streu.png")

streu()
