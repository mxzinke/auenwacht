//! The winter asks: one question every other day, each answer is felt, and nobody freezes or starves of one.
#[path = "hilfe/spieler.rs"]
#[allow(dead_code)]
mod spieler;
use regeln::dank::Zug;
use regeln::klein::{Frage, KLEIN};
use regeln::vorfall::{Sache, Stand};
use regeln::*;

/// The first day of the first winter.
const WINTER: u32 = kalender::im_jahre(0, kalender::WINTER);
fn nummer(f: Frage) -> u8 {
    KLEIN.iter().position(|k| k.frage == Some(f)).unwrap() as u8
}
/// A village in its first winter, played by the simple player.
fn winterdorf() -> &'static Welt {
    static DORF: std::sync::OnceLock<Welt> = std::sync::OnceLock::new();
    DORF.get_or_init(|| gewintert(4))
}
fn gewintert(saat: u64) -> Welt {
    let mut w = Welt::neu(saat);
    let mut s = spieler::Suche::default();
    spielen(&mut w, &mut s, WINTER as f64 + 0.3, |_| ());
    w
}
fn spielen(w: &mut Welt, s: &mut spieler::Suche, bis: f64, mut sieh: impl FnMut(&Welt)) {
    while w.zeit < bis * TAG as f64 {
        w.schritt();
        if w.takt % 100 == 0 {
            spieler::regiere(w, s);
        }
        sieh(w);
    }
}
fn versorgt() -> Welt {
    satt(winterdorf().clone())
}
fn satt(mut w: Welt) -> Welt {
    // Logs for eight of the coldest days at every hearth.
    let holz = (8. * not::HEIZT[3] * w.haushalte.len() as f32) as u16;
    for (x, n) in [(Ware::Brennholz, holz), (Ware::Kohl, 60)] {
        let b = w.bauten.iter_mut().find(|b| b.art == Art::Lager).unwrap();
        b.einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    (w.vorfall, w.szene) = (None, None);
    w
}
/// Lets this one be asked and answers it. How far the world has got before that is up to the walk.
fn frage(w: &mut Welt, f: Frage, k: u8) {
    w.ohne_vorfaelle = true;
    // By day, as in the game: at ten in the evening robbers may come, and before them every story runs away.
    assert!(
        (0..1000).any(|_| {
            (0..20).for_each(|_| w.schritt());
            let gefragt = (8. ..16.).contains(&w.stunde()) && w.vorfall.is_none() && w.beginne(Sache::Klein(nummer(f)));
            while gefragt && w.vorfall_offen().is_none() && w.vorfall.is_some() {
                w.schritt();
            }
            gefragt && w.vorfall_offen().is_some()
        }),
        "{f:?} wird nie gefragt"
    );
    assert!(w.vorfall.as_ref().is_some_and(|v| v.was == Sache::Klein(nummer(f)) && v.stand == Stand::Offen));
    w.befehl(Befehl::Entscheide(k)).unwrap_or_else(|e| panic!("{f:?}/{k}: {e:?}"));
}

/// Even who has everything gets something to decide, but never two within two days, and only in winter.
/// Six valleys: in a single one other questions may take every turn of the winter.
#[test]
fn der_winter_fragt_hoechstens_jeden_zweiten_tag() {
    let je_tal: Vec<Vec<(u32, Sache)>> = std::thread::scope(|s| {
        let dran: Vec<_> = (1..=6).map(|saat| s.spawn(move || gefragt(saat))).collect();
        dran.into_iter().map(|t| t.join().unwrap()).collect()
    });
    println!("{je_tal:?}");
    for tage in &je_tal {
        assert!(tage.len() <= 3, "{tage:?}");
        assert!(tage.windows(2).all(|t| t[1].0 >= t[0].0 + winterfrage::TAGE && t[0].1 != t[1].1), "{tage:?}");
        assert!(tage.iter().all(|t| (WINTER..WINTER + JAHRESZEIT).contains(&t.0)), "{tage:?}");
    }
    assert!(je_tal.iter().filter(|t| !t.is_empty()).count() >= 4, "{je_tal:?}");
}
fn gefragt(saat: u64) -> Vec<(u32, Sache)> {
    let mut w = satt(gewintert(saat));
    w.ohne_vorfaelle = false;
    let mut s = spieler::Suche::default();
    let (mut tage, mut andere, mut zuletzt) = (vec![], vec![], 0);
    spielen(&mut w, &mut s, (WINTER + JAHRESZEIT) as f64 + 2., |w| {
        if let Some(v) = w.vorfall_offen().filter(|v| v.id != zuletzt) {
            zuletzt = v.id;
            if matches!(v.was, Sache::Klein(k) if KLEIN[k as usize].frage.is_some()) {
                tage.push((w.tag(), v.was));
            } else {
                andere.push((w.tag(), v.was));
            }
        }
    });
    println!("Tal {saat}: {tage:?}, sonst {andere:?}");
    tage
}
/// Stuffed ovens eat more, counted logs less, and both as much as was said before.
#[test]
fn holz_einteilen_wirkt_und_laesst_keinen_frieren() {
    let mut raus = vec![];
    for k in [0, 1] {
        let mut w = versorgt();
        frage(&mut w, Frage::Holz, k);
        assert_eq!(w.stuben(), winterfrage::STUBEN[k as usize]);
        let (ab, tag) = (w.buch.raus[Ware::Brennholz as usize], w.zeit);
        let mut kalt = 0f32;
        while w.zeit < tag + winterfrage::TAGE as f64 * TAG as f64 {
            w.schritt();
            kalt = w.haushalte.iter().filter(|h| h.haus.is_some()).map(|h| h.kalt()).fold(kalt, f32::max);
        }
        raus.push(w.buch.raus[Ware::Brennholz as usize] - ab);
        assert_eq!(w.stuben(), 1., "nach zwei Tagen heizt jeder wieder wie immer");
        assert!(kalt < 1., "{kalt}");
        w.bilanz().unwrap();
    }
    assert!(raus[0] > raus[1] + winterdorf().haushalte.len() as i64 / 2, "{raus:?}");
}
/// With a thin pile nobody may stuff the ovens, and stuffed ones go back to normal before the store is bare.
#[test]
fn eingeheizt_wird_nur_mit_vorrat() {
    let mut w = versorgt();
    frage(&mut w, Frage::Holz, 0);
    assert!(w.stuben() > 1.);
    for b in &mut w.bauten {
        for x in [Ware::Brennholz, Ware::Kohle] {
            w.buch.raus[x as usize] += b.lager()[x] as i64;
            b.stelle_lager(x, 0);
        }
    }
    assert_eq!(w.stuben(), 1.);
}
/// Who may stay sleeps in a house and lends a hand; who gets a soup is gone after the night.
#[test]
fn der_wanderer_bleibt_oder_geht() {
    for (k, bleibt) in [(0, true), (1, false)] {
        let mut w = versorgt();
        // As if one bed were left.
        let h = w.haushalte.iter().find(|h| h.haus.is_some()).unwrap().id;
        while w.leute.iter().filter(|m| m.haushalt == h).count() > 3 {
            let i = w.leute.iter().rposition(|m| m.haushalt == h).unwrap();
            w.leute.remove(i);
        }
        frage(&mut w, Frage::Quartier, k);
        let id = w.chronik().last().unwrap().mensch;
        let ab = w.zeit;
        while w.zeit < ab + 1.6 * TAG as f64 {
            w.schritt();
        }
        let da = w.leute.iter().find(|m| m.id == id);
        assert_eq!(da.is_some_and(|m| m.rolle == leute::Rolle::Dorf), bleibt, "{da:?}", da = da.map(|m| (&m.name, m.rolle)));
        assert_eq!(da.is_some(), bleibt);
        w.bilanz().unwrap();
    }
}
/// The fire costs logs and says so; with it more fish comes out of the hole.
#[test]
fn feuer_am_eis_bringt_fisch() {
    let fisch = |w: &Welt, v: &regeln::vorfall::Vorfall, k| {
        w.zuege(v, k).into_iter().find_map(|(x, sicher)| if let Zug::Ware(Ware::Fisch, n) = x { (!sicher).then_some(n as i64) } else { None })
    };
    let offen = versorgt();
    let traegt = |w: &Welt| w.bauten.iter().any(|b| b.art == Art::Fischer && b.fertig() && w.eis_haelt(b.eisloch(0), TAG));
    assert!(!traegt(&offen));
    // Only on ice there is something to ask: at open water the fire draws nothing.
    let eis = {
        let mut w = offen.clone();
        while w.tag() < WINTER + 3 && !traegt(&w) {
            w.schritt();
        }
        (w.vorfall, w.szene) = (None, None);
        // Nobody lights a fire for fish that has no room any more.
        for b in &mut w.bauten {
            w.buch.raus[Ware::Fisch as usize] += b.nimm_hoechstens(Ware::Fisch, u16::MAX) as i64;
        }
        // And somebody has to be angling.
        for b in w.bauten.iter().filter(|b| b.art == Art::Fischer && b.fertig()).map(|b| b.id).collect::<Vec<_>>() {
            while w.haende(b) < w.bau(b).unwrap().stellen() {
                let Some(m) = w.dorf().find(|m| m.tauglich() && m.arbeit.is_none()).map(|m| m.id) else { break };
                w.befehl(Befehl::Umsetzen { mensch: m, bau: Some(b) }).unwrap();
            }
        }
        w
    };
    assert!(traegt(&eis));
    let mut w = eis.clone();
    let v = |w: &mut Welt| {
        frage(w, Frage::Eis, 0);
        w.eisfeuer().len()
    };
    let vorher = w.buch.raus[Ware::Brennholz as usize];
    assert_eq!(v(&mut w), w.bauten.iter().filter(|b| b.art == Art::Fischer && b.fertig()).count());
    assert!(w.buch.raus[Ware::Brennholz as usize] >= vorher + winterfrage::EISFEUER as i64);
    let z = eis.clone();
    let vorfall = regeln::vorfall::Vorfall { was: Sache::Klein(nummer(Frage::Eis)), ..w.vorfall.clone().unwrap() };
    assert!(z.zuege(&vorfall, 0).contains(&(Zug::Ware(Ware::Brennholz, -(winterfrage::EISFEUER as i32)), true)));
    // What he says it brings, before anybody has lit anything.
    let gesagt = fisch(&z, &vorfall, 0).expect("sagt nicht, was es bringt");
    assert_eq!((fisch(&z, &vorfall, 1), fisch(&offen, &vorfall, 0)), (None, None));
    // The same two days with cold fingers, from three starts: never less than was said, and not worlds more.
    let fang = |spaeter: usize, k: u8| {
        let mut w = eis.clone();
        (0..spaeter).for_each(|_| w.schritt());
        frage(&mut w, Frage::Eis, k);
        let (ab, da) = (w.zeit, w.buch.rein[Ware::Fisch as usize]);
        while w.zeit < ab + 2.1 * TAG as f64 {
            w.schritt();
        }
        w.bilanz().unwrap();
        w.buch.rein[Ware::Fisch as usize] - da
    };
    let fang = &fang;
    let mehr: Vec<[i64; 2]> = std::thread::scope(|s| {
        let h: Vec<_> = [0, 300, 900].map(|n| [0, 1].map(|k| s.spawn(move || fang(n, k)))).into_iter().collect();
        h.into_iter().map(|h| h.map(|h| h.join().unwrap())).collect()
    });
    println!("Fisch mit und ohne Feuer: {mehr:?}, gesagt {gesagt}");
    assert!(gesagt >= 3 && mehr.iter().all(|[mit, ohne]| (gesagt..=6 * gesagt).contains(&(mit - ohne))), "{mehr:?}, gesagt {gesagt}");
    while w.tag() < WINTER + 28 && !w.eisfeuer().is_empty() {
        w.schritt();
    }
    assert!(w.eisfeuer().is_empty(), "irgendwann ist es ausgebrannt");
}
