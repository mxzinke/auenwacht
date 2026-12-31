//! A cradle, first steps, new clothes at New Year, and one who does not get up any more.
use regeln::welt::{Tod, Was};
use regeln::wunsch::Rang;
use regeln::*;

/// First days of the second and the third year.
const FRUEHLING: u32 = kalender::im_jahre(1, 0);
const NEUJAHR: u32 = kalender::im_jahre(2, 0);

/// Families under their own roofs, fed and warm.
fn ort(rang: Rang, tag: u32) -> Welt {
    let mut w = Welt::neu(7);
    w.ohne_vorfaelle = true;
    let lager = w.stelle_hin(Art::Lager, [24., 14.], 0.3);
    for (x, n) in [(Ware::Bretter, 30), (Ware::Brot, 200), (Ware::Fisch, 120), (Ware::Kohl, 80), (Ware::Brennholz, 300), (Ware::Tuch, 20)] {
        w.bau_mut(lager).unwrap().einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    for (x, z) in [(-22., 26.), (-34., 26.), (-46., 26.), (-22., 40.)] {
        w.stelle_hin(Art::Wohnhaus, [x, z], 0.);
    }
    (w.rang, w.taler) = (rang, 300);
    w.zeit = tag as f64 * TAG as f64 + 4.5 * 45.;
    w
}
/// Keeps the pot full and runs until that day and hour. What was said, with the day.
fn bis(w: &mut Welt, tag: u32, stunde: f32) -> Vec<(u32, Was)> {
    let (mut v, mut gelesen) = (vec![], w.gemeldet);
    while w.tag() < tag || w.stunde() < stunde {
        w.schritt();
        if w.takt % 10800 == 0 {
            let lager = w.bauten.iter().find(|b| b.art == Art::Lager).unwrap().id;
            for (x, n) in [(Ware::Brot, 30), (Ware::Fisch, 20), (Ware::Brennholz, 20)] {
                w.bau_mut(lager).unwrap().einlagern(x, n);
                w.buch.rein[x as usize] += n as i64;
            }
        }
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        let tag = w.tag();
        v.extend(w.meldungen.iter().rev().take(neu).map(|m| (tag, m.was.clone())).collect::<Vec<_>>().into_iter().rev());
        gelesen = w.gemeldet;
    }
    v
}
fn leben(x: &Was) -> bool {
    matches!(x, Was::Wiege(_) | Was::Geboren(..) | Was::Laeuft(_) | Was::Erwachsen(..) | Was::Muede(_) | Was::Tot(_, Tod::Alter))
}
#[test]
fn vor_dem_markt_bleibt_jeder_wie_er_ist() {
    let mut w = ort(Rang::Dorf, NEUJAHR - 3);
    let v = bis(&mut w, NEUJAHR + 1, 12.);
    assert!(!v.iter().any(|x| leben(&x.1)), "{v:?}");
    assert!(w.haushalte.iter().all(|h| h.kind.is_none()));
}
#[test]
fn erst_die_wiege_dann_das_kind_und_ein_jahr_spaeter_laeuft_es() {
    let mut w = ort(Rang::Marktflecken, FRUEHLING + 1);
    let (mut wiege, mut fern) = (None, 0);
    while wiege.is_none() || w.leben.wiege.as_ref().is_some_and(|x| x.stand < 1.) {
        let vorher = w.leben.wiege.as_ref().map_or(0., |x| x.stand);
        w.schritt();
        if let Some(x) = &w.leben.wiege {
            wiege = Some(x.haushalt);
            fern += (x.stand > vorher && !w.leute.iter().any(|m| m.haushalt == x.haushalt && abstand(m.ort, x.ort) < 1.6)) as u32;
        }
        assert!(w.tag() < FRUEHLING + 8, "in einer Woche keine Wiege");
    }
    assert_eq!(fern, 0, "eine Wiege baut sich nicht selbst");
    let (h, tag) = (wiege.unwrap(), w.tag());
    let v = bis(&mut w, tag, 23.);
    assert!(!v.iter().any(|x| matches!(x.1, Was::Geboren(..))));
    assert!(w.leben.wiege.as_ref().is_none_or(|x| x.stand == 0.) || w.leute.iter().all(|m| m.festlast().is_none()), "abends steht sie nicht mehr draußen");
    let v = bis(&mut w, tag + 1, 9.);
    assert!(v.iter().any(|x| matches!(x.1, Was::Geboren(..))), "{v:?}");
    let name = w.haushalt(h).unwrap().kind.clone().unwrap().name;
    assert_eq!(w.leute.iter().filter(|m| w.traegt_kind(m)).count(), 1, "eine trägt es");
    // Somebody else in the village may have the same name.
    assert!(!w.leute.iter().any(|m| m.name == name && m.haushalt == h), "noch läuft es nicht");
    let v = bis(&mut w, tag + kalender::JAHR, 20.);
    assert!(!v.iter().any(|x| x.1 == Was::Laeuft(name.clone())), "{v:?}");
    let v = bis(&mut w, tag + kalender::JAHR + 1, 9.);
    assert!(v.iter().any(|x| x.1 == Was::Laeuft(name.clone())), "{v:?}");
    let k = w.leute.iter().find(|m| m.name == name && m.haushalt == h).unwrap();
    assert!(k.wer == Wer::Kind && k.haushalt == h);
    assert_eq!(matches!(k.gesicht % 6, 2 | 5), welt::NAMEN_F.contains(&name.trim_start_matches("Klein-")));
    w.bilanz().unwrap();
}
#[test]
fn am_neujahrsmorgen_sind_kinder_gross_und_lernen_etwas() {
    let mut w = ort(Rang::Marktflecken, NEUJAHR - 1);
    let kinder: Vec<u32> = w.leute.iter().filter(|m| m.wer == Wer::Kind).map(|m| m.id).collect();
    let v = bis(&mut w, NEUJAHR - 1, 23.);
    assert!(!v.iter().any(|x| matches!(x.1, Was::Erwachsen(..))), "{v:?}");
    let v = bis(&mut w, NEUJAHR, 9.);
    let sagt = v.iter().filter(|x| matches!(x.1, Was::Erwachsen(..))).count();
    assert_eq!(sagt, 1, "{v:?}");
    let gross: Vec<u32> = kinder.iter().copied().filter(|&k| w.wer(k).unwrap().wer != Wer::Kind).collect();
    assert!(!gross.is_empty() && gross.len() < kinder.len(), "nicht alle auf einmal: {} von {}", gross.len(), kinder.len());
    for id in &gross {
        let m = w.wer(*id).unwrap();
        assert_eq!(m.wer == Wer::Frau, welt::NAMEN_F.contains(&m.name.trim_start_matches("Klein-")));
    }
    w.stelle_hin(Art::Holzfaeller, [40., 40.], 0.);
    bis(&mut w, NEUJAHR + 1, 12.);
    assert!(w.bauten.iter().any(|b| b.lehre.is_some_and(|l| gross.contains(&l.0))), "eine Lehrstelle war frei");
}
#[test]
fn die_alten_gehen_im_schlaf_und_nie_ohne_ein_wort() {
    let mut w = ort(Rang::Marktflecken, FRUEHLING + 1);
    for m in w.leute.iter_mut().filter(|m| m.wer == Wer::Mann && m.id != 0) {
        m.gesicht = 3;
    }
    let (n, v) = (w.leute.len(), bis(&mut w, FRUEHLING + 1 + 2 * kalender::JAHR, 5.));
    let muede: Vec<_> = v.iter().filter_map(|(t, x)| if let Was::Muede(n) = x { Some((*t, n.clone())) } else { None }).collect();
    let tot: Vec<_> = v.iter().filter_map(|(t, x)| if let Was::Tot(n, Tod::Alter) = x { Some((*t, n.clone())) } else { None }).collect();
    assert!(!tot.is_empty() && tot.len() <= 2, "höchstens einer im Jahr: {tot:?} von {n}");
    assert_eq!(muede.len(), tot.len());
    for ((t, a), (u, b)) in muede.iter().zip(&tot) {
        assert!(a == b && u - t >= 2, "{a} am {t}, {b} am {u}");
    }
    assert!(tot.windows(2).all(|x| kalender::jahr(x[0].0) != kalender::jahr(x[1].0)));
    assert!(!v.iter().any(|x| matches!(x.1, Was::Wegzug(_))), "Trauer vertreibt keinen");
    w.bilanz().unwrap();
}
