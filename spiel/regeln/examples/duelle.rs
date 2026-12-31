//! Fights on an open meadow, each pair for itself, so that one sees blades, wounds and falls from close by.
//! cargo run --profile schnell -p regeln --example duelle -- STAND.json OUT.json [SEED] [PAIRS] [X Z] [LIFE]
//! Says for every pair what it does in the next seconds, and where: then `sicht` there and `warte`.
//! Guards with spear, bow and pitchfork against club, axe and spear, in turn. With five pairs the last guard is an
//! archer with a robber twelve metres off. LIFE below 0.5 for our side, and soon wounded limp home.
use regeln::leute::{Fuhre, Rolle};
use regeln::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let zahl = |k: usize, v: f32| a.get(k).and_then(|x| x.parse().ok()).unwrap_or(v);
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    w.zufall = Zufall(0x9e37_79b9_7f4a_7c15u64.wrapping_mul(zahl(2, 1.) as u64 + 1) | 1);
    w.ohne_vorfaelle = true;
    let (n, um) = (zahl(3, 5.) as usize, [zahl(4, -70.), zahl(5, -4.)]);
    let mut plaetze: Vec<Ort> = vec![];
    let frei = |w: &Welt, o: Ort| {
        (-3..=3).all(|i| (-3..=3).all(|j| w.karte_frei([o[0] + i as f32, o[1] + j as f32])))
            && w.land.buesche.iter().all(|b| abstand(b.0, o) > b.1 + 2.6)
            && w.land.baeume.iter().all(|b| abstand(b.ort, o) > 5.)
            && w.bauten.iter().all(|b| !b.drin(o, 3.))
    };
    for k in 0..9000 {
        let (r, v) = (0.4 * (k as f32).sqrt(), k as f32 * 2.399);
        let o = [um[0] + r * v.sin(), um[1] + r * v.cos()];
        if plaetze.len() < n && plaetze.iter().all(|&p| abstand(p, o) > 6.5) && frei(&w, o) {
            plaetze.push(o);
        }
    }
    let fern = (0..4000).map(|k| [90. - (k % 60) as f32 * 3., 90. - (k / 60) as f32 * 3.]).find(|&o| w.pruefe(Art::Wachturm, o, 0.).is_ok()).unwrap_or([60., 60.]);
    let turm = w.stelle_hin(Art::Wachturm, fern, 0.);
    w.bau_mut(turm).unwrap().stelle_lager(Ware::Waffen, 4 * n as u16);
    let start = w.eingang();
    w.ueberfall(start, n as u16);
    let boese: Vec<u32> = w.leute.iter().filter(|m| matches!(m.rolle, Rolle::Raeuber(_))).map(|m| m.id).collect();
    let boese = &boese[boese.len() - n..];
    let gut: Vec<u32> = w.dorf().filter(|m| m.wer == Wer::Mann && m.tauglich() && m.fuhre == Fuhre::Hand).map(|m| m.id).take(n).collect();
    let allein = n - 1;
    for (k, &o) in plaetze.iter().enumerate().take(gut.len()) {
        // Across the usual view from the south.
        let (weit, schiesst) = if k == allein { (6., true) } else { (0.675, false) };
        for (id, er, s) in [(gut[k], boese[k], -1.), (boese[k], gut[k], 1.)] {
            let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
            m.ort = [o[0] + weit * s, o[1]];
            m.blick = -s * std::f32::consts::FRAC_PI_2;
            (m.drin, m.seit, m.tempo, m.haltung) = (None, 0., 0., Haltung::Stehen);
            m.hergeben();
            m.plan_abbrechen();
            m.pfad_verwerfen();
            m.stelle_leben(if s < 0. { zahl(6, 1.) } else { 1. });
            if s < 0. {
                (m.arbeit, m.posten) = (Some(turm), Some(m.ort));
                if k % 3 == 2 {
                    (m.arbeit, m.miliz) = (None, 1);
                }
            }
            if !schiesst {
                m.gegner = Some(er);
                m.schlag = if s < 0. { -0.9 } else { -9. };
            }
        }
    }
    std::fs::write(&a[1], w.speichern()).unwrap();
    let mut war = vec![None; 2 * n];
    let mut zeilen = vec![String::new(); n];
    for t in 0..240 {
        for (k, z) in zeilen.iter_mut().enumerate().take(gut.len()) {
            for (i, id) in [gut[k], boese[k]].into_iter().enumerate() {
                let Some(m) = w.wer(id) else { continue };
                if war[2 * k + i] != Some(m.haltung) {
                    war[2 * k + i] = Some(m.haltung);
                    if !matches!(m.haltung, Haltung::Stehen | Haltung::Gehen) {
                        z.push_str(&format!(" {:.1}{}{:?}{}", t as f32 * SCHRITT, ["W", "R"][i], m.haltung, if m.stich { "*" } else { "" }));
                    }
                }
            }
        }
        w.schritt();
        for p in w.pfeile.iter().filter(|p| (0. ..SCHRITT).contains(&(p.seit - p.flug + 0.001))) {
            println!("Pfeil {} bei {:.1} s in {:.1?} auf {}", if p.sitzt { "trifft" } else { "fehlt" }, (t + 1) as f32 * SCHRITT, p.nach, p.ziel);
        }
    }
    for (k, z) in zeilen.iter().enumerate() {
        println!("{k}: {:?} Wache {} Räuber {}:{z}", plaetze[k].map(|v| (v * 10.).round() / 10.), gut[k], boese[k]);
    }
}
