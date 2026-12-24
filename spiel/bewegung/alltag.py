"""Village work, guard duty and shared gestures."""

from math import cos, pi, sin, tau

import numpy as np

from gelenke import E, kurve, rx, ry, rz, weich

ALLTAG = {
    "wachgang": (1.24,.92,"spiess","rechts"),
    "wache_stehen": (5.28,0,"spiess","rechts"),
    "bogen_stehen": (3.66,0,"pfeil","rechts"),
    "verkaufen": (3.37,0,"apfel","rechts",[1.08,1.56,2.38]),
    "anstossen": (2.68,0,"krug","rechts",[1.08]),
    "musizieren": (3.84,0,"floete","arme"),
    "jonglieren": (1.8,0,"ball_rot","", [.09,.39,.69,.99,1.29,1.59]),
    "aufstehen": (1.64,0),
    "hinsetzen": (1.87,0),
    "strecken": (3.72,0),
    "kind_an_hand": (1.03,1.02),
    "tragen_eimer": (1.32,.81,"wasserjoch","schulter"),
    "decken": (2.21,0,"schmiedehammer","rechts",[.69,1.21,1.85]),
}

def wurf(s,q):
    # The hand dips under the catch and accelerates back to the inside.
    x=kurve(q,(0,.143),(.3,.332),(.58,.292),(.9,.156),(1.43,.152),(2,.143))
    y=kurve(q,(0,1.20),(.3,1.20),(.62,1.022),(1.22,1.054),(1.68,1.071),(2,1.20))
    return np.array([s*x,y,.416+.016*cos(pi*q)])

def ball(t,i):
    b=(t/.3+2*i)%6
    s=-1 if b<3 else 1
    q=b%3
    if q>=2.3:
        return wurf(-s,q-2)
    u=q/2.3
    p=wurf(s,0)*(1-u)+wurf(-s,.3)*u
    p[1]+=4.905*.69**2*u*(1-u)
    return p

def leben(f,name,t,u,m,hand):
    a=tau*u
    x,y,z=.026*sin(a),.894+.008*cos(2*a),.0
    huefte,roll,beuge,dreh,neige=.044*sin(a),.027*sin(a),.078,-.087*sin(a),0.
    blick,nick=.11*cos(a),.094+.026*sin(2*a)
    if name in ("wachgang","wache_stehen"):
        geht=name=="wachgang"
        schritt=sin(a) if geht else 0
        blick=.67*sin(a-.12)+.144*sin(3*a)
        dreh=.19*sin(a-.38)
        x=.045*sin(a-.58)
        h=1.12/m if not geht else 1.422+.033*cos(2*a)
        hand(-1,-.314+.034*schritt,h,.263-.052*schritt,rx(.207+.052*schritt if geht else 0))
        hand(1,.324+.053*sin(a),1.356+.052*cos(a) if geht else 1.139+.054*sin(a),.412+.062*schritt,rx(.113*sin(a-.32)))
    elif name=="verkaufen":
        reich=kurve(u,(0,0),(.16,.3),(.28,.64),(.5,.71),(.706,1),(.812,.942),(1,0))
        wiege=sin(2*a-2.46)*sin(pi*u)**2
        y-=.053*(1-reich)
        z=.096*reich
        beuge=.41-.183*reich
        dreh=.24*reich-.11
        blick,nick=-.18+.31*reich,.56-.434*reich+.117*wiege
        hand(-1,-.234+.173*reich,1.001+.277*reich+.079*wiege,.354+.264*reich,rx(.09*wiege))
        hand(1,.215+.118*reich,1.028+.133*reich,.394+.013*cos(a))
    elif name=="anstossen":
        hub=kurve(t,(0,0),(.524,.5),(.834,.746),(1.08,1),(1.21,.933),(1.57,.96),(2.68,0))
        z,beuge,dreh=.051*hub,.086+.125*hub,.262*hub
        nick=.144-.24*hub
        hand(-1,-.246+(.246-.098/m)*hub,1.007+(1.283/m-1.007)*hub,.203+(.482/m-.203)*hub,rx(.13*sin(a)*sin(pi*hub)))
    elif name=="musizieren":
        nick=.194+.033*sin(3*a)
        blick=.134*sin(a)
        dreh=blick-.047*cos(a)
        r=ry(blick)@rx(-.903+.035*sin(3*a))
        mund=np.array([x+.131*sin(blick),1.53+.01*cos(2*a),.161])
        hand(-1,*(mund-r[:,1]*.344/m),r)
        hand(1,*(mund-r[:,1]*.193/m),r)
    elif name=="jonglieren":
        x=.034*sin(3*a-.16)
        y=.879+.016*cos(6*a-.08)
        blick,nick=.164*sin(3*a+.26),-.162+.061*cos(6*a)
        dreh=.091*cos(3*a)
        for s in (-1,1):
            q=(t/.3+(1 if s>0 else 0))%2
            hand(s,*wurf(s,q),rx(.19))
    elif name in ("aufstehen","hinsetzen"):
        q=u if name=="aufstehen" else 1-u
        hoch=weich((q-.246)/.605)
        druck=kurve(q,(0,0),(.29,.902),(.43,1),(.73,.38),(.957,0))
        f.stand=.139,.048
        x,y,z=.039*sin(tau*q)*druck,.556+.366*hoch-.022*druck,-.063*(1-hoch)+.152*druck
        huefte,roll,dreh=.052*sin(tau*q),.026*sin(tau*q),-.084*sin(tau*q)
        beuge=.16-.115*hoch+.784*druck
        nick=.23-.13*hoch+.397*druck
        blick=.055
        for s in (-1,1):
            rueck=weich((q-(.017 if s>0 else .233))/.218)
            f.fuss[s]=np.array([0,.086*sin(pi*rueck),.405*(1-rueck)])
            hand(s,s*(.177+.07*hoch+.048*druck),.704+.157*hoch+.041*druck,.287-.249*hoch+.15*druck)
    elif name=="strecken":
        hoch=kurve(u,(0,0),(.135,.119),(.399,1),(.717,.953),(.926,.089),(1,0))
        y+=.016*hoch
        beuge=.096-.273*hoch
        neige=.124*hoch*sin(2*a)
        nick=.16-.563*hoch
        for s in (-1,1):
            hand(s,s*(.26+.345*sin(pi*hoch))-.144*neige, .842+1.123*hoch+.038*hoch*s*sin(2*a),.081+.221*sin(pi*hoch))
    elif name=="kind_an_hand":
        s=-1 if m<.8 else 1
        hand(s,s*(.244 if s<0 else .319)/m,(.824+.016*cos(2*a))/m,(.102-.059*cos(a))/m,E)
    elif name=="tragen_eimer":
        r=rz(.039*sin(a-.28))@ry(.049*cos(a))
        p=np.array([.032*sin(a-.19),1.432-.022*cos(2*a-.55),.071])
        for s in (-1,1):
            hand(s,*(p+r@np.array([s*.31,0,.127])/m),r)
    elif name=="decken":
        dt=min(((t-h+1.105)%2.21-1.105 for h in ALLTAG[name][4]),key=abs)
        schlag=kurve(dt,(-.267,.038),(-.088,.307),(0,1),(.062,.841),(.119,.892),(.255,.038))
        f.stand=.173,.359
        x,y,z=.029,.461-.037*schlag,-.032
        beuge,nick=1.006+.219*schlag,1.166+.154*schlag
        dreh=-.295+.249*schlag
        hand(-1,-.123,.759-.313*schlag,.537+.229*schlag,rx(1.021+1.822*schlag))
        hand(1,.217,.254,.677)
    f.becken=x,y,z
    f.rumpf=huefte,roll,beuge,dreh,neige
    f.kopf=blick,nick
