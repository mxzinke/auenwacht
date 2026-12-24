"""Animal skeletons, gaits and actions. Units are metres and seconds."""

from math import cos,sin,pi,tau,sqrt
import json
import numpy as np
from glb import Datei, VORLAGE, ZIEL, animation
from geraete import X,Y,Z
from gelenke import E,rx,ry,rz,kurve,weich,rahmen,norm,einheit

ARTEN={
    "hund":("klein",dict(stehen=3.7,gehen=.81,rennen=.46,sitzen=3.5,bellen=1.86,liegen=4.2)),
    "katze":("klein",dict(sitzen=3.5,gehen=.78,liegen=4.3)),
    "schaf":("hof",dict(grasen=4.5,gehen=1.08,stehen=4.1)),
    "ochse":("hof",dict(stehen=5.1,gehen=1.45,grasen=4.85)),
    "schwein":("hof",dict(stehen=3.41,gehen=.89,wuehlen=2.86,grasen=3.3)),
    "reh":("wild",dict(aesen=4.18,aufmerken=2.89,fliehen=.526,gehen=.89,stehen=3.82)),
    "huhn":("",dict(stehen=2.7,picken=1.71,gehen=.73,flattern=1.42)),
    "kraehe":("",dict(sitzen=3.14,auffliegen=1.15,fliegen=.57))
}

def material(d,gruppe):
    for i,m in enumerate(d.d["materials"]):
        if m["name"]==gruppe: return i
    pbr=dict(metallicFactor=0,roughnessFactor=.94)
    m=dict(name=gruppe or "Federn",doubleSided=True,pbrMetallicRoughness=pbr)
    if gruppe:
        for zusatz in ["","_n"]:
            name=gruppe+zusatz+".png"
            quelle=(VORLAGE/name).read_bytes()
            if not (ZIEL/name).exists() or (ZIEL/name).read_bytes()!=quelle:
                (ZIEL/name).write_bytes(quelle)
            bilder=d.d.setdefault("images",[])
            d.d.setdefault("textures",[]).append(dict(source=len(bilder)))
            if zusatz:
                m["normalTexture"]=dict(index=len(bilder),scale=.81)
            else:
                pbr["baseColorTexture"]=dict(index=len(bilder))
            bilder.append(dict(uri=name))
        m.update(alphaMode="MASK",alphaCutoff=.45)
    d.d["materials"].append(m)
    return len(d.d["materials"])-1

class Tier:
    def __init__(self,d,art,ort,namen,vater):
        self.art=art
        self.ort=ort
        self.vater=vater
        self.lokal=ort-ort[vater]
        self.lokal[0]=ort[0]
        self.start=len(d.d["nodes"])
        for i,k in enumerate(namen):
            kinder=(self.start+np.where(vater==i)[0]).tolist()
            d.knoten(art+"_"+k,translation=self.lokal[i].tolist(),**({"children":kinder} if kinder else {}))
        invers=np.tile(np.eye(4),(len(ort),1,1))
        invers[:,3,:3]=-ort
        skins=d.d.setdefault("skins",[])
        skins.append(dict(name=art,joints=list(range(self.start,self.start+len(ort))),inverseBindMatrices=d.feld(invers),skeleton=self.start))
        kinder=[self.start]
        for i in range(3):
            name=art+"_"+str(i)
            index,daten=self.netz(i)
            mesh=d.netz(name,material(d,ARTEN[art][0]),index,**daten)
            kinder.append(d.knoten(name,mesh=mesh,skin=len(skins)-1))
        d.knoten(art,True,children=kinder)

class Vierbeiner(Tier):
    def __init__(self,d,art,vorlage):
        self.daten={k[len(art)+1:]:vorlage[k] for k in vorlage if k.startswith(art+"_")}
        super().__init__(d,art,*[self.daten[k]for k in ("ort","namen","vater")])
        self.h=self.ort[14,1]
        self.bogen=0
        if art in ("schwein","schaf","ochse","reh"):
            def hoehe(x):
                p=self.ort[4]-.164*self.h*Y
                for i,w in [(5,0),(6,.65),(7,.90),(8,1)]:
                    p+=rx(.3+x*w)@(self.lokal[i] if i<8 else self.daten["nase"]-self.ort[7])
                return p[1]
            lo=0
            hi=min(np.arange(0,2.4,.04),key=hoehe)
            for i in range(15):
                mitte=(lo+hi)*.5
                if hoehe(mitte)>.072*self.h: lo=mitte
                else: hi=mitte
            self.bogen=hi

    def netz(self,stufe):
        d=self.daten
        ids,index=np.unique(d[str(stufe)].ravel(),return_inverse=True)
        uv=d["uv"][ids]/65535
        uv[:,1]=1-uv[:,1]
        n=d["n"][ids].astype(float)
        n/=np.maximum(1,np.linalg.norm(n,axis=1,keepdims=True))
        w=d["w"][ids].astype(float)
        w/=w.sum(axis=1,keepdims=True)
        return index,dict(POSITION=d["p"][ids],NORMAL=n,TEXCOORD_0=uv,JOINTS_0=d["j"][ids],WEIGHTS_0=w)

    def weg(self,name):
        return self.h*{"gehen":1.17 if self.art=="ochse" else 1.36,"rennen":3.35,"fliehen":3.84}.get(name,0)

class Haltung:
    def __init__(self,f):
        self.f=f
        self.p=f.ort.copy()
        self.r=np.tile(E,(len(self.p),1,1))
        self.kontakte={}

    def fk(self,i,r=E):
        v=self.f.vater[i]
        self.p[i]=self.p[v]+self.r[v]@self.f.lokal[i]
        self.r[i]=self.r[v]@r

    def bein(self,i,ziel,pol):
        a,b=self.f.lokal[i+1:i+3]
        delta=ziel-self.p[i]
        l,r=norm(a),norm(b)
        d=np.clip(norm(delta),abs(l-r)+.003,(l+r)*.999)
        v=einheit(delta)
        u=einheit(pol-v*(v@pol))
        x=(l*l-r*r+d*d)/(2*d)
        # Allow the shoulder or pelvis to travel with the stride.
        self.p[i]=ziel-d*v
        self.p[i+1]=self.p[i]+x*v+sqrt(max(0,l*l-x*x))*u
        self.p[i+2]=ziel
        for k in [i,i+1]:
            self.r[k]=rahmen(self.p[k+1]-self.p[k],X)@rahmen(self.f.lokal[k+1],X).T

class Gang(Haltung):
    def __init__(self,f,name,u):
        super().__init__(f)
        a=tau*u
        h=f.h
        weg=f.weg(name)
        schnell=name in ("rennen","fliehen")
        sitzt=name=="sitzen"
        liegt=name=="liegen"
        katze=f.art=="katze"
        grast=name in ("grasen","aesen","wuehlen")
        grau=(.967+.029*sin(3*a)-.115*max(0,sin(a))**4) if grast else 0
        ruf=kurve(u,(0,0),(.11,.12),(.177,1),(.26,0),(.32,.08),(.413,1),(.49,0),(1,0)) if name=="bellen" else 0
        hebt=kurve(u,(0,0),(.13,0),(.245,1),(.68,.92),(1,0)) if name=="aufmerken" else 0
        senk=.6*h*liegt
        neig=-.78*sitzt-.07*liegt-.057*ruf
        if weg:
            senk+=h*(-.065*sin(a) if schnell else .017*cos(2*a))
            neig+=.118*sin(a+1.02) if schnell else .018*sin(2*a)
        self.p[0]=-senk*Y
        self.fk(1,rx(neig)@rz(.027*sin(a) if weg else 0))
        if sitzt:
            self.p[1]=f.ort[14]*[0,.316,1]+.05*h*Z-self.r[1]@(f.ort[14]-f.ort[1])
            self.p[1,0]=0
        bogen=.316 if katze and (sitzt or liegt) else .118*sitzt
        flex=.116*sin(a)*schnell
        self.fk(2,rx(-flex-.451*sitzt-.32*(liegt and katze)))
        if liegt and katze: self.p[2]+=.18*h*Z
        self.fk(3,rx((flex+ bogen)*.4))
        self.fk(4,rx((flex+bogen)*.6+.3*grau))
        self.p[4]-=.164*grau*h*Y
        blick=(.036 if weg else .21)*sin(a+.29)+.133*sin(2*a)*hebt
        nick=.018*sin(2*a)-.41*ruf-.31*hebt+(.78-bogen)*.95*sitzt-.12*liegt
        if name=="wuehlen": nick+=.087*sin(4*a)
        if weg: nick+=.06*sin(2*a)+(.106 if f.art in ("hund","ochse") else -.038)
        if schnell and f.art=="reh": nick-=.171
        for i,q,s in [(5,.65,.5),(6,.25,.3),(7,.10,.2)]:
            self.fk(i,ry(s*blick)@rx(q*grau*f.bogen+s*nick))
        self.fk(8,rx(.453*ruf+.082*grau*max(0,sin(6*a))))
        for i,s in [(9,1),(10,-1)]:
            zuck=.29*max(0,sin(a+s))**16
            self.fk(i,ry(s*(zuck-.61*schnell))@rz(s*(.19*hebt-.2*schnell)))
        for i in [11,12,13]:
            if sitzt or liegt:
                self.fk(i)
                v=(f.ort[i+1] if i<13 else f.daten["spitze"])-f.ort[i]
                if norm(v)<1e-5:continue
                dy=np.clip(.063*h-self.p[i,1],-.88*norm(v),.7*norm(v))
                richtung=ry((1.02 if katze else .34)*(i-10)+.1*sin(a))@(-Z)
                self.r[i]=rahmen(richtung*sqrt(norm(v)**2-dy*dy)+dy*Y,Y)@rahmen(v,X).T@rahmen(v,X)@rahmen(v,Y).T
            else:
                wackel=.39*sin((3 if name=="bellen" else 1)*a-.54*(i-11))
                if f.art!="hund": wackel*=.48
                self.fk(i,rx((.83 if i==11 else .12)*schnell+.07*sin(a))@ry(wackel)@rz(wackel*.38))
        for k,i in enumerate((23,28,14,18)):
            vorn=k<2
            s=(-1)**k
            stand=.276 if schnell else .612
            t=(u+([.03,.168,.516,.657] if schnell else [0,.5,.269,.769])[k])%1
            q=max(0,(t-stand)/(1-stand))
            hub=sin(pi*q)
            dz=weg*(stand*.5-t if t<stand else stand*(weich(q)-.5))
            if vorn:
                self.fk(i-1,rx(-.305*dz/h))
            self.fk(i)
            ziel=f.ort[i+3]+dz*Z+(.32 if schnell else .135)*hub*h*Y
            knick=(1.02 if vorn else -.56)*hub-.39*dz/h
            zehe=.706*hub
            if sitzt:
                ziel[2]=self.p[i,2]+(.038*h if vorn else .953*norm(f.lokal[i+3]))
                if not vorn: knick,zehe=-1.38,.22
            if liegt:
                ziel[2]+=h*(-.17 if vorn and katze else .435)
                if not vorn: ziel[0]*=1.53
                knick,zehe=(2.51,1.31) if vorn and katze else (-1.41,.2)
            self.bein(i,ziel-rx(knick)@f.lokal[i+3],(-1 if vorn else 1)*(Z+.2*Y))
            self.r[i+2]=rx(knick)
            self.fk(i+3,rx(zehe-knick))
            if weg and t<stand:self.kontakte[i+3]=t
