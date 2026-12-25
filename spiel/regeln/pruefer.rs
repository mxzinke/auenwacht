//! What an eye close by would stumble over, counted from the rules alone. No part of the game:
//! examples/beobachte.rs and the quick build of the picture (order suche) take it in by its path.
use regeln::leute::{Fuhre, Haltung, Rolle, Tun, Wirkung};
use regeln::*;
use std::collections::BTreeMap;

fn was(m: &Mensch) -> String {
    let f = if m.fuhre == Fuhre::Hand { String::new() } else { format!("{:?}+", m.fuhre) };
    let r = match m.rolle {
        Rolle::Dorf => "",
        Rolle::Haendler(_) => "Händler ",
        Rolle::Raeuber(_) => "Räuber ",
        Rolle::Fremder => "Fremder ",
    };
    format!("{r}{f}{:?}", m.haltung)
}
#[derive(Default)]
struct Spur {
    blick: f32,
    ort: Ort,
    zuletzt: Ort,
    drinnen: bool,
    gedreht: f32,
    seit: f32,
    haltung: Haltung,
    wechsel: Vec<f32>,
    schritte: Vec<String>,
}
/// Kind of fault, who, how often, and one place to look at.
#[derive(Default)]
pub struct Pruefer {
    zaehl: BTreeMap<&'static str, BTreeMap<String, (u32, String)>>,
    spuren: BTreeMap<u32, Spur>,
    pub sekunden: u32,
    t: f32,
    /// Prints the last steps of whoever turned on the spot.
    pub dreht: bool,
    gezeigt: u32,
    /// Fences and what stands around the houses, and for how many finished houses.
    zeug: (usize, Vec<hof::Stueck>),
}
impl Pruefer {
    /// For what only the picture knows.
    pub fn merke(&mut self, art: &'static str, wer: String, wo: String) {
        self.zaehl.entry(art).or_default().entry(wer).or_insert((0, wo)).0 += 1;
    }
    /// After every step of the rules.
    pub fn schritt(&mut self, w: &Welt) {
        let Self { zaehl, spuren, sekunden, t, dreht, gezeigt, zeug } = self;
        *t += SCHRITT;
        let (t, dreht) = (*t, *dreht);
        let mut merke = |art: &'static str, wer: String, wo: String| {
            zaehl.entry(art).or_default().entry(wer).or_insert((0, wo)).0 += 1;
        };
        let zehntel = (t * 10.).round() as u32;
        let leute: Vec<_> = w.leute.iter().filter(|m| m.tot.is_none() && m.drin.is_none() && !Welt::oben(m) && m.gegner.is_none() && m.bahre.is_none()).collect();
        let hier = |m: &Mensch| format!("{:.2}h {} {} {:.1?} {:?}", w.stunde(), m.id, m.name, m.ort, m.plan.front());
        for (id, s) in spuren.iter_mut() {
            s.drinnen |= !leute.iter().any(|m| m.id == *id);
        }
        for m in &leute {
            let s = spuren.entry(m.id).or_insert(Spur { blick: m.blick, ort: m.ort, zuletzt: m.ort, haltung: m.haltung, ..Default::default() });
            // Nobody jumps. Whoever comes out of a door was somewhere else before.
            let weit = abstand(m.ort, s.zuletzt);
            if !s.drinnen && weit > 0.6 {
                merke("springt (>60 cm in 0,1 s)", was(m), format!("{weit:.2} m {}", hier(m)));
            }
            (s.zuletzt, s.drinnen) = (m.ort, false);
            // Turning on the spot.
            let d = (m.blick - s.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            s.blick = m.blick;
            if abstand(m.ort, s.ort) > 0.4 || t - s.seit > 5. {
                if s.gedreht > 7. {
                    if dreht && *gezeigt < 4 {
                        *gezeigt += 1;
                        println!("-- {}\n{}", hier(m), s.schritte.join("\n"));
                    }
                    merke("dreht sich (>400° in 5 s)", was(m), hier(m));
                }
                (s.ort, s.seit, s.gedreht) = (m.ort, t, 0.);
                s.schritte.clear();
            }
            s.gedreht += d.abs();
            if dreht {
                let nah = leute.iter().filter(|n| n.id != m.id).map(|n| (abstand(n.ort, m.ort), n.haltung)).min_by(|a, b| a.0.total_cmp(&b.0));
                s.schritte.push(format!("{t:.1} {:.2?} blick {:.2} stau {} weicht {:.2} v {:.2} pfad {:.1?} nah {nah:.2?} {:?}", m.ort, m.blick, m.stau, m.weicht, m.tempo, m.pfad.last(), m.haltung));
            }
            // Fidgeting: many postures in a short time.
            if s.haltung != m.haltung {
                s.haltung = m.haltung;
                s.wechsel.push(t);
                s.wechsel.retain(|x| t - x < 4.);
                if s.wechsel.len() >= 6 {
                    merke("zappelt (6 Haltungen in 4 s)", was(m), hier(m));
                    s.wechsel.clear();
                }
            }
        }
        if zehntel % 10 != 0 {
            return;
        }
        *sekunden += leute.len() as u32;
        let fertig = w.bauten.iter().filter(|b| b.fertig()).count();
        if zeug.0 != fertig + 1 {
            *zeug = (fertig + 1, w.bauten.iter().filter(|b| b.fertig()).flat_map(|b| w.hof(b)).filter(|s| s.was != hof::Zeug::Bank).collect());
        }
        for d in w.dinge.iter().filter(|d| w.land.y(d.ort) < 0.) {
            merke("Ware im Wasser", format!("{:?}", d.ware), format!("{:.1?}", d.ort));
        }
        for (k, m) in leute.iter().enumerate() {
            if let Some(s) = zeug.1.iter().find(|s| s.drin(m.ort, 0.02)) {
                merke("in Zaun oder Hofgerät", format!("{} {:?}", was(m), s.was), hier(m));
            }
            let arbeitet = matches!(m.plan.front(), Some(Tun::Tu(_, _, x)) if *x != Wirkung::Nichts);
            if !w.karte_frei(m.ort) && !arbeitet && !matches!(m.haltung, Haltung::Gehen | Haltung::Sitzen | Haltung::Hinsetzen | Haltung::Aufstehen) {
                merke("steht im Verbauten", was(m), hier(m));
            }
            if let Some(b) = w.bauten.iter().find(|b| b.fertig() && !b.art.offen() && b.drin(m.ort, -0.15)) {
                merke("in der Hauswand", format!("{} {}", was(m), b.art.name()), hier(m));
            }
            if !arbeitet && w.bauten.iter().any(|b| b.fertig() && b.im_garten(m.ort, -0.2)) {
                merke("im Beet", was(m), hier(m));
            }
            if w.land.baeume.iter().any(|b| b.gefaellt.is_none() && b.wuchs > 0.5 && abstand(b.ort, m.ort) < 0.4) {
                merke("im Baum", was(m), hier(m));
            }
            if m.haltung == Haltung::Stehen && m.seit > 8. && m.seit < 9. {
                merke("steht 8 s nur da", format!("{} {:?}", was(m), m.plan.front().map(|t| if let Tun::Tu(_, d, x) = t { format!("{d:.0} {x:?}") } else { format!("{t:?}") })), hier(m));
            }
            if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) && m.stau >= 30 {
                merke("kommt nicht voran", was(m), hier(m));
            }
            for n in &leute[..k] {
                if m.hand == Some(n.id) || n.hand == Some(m.id) || [m, n].iter().any(|x| matches!(x.haltung, Haltung::Umarmen | Haltung::Tanzen)) {
                    continue;
                }
                let d = abstand(m.ort, n.ort);
                if d < 0.45 {
                    let mut p = [was(m), was(n)];
                    p.sort();
                    merke("Leib in Leib (<45 cm)", p.join(" / "), format!("{d:.2} m {} | {}", hier(m), hier(n)));
                }
            }
            let (s, c) = m.blick.sin_cos();
            // A trunk on the shoulder reaches further back than forward.
            if matches!(m.traegt, Some((Ware::Stamm, _))) && m.fuhre == Fuhre::Hand {
                let vorn = |l: f32| [m.ort[0] + l * s, m.ort[1] + l * c];
                for n in leute.iter().filter(|n| n.id != m.id) {
                    let l = ((n.ort[0] - m.ort[0]) * s + (n.ort[1] - m.ort[1]) * c).clamp(-1.4, 0.85);
                    if abstand(n.ort, vorn(l)) < 0.3 {
                        merke("Stamm im Leib", format!("{} / {}", was(m), was(n)), format!("{} | {}", hier(m), hier(n)));
                    }
                }
                if let Some(b) = w.bauten.iter().find(|b| b.fertig() && !matches!(b.art, Art::Burg | Art::Saege | Art::Weg | Art::Acker | Art::Weide | Art::Marktplatz) && [-1.4, 0.85].iter().any(|&l| b.drin(vorn(l), -0.1))) {
                    merke("Stamm in der Wand", format!("{} {}", was(m), b.art.name()), hier(m));
                }
            }
            let bett: &[(f32, f32)] = match m.fuhre {
                Fuhre::Hand => &[],
                Fuhre::Karre => &[(1.25, 0.6)],
                Fuhre::Ochse => &[],
            };
            for (l, r) in bett {
                let o = [m.ort[0] + l * s, m.ort[1] + l * c];
                for n in leute.iter().filter(|n| n.id != m.id && abstand(n.ort, o) < *r) {
                    merke("Leib im Karren", format!("{} / {}", was(m), was(n)), format!("{} | {}", hier(m), hier(n)));
                }
                if let Some(b) = w.bauten.iter().find(|b| b.fertig() && !b.art.offen() && b.drin(o, 0.1)) {
                    merke("Karren im Haus", format!("{} {}", was(m), b.art.name()), hier(m));
                }
            }
        }
        // The real bodies of ox and wagon, also of a team whose leader is at the inn.
        for (z, [o, q]) in w.leute.iter().filter_map(|z| Some((z, z.zug?))) {
            let d = (o[0] - q[0]).atan2(o[1] - q[1]);
            let in_kasten = |p: Ort, m: Ort, vor: f32, hinten: f32, halb: f32| {
                let (a, b) = (p[0] - m[0], p[1] - m[1]);
                (-hinten..vor).contains(&(a * d.sin() + b * d.cos())) && (a * d.cos() - b * d.sin()).abs() < halb
            };
            if z.drin.is_none() && (in_kasten(z.ort, o, 1.75, 0.9, 0.3) || in_kasten(z.ort, q, 0.5, 2.5, 0.8)) {
                merke("Im eigenen Gespann", was(z), hier(z));
            }
            for n in leute.iter().filter(|n| n.id != z.id) {
                if in_kasten(n.ort, o, 1.75, 0.9, 0.4) {
                    merke("Leib im Ochsen", format!("{} / {}", was(z), was(n)), format!("{} | {}", hier(z), hier(n)));
                }
                if in_kasten(n.ort, q, 0.5, 2.5, 0.95) {
                    merke("Leib im Wagen", format!("{} / {}", was(z), was(n)), format!("{} | {}", hier(z), hier(n)));
                }
            }
            for l in [0.3, -0.8, -2.2] {
                let p = [q[0] + l * d.sin(), q[1] + l * d.cos()];
                if let Some(b) = w.bauten.iter().find(|b| b.fertig() && !b.art.offen() && b.drin(p, 0.4)) {
                    merke("Wagen im Haus", format!("{} {}", was(z), b.art.name()), hier(z));
                    break;
                }
            }
            for (y, [o2, q2]) in w.leute.iter().filter(|y| y.id < z.id).filter_map(|y| Some((y, y.zug?))) {
                if abstand(q, q2) < 1.8 || abstand(o, q2) < 1.3 || abstand(o2, q) < 1.3 {
                    merke("Wagen in Wagen", format!("{} / {}", was(z), was(y)), format!("{} | {}", hier(z), hier(y)));
                }
            }
        }
        if zehntel % 100 == 0 {
            if let Err(e) = w.bilanz() {
                merke("Ware ohne Ort", e, format!("{:.2}h", w.stunde()));
            }
        }
    }
    pub fn bericht(&self) -> String {
        let mut aus = String::new();
        for (art, z) in &self.zaehl {
            aus += &format!("{art}: {}\n", z.values().map(|e| e.0).sum::<u32>());
            let mut z: Vec<_> = z.iter().collect();
            z.sort_by_key(|e| std::cmp::Reverse(e.1.0));
            for (wer, (n, wo)) in z.into_iter().take(7) {
                aus += &format!("   {n:4} {wer}   z. B. {}\n", wo.chars().take(210).collect::<String>());
            }
        }
        aus
    }
}
