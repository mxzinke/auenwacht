//! Every accident a village on the shelf can meet. The numbers are those of the code review of the 26th of December.
use super::*;
use std::sync::atomic::Ordering::Relaxed;

/// A shelf of its own, gone after the test.
struct Regal(PathBuf);
impl Regal {
    fn neu(name: &str) -> (Self, Ablage) {
        let o = std::env::temp_dir().join(format!("auenwacht-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&o);
        fs::create_dir_all(&o).unwrap();
        (Self(o.clone()), Ablage::neu(o))
    }
    fn frisch(&self) -> Ablage {
        Ablage::neu(self.0.clone())
    }
    /// All villages in any file, however it is called: number and day.
    fn alle(&self) -> Vec<(u64, u32)> {
        let lies = |p: PathBuf| fs::read_to_string(p).ok().and_then(|t| Welt::laden(&t).ok()).map(|w| (w.kennung, w.tag()));
        fs::read_dir(&self.0).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).filter_map(lies).collect()
    }
    fn sperre(&self, zu: bool) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.0, fs::Permissions::from_mode(if zu { 0o555 } else { 0o755 })).unwrap();
    }
}
impl Drop for Regal {
    fn drop(&mut self) {
        self.sperre(false);
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dorf(kennung: u64, tag: u32) -> Welt {
    static TAL: std::sync::OnceLock<Welt> = std::sync::OnceLock::new();
    let mut w = TAL.get_or_init(|| Welt::neu(3)).clone();
    (w.kennung, w.zeit) = (kennung, (tag as f64 + 0.3) * regeln::TAG as f64);
    w
}
fn liegt(a: &Ablage, i: u32) -> Option<(u64, u32)> {
    a.lies(i).ok().map(|w| (w.kennung, w.tag()))
}
const EIGENES: Tisch = Tisch { partie: Partie::Eigene, leer: false, zerbrochen: false, unterwegs: false };
const ALLE: [Anlass; 7] = [Anlass::NeuerTag, Anlass::ZumAnfang, Anlass::Beenden, Anlass::Messen, Anlass::NeuesDorf, Anlass::Laden(2), Anlass::VonHand(2)];

/// 1: Esc or the right button in the middle of the measuring led to the title, and that saved the big town.
#[test]
fn die_messstadt_wird_nie_gesichert() {
    for warum in ALLE {
        for partie in [Partie::Messstadt, Partie::Schaustadt, Partie::Abgelegt] {
            assert_eq!(Tisch { partie, ..EIGENES }.wohin(warum), None, "{partie:?} {warum:?}");
        }
        assert!(EIGENES.wohin(warum).is_some());
    }
}
/// 2: closing the window on the last page wrote the empty village over the last living one.
#[test]
fn ein_leeres_dorf_ersetzt_kein_lebendes() {
    let mut w = dorf(7, 5);
    assert!(!ausgestorben(&w));
    w.leute.clear();
    assert!(ausgestorben(&w));
    for warum in ALLE {
        assert_eq!(Tisch { leer: ausgestorben(&w), ..EIGENES }.wohin(warum), None, "{warum:?}");
    }
}
/// 4, our part: what is left after a step that broke off does not go onto the shelf, neither over the village itself nor beside it.
#[test]
fn ein_halber_schritt_wird_nicht_gesichert() {
    for warum in ALLE {
        assert_eq!(Tisch { zerbrochen: true, ..EIGENES }.wohin(warum), None, "{warum:?}");
    }
}
/// 3: whoever asks to save hears that it failed, and why, every time. What lay there before still does.
#[test]
fn ein_gesperrter_ordner_meldet_sich_jedes_mal() {
    let (r, a) = Regal::neu("gesperrt");
    a.sichere(0, &dorf(7, 5), "", None).unwrap();
    r.sperre(true);
    for _ in 0..2 {
        assert_eq!(a.sichere(0, &dorf(7, 6), "", None), Err(Fehler::Verboten));
        assert_eq!(a.sichere(2, &dorf(7, 6), "", None), Err(Fehler::Verboten));
    }
    assert_eq!(liegt(&a, 0), Some((7, 5)));
    assert_eq!(a.raeume_tisch(), Err(Fehler::Verboten));
    r.sperre(false);
    a.sichere(0, &dorf(7, 6), "", None).unwrap();
    assert_eq!(liegt(&a, 0), Some((7, 6)));
}
/// The save of every day, cut off at any step: yesterday or today lies there, whole.
#[test]
fn stromausfall_beim_sichern() {
    for strom in 0.. {
        let (r, a) = Regal::neu("strom");
        a.sichere(0, &dorf(7, 5), "", None).unwrap();
        a.strom.store(strom, Relaxed);
        let gut = a.sichere(0, &dorf(7, 6), "", None).is_ok();
        assert!(matches!(liegt(&a, 0), Some((7, 5 | 6))), "nach {strom} Schritten");
        let fertig = gut && a.strom.load(Relaxed) > 0;
        drop(a);
        r.frisch().raeume_auf().unwrap();
        assert!(matches!(liegt(&r.frisch(), 0), Some((7, 5 | 6))), "nach {strom} Schritten");
        if fertig {
            break;
        }
    }
}
/// 5: a torn note made a whole village look torn, and a single click wrote over it.
#[test]
fn ein_zerrissener_zettel_gibt_kein_dorf_frei() {
    let (r, a) = Regal::neu("zettel");
    a.sichere(1, &dorf(8, 9), "1 2 3", None).unwrap();
    let ganz = fs::read_to_string(a.zettel(1)).unwrap();
    drop(a);
    for text in ["", "Auenwacht\nhof", &ganz[..ganz.len() / 2], &ganz.replace(' ', "0 "), "Fremdes\nweiler\n3\n1\n\n3\n4\n8"] {
        fs::write(r.frisch().zettel(1), text).unwrap();
        let a = r.frisch();
        let k = a.kopf(1).expect("das Dorf ist ganz");
        assert_eq!((k.kennung, k.tag), (8, 9));
        assert!(matches!(a.fremd(1, &dorf(7, 5)), Some(Fremd::Dorf(k)) if k.kennung == 8));
        assert_eq!(fs::read_to_string(a.zettel(1)).unwrap().lines().count(), 12, "der Zettel ist neu geschrieben");
    }
    // And where the village itself is torn nobody can say whose it was.
    let a = r.frisch();
    fs::write(a.pfad(1), "{").unwrap();
    assert!(matches!(r.frisch().fremd(1, &dorf(7, 5)), Some(Fremd::Unlesbar)));
    // One's own earlier day needs no question, a later one does.
    a.sichere(2, &dorf(7, 5), "", None).unwrap();
    assert!(a.fremd(2, &dorf(7, 6)).is_none() && a.fremd(2, &dorf(7, 4)).is_some() && a.fremd(3, &dorf(7, 4)).is_none());
}
/// 5: where the save itself failed the note of the old one stays.
#[test]
fn ein_misslungenes_sichern_laesst_den_zettel_in_ruhe() {
    let (_r, a) = Regal::neu("ruhe");
    a.sichere(1, &dorf(8, 9), "", None).unwrap();
    for strom in 0..2 {
        a.strom.store(strom, Relaxed);
        assert!(a.sichere(1, &dorf(7, 5), "", None).is_err());
        a.strom.store(i32::MAX, Relaxed);
        assert_eq!(a.kopf(1).map(|k| (k.kennung, k.tag)), Some((8, 9)));
    }
}
/// 6: A before, B running, both in the same valley. Fetching A from the title threw B away.
#[test]
fn das_dorf_davor_verdraengt_keinen_nachbarn_im_selben_tal() {
    let (_r, a) = Regal::neu("nachbar");
    a.sichere(0, &dorf(1, 9), "", None).unwrap();
    a.raeume_tisch().unwrap();
    a.sichere(0, &dorf(2, 4), "", None).unwrap();
    assert_eq!((liegt(&a, 0), liegt(&a, 4)), (Some((2, 4)), Some((1, 9))));
    let w = a.lies(4).unwrap();
    a.hole_an_den_tisch(4, &w).unwrap();
    assert_eq!((liegt(&a, 0), liegt(&a, 4)), (Some((1, 9)), Some((2, 4))));
    // And back again.
    let w = a.lies(4).unwrap();
    a.hole_an_den_tisch(4, &w).unwrap();
    assert_eq!((liegt(&a, 0), liegt(&a, 4)), (Some((2, 4)), Some((1, 9))));
}
/// The same for villages from before they had numbers.
#[test]
fn auch_ohne_kennung_geht_keines_verloren() {
    let (_r, a) = Regal::neu("alt");
    a.sichere(4, &dorf(0, 9), "", None).unwrap();
    a.sichere(0, &dorf(0, 14), "", None).unwrap();
    a.sichere(0, &dorf(0, 15), "", None).unwrap();
    assert_eq!((liegt(&a, 0), liegt(&a, 4)), (Some((0, 15)), Some((0, 9))), "der neue Tag verdrängt das Dorf davor nicht");
    let w = a.lies(4).unwrap();
    a.hole_an_den_tisch(4, &w).unwrap();
    assert_eq!((liegt(&a, 0), liegt(&a, 4)), (Some((0, 9)), Some((0, 15))));
}
/// 7: cut the current at any step of the exchange. Both villages lie in files, and the next start finds both.
#[test]
fn stromausfall_beim_tausch() {
    let mut proben = 0;
    for strom in 0.. {
        let (r, a) = Regal::neu("tausch");
        a.sichere(4, &dorf(1, 9), "", None).unwrap();
        a.sichere(0, &dorf(2, 4), "", None).unwrap();
        let w = a.lies(4).unwrap();
        a.strom.store(strom, Relaxed);
        let gut = a.hole_an_den_tisch(4, &w).is_ok();
        let fertig = gut && a.strom.load(Relaxed) > 0;
        let da = r.alle();
        assert!(da.contains(&(1, 9)) && da.contains(&(2, 4)), "nach {strom} Schritten liegen nur noch {da:?} da");
        drop(a);
        let a = r.frisch();
        a.raeume_auf().unwrap();
        let mut da = [liegt(&a, 0), liegt(&a, 4)];
        da.sort_unstable();
        assert_eq!(da, [Some((1, 9)), Some((2, 4))], "nach {strom} Schritten und einem neuen Start");
        assert!(!a.tausch().exists());
        proben += 1;
        if fertig {
            break;
        }
    }
    assert!(proben > 5, "so viele Schritte hat ein Tausch mindestens: {proben}");
}
/// Three villages: whoever fetches the one before must not see it written over by the running one that is put away first.
#[test]
fn wer_geholt_wird_wird_nicht_vorher_verdraengt() {
    let (r, a) = Regal::neu("drei");
    a.sichere(4, &dorf(1, 9), "", None).unwrap();
    a.sichere(0, &dorf(2, 4), "", None).unwrap();
    a.sichere(0, &dorf(3, 2), "", Some(4)).unwrap();
    let w = a.lies(4).unwrap();
    a.hole_an_den_tisch(4, &w).unwrap();
    let mut da = r.alle();
    da.sort_unstable();
    assert_eq!((liegt(&a, 0), liegt(&a, 4), da), (Some((1, 9)), Some((3, 2)), vec![(1, 9), (2, 4), (3, 2)]));
}
/// Back to this morning, or to an earlier day by hand: the village as it stands now goes onto the shelf.
#[test]
fn wer_einen_frueheren_tag_holt_behaelt_den_spaeteren() {
    let (_r, a) = Regal::neu("frueher");
    a.sichere(2, &dorf(7, 5), "", None).unwrap();
    a.sichere(0, &dorf(7, 9), "", None).unwrap();
    assert_eq!(EIGENES.wohin(Anlass::Laden(0)), Some(4));
    let mut heute = dorf(7, 9);
    heute.zeit += 200.;
    a.sichere(4, &heute, "", None).unwrap();
    assert_eq!(a.lies(4).unwrap().zeit, heute.zeit);
    let w = a.lies(2).unwrap();
    a.hole_an_den_tisch(2, &w).unwrap();
    assert_eq!((liegt(&a, 0), liegt(&a, 2), liegt(&a, 4)), (Some((7, 5)), Some((7, 5)), Some((7, 9))));
    // Only looked at: it lies on its own place anyway, and the one before stays.
    let w = a.lies(4).unwrap();
    a.sichere(3, &dorf(8, 3), "", None).unwrap();
    let drei = a.lies(3).unwrap();
    a.hole_an_den_tisch(3, &drei).unwrap();
    assert_eq!((liegt(&a, 0), liegt(&a, 4)), (Some((8, 3)), Some((7, w.tag()))));
}
/// 8, our part: what cannot be read moves aside as it is, and "Weiterspielen" takes the next.
#[test]
fn unlesbares_bleibt_wie_es_ist() {
    let (r, a) = Regal::neu("unlesbar");
    a.sichere(4, &dorf(1, 9), "", None).unwrap();
    fs::write(a.pfad(0), "von morgen").unwrap();
    // Both may be written within one tick of the clock.
    fs::File::open(a.pfad(0)).unwrap().set_modified(SystemTime::now() + std::time::Duration::from_secs(5)).unwrap();
    drop(a);
    let a = r.frisch();
    let i = a.zuletzt_gespielt().into_iter().find(|&i| a.lies(i).is_ok()).unwrap();
    assert_eq!((i, a.zuletzt_gespielt()[0]), (4, 0));
    let w = a.lies(i).unwrap();
    a.hole_an_den_tisch(i, &w).unwrap();
    assert_eq!((liegt(&a, 0), a.belegt()), (Some((1, 9)), vec![0, 5]));
    assert_eq!(fs::read_to_string(a.pfad(5)).unwrap(), "von morgen");
    // The same when it lies where the running one wants to go.
    fs::rename(a.pfad(5), a.pfad(4)).unwrap();
    a.raeume_tisch().unwrap();
    assert_eq!((liegt(&a, 4), fs::read_to_string(a.pfad(5)).unwrap()), (Some((1, 9)), "von morgen".into()));
}
/// A village where nobody has built anything takes no place from another.
#[test]
fn ein_unberuehrtes_dorf_geht_nicht_aufs_brett() {
    let (_r, a) = Regal::neu("leer");
    a.sichere(4, &dorf(1, 9), "", None).unwrap();
    a.sichere(0, &dorf(2, 0), "", None).unwrap();
    a.raeume_tisch().unwrap();
    assert_eq!(liegt(&a, 4), Some((1, 9)));
}
/// Saves of the older games have a shorter note. It is written anew, and the camera finds its place again.
#[test]
fn alte_zettel_gelten_weiter() {
    let (r, a) = Regal::neu("altzettel");
    fs::write(a.pfad(2), dorf(0, 6).speichern()).unwrap();
    fs::write(a.zettel(2), "Igelbach\nweiler\n9\n1\n4 5 0.5 40 0.6\n3\n6\n0").unwrap();
    let k = r.frisch().kopf(2).unwrap();
    assert_eq!((k.tag, k.blick.as_str()), (6, "4 5 0.5 40 0.6"));
}

#[test]
fn zwei_spiele_teilen_sich_keinen_schreibplatz() {
    let (r, a) = Regal::neu("zugleich");
    let b = r.frisch();
    a.sichere(0, &dorf(7, 5), "", None).unwrap();
    let gestern = fs::read(a.pfad(0)).unwrap();
    fs::remove_file(a.zettel(0)).unwrap();
    assert_eq!(b.kopf(0).unwrap().kennung, 7);
    assert!(!b.zettel(0).exists());
    assert_eq!(b.raeume_auf(), Err(Fehler::Besetzt));
    assert_eq!(b.raeume_tisch(), Err(Fehler::Besetzt));
    assert_eq!(b.sichere(0, &dorf(8, 6), "", None), Err(Fehler::Besetzt));
    assert_eq!(b.sichere(1, &dorf(8, 6), "", None), Err(Fehler::Besetzt));
    assert!(fs::read(b.pfad(0)).unwrap() == gestern && !b.gibt_es(1));
    drop(a);
    b.sichere(0, &dorf(8, 6), "", None).unwrap();
    assert_eq!((liegt(&b, 0), liegt(&b, 4)), (Some((8, 6)), Some((7, 5))));
}

#[test]
fn auch_fremde_und_zerstoerte_tauschdateien_geben_den_tisch_frei() {
    for text in [b"\xff\xfe".as_slice(), b"{", br#"{"fassung":200,"rang":"Kaiserpfalz"}"#] {
        let (r, a) = Regal::neu("fremd");
        fs::write(a.tausch(), text).unwrap();
        a.raeume_auf().unwrap();
        assert!(!a.tausch().exists());
        a.sichere(0, &dorf(7, 5), "", None).unwrap();
        assert_eq!(liegt(&a, 0), Some((7, 5)));
        assert_eq!(fs::read(a.pfad(5)).unwrap(), text);
        drop(a);
        r.frisch().raeume_auf().unwrap();
    }
}

#[test]
fn ein_neuerer_stand_bleibt_beim_sichern_unangetastet() {
    let (_r, a) = Regal::neu("neuer");
    let mut neu: serde_json::Value = serde_json::from_str(&dorf(7, 5).speichern()).unwrap();
    neu["fassung"] = 200.into();
    neu["rang"] = "Kaiserpfalz".into();
    let text = neu.to_string();
    fs::write(a.pfad(0), &text).unwrap();
    assert!(a.lies(0).err().unwrap().contains("neueren Fassung"));
    a.sichere(0, &dorf(7, 6), "", None).unwrap();
    assert_eq!(liegt(&a, 0), Some((7, 6)));
    assert!(fs::read_to_string(a.pfad(5)).unwrap() == text);
}

#[test]
fn volle_platte_mitten_im_schreiben() {
    let (_r, a) = Regal::neu("voll");
    a.sichere(1, &dorf(7, 5), "", None).unwrap();
    let gestern = fs::read(a.pfad(1)).unwrap();
    let neu = a.pfad(1).with_extension("json.neu");
    // Even a leftover hard link may not truncate the save.
    fs::hard_link(a.pfad(1), &neu).unwrap();
    let fehler = schreibe_mit(
        &a.pfad(1),
        gestern.len(),
        |f| {
            f.write_all(&gestern[..gestern.len() / 2])?;
            Err(ErrorKind::StorageFull.into())
        },
        |tu| tu(),
    );
    assert_eq!(fehler.map_err(Fehler::from), Err(Fehler::Voll));
    assert!(!neu.exists() && fs::read(a.pfad(1)).unwrap() == gestern);
}

#[test]
fn eine_halbe_neben_datei_bleibt_beim_neustart_aussen_vor() {
    let (r, a) = Regal::neu("abbruch");
    a.sichere(0, &dorf(7, 5), "", None).unwrap();
    let heute = dorf(7, 6).speichern();
    let neu = a.tausch().with_extension("json.neu");
    fs::write(&neu, &heute.as_bytes()[..heute.len() / 2]).unwrap();
    drop(a);
    let b = r.frisch();
    b.raeume_auf().unwrap();
    assert_eq!(liegt(&b, 0), Some((7, 5)));
    b.sichere(0, &dorf(7, 6), "", None).unwrap();
    assert!(!neu.exists());
    assert_eq!(liegt(&b, 0), Some((7, 6)));
}

#[test]
fn auch_nach_einem_abbruch_bleibt_das_noch_zu_ladende_dorf_erhalten() {
    let (r, a) = Regal::neu("dreitausch");
    a.sichere(4, &dorf(1, 9), "", None).unwrap();
    a.sichere(0, &dorf(2, 4), "", None).unwrap();
    // Saving village 3 before fetching village 1: the exchange is durable, the first move still to come.
    fs::write(a.tausch(), dorf(3, 2).speichern()).unwrap();
    drop(a);
    let b = r.frisch();
    b.raeume_auf().unwrap();
    assert_eq!((liegt(&b, 0), liegt(&b, 4), liegt(&b, 5)), (Some((3, 2)), Some((1, 9)), Some((2, 4))));
    assert!(!b.tausch().exists());
}

#[test]
fn bei_zerrissenem_stand_findet_weiter_den_letzten_tag() {
    let (r, a) = Regal::neu("gestern");
    for tag in 5..=7 {
        a.sichere(0, &dorf(7, tag), &tag.to_string(), None).unwrap();
    }
    assert_eq!(a.belegt(), vec![0]);
    assert_eq!(a.zuletzt_gespielt(), vec![0, GESTERN]);
    fs::write(a.pfad(0), b"{").unwrap();
    drop(a);
    let b = r.frisch();
    b.raeume_auf().unwrap();
    let (i, w) = b.zuletzt_gespielt().into_iter().find_map(|i| Some((i, b.lies(i).ok()?))).unwrap();
    assert_eq!((i, w.kennung, w.tag()), (GESTERN, 7, 6));
    b.hole_an_den_tisch(i, &w).unwrap();
    assert_eq!(liegt(&b, 0), Some((7, 6)));
    assert_eq!(b.kopf(0).unwrap().blick, "6");
    assert_eq!(fs::read(b.pfad(5)).unwrap(), b"{");
    assert_eq!(b.belegt(), vec![0, 5]);
}

#[test]
fn ein_zettel_aus_der_zukunft_bestaetigt_keinen_unlesbaren_stand() {
    let (_r, a) = Regal::neu("neuerzettel");
    let w = dorf(7, 5);
    fs::write(a.pfad(0), br#"{"fassung":200,"rang":"Kaiserpfalz"}"#).unwrap();
    let zettel = Kopf::von(&w, "").zettel(stempel(&a.pfad(0)).unwrap());
    for version in ["1404", "1404/200"] {
        fs::write(a.zettel(0), zettel.replace(&fassung(), version)).unwrap();
        assert!(Kopf::lies(&fs::read_to_string(a.zettel(0)).unwrap(), stempel(&a.pfad(0)).unwrap()).is_none());
    }
    a.sichere(0, &dorf(7, 6), "", None).unwrap();
    assert!(a.lies(5).err().unwrap().contains("neueren Fassung"));
}

#[test]
fn auch_lesbarer_unsinn_ersetzt_keinen_guten_stand() {
    let (_r, a) = Regal::neu("unsinn");
    let mut w = dorf(7, 5);
    a.sichere(0, &w, "", None).unwrap();
    w.leute[1].id = w.leute[0].id;
    assert_eq!(a.sichere(0, &w, "", None), Err(Fehler::Anders));
    assert_eq!(liegt(&a, 0), Some((7, 5)));
    assert!(!a.tausch().exists());
}

#[test]
fn das_laden_merkt_den_kopf_auch_ohne_zettel() {
    let (_r, a) = Regal::neu("kopf");
    fs::write(a.pfad(0), dorf(1, 6).speichern()).unwrap();
    let w = a.lies(0).unwrap();
    let k = Kopf::von(&w, "");
    assert_eq!(a.gemerkt()[&0].1.as_ref(), Some(&k));
    assert_eq!(Kopf::lies(&fs::read_to_string(a.zettel(0)).unwrap(), stempel(&a.pfad(0)).unwrap()), Some(k));
}

#[test]
fn ein_neuer_tag_liest_keine_fremden_doerfer() {
    let (_r, a) = Regal::neu("fremde");
    a.sichere(0, &dorf(7, 5), "", None).unwrap();
    fs::write(a.pfad(1), dorf(8, 3).speichern()).unwrap();
    a.sichere(0, &dorf(7, 6), "", None).unwrap();
    assert!(!a.gemerkt().contains_key(&1));
}

#[test]
fn der_naechste_tag_im_grossen_land_bleibt_gleich() {
    let (_r, a) = Regal::neu("morgen");
    let mut w = crate::frisches_land(5001, true, true);
    for _ in 0..250 {
        w.schritt();
    }
    a.sichere(0, &w, "", None).unwrap();
    let mut geladen = a.lies(0).unwrap();
    assert!(w.speichern() == geladen.speichern(), "das Laden hat das Lager verändert");
    let bis = w.zeit + regeln::TAG as f64;
    while w.zeit < bis {
        w.schritt();
        geladen.schritt();
    }
    assert!(w.speichern() == geladen.speichern(), "nach einem Tag unterscheiden sich die Dörfer");
}

#[test]
fn gleich_grosse_doerfer_mit_gleichem_datum_bleiben_beim_tausch_erhalten() {
    let (_r, a) = Regal::neu("gleich");
    a.sichere(4, &dorf(1, 5), "", None).unwrap();
    a.sichere(0, &dorf(2, 5), "", None).unwrap();
    for i in [0, 4] {
        fs::File::open(a.pfad(i)).unwrap().set_modified(UNIX_EPOCH + std::time::Duration::from_secs(60)).unwrap();
    }
    assert_eq!(stempel(&a.pfad(0)), stempel(&a.pfad(4)));
    let w = a.lies(4).unwrap();
    a.hole_an_den_tisch(4, &w).unwrap();
    assert_eq!((a.kopf(0).unwrap().kennung, a.kopf(4).unwrap().kennung), (1, 2));
    assert_eq!((liegt(&a, 0), liegt(&a, 4)), (Some((1, 5)), Some((2, 5))));
}

#[test]
fn auch_auf_einem_laufwerk_ohne_dateisperren_kann_man_sichern() {
    let (_r, a) = Regal::neu("ohnesperre");
    assert!(matches!(a.schreibrecht_mit(|_| Err(fs::TryLockError::WouldBlock)), Err(Fehler::Besetzt)));
    drop(a.schreibrecht_mit(|_| Err(fs::TryLockError::Error(ErrorKind::Unsupported.into()))).unwrap());
    a.sichere(0, &dorf(7, 5), "", None).unwrap();
    assert_eq!(liegt(&a, 0), Some((7, 5)));
}

#[test]
#[cfg(unix)]
fn nach_dem_umbenennen_ist_der_stand_auch_ohne_ordnersync_gesichert() {
    let (_r, a) = Regal::neu("ordnersync");
    // The file write and rename succeed, then even the directory sync and the note fail.
    a.strom.store(2, Relaxed);
    a.sichere(1, &dorf(7, 5), "", None).unwrap();
    assert!(a.strom.load(Relaxed) < 0);
    a.strom.store(i32::MAX, Relaxed);
    assert_eq!(liegt(&a, 1), Some((7, 5)));
}

#[test]
fn zehn_doerfer_im_selben_tal_bleiben_erreichbar() {
    let (r, a) = Regal::neu("zehn");
    for id in 1..=10 {
        a.raeume_tisch().unwrap();
        for tag in [1, 2] {
            a.sichere(0, &dorf(id, tag), "", None).unwrap();
        }
    }
    drop(a);
    let b = r.frisch();
    let liste = b.doerfer();
    assert_eq!(liste.len(), 10);
    for id in 1..=10 {
        let d = liste.iter().find(|d| d.kopf.as_ref().unwrap().kennung == id).unwrap();
        assert_eq!(liegt(&b, d.platz), Some((id, 2)));
        assert_eq!(d.frueher.len(), 1);
        assert_eq!(liegt(&b, d.frueher[0]), Some((id, 1)));
    }
}

#[test]
fn die_volle_alte_ablage_hat_platz_fuer_alle_und_den_tausch() {
    let (r, a) = Regal::neu("vollstaendig");
    // All numbered files come from the old version, plus two independent villages.
    for i in (0..100).chain([GESTERN]) {
        let w = dorf(i as u64 + 1, 2);
        fs::write(a.pfad(i), w.speichern()).unwrap();
        a.beschrifte(i, &Kopf::von(&w, ""));
    }
    fs::write(a.tausch(), dorf(101, 4).speichern()).unwrap();
    drop(a);
    let b = r.frisch();
    b.raeume_auf().unwrap();
    let liste = b.doerfer();
    assert_eq!(liste.len(), 102);
    for i in (0..101).chain([GESTERN]) {
        assert!(liste.iter().any(|d| d.kopf.as_ref().is_some_and(|k| k.kennung == i as u64 + 1)), "Platz {i}");
    }
    assert!(b.gibt_es(100));
}

#[test]
fn die_liste_liest_nur_die_zettel_und_zeigt_das_neueste_dorf_zuerst() {
    let (r, a) = Regal::neu("nurzettel");
    // Each world is a single byte. Only the notes can supply the names.
    for i in 1..=30 {
        fs::write(a.pfad(i), b"{").unwrap();
        fs::File::open(a.pfad(i)).unwrap().set_modified(UNIX_EPOCH + std::time::Duration::from_secs(i as u64)).unwrap();
        a.beschrifte(i, &Kopf::von(&dorf(i as u64, 1), ""));
    }
    drop(a);
    let b = r.frisch();
    let liste = b.doerfer();
    assert_eq!(liste.iter().map(|d| d.kopf.as_ref().unwrap().kennung).collect::<Vec<_>>(), (1..=30).rev().collect::<Vec<_>>());
    assert!(!b.prueft.load(Relaxed));
}

#[test]
fn loeschen_nimmt_nur_dieses_dorf_mit_all_seinen_staenden() {
    let (r, a) = Regal::neu("loeschen");
    for (i, id, tag) in [(0, 1, 1), (0, 1, 2), (1, 1, 3), (2, 2, 2), (4, 1, 4), (86, 1, 5)] {
        a.sichere(i, &dorf(id, tag), "", None).unwrap();
    }
    let mut anderes_tal = dorf(1, 2);
    anderes_tal.saat += 1;
    a.sichere(6, &anderes_tal, "", None).unwrap();
    fs::write(a.pfad(3), b"fremd").unwrap();
    assert!(a.kopf(3).is_none());
    let id = a.kopf(0).unwrap().dorf();
    a.lege_foto_ab(id, b"foto");
    assert!(a.foto(id).exists());
    let vorher = a.doerfer();
    assert_eq!(vorher.len(), 4);
    assert_eq!(vorher.iter().find(|d| d.kopf.as_ref().is_some_and(|k| k.dorf() == id)).unwrap().frueher.len(), 4);
    assert_eq!(r.frisch().loesche(id), Err(Fehler::Besetzt));
    a.loesche(id).unwrap();
    assert_eq!(a.belegt(), vec![2, 3, 6]);
    assert!(!a.gibt_es(GESTERN) && !a.foto(id).exists());
    assert_eq!(fs::read(a.pfad(3)).unwrap(), b"fremd");
    assert_eq!(liegt(&a, 2), Some((2, 2)));
    assert_eq!(a.kopf(6).unwrap().saat, anderes_tal.saat);
}

#[test]
fn stromausfall_beim_wechsel_mit_vollem_brett() {
    for strom in 0.. {
        let (r, a) = Regal::neu("wechselvoll");
        for (i, id) in [(0, 1), (4, 2), (5, 3), (6, 4)] {
            a.sichere(i, &dorf(id, 3), "", None).unwrap();
        }
        let w = a.lies(6).unwrap();
        a.strom.store(strom, Relaxed);
        let gut = a.hole_an_den_tisch(6, &w).is_ok();
        let fertig = gut && a.strom.load(Relaxed) > 0;
        drop(a);
        for neustart in [false, true] {
            if neustart {
                r.frisch().raeume_auf().unwrap();
            }
            let da = r.alle();
            for id in 1..=4 {
                assert!(da.contains(&(id, 3)), "Strom {strom}, Neustart {neustart}: {da:?}");
            }
        }
        if fertig {
            break;
        }
    }
}

#[test]
fn ein_fremder_oder_zerrissener_stand_bleibt_auch_von_hand_erhalten() {
    let (r, a) = Regal::neu("fremdvonhand");
    fs::write(a.pfad(1), b"zerrissen").unwrap();
    a.sichere(1, &dorf(1, 3), "", None).unwrap();
    a.sichere(1, &dorf(2, 2), "", None).unwrap();
    a.sichere(1, &dorf(2, 1), "", None).unwrap();
    assert_eq!(fs::read(a.pfad(5)).unwrap(), b"zerrissen");
    let da = r.alle();
    assert!(da.contains(&(1, 3)) && da.contains(&(2, 2)) && da.contains(&(2, 1)));
}

#[test]
fn stromausfall_beim_gruenden_schont_auch_das_dorf_davor() {
    for strom in 0.. {
        let (r, a) = Regal::neu("gruenden");
        a.sichere(4, &dorf(1, 2), "", None).unwrap();
        a.sichere(0, &dorf(2, 3), "", None).unwrap();
        a.strom.store(strom, Relaxed);
        let gut = a.raeume_tisch().and_then(|_| a.sichere(0, &dorf(3, 1), "", None)).is_ok();
        let fertig = gut && a.strom.load(Relaxed) > 0;
        drop(a);
        for neustart in [false, true] {
            if neustart {
                r.frisch().raeume_auf().unwrap();
            }
            let da = r.alle();
            assert!(da.contains(&(1, 2)) && da.contains(&(2, 3)) && (!gut || da.contains(&(3, 1))), "Strom {strom}, Neustart {neustart}: {da:?}");
        }
        if fertig {
            break;
        }
    }
}

#[test]
fn ein_passender_zettel_allein_erlaubt_kein_loeschen() {
    let (_r, a) = Regal::neu("loeschschutz");
    a.sichere(0, &dorf(9, 2), "", None).unwrap();
    let k = a.kopf(0).unwrap();
    fs::write(a.pfad(3), b"fremd").unwrap();
    a.beschrifte(3, &k);
    a.loesche(k.dorf()).unwrap();
    assert!(!a.gibt_es(0));
    assert_eq!(fs::read(a.pfad(3)).unwrap(), b"fremd");
    assert!(a.kopf(3).is_none());
}
