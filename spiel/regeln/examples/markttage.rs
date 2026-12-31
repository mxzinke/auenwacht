//! Wie wochenmarkt::sechzig_tage. Eine Zeile je Markttag, Gruppierung über Spalte 4.
//! Auswertung der Ausgabe mit awk 'NR>1 {tage[$4]++; if (!$3) geld+=$5} END {for (g in tage) print g,tage[g]; print geld}'.
//! Bestand, Quelle und Marktlager um 7 Uhr in der Reihenfolge von WAREN. Wetter, Alarm,
//! Vorfall und frei angebotenes Essen bis zum ersten Kauf, an Nulltagen bis 17 Uhr.
//! Kasse in Pfennigen, Differenz über den 18-Uhr-Schritt, keine Aussage zum Transport zur Burg.
#[path = "../tests/hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    Art::*,
    Ware::*,
    leute::{Tun, Wirkung},
    welt::Stelle,
    *,
};

const WAREN: [Ware; 7] = [Fisch, Brot, Kohl, Bier, Tuch, Werkzeug, Salzfisch];

// Bedarf laut marktgang (leute/feierabend.rs), einschließlich Lieferungen ans Haus.
fn bedarf(w: &Welt, x: Ware) -> bool {
    w.haushalte.iter().any(|h| {
        let id = w.heim(h.id);
        let Some(b) = w.bau(id) else { return false };
        let fehlt = b.lager()[x] + w.kommt(id, x) == 0;
        match x {
            Bier => b.art == Wohnhaus && h.bier < 0.8 && w.kommt(id, Bier) == 0,
            Tuch => b.art == Wohnhaus && fehlt && h.tuch < 0.4,
            Werkzeug => {
                b.art == Wohnhaus && fehlt && w.leute.iter().any(|m| m.haushalt == h.id && m.arbeit.and_then(|a| w.bau(a)).is_some_and(|b| b.geschirr() <= 0. && b.art != Schmiede))
            }
            _ => {
                let viele = w.haushalte.iter().filter(|h| w.heim(h.id) == id).count() as u16;
                let ziel = if !w.fremder_markt() {
                    3
                } else if b.lager()[x] == 0 {
                    12
                } else {
                    6
                };
                b.lager().essen() + Ware::ESSEN.iter().map(|&a| w.kommt(id, a)).sum::<u16>() < ziel * viele
            }
        }
    })
}

#[derive(Default)]
struct Tag {
    frueh: bool,
    gast: bool,
    frei: usize,
    grenze: u32,
    bestand: [u32; 7],
    quelle: [bool; 7],
    lager: [u16; 7],
    plan: Vec<Ware>,
    wer: bool,
    offen: bool,
    da: bool,
    essen: bool,
    will: bool,
    kauft: bool,
    alarm: bool,
    nass: bool,
    vorfall: bool,
}

impl Tag {
    // Erste nicht erreichte Stufe, pro Tag genau einmal. Bedarf allein garantiert keinen Besuch.
    fn grund(&self, n: u32) -> &str {
        if n > 0 {
            "Kauf"
        } else if !self.frueh {
            "Bau"
        } else if self.plan.is_empty() {
            if !self.gast && self.frei < 4 {
                "Personal"
            } else if self.bestand.iter().all(|&b| b < self.grenze) {
                // Würde schon das Mitzählen des Marktbestands bei gleicher externer Quelle genügen?
                let reicht = |i: usize| self.quelle[i] && self.bestand[i] + u32::from(self.lager[i]) >= self.grenze;
                if (0..7).any(reicht) { "Marktlager" } else { "Schwelle" }
            } else if !(0..7).any(|i| self.bestand[i] >= self.grenze && self.quelle[i]) {
                "Quelle"
            } else {
                "keinStand"
            }
        } else if !self.wer {
            "unbesetzt"
        } else if !self.offen {
            "geschlossen"
        } else if !self.da {
            "leer"
        } else if self.kauft {
            "abgebrochen"
        } else if self.will {
            "Bedarf"
        } else if self.essen {
            "satt"
        } else {
            "keinBedarf"
        }
    }
}

fn tal(saat: u64) {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    let (mut t, mut vorher, mut n) = (Tag::default(), 0, None);
    while w.zeit < 60. * TAG as f64 {
        let (alt, kasse) = (w.stunde(), w.steuer.stand);
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
        let h = w.stunde();
        if alt < 18. && h >= 18. {
            if let Some(k) = n.take() {
                println!(
                    "{saat} {} {k} {} {} {} {} {} {} {} {} {} {} {:?} {:?} {:?} {:?}",
                    w.tag() + 1,
                    t.grund(k),
                    w.steuer.stand - kasse,
                    w.jahreszeit(),
                    t.gast,
                    t.frei,
                    t.grenze,
                    t.alarm,
                    t.nass,
                    t.vorfall,
                    t.essen,
                    t.bestand,
                    t.quelle,
                    t.lager,
                    t.plan
                );
            }
            t = Tag::default();
        }
        if !(7. ..18.).contains(&h) {
            continue;
        }
        let Some(b) = w.bauten.iter().find(|b| b.art == Marktplatz && b.fertig()) else { continue };
        if alt < 7. {
            t.frueh = true;
            t.gast = w.haendlertag(w.tag());
            t.frei = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
            t.grenze = if t.gast { 6 } else { 4 + w.haushalte.len() as u32 / 2 };
            t.bestand = WAREN.map(|x| w.bestand(x));
            t.quelle = WAREN.map(|x| w.zu_haben(x, b.id));
            t.lager = WAREN.map(|x| b.lager()[x]);
            t.plan = w.staende.iter().map(|s| s.ware).collect();
        }
        if alt < 17. && h >= 17. {
            n = Some(w.geschichte.marktkauf - vorher);
            vorher = w.geschichte.marktkauf;
        }
        if h >= 17. || w.geschichte.marktkauf > vorher {
            continue;
        }
        t.alarm |= w.alarm();
        t.nass |= w.himmel().faellt(w.uhr());
        t.vorfall |= w.vorfall.is_some();
        for stand in &w.staende {
            t.wer |= stand.wer.is_some();
            if !stand.offen(w.zeit) {
                continue;
            }
            t.offen = true;
            let x = stand.ware;
            if b.lager()[x] == 0 {
                continue;
            }
            // Wie uebrig in welt/waren.rs die schon versprochenen Stücke abziehen.
            let mut frei = b.lager()[x];
            for a in w.leute.iter().flat_map(|m| m.plan()) {
                if let Tun::Tu(p, _, Wirkung::Nimm(Stelle::Bau(id), y, z)) = a {
                    if *id == b.id && *y == x {
                        frei = frei.saturating_sub(*z);
                        t.kauft |= *p == Haltung::Kaufen;
                    }
                }
            }
            if frei == 0 {
                continue;
            }
            t.da = true;
            t.essen |= x.essbar();
            t.will = t.will || bedarf(&w, x);
        }
    }
    w.bilanz().unwrap();
}

fn main() {
    println!("Saat Tag Käufe Grund Kassenänderung18 Jahreszeit Händler Freie Grenze Alarm Niederschlag Vorfall Essen Bestand Quelle Marktlager Stände");
    std::thread::scope(|s| {
        for i in 1..=4 {
            s.spawn(move || {
                tal(i);
                tal(i + 4);
            });
        }
    });
}
