use crate::netz::Netz;
use godot::prelude::*;
use regeln::Zufall;
use std::f32::consts::TAU;

pub fn radial(a:f32)->Vector3 { Vector3::new(a.sin(),0.,a.cos()) }

pub fn karte(n:&mut Netz, art:usize, mitte:Vector3, quer:Vector3, hoch:Vector3, normal:Vector3, ton:Color) {
    let (u,v,b) = if art<2 {(art as f32*0.5,0.,0.5)} else {(((art-2)%4) as f32*0.25,0.5+((art-2)/4) as f32*0.25,0.25)};
    let mut i=0;
    for (x,y) in [(-0.5,-0.5),(0.5,-0.5),(0.5,0.5),(-0.5,0.5)] {
        let p=mitte+quer*x+hoch*y;
        let f=(normal+quer.normalized()*x*0.68+hoch.normalized()*y*0.42).normalized();
        i=n.punkt(p,f,ton,Vector2::new(u+b*(0.5+x*0.985),v+b*(0.5-y*0.985)));
    }
    n.viereck(i-3,i-2,i-1,i);
}

pub fn ast(n:&mut Netz,von:Vector3,bis:Vector3,r:f32,s:f32,e:usize,c:Color){
    let achse=(bis-von).normalized();
    let x=achse.cross(if achse.x.abs()<0.8 {Vector3::RIGHT} else {Vector3::UP}).normalized();
    let z=achse.cross(x);
    for j in 0..=e {
        let a=j as f32/e as f32;
        let (u,v)=(a*TAU).sin_cos();
        let d=x*u+z*v;
        n.punkt(von+d*r,d,c,Vector2::new(-1.-a,von.y*0.43));
        let i=n.punkt(bis+d*s,d,c,Vector2::new(-1.-a,bis.y*0.43));
        if j>0 { n.viereck(i-3,i-1,i,i-2); }
    }
}

pub fn baum(art:usize,variante:usize,stufe:usize)->Netz {
    let mut n=Netz::default();
    let mut z=Zufall(0xb218bc1718be8 + (variante*1532+art*18) as u64);
    let nadel=art>=3;
    let h=[8.6,7.9,9.4,11.4,13.2][art]*[1.,0.91,1.08][variante];
    let b=[3.05,3.8,2.18,2.61,2.22][art]*[1.,1.16,0.95][variante];
    let r=[0.35,0.47,0.21,0.29,0.25][art];
    let holz=if art==2 {Color::from_rgb(0.75,0.68,0.52)} else {Color::from_rgb(0.21,0.089,0.036)};
    let y=Vector3::UP;
    let e=[11,6,4][stufe.min(2)];
    let fuss=radial(z.zahl()*TAU)*if nadel{0.04}else{r*1.12};
    ast(&mut n,-y*0.24,y*h*0.26+fuss,r*1.31,r*0.82,e,holz);
    ast(&mut n,y*h*0.25+fuss,y*h*0.94,r*0.8,0.021,e,holz);
    if stufe==0 {
        for j in 0..6 {
            ast(&mut n,y*r*1.75,radial(j as f32*1.05)*r*3.1-y*0.1,r*0.65,0.042,5,holz);
        }
    }
    let laub=match art {
        0=>Color::from_rgba(0.59,0.73,0.24,0.3),
        1=>Color::from_rgba(0.4,0.56,0.20,0.3),
        2=>Color::from_rgba(0.78,0.88,0.39,0.3),
        3=>Color::from_rgba(0.26,0.48,0.25,0.6),
        _=>Color::from_rgba(0.22,0.39,0.31,0.6),
    };
    if stufe==4 {
        for j in 0..10 {
            let f=j as f32*0.1;
            let mitte=fuss*(1.-f)+y*h*(0.26+f*0.48);
            ast(&mut n,mitte,mitte+radial(j as f32*2.4)*b*0.75+y*1.6,r*0.29,0.01,3,holz);
        }
        return n;
    }
    if stufe==3 {
        // A closed core and small lobes give a broken outline in the shadow map.
        let breite=if nadel{0.51}else{0.72};
        let unten=if nadel{0.19}else{0.41};
        ast(&mut n,y*h*unten,y*h*0.95,b*breite,0.01,7,laub);
        for j in 0..7 {
            let a=j as f32*2.4;
            let f=j as f32/7.;
            let d=radial(a);
            let k=if nadel {1.-f*0.81}else{1.};
            let p=y*h*(unten+f*(0.88-unten));
            let q=p+d*b*k*z.zwischen(0.41,0.69);
            let oben=if nadel {p+y*1.1} else {q+y*h*0.19};
            ast(&mut n,q,oben,k*b*0.39,0.02,5,laub);
            ast(&mut n,q-y*h*0.13,q,0.01,k*b*0.39,5,laub);
        }
        return n;
    }
    let anzahl=if nadel {[44,24,14][stufe]}else{[17,11,8][stufe]};
    for j in 0..anzahl {
        let f=j as f32/anzahl as f32;
        let a=j as f32*2.4+z.zwischen(-0.25,0.25);
        let d=radial(a);
        let q=d.cross(y);
        let tint=|k:f32|Color::from_rgba(laub.r*k,laub.g*k,laub.b*k,laub.a);
        let k=z.zwischen(0.75,1.14)*(0.48+0.64*f);
        if nadel {
            let breite=b*(1.-f*0.85)*z.zwischen(0.84,1.21);
            let start=y*h*(0.27+0.73*f);
            let ziel=start+d*breite-y*breite*0.51;
            if stufe==0 {ast(&mut n,start,ziel,0.064,0.01,3,holz);}
            let laenge=breite*0.9+0.83;
            let mitte=start+d*breite*0.46-y*breite*0.33;
            karte(&mut n,1,mitte,q*laenge*[0.85,1.04,1.65][stufe],(y*0.8-d)*laenge,(d+y*0.64).normalized(),tint(k));
            if stufe<2 {karte(&mut n,1,mitte,(q*0.56+y*0.58)*laenge,(y*0.49-d)*laenge,d+y*0.45,tint(k*0.77));}
        } else {
            let breite=b*(0.59+0.23*(f*4.).sin())*z.zwischen(0.78,1.06);
            let start=fuss*(1.-f)+y*h*(0.26+f*0.48);
            let ziel=d*breite+y*h*(0.48+0.44*f+z.zwischen(-0.055,0.055));
            let knick=start.lerp(ziel,0.52)+d*0.33+q*z.zwischen(-0.36,0.36);
            if stufe<2 {
                ast(&mut n,start,knick,r*0.45*(1.-f*0.6),r*0.19,4,holz);
                ast(&mut n,knick,ziel,r*0.22,0.021,3,holz);
                for s in [-1.,1.] {
                    let gabel=ziel+q*s*b*0.32-y*0.36;
                    ast(&mut n,knick,gabel,r*0.15,0.012,3,holz);
                    if stufe==0 {
                        let g=knick.lerp(gabel,0.76);
                        ast(&mut n,g,gabel+y*0.52-d*0.2,r*0.09,0.006,3,holz);
                        ast(&mut n,g,gabel-d*0.42+q*s*0.61,r*0.08,0.007,3,holz);
                    }
                }
            } else {ast(&mut n,start,ziel,r*0.35,0.01,3,holz);}
            let len=b*[0.78,1.02,1.19][stufe];
            for g in 0..[7,4,3][stufe] {
                let w=radial(a+g as f32*2.4);
                let quer=w.cross(y);
                let p=ziel+(w*(0.21+0.07*(g%2) as f32)+y*(g as f32*0.079-0.13))*len*0.91;
                let hoch=if g%3==0 {y*0.68-w} else {y-w*0.57};
                karte(&mut n,0,p,quer*len,hoch*len,(w*0.48+d*0.63+y*(0.32+f*0.55)).normalized(),tint(k*(0.73+0.088*g as f32)));
            }
        }
    }
    n
}
