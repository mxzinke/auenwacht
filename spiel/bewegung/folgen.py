"""Work, village life and combat. Normalized targets unless divided by m."""
from math import cos,sin,pi,tau
import numpy as np
from gelenke import E,rx,ry,rz,weich,kurve

NEU = {
    "kneten":(2.42,0,"nudelholz","arme"),
    "schmieden":(2.8,0,"schmiedehammer","rechts",[.69,1.58,2.52]),
    "winken":(2.45,0),"tanzen":(2.4,0),"tanzen_2":(2.4,0),
    "reden_2":(4.62,0),"stehen_2":(6.7,0),
    "schieben":(1.25,.84),"fuehren":(1.18,1.04),
    "schoepfen":(3.83,0,"eimer","rechts"),
    "huepfen":(1.22,0),"fangen":(.81,2.23),
    "kampf_stehen":(2.65,0,"schwert","rechts"),
    "schlag":(1.5,0,"schwert","rechts",[.55]),
    "schlag_2":(1.5,0,"schwert","rechts",[.55]),
    "abwehr":(1.5,0,"schwert","rechts",[.55]),
    "getroffen":(1.26,0,"schwert","rechts"),
    "sturz":(1.1,0),"sturz_2":(1.1,0)
}
KAMPF={"kampf_stehen","schlag","schlag_2","abwehr","getroffen"}
AUCH_KIND={"winken","tanzen","tanzen_2","reden_2","stehen_2","huepfen","fangen"}
EINMAL=KAMPF-{"kampf_stehen"}|{"heben","ablegen","sturz","sturz_2"}


class Folge:
    def __init__(self,name,t,u,m):
        a=tau*u
        self.fall=0.
        self.hand={}
        self.fuss={s:np.zeros(3) for s in (-1,1)}
        self.stand=.134,.056
        x,y,z=.026*sin(a),.902+.008*cos(a),0
        huefte,roll,beuge,dreh,neige=.04*sin(a),.032*sin(a),.054,-.09*sin(a),0
        blick,nick=.11*cos(a),.08+.041*sin(2*a)
        def hand(s,x,y,z,r=None):
            self.hand[s]=(np.array([x,y,z]),r)
        if name=="kneten":
            hub=.5-.5*cos(2*a+.19*sin(a))
            y,z,beuge=.87-.038*hub,.036+.063*hub,.33+.259*hub
            nick,dreh=.72+.08*hub,.07*sin(2*a)
            for s in (-1,1):
                hand(s,s*.198/m,(.924+.012*(1-hub))/m,.345+.253*hub,E)
        elif name=="schmieden":
            dt=min(((t-h+1.4)%2.8-1.4 for h in NEU[name][4]),key=abs)
            schlag=kurve(dt,(-.405,.22),(-.21,.055+.047*sin(a)),(-.094,.32),(0,1),(.072,.882),(.153,.925),(.405,.22))
            x,y,z=-.018+.046*schlag,.845-.065*schlag,.145+.102*schlag
            huefte,beuge,dreh=.07*schlag,.264+.33*schlag,-.29+.51*schlag
            self.stand=.164,.127
            blick,nick=-.08,.56+.11*schlag
            hand(-1,-.161+.077*schlag,1.485*(1-schlag)+.885/m*schlag,
                 .474*(1-schlag)+.58/m*schlag,rx(-.46+2.031*schlag))
            hand(1,.119,.861/m,.571/m,ry(-.35)@rx(.135))
        elif name=="winken":
            hebe=weich(u/.226)*weich((1-u)/.241)
            welle=sin(3*a-.64)
            dreh,blick,nick=.17*hebe,-.23+.085*welle,.068-.087*hebe
            hand(-1,-.264-hebe*(.091+.108*welle),.817+hebe*(.741+.055*cos(3*a)),.12+.126*hebe)
        elif name=="stehen_2":
            lehne=np.tanh(2.1*sin(a))
            x,roll,huefte=.059*lehne,.064*lehne,-.097*lehne
            y=.89+.016*lehne**2
            blick,nick=.48*sin(a+.41)+.14*sin(2*a),.094+.1*cos(2*a)
            dreh=.12*sin(a+.12)
            hand(1,.179+.039*lehne,.979+.014*cos(2*a),.143)
        elif name=="reden_2":
            zeig=kurve(u,(0,0),(.18,.84),(.33,.56),(.4,1),(.73,0),(1,0))
            blick,nick=.39*zeig-.19,.112+.065*cos(4*a)
            dreh=.18*sin(a)
            hand(1,.232+.149*zeig,.908+.371*zeig,.161+.232*zeig)
            hand(-1,-.166-.047*sin(2*a),1.003+.138*cos(a+.3),.271+.057*sin(2*a))
        elif name.startswith("tanzen"):
            spiegel=1 if name=="tanzen" else -1
            x=spiegel*.105*sin(a)
            y=.837+.052*sin(2*a-.47)
            huefte,roll,dreh,neige=.188*cos(a),.06*sin(a),-.205*cos(a),.046*cos(2*a)
            blick,nick=.083*sin(a),.065+.066*sin(2*a)
            for s in (-1,1):
                q=s*spiegel
                schritt=max(0,-q*sin(a))
                self.fuss[s]=np.array([-s*.077*schritt,.109*schritt**2,.137*schritt])
                hand(s,s*(.342+.051*cos(2*a)),1.18+.184*q*cos(a),.345+.044*q*sin(a))
        elif name=="schieben":
            for s in (-1,1):
                hand(s,s*.245/m,.9/m,.418,rx(.49))
        elif name=="fuehren":
            hand(-1,-.292,1.058+.034*cos(a),.36+.037*sin(a),rx(.19))
        elif name=="schoepfen":
            tief=kurve(u,(0,0),(.23,.82),(.36,1),(.48,.98),(.82,0),(1,0))
            x,y,z=-.061-.031*tief,.892-.243*tief,.037+.121*tief
            beuge,dreh,nick=.08+.815*tief,-.16-.122*tief,.51+.50*tief
            hand(-1,-.263,1.026-.389*tief,.354+.32*tief,E)
            hand(1,.132,.934,.472)
        elif name=="huepfen":
            sprung=kurve(u,(0,0),(.22,0),(.42,1),(.68,0),(1,0))
            knick=kurve(u,(0,0),(.14,1),(.255,0),(.64,0),(.752,.73),(1,0))
            y=.87+.264*sprung-.151*knick
            beuge=.09+.22*knick
            for s in (-1,1):
                self.fuss[s]=np.array([0,(.289+s*.065)*sprung,-.203*sprung])
                hand(s,s*(.266+.117*sprung),.945+.66*sprung-.096*knick,.148+.218*sprung)
        elif name=="fangen":
            for s in (-1,1):
                hand(s,s*(.165+.044*sin(a)),1.14+.09*s*cos(a),.487+.043*s*sin(a))
        elif name in KAMPF:
            self.stand=.185,.154
            x,y,z=.014*sin(a),.834+.014*cos(a),.018
            huefte,roll,beuge,dreh,neige=-.112,.022*sin(a),.167,-.237+.034*sin(a),.03
            blick,nick=-.025,.075+.015*cos(a)
            schwert=np.array([-.33,1.10+.014*sin(a),.377])
            schild=np.array([.25,1.157+.017*cos(a),.474])
            klinge=ry(.27)@rx(.48)
            deckung=ry(.16)
            if name in ("schlag","schlag_2"):
                hoch=name=="schlag_2"
                laden=kurve(t,(0,0),(.30,1),(.51,0),(1.5,0))
                hieb=kurve(t,(0,0),(.31,0),(.46,.51),(.55,1),(.616,1.035),(.74,.946),(1.42,0))
                tritt=kurve(t,(0,0),(.12,0),(.43,1),(.85,1),(1.31,0))
                self.fuss[1]=np.array([0,.086*sin(pi*tritt),.223*tritt])
                x,y,z=-.05*laden+.051*hieb,.835-.086*hieb-.029*laden,.029+.128*tritt-.043*laden
                huefte=-.11-.172*laden+.354*hieb
                beuge=.164-.144*laden+.146*hieb
                dreh=-.24-.38*laden+.633*hieb
                schild += [.205*hieb-.041*laden,-.16*hieb,-.245*hieb]
                deckung=ry(.16+.96*hieb)
                schwert += np.array([.045,.441,-.143] if hoch else [-.175,.113,-.087])*laden
                schwert += np.array([.281,-.042,.351] if hoch else [.343,.107,.342])*hieb
                klinge=ry(.27-.79*laden-.15*hieb)@rx(.48-(1.14 if hoch else .16)*laden+1.05*hieb)
            if name=="abwehr":
                hoch=kurve(t,(0,0),(.17,.04),(.49,1),(.64,1),(.87,.86),(1.43,0))
                stoss=kurve(t,(0,0),(.55,0),(.644,1),(.79,.43),(1.29,0))
                schild += [-.207*hoch,.163*hoch,.114*hoch-.174*stoss]
                deckung=ry(.16-.26*hoch)@rx(-.16*hoch-.247*stoss)
                z-=.099*stoss
                y-=.09*stoss
                beuge-=.103*stoss
                schwert+= [-.061*hoch,.032*hoch,-.117*hoch]
            if name=="getroffen":
                stoss=kurve(t,(0,0),(.19,1),(.35,.68),(.63,.86),(1.26,.23))
                zurueck=weich((t-.124)/.356)
                self.fuss[-1]=np.array([-.061*zurueck,.124*sin(pi*zurueck),-.277*zurueck])
                z-=.151*zurueck
                y-=.112*stoss
                beuge-=.416*stoss
                dreh+=.45*stoss
                nick-=.53*stoss
                schild += [.108*stoss,-.28*stoss,-.36*stoss]
                schwert += [-.108*stoss,-.21*stoss,-.285*stoss]
                klinge=ry(-.48*stoss)@rx(.48+.865*stoss)
            hand(-1,*schwert,klinge)
            hand(1,*schild,deckung)
        elif name.startswith("sturz"):
            richtung=1 if name=="sturz" else -1
            sinken=weich((t-.08)/.74)
            kippen=weich((t-.21)/.62)
            aufprall=kurve(t,(0,0),(.831,0),(.914,1),(1.083,0))
            self.fall=richtung*(pi/2*kippen-.053*aufprall)
            x,y,z=.036*sinken,.881-.718*sinken+.021*aufprall,richtung*(.838 if richtung>0 else .798)*sinken+(.11*sin(pi*sinken) if richtung>0 else 0)
            huefte,roll,dreh,neige=.083*sin(pi*sinken),.04*kippen,-.078+.065*sinken,.032*kippen
            beuge=.164*(1-sinken)+.281*sin(pi*sinken)
            blick,nick=.63*sinken,beuge+.038+.053*aufprall
            self.stand=.138,.005
            for s in (-1,1):
                schreck=sin(pi*sinken)
                hand(s,s*(.237+.281*sinken+.079*schreck),y-.07+.283*schreck+(.60+.063*s)*sinken,
                     z+.21*(1-sinken)+richtung*.093*sinken+.218*schreck)
        self.becken=x,y,z
        self.rumpf=huefte,roll,beuge,dreh,neige
        self.kopf=blick,nick
