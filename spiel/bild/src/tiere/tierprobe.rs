//! werkzeug/live 'tiergang 180' runs three pictures per step of the rules, even far from the camera.
use super::*;

#[derive(Default)]
pub(crate) struct Tierprobe {
    bild: usize,
    zahlen: HashMap<Sorte, Zahlen>,
    hof: platz::Hofplan,
}
#[derive(Default)]
struct Zahlen {
    vorher: HashMap<i64, (usize, Vector3, f32, Vector3)>,
    bilder: usize,
    nah: [usize; 8],
    sprung: f32,
    wende: f32,
    abstand: Option<f32>,
    rennt: usize,
    ruck: usize,
}

impl Tierprobe {
    pub fn bild(&mut self, tiere: &Tiere, leute: &crate::leute::Leute, welt: &Welt, haeuser: &crate::haeuser::Haeuser, spur: bool) {
        self.bild += 1;
        self.hof.merke(welt, haeuser);
        let alle = || tiere.herde.iter().chain(tiere.zug.values()).chain(tiere.rinder.values()).chain(tiere.gaeste.values()).filter(|t| t.sichtbar && t.hoch <= 0.);
        let menschen: Vec<_> = welt.leute.iter().filter_map(|m| leute.ort(m.id)).collect();
        for t in alle().filter(|t| t.sorte.frei()) {
            let Some((p, w)) = t.lage else { continue };
            let z = self.zahlen.entry(t.sorte).or_default();
            z.bilder += 1;
            let alt = z.nah;
            let id = t.knoten.instance_id().to_i64();
            let mut schritt = Vector3::ZERO;
            if let Some(&(bild, q, a, alt)) = z.vorher.get(&id)
                && bild + 1 == self.bild
            {
                schritt = p - q;
                // A step immediately back in the opposite direction when braking.
                if t.v < 0.7 && schritt.dot(alt) < -0.0004 {
                    z.ruck += 1;
                }
                let d = p.distance_to(q);
                z.sprung = z.sprung.max(d);
                z.wende = z.wende.max((w - a).sin().atan2((w - a).cos()).abs());
                z.rennt += (d > 0.01) as usize;
            }
            z.vorher.insert(id, (self.bild, p, w, schritt));
            let (l, r, _) = t.sorte.leib();
            let r = r * t.groesse;
            let ende = |s: f32| [p.x + s * w.sin() * t.groesse, p.z + s * w.cos() * t.groesse];
            let [a, b] = [-l, l].map(ende);
            let d = menschen.iter().filter(|q| (p.y - q.y).abs() < 0.75).map(|q| neben([q.x, q.z], a, b) - r).fold(f32::MAX, f32::min);
            z.abstand = Some(z.abstand.map_or(d, |alt| alt.min(d)));
            if d < 0.2 && z.nah[0] == 0 {
                godot_print!("SPUR {:?} von Haus {} nahe Mensch im Bild {} bei {:.2}, {:.2}", t.sorte, t.heim, self.bild, p.x, p.z);
            }
            z.nah[0] += (d < 0.20) as usize;
            z.nah[1] += alle().filter(|n| !std::ptr::eq(*n, t)).any(|n| {
                let Some((q, v)) = n.lage else { return false };
                if (p.y - q.y).abs() >= 0.75 || p.distance_squared_to(q) > 6.25 {
                    return false;
                }
                let (ln, rn, _) = n.sorte.leib();
                (-3..=3).any(|k| {
                    let s = k as f32 / 3. * ln * n.groesse;
                    neben([q.x + s * v.sin(), q.z + s * v.cos()], a, b) < r + rn * n.groesse
                })
            }) as usize;
            let mut nah = [false; 6];
            for k in self.hof.bei([p.x, p.z]) {
                if [a, ende(0.), b].iter().any(|&o| k.abstand(o).0 < r) {
                    nah[k.art as usize] = true;
                }
            }
            for (n, trifft) in z.nah[2..].iter_mut().zip(nah) {
                *n += trifft as usize;
            }
            if spur && alt != z.nah {
                let nah: Vec<_> = alle().filter(|n| !std::ptr::eq(*n, t) && abstand(t.ort, n.ort) < 1.).map(|n| (n.sorte, n.ort)).collect();
                let menschen: Vec<_> = menschen.iter().filter(|q| p.distance_to(**q) < 1.).map(|q| [q.x, q.z]).collect();
                godot_print!(
                    "SPUR Kontakt {} {:?} {}.{} bei {:.2?} Schritt {:.3?} {:?} m{:.2?} t{:.2?}",
                    self.bild,
                    t.sorte,
                    t.heim,
                    t.nr,
                    t.ort,
                    t.stoss,
                    [0, 1, 2, 3, 4, 5, 6, 7].map(|i| z.nah[i] - alt[i]),
                    menschen,
                    nah
                );
            }
        }
    }

    pub fn bericht(&self) {
        godot_print!("SPUR Überschneidungen je Bild mit Mensch, Tier, Wand, Treppe, Hof, Zaun, Stand, Ware");
        for s in Sorte::ALLE {
            if let Some(z) = self.zahlen.get(&s) {
                godot_print!(
                    "SPUR {:?} {} Tiere, {} Bilder, {} im Lauf, {:?}, Abstand zum Menschen mindestens {:.3} m, größter Schritt {:.3} m, Drehung {:.3} rad, {} Rückschritte",
                    s,
                    z.vorher.len(),
                    z.bilder,
                    z.rennt,
                    z.nah,
                    z.abstand.unwrap_or_default(),
                    z.sprung,
                    z.wende,
                    z.ruck
                );
            }
        }
    }
}
