//! How people get along in the open: nobody is run over, nobody slides, nobody appears from nowhere.
#[path = "hilfe/spieler.rs"]
mod spieler;
use regeln::leute::{Fuhre, Haltung, Tun, Wirkung};
use regeln::vorfall::{Sache, Stand};
use regeln::*;

fn dorf(tage: f32) -> Welt {
    dorf_in(3, tage)
}
fn dorf_in(saat: u64, tage: f32) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    for k in 0..(tage * TAG / SCHRITT) as usize {
        w.schritt();
        if k % 200 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    w.ohne_vorfaelle = true;
    w
}
/// A square in the west. The village may have laid out a field there itself, and then the steps of the stage would end in the cabbages.
fn markt_hin(w: &mut Welt) -> u32 {
    let passt = |o: Ort| {
        let platz: Vec<Ort> = (0..361).map(|k| [o[0] + (k % 19) as f32 - 9., o[1] + (k / 19) as f32 - 9.]).collect();
        let hoch = platz.iter().map(|&p| w.land.y(p));
        platz.iter().all(|&p| !w.land.nass(p) && !w.bauten.iter().any(|b| b.drin(p, 0.5))) && hoch.clone().fold(f32::MIN, f32::max) - hoch.fold(f32::MAX, f32::min) < 2.8
    };
    let o =
        (0..3600).map(|k| (k as f32 * 2.4, 1.3 * (k as f32).sqrt())).map(|(a, r)| [-34. + r * a.sin(), 26. + r * a.cos()]).find(|&o| passt(o)).expect("kein Platz für den Markt");
    w.stelle_hin(Art::Marktplatz, o, 0.)
}
#[test]
fn der_karre_macht_man_platz() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let mut ids: Vec<u32> = w.leute.iter().filter(|m| m.tauglich()).map(|m| m.id).collect();
    let karre = ids.remove(0);
    w.leute.retain(|m| m.id == karre || ids[..2].contains(&m.id));
    for m in &mut w.leute {
        m.pfad_verwerfen();
        m.drin = None;
        if m.id == karre {
            m.ort = [22., 16.];
            m.fuhre = Fuhre::Karre;
            m.neuer_plan([Tun::Geh([36., 16.]), Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)].into());
        } else {
            m.ort = [28., 15.9 + 0.8 * (m.id % 2) as f32];
            m.neuer_plan([Tun::Tu(Haltung::Reden, 90., Wirkung::Nichts)].into());
        }
    }
    let mut nah = f32::MAX;
    for _ in 0..200 {
        w.schritt();
        let k = w.wer(karre).unwrap();
        let bett = [k.ort[0] + 1.2 * k.blick.sin(), k.ort[1] + 1.2 * k.blick.cos()];
        for m in w.leute.iter().filter(|m| m.id != karre) {
            nah = nah.min(abstand(m.ort, bett));
        }
    }
    assert!(w.wer(karre).unwrap().ort[0] > 35., "die Karre steht im Stau");
    assert!(nah > 0.55, "überfahren: {nah}");
    assert!(w.leute.iter().filter(|m| m.id != karre).all(|m| m.haltung == Haltung::Reden), "der Schwatz geht nicht weiter");
}
#[test]
fn wer_sich_trifft_steht_beieinander() {
    let basis = dorf(9.);
    for (was, stunde) in [(Sache::Wette, 8.), (Sache::Schlafwandler, 0.3), (Sache::Nachtsuche, 0.3)] {
        let mut w = basis.clone();
        for _ in 0..(1.2 * TAG / SCHRITT) as usize {
            w.schritt();
            if (stunde..stunde + 2.5).contains(&w.stunde()) && w.beginne(was) {
                break;
            }
        }
        let mut offen = false;
        for _ in 0..(0.4 * TAG / SCHRITT) as usize {
            w.schritt();
            offen = w.vorfall.as_ref().is_some_and(|v| v.stand == Stand::Offen);
            if offen || w.vorfall.is_none() {
                break;
            }
        }
        assert!(offen, "{was:?} fragt nicht");
        let v = w.vorfall.clone().unwrap();
        // Nobody walks in his sleep who is still in bed.
        assert!(w.wer(v.mensch).unwrap().drin.is_none(), "{was:?} spielt im Bett");
        if was == Sache::Wette {
            let [a, b] = [v.mensch, v.zweiter.unwrap()].map(|i| w.wer(i).unwrap());
            assert!((0.9..1.7).contains(&abstand(a.ort, b.ort)), "{} m", abstand(a.ort, b.ort));
            continue;
        }
        w.befehl(Befehl::Entscheide(0)).unwrap();
        for _ in 0..(0.4 * TAG / SCHRITT) as usize {
            w.schritt();
            if w.vorfall.is_none() {
                break;
            }
        }
        // Somebody stands beside them and waves.
        let m = w.wer(v.mensch).unwrap();
        assert!(w.leute.iter().any(|x| x.id != m.id && x.drin.is_none() && abstand(x.ort, m.ort) < 1.9), "{was:?}: allein gelassen");
    }
}
#[test]
fn das_wasser_kommt_von_daheim_und_geht_heim() {
    let mut w = dorf(5.);
    let mut geholt = 0;
    let mut vorher: Vec<(u32, bool)> = vec![];
    // Water is fetched in spare time. Allow a third day for the first free hands after the building rush.
    for _ in 0..(3. * TAG / SCHRITT) as usize {
        w.schritt();
        for m in w.leute.iter().filter(|m| m.tot().is_none()) {
            let alt = vorher.iter().find(|x| x.0 == m.id).map(|x| x.1);
            if alt == Some(!m.eimer()) && m.drin.is_none() {
                // In the open the buckets are only put down and taken up at the well.
                geholt += m.eimer() as u32;
                assert!(abstand(m.ort, regeln::hof::PLATZ) < 2., "{}: Eimer {} bei {:?}", m.name, m.eimer(), m.ort);
            }
        }
        vorher = w.leute.iter().map(|m| (m.id, m.eimer())).collect();
    }
    assert!(geholt > 0, "niemand holt Wasser");
}
/// A step is about 0.7 m long. Whoever walks freely sets his feet where his trunk looks: a third of a centimetre to the side is all.
/// In a throng one squeezes past sideways, and is meant to: that is counted for itself, or one throng somewhere drowns what this is about.
#[test]
fn die_fuesse_gehen_wohin_der_koerper_schaut() {
    let faeden = [3, 4, 5, 6, 7, 8].map(|saat| std::thread::spawn(move || seitwaerts(saat)));
    let je = faeden.map(|f| f.join().unwrap());
    let mitte = |k: usize| je.iter().map(|x| x[k]).sum::<f32>() / je.len() as f32;
    println!("{:.2} cm je Schritt, {:.1} % des Wegs im Gedränge, je Dorf {je:.4?}", 70. * mitte(0), 100. * mitte(1));
    assert!(mitte(0) < 0.0035 / 0.7, "{:.2} cm je Schritt, je Dorf {je:.4?}", 70. * mitte(0));
    assert!(mitte(1) < 0.03, "{:.1} % des Wegs im Gedränge, je Dorf {je:.4?}", 100. * mitte(1));
}
/// Nobody treads the same spot for ever, neither one of us nor a robber on his way into the valley.
#[test]
fn niemand_tritt_auf_der_stelle() {
    std::thread::scope(|s| {
        let f = [3, 4].map(|saat| s.spawn(move || tritt(saat)));
        let fest: Vec<String> = f.into_iter().flat_map(|f| f.join().unwrap()).collect();
        assert!(fest.is_empty(), "{}", fest.join("\n"));
    });
}
fn tritt(saat: u64) -> Vec<String> {
    let mut w = dorf_in(saat, 9.);
    while !(9. ..9.1).contains(&w.stunde()) {
        w.schritt();
    }
    let mut seit: std::collections::HashMap<u32, (Ort, u32)> = Default::default();
    let mut fest = vec![];
    for _ in 0..3000 {
        w.schritt();
        for m in &w.leute {
            let geht = m.drin.is_none() && m.tot().is_none() && matches!(m.haltung, Haltung::Gehen | Haltung::Rennen);
            let x = seit.entry(m.id).or_insert((m.ort, 0));
            // Those who stop for a breath in between are at it all the same.
            *x = if geht && abstand(x.0, m.ort) < 1.5 {
                (x.0, x.1 + 1)
            } else if abstand(x.0, m.ort) < 1.5 {
                *x
            } else {
                (m.ort, 0)
            };
            if x.1 == 600 {
                fest.push(format!(
                    "{saat}: {} tritt bei {:.1?} auf der Stelle, Ziel {:?}, Weg {:?}, Stau {}, Halt {:?}",
                    m.name,
                    m.ort,
                    m.plan().front(),
                    m.pfad().last(),
                    m.stau(),
                    m.haltung
                ));
            }
        }
    }
    fest
}
/// What share of their way those who walk freely go sideways in this village, and what share of all ways leads through a throng.
fn seitwaerts(saat: u64) -> [f32; 2] {
    /// So many steps without getting nearer, and one begins to squeeze through.
    const GEDRAENGE: u16 = 6;
    let mut w = dorf_in(saat, 9.);
    while !(9. ..9.1).contains(&w.stunde()) {
        w.schritt();
    }
    let (mut quer, mut frei, mut eng) = (0f32, 0f32, 0f32);
    for _ in 0..3000 {
        let vor: Vec<_> = w.leute.iter().map(|m| (m.id, m.ort, m.drin, matches!(m.haltung, Haltung::Gehen | Haltung::Rennen))).collect();
        w.schritt();
        for m in w.leute.iter().filter(|m| m.drin.is_none() && m.tot().is_none() && m.gegner.is_none() && !Welt::oben(m)) {
            let Some(v) = vor.iter().find(|v| v.0 == m.id && v.2.is_none()) else { continue };
            let d = abstand(v.1, m.ort);
            assert!(
                d < 0.48,
                "Saat {saat} {:.2} h: {} springt {d} m von {:.2?} nach {:.2?}, {:?} {:?}, Stau {}, {:?}, {:?}",
                w.stunde(),
                m.name,
                v.1,
                m.ort,
                m.haltung,
                m.fuhre,
                m.stau(),
                m.pfad(),
                m.plan()
            );
            if !matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) {
                // The last step of a run counts for the run.
                assert!(d < 0.16 || v.3, "{} gleitet {d} m: {:?} {:?}", m.name, m.haltung, m.plan());
            } else if m.stau() >= GEDRAENGE {
                eng += d;
            } else {
                quer += (d * ((m.ort[0] - v.1[0]).atan2(m.ort[1] - v.1[1]) - m.blick).sin()).abs();
                frei += d;
            }
        }
    }
    assert!(frei > 1000.);
    [quer / frei, eng / (frei + eng)]
}

/// Seven in the morning is past, the newcomer reaches the bed at eight: that must not cost the whole day.
#[test]
fn wer_zu_spaet_ins_bett_kommt_verschlaeft_nicht_den_tag() {
    let mut w = Welt::neu(3);
    while !(8.0..8.1).contains(&w.stunde()) {
        w.schritt();
    }
    let wer: Vec<u32> = w.dorf().map(|m| m.id).collect();
    for m in &mut w.leute {
        m.neuer_plan([Tun::Bis(Haltung::Liegen, 6.5)].into());
    }
    for _ in 0..50 {
        w.schritt();
    }
    assert!(wer.iter().all(|&id| w.wer(id).unwrap().haltung != Haltung::Liegen));
}

/// Nobody dances with an ox on the rope, and nobody goes to bed with one.
#[test]
fn abends_stehen_karren_und_ochsen_im_stall() {
    let mut w = Welt::neu(2);
    w.ohne_vorfaelle = true;
    w.stelle_hin(Art::Karrenschuppen, [16., -15.], 0.);
    let bruch = w.stelle_hin(Art::Steinbruch, [42., 12.], 0.);
    w.befehl(Befehl::Betrieb(bruch, bauen::Betrieb::Immer)).unwrap();
    let mut gefahren = 0;
    for _ in 0..(2. * TAG / SCHRITT) as usize {
        w.schritt();
        for m in w.dorf().filter(|m| m.fuhre != Fuhre::Hand) {
            gefahren += 1;
            assert!(m.drin.is_none() && !matches!(m.haltung, Haltung::Tanzen | Haltung::Sitzen | Haltung::Liegen), "{} {:?} mit {:?}", m.name, m.haltung, m.fuhre);
        }
    }
    assert!(gefahren > 1000, "niemand fährt");
}
#[test]
fn auf_die_buehne_fuehrt_nur_die_treppe() {
    let mut w = dorf(9.);
    // One square only: a second one finished in the middle of the feast would take the stage along.
    w.bauten.retain(|b| b.art != Art::Marktplatz);
    markt_hin(&mut w);
    while !(14.5..15.).contains(&w.stunde()) {
        w.schritt();
    }
    // The village lies a long way round from here: time to bring the boards.
    w.fest = 7.5;
    let (mut hoch, mut gespielt, mut stand) = (std::collections::HashMap::new(), 0, false);
    let ende = w.zeit + 0.5 * TAG as f64;
    while w.zeit < ende {
        w.schritt();
        for m in w.leute.iter().filter(|m| m.drin.is_none()) {
            let y = w.bretter(m.ort);
            let alt = hoch.insert(m.id, y).unwrap_or(0.);
            assert!(
                (y - alt).abs() < 0.3,
                "{} springt an {:?} von {alt} auf {y}, Bühne {:?}, {:?} {:?} {:?} stau {}",
                m.name,
                m.ort,
                w.buehne(),
                m.haltung,
                m.plan(),
                m.pfad(),
                m.stau()
            );
            gespielt += (y > 0.7 && matches!(m.haltung, Haltung::Musizieren | Haltung::Jonglieren)) as u32;
        }
        stand |= w.buehne().is_some();
    }
    assert!(stand && gespielt > 100, "niemand spielt auf: {stand} {gespielt}");
    assert!(w.buehne().is_none(), "die Bühne steht noch nach dem Fest");
}
#[test]
fn niemand_vertreibt_sich_die_zeit_vor_einer_wand() {
    let mut w = dorf(9.);
    let (mut alle, mut wand) = (0, 0);
    for _ in 0..(2. * TAG / SCHRITT) as usize {
        w.schritt();
        for m in w.leute.iter().filter(|m| m.drin.is_none() && m.id != 0 && (m.seit - 2.).abs() < 0.05) {
            if !matches!(m.plan().front(), Some(Tun::Tu(Haltung::Stehen | Haltung::Spielen | Haltung::Essen, d, Wirkung::Nichts | Wirkung::Mittag)) if *d > 4.) {
                continue;
            }
            alle += 1;
            let vor = [m.ort[0] + 0.6 * m.blick.sin(), m.ort[1] + 0.6 * m.blick.cos()];
            wand += w.bauten.iter().any(|b| !b.art.offen() && b.drin(vor, 0.)) as u32;
        }
    }
    assert!(alle > 50 && wand * 20 < alle, "{wand} von {alle} mit der Nase an der Wand");
}
#[test]
fn am_markt_liegt_die_ware_wo_man_sie_ablegt() {
    let mut w = dorf(9.);
    markt_hin(&mut w);
    let mut n = 0;
    for tag in 0..12 {
        // The village may finish one of its own meanwhile, and the first one is the one in use.
        let markt = w.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()).unwrap().id;
        w.bau_mut(markt).unwrap().stelle_lager(Ware::Bier, 0);
        let lager = w.bauten.iter().find(|b| b.art == Art::Lager && b.fertig()).unwrap().id;
        w.bau_mut(lager).unwrap().stelle_lager(Ware::Bier, 24);
        let mut lag = vec![];
        for _ in 0..(TAG / SCHRITT) as usize {
            w.schritt();
            let b = w.bau(markt).unwrap();
            // A stall that goes up in this very moment takes the pile with it.
            let buden: Vec<_> = w.staende.iter().map(|s| (s.ware, s.da)).collect();
            if std::mem::replace(&mut lag, buden.clone()) != buden {
                continue;
            }
            for m in &w.leute {
                let Some(Tun::Tu(Haltung::Ablegen, _, Wirkung::Gib(regeln::welt::Stelle::Bau(x), ware, _))) = m.plan().front() else { continue };
                if *x == markt && m.seit > 0.05 && m.seit < 0.2 {
                    let (dort, _) = w.stapel(b, *ware).unwrap();
                    assert!(
                        abstand(m.ort, dort) < 1.9,
                        "Tag {tag}: {ware:?} liegt {:.1} m weit weg: {:?} nach {dort:?}, Markt {:?}, {:?}",
                        abstand(m.ort, dort),
                        (&m.name, m.ort, m.plan(), m.pfad(), m.stau()),
                        b.ort,
                        w.staende.iter().map(|s| (s.ware, s.platz, s.da)).collect::<Vec<_>>()
                    );
                    n += 1;
                }
            }
        }
    }
    assert!(n > 0, "niemand bringt etwas");
}
/// Round a field and in at its gate: ox and wagon know the fence, not only the one who leads them.
#[test]
fn der_ochsenkarren_faehrt_nicht_durch_den_zaun() {
    let mut w = Welt::neu(1);
    w.ohne_vorfaelle = true;
    let frei = |w: &Welt, o: Ort| (0..169).all(|k| w.karte_frei([o[0] + (k % 13) as f32 * 2. - 12., o[1] + (k / 13) as f32 * 2. - 12.]));
    let o = (0..4000).map(|k| (k as f32 * 2.399, 20. + (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| frei(&w, o)).unwrap();
    let id = w.stelle_hin(Art::Acker, o, 0.4);
    w.schritt();
    let [x, z] = Art::Acker.plan().mass.map(|l| l / 2.);
    let b = w.bau(id).unwrap().clone();
    // Tight round every corner, in at the gate and out again.
    let weg = [[x + 1.2, z + 1.2], [x + 1.2, -z - 1.2], [-x - 1.2, -z - 1.2], [-x - 1.2, z + 1.2], [0., z + 2.], [0., 0.], [0., z + 2.], [x + 1.2, z + 1.2]].map(|p| b.welt(p));
    let wer = w.leute.iter().find(|m| m.tauglich()).unwrap().id;
    w.leute.retain(|m| m.id == wer);
    let m = &mut w.leute[0];
    (m.ort, m.drin, m.fuhre, m.blick, m.zug) = (weg[0], None, Fuhre::Ochse, b.dreh, None);
    m.pfad_verwerfen();
    m.neuer_plan(weg.into_iter().map(Tun::Geh).collect());
    m.einplanen([Tun::Tu(Haltung::Stehen, 90., Wirkung::Nichts)]);
    let (mut tief, mut fuhr) = (0f32, 0);
    for _ in 0..3000 {
        w.schritt();
        let m = &w.leute[0];
        if m.plan().len() < 2 {
            break;
        }
        fuhr += (m.tempo > 0.) as u32;
        if let Some((was, _, t)) = w.gespann_steckt(m) {
            assert_eq!(was, "Feldzaun");
            tief = tief.max(t);
        }
    }
    assert!(w.leute[0].plan().len() < 2 && fuhr > 200, "das Gespann kommt nicht an: {:?}", w.leute[0].plan());
    assert!(tief < 0.35, "{tief:.2} m im Zaun");
}

/// Whoever let go of the rope leaves no team lying halfway between himself and his ox.
#[test]
fn ohne_seil_liegt_nichts_dazwischen() {
    let mut w = Welt::neu(1);
    let frei = |w: &Welt, o: Ort| (0..169).all(|k| w.karte_frei([o[0] + (k % 13) as f32 * 2. - 12., o[1] + (k / 13) as f32 * 2. - 12.]));
    let o = (0..4000).map(|k| (k as f32 * 2.399, 20. + (k as f32).sqrt())).map(|(a, l)| [l * a.sin(), l * a.cos()]).find(|&o| frei(&w, o)).unwrap();
    w.stelle_hin(Art::Wohnhaus, o, 0.);
    w.schritt();
    let m = &mut w.leute[0];
    (m.ort, m.drin, m.fuhre) = ([o[0] - 8., o[1]], None, Fuhre::Ochse);
    // Looking away from him, its shoulder 1.3 m further on: the middle lies in the living room.
    m.zug = Some([[o[0] + 8., o[1]], [o[0] + 10.2, o[1]]]);
    assert_eq!(w.gespann_steckt(&w.leute[0]), None);
}
