//! Every thrown valley is one where people can live, whatever the seed.
use regeln::tal::{ARTEN, GRUNDTAELER, Talart};
use regeln::*;
use std::collections::HashSet;

/// Does this for many seeds at once, in as many threads as there are.
fn alle<T: Send>(saaten: impl Iterator<Item = u64>, f: impl Fn(u64) -> T + Sync) -> Vec<(u64, T)> {
    let saaten: Vec<u64> = saaten.collect();
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let naechste = std::sync::atomic::AtomicUsize::new(0);
    let mut aus: Vec<(u64, T)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..n)
            .map(|_| {
                s.spawn(|| {
                    let mut v = vec![];
                    while let Some(&saat) = saaten.get(naechste.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        v.push((saat, f(saat)));
                    }
                    v
                })
            })
            .collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    aus.sort_by_key(|x| x.0);
    aus
}
/// What is wrong with a valley, looked at from outside and not with the eyes of the dice.
fn fehler(saat: u64) -> Vec<String> {
    let (w, wuerfe) = Welt::gewuerfelt(saat);
    let l = &w.land;
    let mut aus = vec![];
    let mut soll = |gut: bool, wort: String| {
        if !gut {
            aus.push(format!("Saat {saat} {:?}: {wort}", l.talart()));
        }
    };
    soll(l.wesen.einfahrt.is_some(), "nach allen Würfen nur ein altes Tal".into());
    soll(wuerfe.len() < 40, format!("{} Würfe", wuerfe.len()));
    // One great piece of ground, flooded from the castle gate over everything one can walk on.
    let frei: Vec<bool> = (0..w.land.felder()).map(|f| w.karte_frei(w.land.ort(f))).collect();
    let mut da = vec![false; w.land.felder()];
    let start =
        (0..w.land.felder()).filter(|&f| frei[f]).min_by(|&a, &b| abstand(w.land.ort(a), w.bauten[0].tuer()).total_cmp(&abstand(w.land.ort(b), w.bauten[0].tuer()))).unwrap();
    let (n, mut stapel) = (w.land.n(), vec![start]);
    da[start] = true;
    while let Some(f) = stapel.pop() {
        for h in [f.wrapping_sub(1), f + 1, f.wrapping_sub(n), f + n] {
            if h < w.land.felder() && (h / n == f / n || h % n == f % n) && frei[h] && !da[h] {
                da[h] = true;
                stapel.push(h);
            }
        }
    }
    let hin = |o: Ort, weit: f32| (0..w.land.felder()).any(|f| da[f] && abstand(w.land.ort(f), o) < weit);
    let ein = l.wesen.einfahrt.unwrap_or_default();
    soll(hin(ein, 1.5), "Straße nicht erreichbar".into());
    let pass = l.wesen.pass(ein) > 0.9 && (0..w.land.felder()).any(|f| da[f] && l.wesen.pass(w.land.ort(f)) > 0.8 && w.land.ort(f).iter().any(|v| v.abs() > 122.));
    soll(pass, "die Straße hat keinen Pass bis zum Kartenrand".into());
    soll((5..=8).contains(&l.gebiete.len()), format!("{} Gebiete", l.gebiete.len()));
    soll(l.gebiete.iter().map(|g| &g.name).collect::<HashSet<_>>().len() == l.gebiete.len(), "zwei Gebiete heißen gleich".into());
    for (i, g) in l.gebiete.iter().enumerate() {
        let felder = (0..w.land.felder()).filter(|&f| da[f] && l.gebiet(w.land.ort(f)) == i).count();
        soll(felder > 800 && hin(g.mitte, 9.), format!("{} abgeschnitten, {felder} Felder", g.name));
        soll((g.preis > 0) == (i > 0 && g.lager.is_none()) && g.preis <= 120, format!("{} kostet {}", g.name, g.preis));
        if let Some(o) = g.lager {
            soll(hin(o, 2.) && !l.nass(o) && !l.ist_fels(o) && l.gebiet(o) == i, format!("Lager in {} steht schlecht", g.name));
        }
    }
    let lager = l.gebiete.iter().filter(|g| g.lager.is_some()).count();
    soll(lager <= 2 && (lager > 0 || matches!(l.talart(), Talart::Auental | Talart::Moor)), format!("{lager} Lager"));
    soll(l.gebiete[l.wesen.kornkammer].schatz.contains("Acker"), "die Kornkammer ist keine".into());
    let eigen = |o: Ort| l.gebiete[l.gebiet(o)].eigen;
    soll(
        w.adern.iter().any(|a| eigen(a.ort) && hin(a.ort, 8.)),
        format!("keine eigene Ader: {:?}", w.adern.iter().map(|a| (a.ort, eigen(a.ort), hin(a.ort, 8.))).collect::<Vec<_>>()),
    );
    soll(w.adern.iter().all(|a| !l.nass(a.ort)), "eine Ader im Wasser".into());
    soll(w.adern.iter().any(|a| a.was == Ware::Eisen) && w.adern.iter().any(|a| a.was == Ware::Kohle), "nur eine Sorte Erz".into());
    soll(
        w.adern.iter().all(|a| (regeln::tal::ADERMENGE[0]..=regeln::tal::ADERMENGE[1]).contains(&a.menge)),
        format!("Adern mit {:?}", w.adern.iter().map(|a| a.menge).collect::<Vec<_>>()),
    );
    for b in &w.bauten {
        soll(
            hin(b.tuer(), 2.) && !l.im_bach(b.ort) && l.y(b.ort) > 0.6,
            format!("{:?} steht schlecht: {:?} Tür {} Bach {} Höhe {}", b.art, b.ort, hin(b.tuer(), 2.), l.im_bach(b.ort), l.y(b.ort)),
        );
    }
    soll(l.baeume.iter().all(|t| !l.nass(t.ort)), "ein Baum im Wasser".into());
    for f in &l.wesen.furten {
        soll(hin([(f[0] + f[2]) / 2., (f[1] + f[3]) / 2.], 1.), "Furt nicht zu begehen".into());
    }
    // The river is one, from rim to rim, and only the fords lead over it.
    if l.talart() == Talart::Flusstal {
        let tief = |o: &&[f32; 3]| w.land.feld([o[0], o[1]]).is_some() && !l.wesen.furten.iter().any(|f| abstand([(f[0] + f[2]) / 2., (f[1] + f[3]) / 2.], [o[0], o[1]]) < 9.);
        soll(
            l.wesen.fluss.iter().filter(tief).all(|o| l.y([o[0], o[1]]) < -0.6 && !w.karte_frei([o[0], o[1]])),
            format!(
                "der Fluss ist unterbrochen: {:?}",
                l.wesen
                    .fluss
                    .iter()
                    .filter(tief)
                    .filter(|o| l.y([o[0], o[1]]) >= -0.6 || w.karte_frei([o[0], o[1]]))
                    .map(|o| (o, l.y([o[0], o[1]]), l.wesen.klippen.iter().map(|k| abstand(*k, [o[0], o[1]])).fold(99., f32::min)))
                    .collect::<Vec<_>>()
            ),
        );
    }
    let b = w.befund();
    soll(b.haeuser >= 20 && b.aecker >= 7 && b.stege >= 3 && b.brueche >= 2 && b.stollen >= 1 && b.holz[0] >= 70, format!("{b:?}"));
    aus
}
#[test]
fn zweihundert_taeler_jeder_art_sind_bewohnbar() {
    let v: Vec<String> = alle(7000..7000 + 200 * ARTEN, fehler).into_iter().flat_map(|x| x.1).collect();
    assert!(v.is_empty(), "{} Mängel:\n{}", v.len(), v[..v.len().min(20)].join("\n"));
}
#[test]
fn dieselbe_saat_gibt_dasselbe_tal_und_jede_andere_ein_anderes() {
    let bild = |saat: u64| {
        let w = Welt::neu(saat);
        (
            w.land.hoehe.iter().map(|h| h.to_bits()).collect::<Vec<_>>(),
            w.land.gebiete.iter().map(|g| (g.name.clone(), g.preis)).collect::<Vec<_>>(),
            w.adern.iter().map(|a| a.menge).collect::<Vec<_>>(),
        )
    };
    for saat in [1_766_700_000, 5003] {
        assert!(bild(saat) == bild(saat));
        assert_eq!(Land::neu(saat).gebiete[1].name, Welt::neu(saat).land.gebiete[1].name);
    }
    // Same character, next throw: neither water nor ways lie where they lay.
    for art in 0..ARTEN {
        let v: Vec<Welt> = (0..6).map(|k| Welt::neu(9000 + art + k * ARTEN)).collect();
        for (i, a) in v.iter().enumerate() {
            assert_eq!(a.land.talart(), Talart::ALLE[art as usize]);
            for b in &v[i + 1..] {
                let nass = |w: &Welt| (0..w.land.felder()).map(|f| w.land.y(w.land.ort(f)) < 0.).collect::<Vec<_>>();
                let (x, y) = (nass(a), nass(b));
                let beide = x.iter().zip(&y).filter(|p| *p.0 && *p.1).count();
                let eins = x.iter().zip(&y).filter(|p| *p.0 || *p.1).count();
                assert!(beide * 10 < eins * 7, "{:?}: Saat {} und {} haben dasselbe Wasser", a.land.talart(), a.saat, b.saat);
            }
        }
    }
}
#[test]
fn alte_saaten_behalten_ihr_tal() {
    for (saat, name, kammer) in [(0, "Auental", 4), (1, "Weiherfeld", 4), (2, "Steingrund", 3)] {
        for s in [saat, saat + 999 / 3 * 3 - 3] {
            assert!(s < GRUNDTAELER);
            let w = Welt::neu(s);
            assert_eq!(w.land.gebiete[0].name, name);
            assert_eq!((w.land.wesen.kornkammer, w.land.wesen.einfahrt), (kammer, None));
        }
    }
}
/// A save from before the valleys were thrown has no word about what its valley is like.
#[test]
fn ein_stand_ohne_wesen_bekommt_das_seines_tals() {
    for saat in 0..3 {
        let w = Welt::neu(saat);
        let mut j: serde_json::Value = serde_json::from_str(&w.speichern()).unwrap();
        j["land"].as_object_mut().unwrap().remove("wesen").expect("wird gar nicht gespeichert");
        let alt = Welt::laden(&j.to_string()).unwrap();
        for p in [[0., 20.], [-30., 92.], [26., 100.], [104., 24.]] {
            assert_eq!(alt.boden(p), w.boden(p));
        }
        assert_eq!(alt.land.bach, w.land.bach);
        assert_eq!(alt.land.wesen.klippen, w.land.wesen.klippen);
    }
    // And a thrown one comes back as it was.
    let w = Welt::neu(5003);
    let z = Welt::laden(&w.speichern()).unwrap();
    assert_eq!((z.eingang(), z.land.bach.clone(), z.land.wesen.fluss.len()), (w.eingang(), w.land.bach.clone(), w.land.wesen.fluss.len()));
}
#[test]
fn zur_wahl_stehen_drei_verschiedene_und_das_sanfte_zuerst() {
    let mut paare = HashSet::new();
    for k in 0..12 {
        let v = Talart::angebot(1_766_700_000 / ARTEN * ARTEN + 7 * ARTEN * k);
        let arten = v.map(Talart::aus_saat);
        assert_eq!(arten[0], Talart::Auental);
        assert_eq!(HashSet::from(arten).len(), 3, "{arten:?}");
        paare.insert(v.map(|s| s % ARTEN));
    }
    assert_eq!(paare.len(), 6, "jedes Paar kommt einmal dran");
}
/// The bars at the start tell the truth: they differ as the valleys do, and just as much where a whole land lies around them.
fn die_balken_stimmen(wie_viele: u64, land: impl Fn(u64) -> Welt + Sync) {
    let mittel = |art: u64| {
        let v = alle((0..wie_viele).map(|k| 9000 + art + k * ARTEN), |s| land(s).gaben().map(|g| g.1));
        [0, 1, 2, 3].map(|i| v.iter().map(|x| x.1[i]).sum::<f32>() / v.len() as f32)
    };
    let [aue, feld, stein, fluss, moor] = [0, 1, 2, 3, 4].map(mittel);
    println!("{aue:.2?} {feld:.2?} {stein:.2?} {fluss:.2?} {moor:.2?}");
    assert!(feld[0] > aue[0] && aue[0] > stein[0] + 0.15 && fluss[0] > moor[0], "Korn");
    assert!(aue[1] > feld[1] + 0.15 && stein[1] > feld[1], "Holz");
    assert!(stein[2] > aue[2] + 0.2 && stein[2] > fluss[2], "Erz");
    assert!(fluss[3] > aue[3] && moor[3] > stein[3], "Fisch");
}
#[test]
fn die_balken_sagen_was_da_ist() {
    die_balken_stimmen(12, Welt::neu);
}
#[test]
fn die_balken_stimmen_auch_im_grossen_land() {
    die_balken_stimmen(6, Welt::gross);
}
/// Enemies wade as well as we do: the river does the work of a wall, a ford does not.
#[test]
fn an_einer_furt_endet_keine_mauer() {
    let mut gefragt = 0;
    for saat in [5003, 5008, 5013, 5018, 5023] {
        let mut w = Welt::neu(saat);
        w.wehr_frei = true;
        w.land.gebiete.iter_mut().for_each(|g| g.eigen = true);
        for f in &w.land.wesen.furten {
            let (m, d) = ([(f[0] + f[2]) / 2., (f[1] + f[3]) / 2.], abstand([f[0], f[1]], [f[2], f[3]]));
            let u = [(f[2] - f[0]) / d * 2., (f[3] - f[1]) / d * 2.];
            let r = w.pruefe_wehr(Art::Mauer, [m[0] - u[0], m[1] - u[1]], [m[0] + u[0], m[1] + u[1]]);
            assert_eq!(r, Ok(false), "Saat {saat}, Furt bei {m:?}");
            gefragt += 1;
        }
        let tief = w.land.wesen.fluss.iter().map(|o| [o[0], o[1]]).filter(|&o| w.land.feld(o).is_some()).min_by(|a, b| w.land.y(*a).total_cmp(&w.land.y(*b))).unwrap();
        assert_eq!(w.pruefe_wehr(Art::Mauer, [tief[0] - 1., tief[1]], [tief[0] + 1., tief[1]]), Ok(true));
    }
    assert_eq!(gefragt, 10);
}
