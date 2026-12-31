//! A letter, four days, three answers, and in the end one table for everybody.
use regeln::fehde::{Antwort, Kunde, LOESEGELD, Stand};
use regeln::herren::Herr;
use regeln::leute::Haltung;
use regeln::welt::Was;
use regeln::wunsch::Rang;
use regeln::*;

/// A town with stores and so many manned towers, on a spring morning of the second year.
fn stadt(tuerme: usize, taler: i32) -> Welt {
    stadt_in(7, tuerme, taler)
}
pub fn stadt_in(tal: u64, tuerme: usize, taler: i32) -> Welt {
    let mut w = Welt::neu(tal);
    w.ohne_vorfaelle = true;
    let lager = w.stelle_hin(Art::Lager, [24., 14.], 0.3);
    for (x, n) in [(Ware::Bretter, 40), (Ware::Brot, 160), (Ware::Fisch, 40), (Ware::Brennholz, 90), (Ware::Waffen, 24)] {
        w.bau_mut(lager).unwrap().einlagern(x, n);
        w.buch.rein[x as usize] += n as i64;
    }
    for ort in [[-22., 26.], [30., -8.], [-30., 4.]].into_iter().take(tuerme) {
        w.stelle_hin(Art::Wachturm, ort, 0.);
    }
    (w.rang, w.taler) = (Rang::Stadt, taler);
    let ab = kalender::im_jahre(1, 0);
    w.zeit = ab as f64 * TAG as f64 + 8. * 45.;
    // What they think of us they think since this morning.
    w.herren.seit = [ab; 3];
    w
}
fn bis(w: &mut Welt, tag: u32, stunde: f32, mut schau: impl FnMut(&Welt)) -> Vec<Was> {
    let (mut v, mut gelesen) = (vec![], w.gemeldet);
    while w.tag() < tag || w.stunde() < stunde {
        w.schritt();
        schau(w);
        let neu = (w.gemeldet - gelesen).min(w.meldungen.len() as u64) as usize;
        v.extend(w.meldungen.iter().rev().take(neu).map(|m| m.was.clone()).collect::<Vec<_>>().into_iter().rev());
        gelesen = w.gemeldet;
    }
    v
}
fn sagt(v: &[Was], k: impl Fn(&Kunde) -> bool) -> bool {
    v.iter().any(|w| matches!(w, Was::Fehde(_, x) if k(x)))
}
#[test]
fn der_herold_schlaegt_den_brief_an_und_suehne_reicht() {
    let mut w = stadt(0, 500);
    w.fehde_sofort(Herr::Kuno, false);
    let ab = w.tag();
    assert!(w.fehde().is_some_and(|f| !f.pfahl), "er muss erst herkommen");
    let v = bis(&mut w, ab, 14., |_| {});
    assert!(sagt(&v, |k| *k == Kunde::Brief) && w.fehde().unwrap().pfahl, "{v:?}");
    assert_eq!(w.fehde().unwrap().bis, ab + 4);
    let (vorher, n) = (w.taler, w.suehne());
    assert!((60..200).contains(&n), "Sühne {n}");
    // Nobody likes us enough to send anybody.
    assert!(w.befehl(Befehl::Fehde(Antwort::Hilfe)).is_err());
    w.befehl(Befehl::Fehde(Antwort::Suehne)).unwrap();
    assert_eq!(w.taler, vorher - n);
    let (mut truhe, mut fest) = (false, false);
    let v = bis(&mut w, ab + 5, 10., |w| {
        truhe |= w.fehde().is_some_and(|f| f.truhe);
        fest |= w.feiert().is_some_and(|f| f.anlass == fest::Anlass::Friede);
    });
    assert!(truhe && fest && sagt(&v, |k| *k == Kunde::Friede), "Truhe {truhe}, Fest {fest}, {v:?}");
    assert_eq!((w.fehde().map(|f| (f.stand, f.ab, f.pfahl, f.truhe)), w.banden.iter().filter(|b| b.herr.is_some()).count(), w.herren.gunst[0]), (None, 0, 0));
    assert!(!w.leute.iter().any(|m| m.name == "Fuhrmann" || m.name == "Herold" || m.name == "Graf Kuno"), "alle wieder daheim");
    w.bilanz().unwrap();
}
#[test]
fn freunde_kommen_zu_fuss_und_essen_mit() {
    let mut w = stadt(2, 40);
    w.herren.gunst = [-3, 3, 0];
    w.fehde_sofort(Herr::Kuno, false);
    let ab = w.tag();
    bis(&mut w, ab, 14., |_| {});
    assert!(w.befehl(Befehl::Fehde(Antwort::Suehne)).is_err() == (w.suehne() > 40));
    w.befehl(Befehl::Fehde(Antwort::Hilfe)).unwrap();
    assert_eq!(w.herren.gunst[1], 2, "ein Gefallen ist dann verbraucht");
    let mut am_tor = false;
    bis(&mut w, ab + 1, 12.2, |w| am_tor |= w.leute.iter().any(|m| w.ist_freund(m) && abstand(m.ort, w.eingang()) < 6.));
    let da = w.leute.iter().filter(|m| w.ist_freund(m) && abstand(m.ort, w.freundesfeuer()) < 5.).count();
    assert!(am_tor && da == regeln::fehde::HELFER, "{da} am Feuer");
    let mut isst = 0;
    bis(&mut w, ab + 1, 15., |w| isst = isst.max(w.leute.iter().filter(|m| w.ist_freund(m) && m.haltung == Haltung::Essen).count()));
    assert!(isst >= 3, "nur {isst} essen");
    // By day they sit on the meadow, by night they come, and the friends stand with us.
    let (mut lager, mut kaempft) = (0, false);
    let v = bis(&mut w, ab + 5, 9., |w| {
        if w.fehde().is_some_and(|f| f.stand == Stand::Lager) {
            assert!(!w.alarm());
            lager = lager.max(w.leute.iter().filter(|m| w.herr_von(m) == Some(Herr::Kuno) && abstand(m.ort, w.fehde().unwrap().feld) < 12.).count());
        }
        // Some valleys are done with the siege before each has found his man: then they stand right before the enemy.
        let feinde: Vec<_> = w.leute.iter().filter(|m| m.tot().is_none() && matches!(m.rolle, leute::Rolle::Raeuber(_))).map(|m| m.ort).collect();
        kaempft |= w.alarm() && w.leute.iter().any(|m| w.ist_freund(m) && (m.gegner.is_some() || feinde.iter().any(|&f| abstand(m.ort, f) < 5.)));
    });
    assert!(lager >= 6 && kaempft, "{lager} im Lager, kämpft {kaempft}");
    assert!(sagt(&v, |k| *k == Kunde::Sturm) && sagt(&v, |k| matches!(k, Kunde::Sieg | Kunde::Besiegt)), "{v:?}");
    bis(&mut w, ab + 11, 9., |_| {});
    let noch: Vec<_> = w.leute.iter().filter(|m| m.tot().is_none() && (m.name.contains(" von ") || w.herr_von(m).is_some())).map(|m| (&m.name, m.ort)).collect();
    assert!(w.fehde().is_none() && noch.is_empty(), "{noch:?}");
    w.bilanz().unwrap();
}
#[test]
fn wer_gewinnt_hat_einen_hauptmann_mit_besen() {
    let mut w = stadt(3, 300);
    w.herren.gunst = [-3, 4, 0];
    w.fehde_sofort(Herr::Kuno, false);
    let ab = w.tag();
    bis(&mut w, ab, 14., |_| {});
    w.befehl(Befehl::Fehde(Antwort::Hilfe)).unwrap();
    let mut fegt = false;
    let v = bis(&mut w, ab + 10, 9., |w| fegt |= w.leute.iter().any(|m| m.name == regeln::fehde::HAUPTLEUTE[0] && m.haltung == Haltung::Fegen));
    assert!(sagt(&v, |k| *k == Kunde::Sieg), "{v:?}");
    assert!(fegt && sagt(&v, |k| *k == Kunde::Loesegeld(LOESEGELD)) && sagt(&v, |k| *k == Kunde::Friede), "fegt {fegt}, {v:?}");
    assert_eq!((w.fehden.siege, w.fehden.fahne, w.herren.gunst[0]), (1, Some((Herr::Kuno, false)), 1));
    assert!(w.fehde().is_none());
}
#[test]
fn wer_verliert_hat_ein_fremdes_banner_und_lebt_weiter() {
    let mut w = stadt(0, 400);
    w.herren.gunst = [0, 0, -3];
    w.fehde_sofort(Herr::Ambros, false);
    let (ab, n) = (w.tag(), w.einwohner());
    let mut banner = false;
    let v = bis(&mut w, ab + 9, 9., |w| banner |= w.fehden.fahne == Some((Herr::Ambros, true)));
    assert!(sagt(&v, |k| *k == Kunde::Besiegt) && banner && sagt(&v, |k| *k == Kunde::Friede), "Banner {banner}, {v:?}");
    assert!(w.fehde().is_none() && w.fehden.fahne.is_none() && w.fehden.niederlagen == 1);
    assert!(w.taler > 150, "{} Taler", w.taler);
    // In twelve valleys at most one of them died, and now and then a family of three had enough and left.
    assert!(w.einwohner() + 4 >= n, "{} von {n}", w.einwohner());
}
#[test]
fn erst_eine_stadt_bekommt_briefe_und_hoechstens_einen_im_jahr() {
    for (rang, soll) in [(Rang::Marktflecken, 0), (Rang::Stadt, 1)] {
        let mut w = stadt(0, 500);
        (w.rang, w.ohne_vorfaelle) = (rang, false);
        w.herren.gunst = [-3, -3, -3];
        w.fehden.stadt = 1;
        let mut briefe = vec![];
        // In a hard year nobody rides out, nor while robbers camp in the valley, and here nobody guards it. Then it takes a second summer.
        while w.tag() < kalender::im_jahre(2 + (soll > 0 && briefe.is_empty()) as u32, 0) {
            w.schritt();
            // Whoever leaves every question open has no quiet hour in which a letter could come.
            if w.vorfall_offen().is_some() {
                let _ = (0..3).any(|k| w.befehl(Befehl::Entscheide(k)).is_ok());
            }
            if let Some(f) = w.fehde()
                && briefe.last() != Some(&f.seit)
            {
                briefe.push(f.seit);
            }
        }
        assert!((soll..=2 * soll).contains(&briefe.len()), "{rang:?}: {briefe:?}");
        assert!(briefe.windows(2).all(|t| kalender::jahr(t[0]) < kalender::jahr(t[1])), "zwei in einem Jahr: {briefe:?}");
        assert!(briefe.iter().all(|t| kalender::im_jahr(*t) < kalender::WINTER - 1), "nicht im Schnee: {briefe:?}");
    }
}
/// `SPAET=stand.json`: where would they camp in this town?
#[test]
fn das_lager_steht_auf_einer_wiese() {
    let mut w = std::env::var("SPAET").ok().map_or_else(|| stadt(2, 100), |f| Welt::laden(&std::fs::read_to_string(f).unwrap()).unwrap());
    w.fehde_sofort(Herr::Kuno, false);
    let ab = w.tag();
    bis(&mut w, ab + 4, 14., |_| {});
    let o = w.fehde().unwrap().feld;
    assert!(w.fehde().unwrap().stand == Stand::Lager);
    let eng: Vec<_> = w.bauten.iter().filter(|b| b.drin(o, 6.)).map(|b| (b.art, b.ort)).collect();
    println!(
        "Lager {o:?}, Baum {:.1}, Tor {:?}",
        w.land.baeume.iter().filter(|b| b.gefaellt.is_none()).map(|b| abstand(b.ort, o)).fold(99., f32::min),
        w.bauten.iter().filter(|b| b.art == Art::Tor).map(|b| abstand(b.ort, o) as i32).collect::<Vec<_>>()
    );
    assert!(eng.is_empty(), "{o:?}: {eng:?}");
}
