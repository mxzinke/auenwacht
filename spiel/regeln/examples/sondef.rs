//! Firewood day by day: sondef SAAT TAGE [handel]
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (saat, tage): (u64, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    s.tuechtig = true;
    s.handel = a.len() > 2;
    let (mut tag, mut v) = (0, w.buch.clone());
    let mut kalt = 0;
    let mut h = 99;
    while w.tag() < tage {
        w.schritt();
        if (w.zeit * 10.).round() as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        if w.stunde() as u32 != h {
            h = w.stunde() as u32;
            kalt += w.haushalte.iter().filter(|h| h.kalt > 0.).count();
        }
        if w.tag() != tag {
            tag = w.tag();
            let b = &w.buch;
            let d = |x: Ware| (b.rein[x as usize] - v.rein[x as usize], b.raus[x as usize] - v.raus[x as usize]);
            let hacker: Vec<_> = w.bauten.iter().filter(|b| b.art == Art::Holzfaeller && b.fertig()).map(|b| (w.leute.iter().filter(|m| m.arbeit == Some(b.id)).count(), b.lager[Ware::Stamm], b.lager[Ware::Brennholz], w.land.baeume.iter().filter(|t| t.reif() && t.gefaellt.is_none() && abstand(t.ort, b.revier) < 28. && w.land.gebiete[w.land.gebiet(t.ort)].eigen).count())).collect();
            let foerster = w.bauten.iter().filter(|b| b.art == Art::Foerster && b.fertig()).count();
            let unter = w.bauten.iter().filter(|b| !b.fertig()).count();
            println!("Tag {tag:3} JZ {} Leute {:3} HH {:2} Holz {:3}/{:3} daheim {:3} Stamm {:3} | Bund {:?} Stamm {:?} | Hacker(Hände,Stamm,Bund,reif) {hacker:?} Förster {foerster} Baustellen {unter} Taler {} bestellt {} kalt {kalt}", w.jahreszeit(), w.einwohner(), w.haushalte.len(), w.bestand(Ware::Brennholz), w.ziel(Ware::Brennholz), w.daheim(Ware::Brennholz), w.bestand(Ware::Stamm), d(Ware::Brennholz), d(Ware::Stamm), w.taler, w.bestellt[Ware::Brennholz as usize]);
            v = w.buch.clone();
            kalt = 0;
        }
    }
}
