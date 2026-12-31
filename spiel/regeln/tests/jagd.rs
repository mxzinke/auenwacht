//! A thief, a dog, two lanterns: from the first bark to the broom.
use regeln::leute::{Haltung, Rolle, Tun};
use regeln::welt::Was;
use regeln::*;

#[derive(Debug, Default, Clone)]
struct Jagd {
    versteckt: bool,
    gestellt: bool,
    entwischt: bool,
    gestohlen: u16,
    fegt: bool,
    /// Seconds from the bark to the news how it ended, and until he is out of the valley.
    ausgang: f32,
    fort: f32,
}
/// 0 lets it run, 1 shouts at the bark, 2 sends two guards quietly.
fn jage(saat: u64, wachen: usize, befehl: u8) -> Jagd {
    let mut w = Welt::neu(saat);
    w.ohne_vorfaelle = true;
    let lager = w.stelle_hin(Art::Lager, [25., 22.], 0.);
    w.bau_mut(lager).unwrap().stelle_lager(Ware::Wein, 12);
    w.buch.rein[Ware::Wein as usize] += 12;
    if wachen > 0 {
        let t = w.stelle_hin(Art::Wachturm, [6., 26.], 0.);
        w.bau_mut(t).unwrap().stelle_lager(Ware::Waffen, wachen as u16);
        w.buch.rein[Ware::Waffen as usize] += wachen as i64;
        let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.id != 0).map(|m| m.id).take(wachen).collect();
        w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(t), true));
    }
    while w.stunde() < 22.5 {
        w.schritt();
    }
    let start = w.versteck();
    w.vorhaben = Some(nacht::Vorhaben { start, koepfe: 0, frueh: false });
    while w.vorhaben.is_some() {
        w.schritt();
    }
    let b = w.banden.last().unwrap().clone();
    let id = w.leute.iter().find(|m| m.rolle == Rolle::Raeuber(b.id)).unwrap().id;
    let mut j = Jagd::default();
    let (mut bellt, mut neu) = (None, w.gemeldet);
    for _ in 0..3500 {
        w.schritt();
        for m in w.meldungen.iter().rev().take((w.gemeldet - neu) as usize).cloned().collect::<Vec<_>>() {
            let seit = bellt.map_or(0., |b| (m.zeit - b) as f32);
            match m.was {
                Was::Schleicher => bellt = Some(m.zeit),
                Was::Erwischt(..) => (j.gestellt, j.ausgang) = (true, seit),
                Was::Entwischt(_) => (j.entwischt, j.ausgang) = (true, seit),
                Was::Diebstahl(_, n) => (j.gestohlen, j.ausgang) = (n, seit),
                _ => {}
            }
        }
        let frisch = std::mem::replace(&mut neu, w.gemeldet) != w.gemeldet;
        if bellt.is_some() && frisch && befehl > 0 && !j.gestellt && !j.entwischt && j.gestohlen == 0 {
            _ = w.befehl(if befehl == 1 { Befehl::Haltet(id) } else { Befehl::Stellen(id) });
        }
        let Some(m) = w.wer(id) else {
            j.fort = bellt.map_or(0., |b| (w.zeit - b) as f32);
            break;
        };
        if std::env::var("LAUT").is_ok() && w.zeit as f32 % 2. < 0.1 {
            println!("{saat} {:.0} {:?} {:?} {:?} {:?}", bellt.map_or(-1., |b| w.zeit - b), m.ort, m.haltung, m.traegt(), m.plan().iter().take(3).collect::<Vec<_>>());
        }
        j.versteckt |= w.versteckt(m);
        j.fegt |= m.haltung == Haltung::Fegen;
    }
    assert!(w.wer(id).is_none(), "Saat {saat}: er ist noch da");
    for _ in 0..200 {
        w.schritt();
    }
    assert!(w.dorf().all(|m| m.ziel.is_none()), "Saat {saat}: sie suchen noch immer");
    w.bilanz().unwrap();
    j
}
#[test]
fn der_dieb_wird_gejagt() {
    let zahl = |wachen, befehl| {
        let v: Vec<Jagd> = (0..12).map(|s| jage(s, wachen, befehl)).collect();
        let n = |f: fn(&Jagd) -> bool| v.iter().filter(|j| f(j)).count();
        let mut t: Vec<f32> = v.iter().map(|j| j.fort).collect();
        t.sort_by(f32::total_cmp);
        println!(
            "{wachen} Wachen, Befehl {befehl}: versteckt {}, gestellt {}, leer entwischt {}, mit Beute {}, fegt {}; fort nach {:.0} / {:.0} / {:.0} s",
            n(|j| j.versteckt),
            n(|j| j.gestellt),
            n(|j| j.entwischt),
            n(|j| j.gestohlen > 0),
            n(|j| j.fegt),
            t[0],
            t[6],
            t[11]
        );
        // Every hunt has one end and the village is told of it.
        assert!(v.iter().all(|j| (j.gestellt as u8 + j.entwischt as u8 + (j.gestohlen > 0) as u8) == 1), "{v:?}");
        assert!(t[11] < if wachen == 0 { 330. } else { 150. }, "er braucht zu lange: {t:?}");
        v
    };
    let ohne = zahl(0, 0);
    assert!(ohne.iter().all(|j| !j.gestellt) && ohne.iter().filter(|j| j.gestohlen > 0).count() >= 11, "ohne Wache nimmt er, was er will");
    let rufen = zahl(0, 1);
    assert!(rufen.iter().all(|j| j.gestohlen == 0), "wer ruft, behält seine Ware");
    let von_selbst = zahl(4, 0);
    let geschickt = zahl(4, 2);
    let n = |v: &[Jagd]| v.iter().filter(|j| j.gestellt).count();
    assert!(n(&von_selbst) >= 2 && n(&geschickt) >= n(&von_selbst) && n(&geschickt) < 12);
    assert!(von_selbst.iter().chain(&geschickt).any(|j| j.versteckt));
    assert!(geschickt.iter().all(|j| !j.gestellt || j.fegt), "ohne Besen kommt keiner davon: {geschickt:?}");
}
#[test]
fn erst_der_dieb_dann_die_suppe() {
    let mut w = Welt::neu(3);
    w.ohne_vorfaelle = true;
    let t = w.stelle_hin(Art::Wachturm, [6., 26.], 0.);
    let ids: Vec<u32> = w.dorf().filter(|m| m.tauglich() && m.id != 0).map(|m| m.id).take(4).collect();
    w.leute.iter_mut().filter(|m| ids.contains(&m.id)).for_each(|m| (m.arbeit, m.fest) = (Some(t), true));
    while w.stunde() < 22.9 {
        w.schritt();
    }
    // Late home, and supper still to come.
    let mut v = serde_json::from_str::<serde_json::Value>(&w.speichern()).unwrap();
    for m in v["leute"].as_array_mut().unwrap().iter_mut().filter(|m| ids.contains(&(m["id"].as_u64().unwrap() as u32))) {
        m["tagwerk"]["abend"] = false.into();
        (m["drin"], m["haltung"], m["plan"]) = (serde_json::Value::Null, "Stehen".into(), serde_json::json!([]));
    }
    let mut w = Welt::laden(&v.to_string()).unwrap();
    w.vorhaben = Some(nacht::Vorhaben { start: w.versteck(), koepfe: 0, frueh: false });
    while !w.meldungen.iter().any(|m| matches!(m.was, Was::Schleicher)) {
        w.schritt();
    }
    let dieb = w.leute.iter().find(|m| w.ist_dieb(m)).unwrap().id;
    _ = w.befehl(Befehl::Stellen(dieb));
    for _ in 0..30 {
        w.schritt();
    }
    let los: Vec<_> = w.dorf().filter(|m| m.ziel == Some(dieb)).map(|m| (m.haltung, m.plan().clone())).collect();
    assert!(!los.is_empty() && los.iter().all(|x| matches!(x.0, Haltung::Rennen | Haltung::Gehen | Haltung::Suchen | Haltung::Rufen)), "{los:?}");
    assert!(w.dorf().filter(|m| m.ziel == Some(dieb)).all(|m| !m.plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Essen, ..)))), "sie gehen erst essen");
}
