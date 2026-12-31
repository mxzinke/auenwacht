//! A feast is something to look at: who comes, what stands there, and when everybody is home again.
use regeln::fest::{Anlass, Festding};
use regeln::festbau::Festlast;
use regeln::leute::{Tun, Wirkung};
use regeln::vorfall::Sache;
use regeln::{welt::Was, *};

fn tag_und(w: &mut Welt, tag: u32, h: f32) {
    w.zeit = (tag as f32 * TAG + h / 24. * TAG) as f64;
}
/// One evening from half past four to one in the night. Every line: hour, guests, those who could come, who dances, whether it goes on.
fn abend(w: &mut Welt) -> Vec<(f32, usize, usize, usize, bool)> {
    let mut v = vec![];
    let ende = w.zeit + 8.5 / 24. * TAG as f64;
    for i in 0u32.. {
        if w.zeit >= ende {
            break;
        }
        w.schritt();
        if i % 110 == 0 {
            let (da, alle) = w.festgaeste();
            let tanzt = w.leute.iter().filter(|m| m.haltung == Haltung::Tanzen).count();
            v.push((w.stunde(), da, alle, tanzt, w.feiert().is_some()));
        }
    }
    v
}
fn pruefe(v: &[(f32, usize, usize, usize, bool)], wo: &str) {
    let zeilen: Vec<String> = v.iter().step_by(2).map(|x| format!("{:.1}: {}/{} {}", x.0, x.1, x.2, x.3)).collect();
    println!("{wo}: {}", zeilen.join(" · "));
    let voll = v.iter().filter(|x| (18.2..21.).contains(&x.0));
    let (n, da) = (voll.clone().count(), voll.filter(|x| x.1 * 10 >= x.2 * 6).count());
    assert!(n > 5 && da * 10 >= n * 9, "{wo}: der Platz ist leer");
    // In winter many stand by the fir: over 24 valleys the fullest dance had 5 to 12.
    assert!(v.iter().any(|x| x.3 >= 5), "{wo}: niemand tanzt");
}
fn alle_daheim(w: &Welt, wo: &str) {
    // Whoever is on the way to bed counts as home.
    let heim = |m: &&Mensch| m.plan().iter().any(|t| matches!(t, leute::Tun::Tu(_, _, leute::Wirkung::Rein(_))));
    let draussen = w.dorf().filter(|m| m.drin.is_none() && m.tot().is_none() && !m.krank() && !heim(m)).count();
    for m in w.dorf().filter(|_| std::env::var("LAUT").is_ok()).filter(|m| m.drin.is_none()) {
        println!("  {wo} {} {:?} {:?} {:?} {:?}", m.name, m.haltung, m.festlast(), m.plan(), m.ort);
    }
    assert!(w.feiert().is_none() && draussen * 5 <= w.einwohner(), "{wo}: um {:.1} sind noch {draussen} draußen", w.stunde());
}
#[test]
fn zum_fest_kommt_das_dorf_und_geht_wieder_heim() {
    // Spring, summer, autumn, winter; in every season another valley.
    std::thread::scope(|s| {
        for (saat, tag) in [(1, 1), (2, 5), (3, 9), (4, 13)] {
            s.spawn(move || {
                let mut w = Welt::neu(saat);
                w.ohne_vorfaelle = true;
                tag_und(&mut w, tag, 14.);
                while w.stunde() < 16.5 {
                    w.schritt();
                }
                w.feste(Anlass::Rang);
                assert!(w.feiert().is_none(), "vor fünf feiert keiner");
                let v = abend(&mut w);
                let wo = format!("Saat {saat}, Tag {tag}");
                pruefe(&v, &wo);
                alle_daheim(&w, &wo);
                w.bilanz().unwrap();
            });
        }
    });
}
#[test]
fn geheiratet_wird_vor_allen_leuten() {
    std::thread::scope(|s| {
        for saat in 1..=4 {
            s.spawn(move || {
                let mut w = Welt::neu(saat);
                w.ohne_vorfaelle = true;
                w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
                if saat > 2 {
                    w.bauten.retain(|b| b.art != Art::Marktplatz);
                }
                while w.stunde() < 14. {
                    w.schritt();
                }
                // A son who has grown up in one family, a daughter in another.
                let mut haus = vec![];
                for m in w.leute.iter_mut().filter(|m| m.wer == Wer::Kind) {
                    if haus.len() < 2 && !haus.contains(&m.haushalt) {
                        haus.push(m.haushalt);
                        m.wer = if haus.len() == 1 { Wer::Mann } else { Wer::Frau };
                    }
                }
                w.bauten[0].einlagern(Ware::Bier, 6);
                w.buch.rein[Ware::Bier as usize] += 6;
                while !w.beginne(Sache::Hochzeit) {
                    w.schritt();
                    assert!(w.stunde() < 16.);
                }
                let v = w.vorfall.clone().unwrap();
                while w.vorfall_offen().is_none() {
                    w.schritt();
                }
                assert!(w.stunde() < 17., "erst um {} gefragt", w.stunde());
                w.befehl(Befehl::Entscheide(0)).unwrap();
                let (a, b) = (v.mensch, v.zweiter.unwrap());
                let mut getraut = None;
                while getraut.is_none() && w.stunde() < 22. {
                    let n = w.gemeldet;
                    w.schritt();
                    if w.gemeldet > n && w.meldungen.iter().rev().take((w.gemeldet - n) as usize).any(|m| matches!(m.was, Was::Ausgang(Sache::Hochzeit, _, 1))) {
                        getraut = Some(w.stunde());
                    }
                }
                let h = getraut.expect("keine Trauung");
                let mitte = w.feiert().unwrap().ort;
                let (da, alle) = w.festgaeste();
                println!("Saat {saat}: Trauung um {h:.1} vor {da} von {alle}");
                assert!((17.2..20.5).contains(&h) && da * 2 > alle, "Saat {saat}: um {h} schauen {da} von {alle} zu");
                for id in [a, b] {
                    assert!(abstand(w.wer(id).unwrap().ort, mitte) < 1.2);
                }
                assert_eq!(w.wer(a).unwrap().haushalt, w.wer(b).unwrap().haushalt);
                let (mut arm, mut tanz) = (false, 0);
                for _ in 0..600 {
                    w.schritt();
                    let [x, y] = [a, b].map(|i| w.wer(i).unwrap());
                    arm |= x.haltung == Haltung::Umarmen && y.haltung == Haltung::Umarmen;
                    tanz += (x.haltung == Haltung::Tanzen && y.haltung == Haltung::Tanzen) as u32;
                }
                println!("Saat {saat}: Tanz {tanz}");
                assert!(arm && tanz > 200, "Saat {saat}: Umarmung {arm}, Tanz {tanz}");
                // The last ones are still on their way at midnight.
                while !(0.5..12.).contains(&w.stunde()) {
                    w.schritt();
                }
                alle_daheim(&w, &format!("Saat {saat}"));
                w.bilanz().unwrap();
            });
        }
    });
}

/// Benches, barrels and lamps go the way they came: through somebody's hands, and before midnight.
/// The stage on a square may wait for the morning, see below.
#[test]
fn nach_dem_fest_raeumt_jemand_auf() {
    for saat in 1..=4 {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        while w.stunde() < 16.5 {
            w.schritt();
        }
        w.feste(Anlass::Wein);
        let (mut hatte, mut geist, mut leer) = (0, 0, 12.);
        let mut vorher: Vec<(Ort, bool)> = vec![];
        let ende = w.zeit + 8. / 24. * TAG as f64;
        while w.zeit < ende {
            w.schritt();
            let jetzt: Vec<(Ort, bool)> = w.feier.iter().flat_map(|f| &f.dinge).map(|a| (a.ort, a.da)).collect();
            hatte = hatte.max(jetzt.iter().filter(|a| a.1).count());
            for (k, (o, _)) in vorher.iter().enumerate().filter(|(_, a)| a.1) {
                // The maypole is taken up two and a quarter metres from its foot.
                if jetzt.get(k).is_none_or(|a| !a.1) && !w.leute.iter().any(|m| m.drin.is_none() && abstand(m.ort, *o) < 2.5) {
                    geist += 1;
                }
            }
            if leer == 12. && w.feier.is_none() {
                leer = w.stunde();
            }
            vorher = jetzt;
        }
        println!("Saat {saat}: {hatte} Dinge, {geist} von selbst weg, Platz leer um {leer:.1}");
        assert!(hatte >= 6 && geist == 0 && !(0.5..=22.).contains(&leer), "Saat {saat}: {hatte} Dinge, {geist} von selbst weg, leer um {leer}");
        w.bilanz().unwrap();
    }
}

/// Stage, tree and chains stand because somebody carried and hammered: every step of it has hands beside it.
fn aufbau(w: &mut Welt, tag: u32, wo: &str, erwartet: f32) {
    w.zeit += (tag as f32 * TAG) as f64;
    while !(9. ..9.1).contains(&w.stunde()) {
        w.schritt();
    }
    w.feste(Anlass::Wein);
    let stand = |w: &Welt| w.feier.iter().flat_map(|f| &f.dinge).map(|a| (a.ort, a.stand, a.geholt)).collect::<Vec<_>>();
    let (mut baum, mut vorher, mut geist, mut traegt, mut oben, mut hebt, mut um_fuenf, mut beginn, mut buehne) = (false, stand(w), 0, 0, 0, 0, 0f32, 0., false);
    let mut ganz = 0f32;
    let mut leer = None;
    // Round the maypole: how many dances, how many people at most, how close they came to each other.
    let (mut reigen, mut am_band, mut eng, mut lief) = (0, 0, 9f32, false);
    let ende = w.zeit + 30. / 24. * TAG as f64;
    for i in 0u32.. {
        if w.zeit >= ende {
            break;
        }
        w.schritt();
        let jetzt = stand(w);
        let dreht = w.feier.iter().flat_map(|f| &f.dinge).any(|a| a.reigen > 1.);
        if dreht {
            let orte: Vec<Ort> = w.leute.iter().filter(|m| m.am_band().is_some() && m.seit > 0.2).map(|m| m.ort).collect();
            am_band = am_band.max(orte.len());
            eng = orte.iter().enumerate().flat_map(|(i, a)| orte[..i].iter().map(|b| abstand(*a, *b))).fold(eng, f32::min);
        }
        reigen += (dreht && !lief) as u32;
        lief = dreht;
        for ((o, s, n), (o2, s2, n2)) in vorher.iter().zip(&jetzt) {
            if o == o2
                && (s != s2 || n != n2)
                && !w.leute.iter().any(|m| {
                    m.drin.is_none() && abstand(m.ort, *o) < 7.2 && (m.seit < 0.3 || matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Festbau(..) | Wirkung::Festheben(..)))))
                })
            {
                geist += 1;
            }
        }
        baum |= w.feier.iter().flat_map(|f| &f.dinge).any(|a| a.was == Festding::Maibaum && a.fertig());
        traegt = traegt.max(w.leute.iter().filter(|m| m.festlast().is_some()).count());
        oben += w.leute.iter().any(|m| m.hoch >= 1. && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Festbau(..))))) as u32;
        hebt = hebt.max(w.leute.iter().filter(|m| w.stammhoehe(m).is_some()).count());
        let teil = jetzt.iter().map(|x| x.1).sum::<f32>() / jetzt.len().max(1) as f32;
        ganz = ganz.max(teil);
        buehne |= w.buehne().is_some();
        if beginn == 0. && w.feiert().is_some() {
            (beginn, um_fuenf) = (w.stunde(), teil);
        }
        if i > 3000 && leer.is_none() && w.feier.is_none() {
            leer = Some(w.stunde());
        }
        if i % 450 == 0 && std::env::var("LAUT").is_ok() {
            println!(
                "{wo} {:.1}: {:.2} {:?} trupp {:?}",
                w.stunde(),
                teil,
                jetzt.iter().map(|x| ((x.1 * 100.) as i32, x.2)).collect::<Vec<_>>(),
                w.feier.as_ref().map(|f| f.trupp.len())
            );
        }
        vorher = jetzt;
    }
    println!(
        "{wo}: um fünf {um_fuenf:.2}, höchstens {ganz:.2}, {geist} von selbst, {traegt} tragen, {oben} auf der Leiter, {hebt} heben, Beginn {beginn:.2}, leer {leer:?}, Bühne {buehne}, {reigen} Reigen mit bis zu {am_band}, {eng:.2} auseinander"
    );
    assert!(geist == 0, "{wo}: {geist} Mal ohne Hand");
    assert!((16.95..17.2).contains(&beginn), "{wo}: Beginn um {beginn}");
    assert!(um_fuenf >= erwartet && ganz > 0.99, "{wo}: um fünf {um_fuenf}, höchstens {ganz}");
    assert!(baum == (tag == 2) && (hebt >= 2) == baum, "{wo}: Baum {baum}, {hebt} heben");
    assert!(!baum && reigen == 0 || reigen >= 3 && (5..=8).contains(&am_band) && eng > 1.2, "{wo}: {reigen} Reigen mit {am_band}, {eng} auseinander");
    assert!(traegt > 0 && leer.is_some(), "{wo}: {leer:?}");
    assert!(w.leute.iter().all(|m| m.festlast().is_none() && (m.hoch <= 0. || w.ist_wache(m))), "{wo}: noch etwas in der Hand");
    w.bilanz().unwrap();
}
#[test]
fn das_fest_bauen_die_leute_auf_dem_markt() {
    std::thread::scope(|s| {
        for saat in 1..=3 {
            s.spawn(move || {
                let mut w = Welt::neu(saat);
                w.ohne_vorfaelle = true;
                w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
                aufbau(&mut w, [2, 5, 9][saat as usize - 1], &format!("Markt {saat}"), 0.85);
            });
        }
    });
}
#[test]
fn das_fest_bauen_die_leute_auf_der_wiese() {
    std::thread::scope(|s| {
        for saat in 1..=3 {
            s.spawn(move || {
                let mut w = Welt::neu(saat);
                w.ohne_vorfaelle = true;
                aufbau(&mut w, [18, 2, 5][saat as usize - 1], &format!("Wiese {saat}"), 0.9);
            });
        }
    });
}

/// Whatever it is held for: what stands there follows from the day, on the meadow and on the square.
#[test]
fn der_maibaum_steht_nur_im_mai() {
    use Anlass::*;
    let anlaesse = [Rang, Wein, Markt, Spielmann, Hochzeit, Sieg, Kirchweih, Friede, Grundstein, Kirchweihe, Reichstag];
    let mut wiese = Welt::neu(2);
    wiese.ohne_vorfaelle = true;
    let mut markt = wiese.clone();
    markt.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    for (wo, welt) in [("Wiese", &wiese), ("Markt", &markt)] {
        for tag in 0..32 {
            let mut w = welt.clone();
            tag_und(&mut w, tag, 17.5);
            let anlass = anlaesse[tag as usize % anlaesse.len()];
            w.feste(anlass);
            let f = w.feiert().unwrap();
            let baum = f.dinge.iter().any(|a| a.was == Festding::Maibaum);
            assert_eq!(baum, kalender::Datum::von(tag).monat == 5, "{wo}, Tag {}, {anlass:?}", tag + 1);
            assert_eq!(f.zeit, Some(festzeit::festzeit(tag)));
            // It keeps what it has over midnight and over the end of the season.
            let dinge = f.dinge.len();
            w.zeit += TAG as f64;
            w.schritt();
            assert!(w.feier.as_ref().is_some_and(|f| f.zeit == Some(festzeit::festzeit(tag)) && f.dinge.len() == dinge), "{wo}, Tag {}", tag + 1);
        }
    }
}

#[test]
fn am_letzten_maiabend_legen_die_leute_den_maibaum_um() {
    let mai = kalender::im_jahre(0, kalender::am(5, 31));
    for saat in 1..=3 {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
        tag_und(&mut w, mai, 9.);
        w.feste(Anlass::Wein);
        let (mut stand, mut senken) = (false, false);
        while w.tag() == mai {
            w.schritt();
            if let Some(a) = w.feier.iter().flat_map(|f| &f.dinge).find(|a| a.was == Festding::Maibaum) {
                stand |= a.fertig();
                senken |= stand && a.stand < 1. && w.leute.iter().any(|m| w.stammhoehe(m).is_some());
                if w.tag() != mai {
                    assert!(a.stand <= festbau::LIEGT, "Saat {saat}, im Juni noch aufrecht");
                }
            }
        }
        assert!(stand && senken, "Saat {saat}, aufgerichtet {stand}, umgelegt {senken}");
    }
}

/// The fir comes out of our own wood on somebody's shoulder, the booths have a keeper, and all of it stays for three evenings.
#[test]
fn der_weihnachtsmarkt_bleibt_drei_tage() {
    std::thread::scope(|s| {
        for (saat, markt) in [(1, true), (2, true), (3, true), (1, false), (2, false), (4, false)] {
            s.spawn(move || {
                let wo = format!("{} {saat}", if markt { "Markt" } else { "Wiese" });
                let mut w = Welt::neu(saat);
                w.ohne_vorfaelle = true;
                if markt {
                    w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
                }
                tag_und(&mut w, kalender::im_jahre(0, kalender::JAHRMARKT), 7.);
                let tannen = |w: &Welt| w.land.baeume.iter().filter(|b| b.form >= 3 && b.reif()).count();
                let vorher = tannen(&w);
                let (mut schleift, mut steht, mut abende, mut verkauft, mut am_tag, mut hebt, mut gefaellt) = (0u32, None, 0, [0u32; 3], 0usize, 0, 0);
                let (mut lief, mut leer, mut quer) = (false, None, 0u32);
                // The last chain is carried home soon after noon of the fourth day.
                let ende = w.zeit + 80. / 24. * TAG as f64;
                for i in 0u32.. {
                    if w.zeit >= ende {
                        break;
                    }
                    w.schritt();
                    let (tag, h) = ((w.tag() - kalender::im_jahre(0, kalender::JAHRMARKT)) as usize, w.stunde());
                    schleift += w.leute.iter().any(|m| m.festlast() == Some(Festlast::Tanne)) as u32;
                    hebt = hebt.max(w.leute.iter().filter(|m| w.stammhoehe(m).is_some()).count());
                    gefaellt = gefaellt.max(vorher.saturating_sub(tannen(&w)));
                    let fertig = |was| w.feier.iter().flat_map(|f| &f.dinge).any(|a| a.was == was && a.fertig());
                    if steht.is_none() && fertig(Festding::Tanne) {
                        steht = Some((tag, h));
                    }
                    let jetzt = w.feiert().is_some();
                    abende += (jetzt && !lief) as u32;
                    lief = jetzt;
                    if tag < 3 && w.leute.iter().any(|m| m.haltung == Haltung::Verkaufen && w.feier.iter().flat_map(|f| &f.dinge).any(|a| a.was == Festding::Bude && abstand(m.ort, a.innen()) < 0.9)) {
                        verkauft[tag] += 1;
                    }
                    // Behind the counter there is room for one, and a short cut does not lead through it.
                    let buden = w.feier.iter().flat_map(|f| &f.dinge).filter(|a| a.was == Festding::Bude && a.fertig());
                    quer += buden.map(|a| (w.leute.iter().filter(|m| m.drin.is_none() && abstand(m.ort, a.innen()) < 0.6).count() as u32).saturating_sub(1)).sum::<u32>();
                    if tag == 1 && (10. ..16.).contains(&h) && i % 50 == 0 {
                        assert!(fertig(Festding::Tanne) && fertig(Festding::Bude), "{wo}: am zweiten Tag um {h} steht er nicht");
                        let o = w.feier.as_ref().unwrap().ort;
                        am_tag = am_tag.max(w.dorf().filter(|m| m.drin.is_none() && abstand(m.ort, o) < 9.).count());
                    }
                    if tag == 3 && leer.is_none() && w.feier.is_none() {
                        leer = Some(h);
                    }
                }
                println!("{wo}: Tanne steht {steht:?}, {gefaellt} gefällt, {:.0} s geschleift, {hebt} heben, {abende} Abende, Bude besetzt {:?} s, am zweiten Tag bis zu {am_tag} da, leer {leer:?}, {:.0} s zu zweit hinter der Theke", schleift as f32 * SCHRITT, verkauft.map(|n| (n as f32 * SCHRITT) as u32), quer as f32 * SCHRITT);
                assert!(steht.is_some_and(|x| x.0 == 0 && x.1 < 18.5), "{wo}: Tanne {steht:?}");
                assert!(gefaellt >= 1 && schleift > 30 && hebt >= 2, "{wo}: {gefaellt} gefällt, {schleift} geschleift, {hebt} heben");
                assert!(abende == 3 && verkauft.iter().all(|n| *n > 500) && am_tag >= 3, "{wo}: {abende} Abende, {verkauft:?}, {am_tag} am Tag");
                assert!(quer as f32 * SCHRITT < 8., "{wo}: {quer} Schritte lang drängen sich andere hinter der Theke");
                assert!(leer.is_some(), "{wo}: am vierten Tag steht noch etwas");
                w.bilanz().unwrap();
            });
        }
    });
}
