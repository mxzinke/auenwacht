//! The signs beside an answer are a promise: whoever has a heart there is glad afterwards, whoever has a cloud is cross, and nobody else is either.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::{
    dank::{Wen, Zug},
    klein::KLEIN,
    leute::Wer,
    vorfall::{Fremd, Sache},
    *,
};
use std::collections::BTreeMap;

fn dorf(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    while w.zeit < 6. * TAG as f64 {
        w.schritt();
        if (w.zeit * 10.) as u64 % 100 == 0 {
            spieler::regiere(&mut w, &mut s);
        }
    }
    (w.vorfall, w.szene, w.ohne_vorfaelle, w.taler) = (None, None, true, 60);
    // What a lord still owes would come in between.
    w.nichts_offen();
    for (x, n) in [(Ware::Bier, 6), (Ware::Kohl, 60)] {
        w.bauten.iter_mut().find(|b| b.art == Art::Burg).unwrap().lager[x] += n;
        w.buch.rein[x as usize] += n as i64;
    }
    w
}
/// The story stands there and waits for its answer.
fn gefragt(basis: &Welt, s: Sache, f: u8, zeit: f32) -> Option<Welt> {
    let mut w = basis.clone();
    while !(zeit..zeit + 0.2).contains(&w.stunde()) {
        w.schritt();
    }
    match s {
        Sache::Klein(k) => w.vorgeschichte(k),
        Sache::Fremder(Fremd::Bader) => w.leute.iter_mut().find(|m| m.tauglich() && m.arbeit.is_none()).unwrap().krank = true,
        Sache::Hochzeit => {
            // A son who has grown up in one family, a daughter in another.
            let mut haus = vec![];
            for m in w.leute.iter_mut().filter(|m| m.wer == Wer::Kind) {
                if haus.len() < 2 && !haus.contains(&m.haushalt) {
                    haus.push(m.haushalt);
                    m.wer = if haus.len() == 1 { Wer::Mann } else { Wer::Frau };
                }
            }
        }
        _ => {}
    }
    for _ in 0..3 {
        (0..150).any(|_| {
            (0..20).for_each(|_| w.schritt());
            w.vorfall.is_some() || w.beginne_als(s, f)
        });
        for _ in 0..4000 {
            if w.vorfall_offen().is_none() && w.vorfall.is_some() {
                w.schritt();
            }
        }
        if w.vorfall_offen().is_some_and(|v| v.was == s) {
            return Some(w);
        }
    }
    None
}
fn pruefe(basis: &Welt, s: Sache, f: u8, zeit: f32) -> Vec<String> {
    let Some(mut offen) = gefragt(basis, s, f, zeit) else { return vec![format!("{s:?} {f} kommt nicht zustande")] };
    offen.bitten.clear();
    offen.haushalte.iter_mut().for_each(|h| h.dank = 0.);
    let mut fehler = vec![];
    for k in 0..3 {
        let mut w = offen.clone();
        let v = w.vorfall.clone().unwrap();
        let zuege = w.zuege(&v, k);
        if w.befehl(Befehl::Entscheide(k)).is_err() {
            continue;
        }
        // A wedding lasts until the evening.
        let lang = if s == Sache::Hochzeit { TAG as f64 * 0.6 } else { 420. };
        let stand = |w: &Welt| w.leute.iter().filter_map(|m| Some((m.id, w.haushalt(m.haushalt)?.dank))).collect::<BTreeMap<_, _>>();
        let kasse = |w: &Welt| w.woche()[kasse::Posten::Dank as usize];
        // What this answer did to everybody, without what the night makes them forget.
        let mut wirkt: BTreeMap<u32, f32> = BTreeMap::new();
        let mut alt = stand(&offen);
        let (ab, taler) = (w.zeit, kasse(&offen));
        let mut zweiter = v.zweiter;
        while w.zeit < ab + 5. || w.vorfall.is_some() && w.zeit < ab + lang || w.feier.is_some() && w.zeit < ab + lang {
            zweiter = zweiter.or(w.vorfall.as_ref().and_then(|v| v.zweiter));
            let neu = stand(&w);
            for (id, n) in &neu {
                let a = alt.get(id).copied().unwrap_or(0.);
                if (n - a).abs() > 1e-5 && (n - a * 0.7).abs() > 1e-5 {
                    *wirkt.entry(*id).or_default() += n - a;
                }
            }
            alt = neu;
            if w.vorfall.is_some() || w.feier.is_some() || w.zeit < ab + 5. {
                w.schritt();
            }
        }
        for (id, n) in stand(&w) {
            let a = alt.get(&id).copied().unwrap_or(0.);
            if (n - a).abs() > 1e-5 && (n - a * 0.7).abs() > 1e-5 {
                *wirkt.entry(id).or_default() += n - a;
            }
        }
        let wo = format!("{s:?} {f}/{k} {zuege:?}");
        let zeichen = |id: u32| wirkt.get(&id).copied().unwrap_or(0.);
        let haus = |id: u32| offen.wer(id).map(|m| m.haushalt);
        let gedeckt = |id: u32, d: f32| {
            zuege.iter().any(|(z, _)| {
                let Zug::Herz(wen, gut) = *z else { return false };
                gut == (d > 0.)
                    && match wen {
                        Wen::Mensch(x) => haus(x) == haus(id),
                        Wen::Helfer => zweiter.is_none_or(|z| haus(z) == haus(id)),
                        _ => true,
                    }
            })
        };
        // Up to a tenth nobody in the village says a word about it.
        for (&id, &d) in wirkt.iter().filter(|x| x.1.abs() > 0.101) {
            if !gedeckt(id, d) {
                fehler.push(format!("{wo}: {} {d:+.2} steht nirgends (gefragt hat {}, dabei {zweiter:?})", offen.wer(id).map_or("?", |m| &m.name), v.name));
            }
        }
        for (z, sicher) in zuege.iter().filter(|x| x.1) {
            let Zug::Herz(wen, gut) = *z else { continue };
            let gilt = |d: f32| if gut { d > 0.04 } else { d < -0.04 };
            let wahr = match wen {
                Wen::Mensch(id) => gilt(zeichen(id)),
                Wen::Helfer => zweiter.is_none_or(|z| gilt(zeichen(z))),
                Wen::Dorf => offen.dorf().filter(|m| offen.haushalt(m.haushalt).is_some() && gilt(zeichen(m.id))).count() * 2 > offen.dorf().count(),
                _ => wirkt.values().any(|&d| gilt(d)),
            };
            if !wahr {
                fehler.push(format!("{wo}: {wen:?} spürt nichts davon ({sicher}), {wirkt:?}"));
            }
        }
        if !matches!(s, Sache::Nachbar | Sache::Einkauf | Sache::Hochzeit) {
            let soll: Vec<(i32, bool)> = zuege.iter().filter_map(|(z, s)| if let Zug::Taler(n) = z { Some((*n, *s)) } else { None }).collect();
            let (sicher, moeglich) = (soll.iter().filter(|x| x.1).map(|x| x.0).sum::<i32>(), soll.iter().filter(|x| !x.1).map(|x| x.0).sum::<i32>());
            let ist = kasse(&w) - taler;
            // Whoever walks into the well at night may find a coin there. Nobody can promise that.
            if ist < sicher || ist > sicher + moeglich && s != Sache::Schlafwandler {
                fehler.push(format!("{wo}: {ist:+} Taler"));
            }
        }
    }
    fehler
}
#[test]
fn jede_antwort_haelt_was_sie_zeigt() {
    let alte = [
        (Sache::Verlaufen, 13.6),
        (Sache::Fremder(Fremd::Spielmann), 14.),
        (Sache::Fremder(Fremd::Bader), 14.),
        (Sache::Fremder(Fremd::Soldat), 14.),
        (Sache::Fremder(Fremd::Pilger), 14.),
        (Sache::Fremder(Fremd::Gauner), 14.),
        (Sache::Fund, 9.),
        (Sache::Wette, 8.5),
        (Sache::Nachbar, 9.),
        (Sache::Hochzeit, 15.),
        (Sache::Nickerchen, 9.5),
        (Sache::Schlafwandler, 0.2),
        (Sache::Nachtsuche, 0.2),
        (Sache::Lagerfeuer, 20.),
        (Sache::Morgenplan, 20.),
        (Sache::Zecher, 22.7),
        (Sache::Raschelt, 22.7),
        (Sache::Fruehauf, 3.2),
        (Sache::Hahn, 4.6),
    ];
    let alle: Vec<(Sache, u8, f32)> = alte.into_iter().map(|(s, z)| (s, 0, z)).chain((0..KLEIN.len() as u8).map(|k| (Sache::Klein(k), 0, KLEIN[k as usize].zeit.0 + 0.7))).collect();
    let mut offen = alle.clone();
    let mut fehler = vec![];
    // What has nobody for it in one village gets its chance in the next.
    for saat in 4..6 {
        let basis = dorf(saat);
        let jetzt: Vec<_> = std::thread::scope(|x| {
            let h: Vec<_> = (0..4).map(|i| (basis.clone(), offen.iter().copied().skip(i).step_by(4).collect::<Vec<_>>())).map(|(b, t)| x.spawn(move || t.into_iter().map(|a| (a, pruefe(&b, a.0, a.1, a.2))).collect::<Vec<_>>())).collect();
            h.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        offen = jetzt.iter().filter(|x| x.1.iter().any(|f| f.contains("kommt nicht"))).map(|x| x.0).collect();
        fehler.extend(jetzt.into_iter().flat_map(|x| x.1).filter(|f| !f.contains("kommt nicht")));
    }
    println!("Nie erzählt: {offen:?}");
    assert!(fehler.is_empty(), "{} von {}:\n{}", fehler.len(), alle.len(), fehler.join("\n"));
    assert!(offen.len() <= 3, "{offen:?}");
}
