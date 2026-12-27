//! Nobody works, sets something down or fetches it inside a wall: every place of the trades against the walls as they are drawn.
#[path = "../waende.rs"]
mod waende;
use regeln::*;
use waende::{LEIB, Waende};

/// Every place of one trade that has less air to the walls than half a body across the shoulders, and how many there are.
fn pruefe(art: Art, saaten: u64, versatz: f32) -> (usize, Vec<String>) {
    let mut plan = Waende::default();
    let mut schlecht = vec![];
    let mut n = 0;
    let mut w = Welt::neu(1);
    let id = w.stelle_hin(art, [25., 22.], 0.42);
    for saat in 0..saaten {
        w.bau_mut(id).unwrap().saat = saat;
        let b = w.bau(id).unwrap();
        let mut orte = vec![("arbeitet", b.werk().map(|w| w.0))];
        orte.extend(Ware::ALLE.into_iter().map(|x| ("legt ab", b.ausgabe(x).map(|a| a.0))));
        orte.extend(Ware::ALLE.into_iter().map(|x| ("bringt", b.eingabe(x).map(|a| a.0))));
        orte.push(("kommt aus der Tür", (!art.offen() && !art.reihe()).then(|| b.tuer())));
        for (was, o) in orte {
            let Some(o) = o else { continue };
            n += 1;
            let luft = plan.luft(b, LEIB, [o[0] - versatz * b.dreh.sin(), o[1] - versatz * b.dreh.cos()]);
            if luft < 0.2 {
                schlecht.push(format!("{art:?} {saat} {was}: {luft:.1} m"));
            }
        }
    }
    (n, schlecht)
}
#[test]
fn jeder_werkplatz_ist_frei_von_den_gezeichneten_waenden() {
    let teile: Vec<_> =
        std::thread::scope(|s| Art::ALLE.into_iter().map(|art| s.spawn(move || pruefe(art, 8, 0.))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    let n: usize = teile.iter().map(|t| t.0).sum();
    let schlecht: Vec<String> = teile.into_iter().flat_map(|t| t.1).collect();
    assert!(n > 200, "nur {n} Plätze geprüft");
    assert!(schlecht.is_empty(), "{n} Plätze, davon in der Wand:\n{}", schlecht.join("\n"));
}
/// Troughs, benches and barrels beside the walls stand in the rules as well, or people walk through them.
#[test]
fn das_beiwerk_vor_den_haeusern_kennen_die_regeln() {
    std::thread::scope(|s| {
        for art in [Art::Marktplatz, Art::Braukeller, Art::Schmiede, Art::Backstube, Art::Salzerei, Art::Saege] {
            s.spawn(move || {
                let mut plan = Waende::default();
                let mut w = Welt::neu(1);
                let id = w.stelle_hin(art, [25., 22.], 0.);
                let halb = art.plan().mass.map(|m| m / 2.);
                for saat in 0..8 {
                    w.bau_mut(id).unwrap().saat = saat;
                    let b = w.bau(id).unwrap();
                    let mut fremd = vec![];
                    for i in 0..((halb[0] + 1.5) * 20.) as i32 {
                        for j in 0..((halb[1] + 1.5) * 20.) as i32 {
                            let p = [i as f32 * 0.1 - halb[0] - 1.5, j as f32 * 0.1 - halb[1] - 1.5];
                            let haus = if art == Art::Marktplatz { p[0].hypot(p[1]) < 2.05 } else { p[0].abs() < halb[0] + 0.2 && p[1].abs() < halb[1] + 0.2 };
                            let bekannt = art.beiwerk().iter().any(|&[l, r, h, v]| (l - 0.25..r + 0.25).contains(&p[0]) && (h - 0.25..v + 0.25).contains(&p[1]));
                            if !haus && !bekannt && plan.luft(b, LEIB, b.welt(p)) <= 0. {
                                fremd.push(p);
                            }
                        }
                    }
                    assert!(fremd.len() < 6, "{art:?} {saat}: {} Stellen, z. B. {:.1?}", fremd.len(), fremd[0]);
                }
            });
        }
    });
}
/// The turret of a home stands where the rules think, only at the faces they think, and wholly within what they close.
#[test]
fn der_eckturm_steht_auch_in_den_regeln() {
    let (mut plan, mut w) = (Waende::default(), Welt::neu(1));
    let id = w.stelle_hin(Art::Wohnhaus, [25., 22.], 0.);
    for saat in 0..8 {
        w.bau_mut(id).unwrap().saat = saat;
        let b = w.bau(id).unwrap();
        let mut voll: Vec<Ort> = (0..900).map(|k| [2.6 + (k % 30) as f32 * 0.1, 3.5 + (k / 30) as f32 * 0.1]).collect();
        // Beyond the walls and their flower boxes.
        voll.retain(|p| (p[0] > 3.9 || p[1] > 4.9) && plan.luft(b, LEIB, b.welt(*p)) <= 0.);
        assert_eq!(voll.is_empty(), !b.eckturm(), "{saat}: {voll:.1?}");
        assert!(voll.iter().all(|p| b.beiwerk().iter().any(|&[l, r, h, v]| (l..r).contains(&p[0]) && (h..v).contains(&p[1]))), "{saat}: {voll:.1?}");
    }
}
/// Baskets and barrels in the corners stand in nobody's way: not where one works, sets down or fetches, nor on the way in.
#[test]
fn der_hausrat_laesst_arbeit_und_weg_frei() {
    for art in [Art::Salzerei, Art::Ochsenstall, Art::Saege, Art::Holzfaeller, Art::Steinbruch, Art::Stollen, Art::Karrenschuppen] {
        let mut w = Welt::neu(1);
        let id = w.stelle_hin(art, [25., 22.], 0.42);
        let b = w.bau(id).unwrap();
        // Only what stands inside: fences of the neighbours are not meant.
        let dinge: Vec<_> = w.zaeune().into_iter().filter(|z| (z.0[0] - b.ort[0]).hypot(z.0[1] - b.ort[1]) < 6.).collect();
        let luft = |p: Ort| {
            dinge.iter().fold(9f32, |l, &(o, dreh, mass)| {
                let (s, c) = dreh.sin_cos();
                let (x, z) = (p[0] - o[0], p[1] - o[1]);
                let (x, z) = ((x * c - z * s).abs() - mass[0] / 2., (x * s + z * c).abs() - mass[1] / 2.);
                l.min(x.max(z).max(0.))
            })
        };
        let mut orte = vec![b.welt([0., art.plan().mass[1] / 2. - 0.3]), b.welt([0., art.plan().mass[1] / 2. + 0.5])];
        orte.extend(b.werk().map(|w| w.0));
        orte.extend(Ware::ALLE.into_iter().filter_map(|x| b.ausgabe(x)).map(|a| a.0));
        orte.extend(Ware::ALLE.into_iter().filter_map(|x| b.eingabe(x)).map(|a| a.0));
        for p in orte {
            assert!(luft(p) > 0.15, "{art:?}: {:.2?} hat nur {:.2} m Luft", [p[0] - b.ort[0], p[1] - b.ort[1]], luft(p));
        }
    }
}
/// The other way round: whoever comes out of the door one step further back stands in the wall, and the test sees it.
#[test]
fn ein_platz_in_der_wand_faellt_auf() {
    assert!(!pruefe(Art::Wohnhaus, 1, 0.9).1.is_empty());
}
