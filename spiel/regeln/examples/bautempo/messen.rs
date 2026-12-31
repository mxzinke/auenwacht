//! A single order in a stocked village, or the first orders straight from camp.
use regeln::{
    Art::*,
    Ware::*,
    gruendung::Aufbruch,
    leute::{Tun, Wirkung},
    welt::Stelle,
    *,
};

#[derive(Default, Clone, Copy)]
pub struct Zeit(pub [u32; 7]);
impl Zeit {
    pub fn sekunden(&self) -> f32 {
        self.0.iter().sum::<u32>() as f32 * SCHRITT
    }
}
fn vorrat(w: &mut Welt, i: usize, x: Ware, n: u16) {
    w.bauten[i].einlagern(x, n);
    w.buch.rein[x as usize] += i64::from(n);
}
fn platz(w: &Welt, a: Art, um: Ort) -> (Ort, f32) {
    neben(w, a, um, &[])
}
fn neben(w: &Welt, a: Art, um: Ort, an: &[Art]) -> (Ort, f32) {
    if a.anbau() {
        return w
            .anbauplaetze(a)
            .into_iter()
            .filter(|&(o, d)| w.pruefe(a, o, d).is_ok())
            .min_by_key(|p| (abstand(um, p.0) * 10.) as u32)
            .unwrap_or_else(|| panic!("{}: {a:?}", w.saat));
    }
    (0..4000)
        .map(|k| {
            let v = k as f32 * 2.399 + w.saat as f32;
            let r = 15. + (w.saat % 6) as f32 + k as f32 * 0.04;
            ([um[0] + v.sin() * r, um[1] + v.cos() * r], v + std::f32::consts::PI)
        })
        .find(|&(o, d)| w.pruefe(a, o, d).is_ok() && (an.is_empty() || w.traegt_alle(a, o, d, an)))
        .unwrap_or_else(|| panic!("{}: {a:?}, erlaubt {}", w.saat, w.erlaubt(a)))
}
fn bau(w: &mut Welt, art: Art, um: Ort, stein: bool, zeit: &mut Zeit) {
    if art == Burg || art.burgteil() {
        w.befehl(Befehl::Burg).unwrap();
    } else if stein {
        // Upgrade one existing palisade by the same order as in the village.
        let (o, d) = platz(w, Mauer, um);
        w.stelle_hin(Mauer, o, d);
        w.befehl(Befehl::Ausbau).unwrap();
    } else {
        let (ort, dreh) = neben(w, art, um, if art == Forsthuette && w.lagerplatz() { &[Holzfaeller, Saege] } else { &[] });
        w.befehl(Befehl::Bau { art, ort, dreh }).unwrap();
    }
    let b = w.bauten.last().unwrap();
    assert_eq!(b.art, art);
    let id = b.id;
    let mut unterwegs = false;
    let mut baeume: Vec<_> = w.land.baeume.iter().enumerate().filter(|(_, t)| b.baum_stoert(t)).map(|(i, _)| i).collect();
    let start = w.takt;
    while let Some(b) = w.bau(id).filter(|b| !b.fertig() || stein && b.stufe == 0) {
        let f = b.fortschritt();
        baeume.retain(|&i| w.land.baeume.get(i).is_some_and(|t| t.gefaellt.is_none() || t.liegt()));
        unterwegs = unterwegs
            || w.leute.iter().any(|m| {
                m.plan().iter().any(|t| match t {
                    Tun::Tu(_, _, Wirkung::Bauen(i) | Wirkung::Decken(i) | Wirkung::Gib(Stelle::Bau(i), ..)) => *i == id,
                    Tun::Tu(_, _, Wirkung::Baum(i) | Wirkung::Entasten(i, _)) => baeume.contains(&(*i as usize)),
                    _ => false,
                })
            });
        let dach = b.dach.as_ref().is_some_and(|d| d.offen(f));
        let fehlt = b.deckel() <= f && b.deckel() < 1.;
        let stufe = b.stufe;
        // A supply train for the multi-day project. Only the store is replenished:
        // each load still has to be brought to the church and hoisted into place.
        if art == Stadtkirche && !b.kirche_baut() {
            w.befehl(Befehl::Kirche(w.kirchenangebot()[0].0)).unwrap();
        }
        if art == Stadtkirche && w.takt % 100 == 0 {
            for x in [Stamm, Stein, Bretter, Eisen, Glas, Brennholz, Kohl, Brot] {
                if w.bauten[1].lager()[x] < 50 {
                    vorrat(w, 1, x, 50);
                }
            }
        }
        w.schritt();
        let weiter = w.bau(id).is_none_or(|b| b.fortschritt() > f || b.stufe > stufe);
        let k = if !unterwegs {
            0
        } else if !baeume.is_empty() {
            1
        } else if fehlt {
            5
        } else if dach {
            2
        } else if weiter {
            if f < 0.125 { 3 } else { 4 }
        } else {
            6
        };
        zeit.0[k] += 1;
        assert!(
            w.takt - start < if art == Stadtkirche { 900000 } else { 30000 },
            "{}: {art:?} {f} {:?} {:?}",
            w.saat,
            w.lage(id),
            w.bau(id).map(|b| b.lager().paare().collect::<Vec<_>>())
        );
    }
    // Roads become terrain, and a completed castle or upgrade replaces the previous stage.
    assert!(matches!(art, Burg | Weg) || art.burgteil() || w.bau(id).is_some_and(Bau::fertig), "{}: {art:?}", w.saat);
    w.bilanz().unwrap();
}
fn probe(w: &Welt, name: &str, a: Art) -> Zeit {
    let mut w = w.clone();
    let um = w.karren().map_or_else(|| w.bauten[1].tuer(), |k| k.ort);
    let mut zeit = Zeit::default();
    if a == Burg {
        for _ in 0..2 {
            let (o, d) = platz(&w, Wohnhaus, um);
            let id = w.stelle_hin(Wohnhaus, o, d);
            w.familie_hin(4, id);
        }
        vorrat(&mut w, 0, Stein, 24);
        for _ in 0..10 {
            w.schritt();
        }
        w.rang = wunsch::Rang::Hofdorf;
    }
    if a.burgteil() {
        w.bauten[0].stufe = Art::BURG.iter().position(|&x| x == a).unwrap() as u8;
    }
    if matches!(a, Gaestehaus | Stadtkirche | Marktkreuz) {
        let (o, d) = platz(&w, Marktplatz, um);
        w.stelle_hin(Marktplatz, o, d);
        let (o, d) = platz(&w, Brunnenhaus, um);
        w.stelle_hin(Brunnenhaus, o, d);
    }
    if a == Marktkreuz {
        let (o, d) = platz(&w, Glockenturm, um);
        w.stelle_hin(Glockenturm, o, d);
        vorrat(&mut w, 1, Tuch, 1);
    }
    if a == Stadtkirche {
        for _ in 0..4 {
            let (o, d) = platz(&w, Wohnhaus, um);
            let id = w.stelle_hin(Wohnhaus, o, d);
            w.familie_hin(4, id);
        }
    }
    if a.anbau() && !a.plan().an.iter().any(|&a| w.hat(a)) {
        let haus = a.plan().an[0];
        let (o, d) = neben(&w, haus, um, &[a]);
        w.stelle_hin(haus, o, d);
    }
    bau(&mut w, a, um, name == "Steinmauer", &mut zeit);
    if name == "Forstgruppe" {
        for anbau in [Holzfaeller, Saege] {
            bau(&mut w, anbau, um, false, &mut zeit);
        }
    }
    zeit
}
pub fn tal(saat: u64, faelle: &[(&str, Art)]) -> Vec<Zeit> {
    let mut w = Welt::neu(saat);
    (w.kenner, w.ohne_vorfaelle, w.rang, w.taler) = (true, true, wunsch::Rang::Stadt, 10000);
    for (x, n) in [(Bretter, 12), (Stein, 60), (Eisen, 2)] {
        vorrat(&mut w, 1, x, n);
    }
    // Let the households finish fetching their morning supplies first.
    while w.stunde() < 9. {
        w.schritt();
    }
    let mut lager = Welt::gegruendet(saat, &Aufbruch::vorschlag(saat));
    lager.ohne_vorfaelle = true;
    faelle.iter().map(|&(name, a)| probe(if matches!(name, "Erstes Haus" | "Forstgruppe" | "Burg") { &lager } else { &w }, name, a)).collect()
}
pub fn faelle() -> impl Iterator<Item = (&'static str, Art)> {
    [("Erstes Haus", Wohnhaus), ("Forstgruppe", Forsthuette), ("Palisade", Mauer), ("Steinmauer", Mauer)].into_iter().chain(
        [
            Holzfaeller,
            Saege,
            Foerster,
            Braukeller,
            Salzerei,
            Acker,
            Backstube,
            Schmiede,
            Weide,
            Ochsenstall,
            Keller,
            Karrenschuppen,
            Gaestekammer,
            Wohnhaus,
            Lager,
            Forsthuette,
            Uferhaus,
            Berghuette,
            Handwerkerhaus,
            Bauernhof,
            Muehle,
            Taverne,
            Marktplatz,
            Wachturm,
            Pranger,
            Garten,
            Kapelle,
            Festplatz,
            Brunnenhaus,
            Marktkreuz,
            Burg,
            Glockenturm,
            Gaestehaus,
            Bergfried,
            Palas,
            Rundtuerme,
            Stadtburg,
            Weg,
            Stadtkirche,
        ]
        .map(|a| (a.name(), a)),
    )
}
