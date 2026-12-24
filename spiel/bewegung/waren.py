"""Small loads with bevels, bindings and shaded facets."""

from math import cos,sin,tau
import numpy as np
from geraete import Werk, HOLZ, HELL, EISEN, RINDE, STAHL, SEIL, X,Y,Z
from glb import Datei

LEINEN=(210,189,145)
GOLD=(219,164,59)
BLAU=(49,95,124)
ROT=(153,53,40)
GRUEN=(82,124,48)

def profil(w,farbe,*ringe,n=12):
    for (a,r),(b,s) in zip(ringe,ringe[1:]):
        w.stab(a*Y,b*Y,r,farbe,s,n,False)
    for (h,r),seite in [(ringe[0],1),(ringe[-1],-1)]:
        w.flaeche([h*Y+r*(X*cos(i*tau/n)+seite*Z*sin(i*tau/n)) for i in range(n)],farbe)

def kantig(w,p,m,farbe,k):
    x,y,z=np.array(m)*.5
    def rand(h,d):
        return [p+np.array([a*(x-d),h,b*(z-d)]) for a,b in [(1,1),(1,-1),(-1,-1),(-1,1)]]
    ringe=[rand(-y,k),rand(-y+k,0),rand(y-k,0),rand(y,k)]
    w.flaeche(ringe[0][::-1],farbe)
    for j,(a,b) in enumerate(zip(ringe,ringe[1:])):
        for i in range(4):
            w.flaeche([a[i-1],a[i],b[i],b[i-1]],farbe,(.84,1,1.15)[j])
    w.flaeche(ringe[-1],farbe)

def ware(w):
    name=w.name
    if name=="stein":
        kantig(w,0*Y,[.46,.236,.319],(149,143,128),.022)
        for i in range(10):
            p=np.array([.152-.036*i,.033+.124*sin(7*i)**2,.16])
            w.flaeche([p,p+.023*X+.009*Y,p+.015*X+.002*Y],(101,94,83))
    if name=="korn":
        profil(w,GOLD,(0,.148),(.19,.084),(.372,.135))
        for i in range(13):
            v=X*cos(i*tau/13)+Z*sin(i*tau/13)
            p=.36*Y+.112*v
            q=p+(.08+.041*sin(i*8)**2)*Y+.044*v
            w.stab(.145*v,p,.015,HELL,.009,4,False)
            w.stab(p,q,.017,(237,182,57),.036,5,False)
            w.stab(q,q+.051*Y+.02*v,.036,GOLD,.001,5,False)
        w.stab(.161*Y,.213*Y,.103,RINDE,n=10,schnitt=False)
    if name in ("mehl","salz"):
        salz=name=="salz"
        farbe=(216,218,191) if salz else LEINEN
        profil(w,farbe,(0,.127),(.083,.175),(.263,.16),(.336,.092),(.374,.054),(.449,.099))
        w.stab(.357*Y,.386*Y,.071,HOLZ,n=10)
        w.stab(.081*Y,.111*Y,.177,BLAU if salz else ROT,.175,12,False)
        for i in range(-1,2):
            w.stab(.376*Y,.264*Y+i*.046*X+.155*Z,.007,SEIL,n=5)
        if salz:
            w.p=np.array(w.p)*.84
    if name in ("fass","salzfisch","wein"):
        farbe={"fass":HOLZ,"salzfisch":HELL,"wein":(102,51,31)}[name]
        profil(w,farbe,(0,.14),(.101,.16),(.219,.168),(.35,.16),(.446,.14),n=14)
        for h,r in [(.016,.148),(.126,.166),(.302,.166),(.408,.148)]:
            w.stab(h*Y,(h+.024)*Y,r,EISEN,n=14,schnitt=False)
        w.stab(.445*Y,.453*Y,.123,HELL if name=="fass" else HOLZ,n=14)
        for i in [-2,-1,0,1,2]:
            w.brett(.454*Y+i*.04*X,[.003,.002,.24-.016*i*i],RINDE)
        if name=="salzfisch":
            w.rund(.22*Y+.171*Z,[.09,.038,.007],STAHL,6)
            w.flaeche([-.064*X+.22*Y+.175*Z,-.111*X+.184*Y+.175*Z,-.111*X+.254*Y+.175*Z],STAHL)
        else:
            w.stab(.215*Y+.145*Z,.215*Y+.184*Z,.031,SEIL,n=7)
            if name=="wein": w.stab(.192*Y,.248*Y,.17,ROT,n=14,schnitt=False)
    if name in ("korb_brot","kohl","kohle"):
        profil(w,HOLZ,(0,.151),(.24,.213))
        for i in range(6):
            w.stab((.013+i*.042)*Y,(.027+i*.042)*Y,.162+.0108*i,SEIL,n=12,schnitt=False)
        w.stab(.233*Y,.257*Y,.221,HELL,n=12,schnitt=False)
        for i in range(4):
            p=.252*Y+(.097 if i%2 else -.097)*X+(.088 if i<2 else -.088)*Z
            if name=="kohle":
                for j in range(2):
                    kantig(w,p+j*(.074*Y-.4*(p-.252*Y)),[.158,.156+.018*sin(i),.159],(51+5*i,47+4*i,46+4*i),.037)
            elif name=="korb_brot":
                w.rund(p,[.103,.076,.084],(211,132+i*6,48),6)
                for s in (-1,1):
                    q=p+.076*Y+.023*s*X; w.flaeche([q-.025*Z,q-.005*X,q+.025*Z,q+.005*X],(153,75,29))
            else:
                w.rund(p,[.102,.097,.106],(94+i*11,136+i*8,49),6)
                for s in [-1,1]:
                    w.flaeche([p+.112*s*Z,p+.089*Y+.077*X,p+.099*Y-.062*X],GRUEN)
    if name in ("wolle","tuch","eisen","waffen"):
        if name=="eisen":
            for j in range(3):
                for i in range(3-j):
                    kantig(w,.091*j*Y+(i-1+.5*j)*Z*.113,[.41,.09,.112],EISEN,.014)
        if name=="tuch":
            for i,farbe in enumerate([ROT,BLAU,GOLD,GRUEN]):
                kantig(w,.067*i*Y,[.432,.067,.267],farbe,.019)
                w.brett(.067*i*Y+.134*Z,[.41,.009,.004],LEINEN)
        if name=="wolle":
            for i in range(6):
                w.rund((i//3)*.131*Y+(i%3-1)*.112*Z,[.215,.103,.08],(219,201,165),7)
        if name=="waffen":
            for i in range(5):
                p=(i//3)*.068*Y+(i%3-1+.5*(i//3))*.089*Z
                w.stab(p-.231*X,p-.108*X,.024,RINDE,n=6)
                w.brett(p-.114*X,[.023,.041,.088],HELL)
                w.stab(p-.11*X,p+.183*X,.046,STAHL,.031,4)
                w.stab(p+.183*X,p+.256*X,.031,EISEN,.001,4)
        p=np.array(w.p)
        for s in [-1,1]:
            w.brett(.081*s*X+.5*(p.max(0)+p.min(0)),[.019,*((np.ptp(p,axis=0)+.004)[1:])],SEIL)
    if name=="werkzeug":
        for s in [-1,1]:
            w.brett(.197*s*X,[.029,.208,.31],RINDE)
            for i in [-1,0,1]:
                w.brett(.145*s*Z+.068*i*Y,[.395,.064,.023],HOLZ)
        w.brett(-.099*Y,[.39,.022,.28],RINDE)
        for i in range(5):
            p=(i-2)*.091*X+.219*Y+.076*sin(i*13.8)*Z
            w.stab(.32*p-.091*Y,p,.022,HELL,n=7)
            if i%2==0:
                kantig(w,p,[.066,.072,.155],EISEN,.011)
            else:
                w.stab(p-.02*Y,p+.125*Y,.018,STAHL,.009,5)

def waren():
    d=Datei()
    d.d["materials"].append(dict(name="Markt",doubleSided=True,pbrMetallicRoughness=dict(metallicFactor=0,roughnessFactor=.88)))
    for name in "stein korn mehl korb_brot kohl salzfisch fass wolle eisen werkzeug waffen salz tuch wein kohle".split():
        w=Werk(d,name)
        ware(w)
        p=np.array(w.p,dtype=float)
        w.p=p-p.min(0)-.5*np.ptp(p,axis=0)*[1,0,1]
        assert len(w.i)<=1500 and .36<=np.ptp(p,axis=0).max()<=.55, (name,len(w.i)//3,np.ptp(p,axis=0))
        w.fertig()
    d.schreiben("waren.glb")
