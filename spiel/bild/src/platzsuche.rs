//! Looking for room takes up to a fifth of a second. It happens beside the game, on a copy of the
//! village, and the answer only changes with the houses and the borders.
use crate::{empfohlen, felder, passend, setze_hin};
use regeln::{Art, Ort, Welt, abstand};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frage {
    /// Where an annexe can lean.
    An(Art),
    /// Where it would do well.
    Gut(Art),
    /// Where any other house stands well, if nothing speaks for one place in particular.
    Passt(Art),
    /// Any one place for a house that stands alone.
    Haus(Art),
    /// What has to go so that the church fits.
    ImWeg,
}
pub type Orte = Vec<(Ort, f32)>;
fn antwort(welt: &Welt, f: Frage) -> Orte {
    match f {
        Frage::An(a) => {
            let nah = welt.anbauplaetze(a);
            // A place a little further off is better than one in the middle of the main street.
            if welt.nimmt_auf(a) && nah.iter().all(|p| welt.auf_dem_hauptweg(a, p.0, p.1)) {
                let fern = ferne(welt, a);
                if nah.is_empty() || !fern.is_empty() { fern } else { nah }
            } else {
                welt.neben_dem_hauptweg(a, nah)
            }
        }
        Frage::Gut(Art::Acker) => felder(welt),
        Frage::Gut(Art::Weinberg) => welt.weinberge(),
        Frage::ImWeg => welt.kirche_im_weg().map_or(vec![], |x| x.0.iter().filter_map(|&i| welt.bau(i)).map(|b| (b.ort, 0.)).collect()),
        Frage::Gut(a) => empfohlen(welt, a),
        Frage::Passt(a) => passend(welt, a),
        Frage::Haus(a) => {
            // Around the castle first, then on the land that came later.
            let kreis = |m: Ort, n: usize| (0..n).map(|k| (k as f32 * 2.399, (k as f32).sqrt() * 1.4)).map(move |(w, l)| [m[0] + l * w.sin(), m[1] + l * w.cos()]);
            let land = welt.land.gebiete.iter().filter(|g| g.eigen).flat_map(|g| kreis(g.mitte, 1400));
            let passt = kreis(welt.bauten[0].tuer(), 3000).chain(land).map(|o| setze_hin(welt, a, o, &[])).filter(|h| h.2).map(|h| (h.0, h.1));
            let mut erste = None;
            let frei = passt.into_iter().find(|p| {
                erste.get_or_insert(*p);
                !welt.auf_dem_hauptweg(a, p.0, p.1)
            });
            frei.or(erste).into_iter().collect()
        }
    }
}
/// Beside its house there is no room for a workshop: then the nearest places from there.
fn ferne(welt: &Welt, a: Art) -> Orte {
    let mut gut: Orte = vec![];
    for b in welt.bauten.iter().filter(|b| a.plan().an.contains(&b.art) && b.fertig() && !b.abriss()) {
        for k in 0..900 {
            let (w, l) = (k as f32 * 2.399, 5. + (k as f32).sqrt() * 1.8);
            let o = [b.ort[0] + l * w.sin(), b.ort[1] + l * w.cos()];
            if gut.iter().any(|g| abstand(g.0, o) < 9.) {
                continue;
            }
            let h = setze_hin(welt, a, o, &[]);
            if h.2 && !welt.auf_dem_hauptweg(a, h.0, h.1) {
                gut.push((h.0, h.1));
                if gut.len() == 3 {
                    return gut;
                }
            }
        }
    }
    gut
}
struct Suche {
    /// The copy everybody searches in until the houses change.
    welt: Option<(u64, Arc<Welt>)>,
    weiss: HashMap<Frage, (u64, Rc<Orte>)>,
    offen: HashMap<Frage, u64>,
    /// So many answers still come for the village before. They come in the order of the questions, so they are the next ones.
    verwaist: usize,
    hin: Sender<(Frage, u64, Arc<Welt>)>,
    her: Receiver<(Frage, u64, Orte)>,
}
thread_local! {
    // Never dropped: the searcher must not wake up while the game is being unloaded.
    static SUCHE: std::mem::ManuallyDrop<RefCell<Suche>> = std::mem::ManuallyDrop::new(RefCell::new(Suche::neu()));
    static SOFORT: Cell<bool> = const { Cell::new(false) };
    /// Counts the villages on the table.
    static PARTIE: Cell<u64> = const { Cell::new(0) };
}
impl Suche {
    fn neu() -> Self {
        let (hin, auftrag) = channel::<(Frage, u64, Arc<Welt>)>();
        let (fund, her) = channel();
        std::thread::spawn(move || {
            sofort(true);
            for (f, stand, welt) in auftrag {
                if fund.send((f, stand, antwort(&welt, f))).is_err() {
                    break;
                }
            }
        });
        Self { welt: None, weiss: HashMap::new(), offen: HashMap::new(), verwaist: 0, hin, her }
    }
    fn nimm(&mut self, (f, stand, l): (Frage, u64, Orte)) {
        if self.verwaist > 0 {
            self.verwaist -= 1;
            return;
        }
        self.offen.remove(&f);
        self.weiss.insert(f, (stand, Rc::new(l)));
    }
}
/// Another village is on the table: nothing found for the last one holds, nor what is still being looked for.
pub fn neues_dorf() {
    PARTIE.set(PARTIE.get() + 1);
    SUCHE.with(|s| {
        let s = &mut *s.borrow_mut();
        s.verwaist += s.offen.len();
        s.offen.clear();
        s.weiss.clear();
        s.welt = None;
    });
}
/// In tests and in the searcher itself the answer is worked out on the spot.
pub fn sofort(ja: bool) {
    SOFORT.set(ja);
}
pub(crate) fn baustand(welt: &Welt) -> u64 {
    crate::tafel::stempel(|h| {
        use std::hash::Hash;
        (PARTIE.get(), welt.saat, welt.offen, welt.kenner, welt.rang).hash(h);
        let lage = |b: &regeln::Bau| (b.art as u32, [b.ort[0], b.ort[1], b.dreh].map(f32::to_bits));
        welt.bauten.iter().for_each(|b| (b.id, lage(b), b.fertig(), b.weicht(), b.abriss() || welt.wird_abgerissen(b.id)).hash(h));
        welt.land.gebiete.iter().for_each(|g| g.eigen.hash(h));
    })
}
pub(crate) fn stempel(welt: &Welt) -> u64 {
    crate::tafel::stempel(|h| {
        use std::hash::Hash;
        baustand(welt).hash(h);
        crate::rat::ueberlauf(welt).map(|b| b.id).hash(h);
    })
}
/// The lit places for this house: where it does best, else where it stands well. No house comes without them.
pub fn leuchtet(welt: &Welt, a: Art) -> Option<(Rc<Orte>, u64)> {
    if a.anbau() && a != Art::Acker {
        return frisch(welt, Frage::An(a));
    }
    let gut = frisch(welt, Frage::Gut(a))?;
    if gut.0.is_empty() && !matches!(a, Art::Acker | Art::Weinberg) { frisch(welt, Frage::Passt(a)) } else { Some(gut) }
}
/// The latest answer, and whether it still holds.
fn frag(welt: &Welt, f: Frage) -> (Option<Rc<Orte>>, u64, bool) {
    let stand = stempel(welt);
    let weiss = |s: &Suche| s.weiss.get(&f).map(|e| (e.1.clone(), e.0 == stand));
    if SOFORT.get() {
        if let Some((l, true)) = SUCHE.with(|s| weiss(&s.borrow())) {
            return (Some(l), stand, true);
        }
        let l = Rc::new(antwort(welt, f));
        SUCHE.with(|s| s.borrow_mut().weiss.insert(f, (stand, l.clone())));
        return (Some(l), stand, true);
    }
    SUCHE.with(|s| {
        let s = &mut *s.borrow_mut();
        while let Ok(fund) = s.her.try_recv() {
            s.nimm(fund);
        }
        let da = weiss(s);
        let frisch = da.as_ref().is_some_and(|d| d.1);
        if !frisch && !s.offen.contains_key(&f) {
            if s.welt.as_ref().is_none_or(|w| w.0 != stand) {
                s.welt = Some((stand, Arc::new(welt.clone())));
            }
            let kopie = s.welt.as_ref().unwrap().1.clone();
            s.offen.insert(f, stand);
            let _ = s.hin.send((f, stand, kopie));
        }
        if s.offen.is_empty() {
            s.welt = None;
        }
        (da.map(|d| d.0), stand, frisch)
    })
}
/// What is known so far, perhaps from before the last house. Nothing yet the first time.
pub fn orte(welt: &Welt, f: Frage) -> Option<Rc<Orte>> {
    frag(welt, f).0
}
/// Only an answer that holds now, with the stamp it holds for.
pub fn frisch(welt: &Welt, f: Frage) -> Option<(Rc<Orte>, u64)> {
    let (l, stand, gilt) = frag(welt, f);
    l.filter(|_| gilt).map(|l| (l, stand))
}
/// Before the game is unloaded: lets the searcher finish.
pub fn ruhe() {
    SUCHE.with(|s| {
        let s = &mut *s.borrow_mut();
        while !s.offen.is_empty() || s.verwaist > 0 {
            match s.her.recv_timeout(Duration::from_secs(3)) {
                Ok(fund) => s.nimm(fund),
                Err(_) => break,
            }
        }
    });
}
/// 14: a place found for one village lit up in the next, and building there failed.
#[test]
fn plaetze_wandern_nicht_ins_naechste_dorf() {
    sofort(false);
    let (w, f) = (Welt::neu(1), Frage::Passt(Art::Lager));
    assert!(orte(&w, f).is_none());
    neues_dorf();
    SUCHE.with(|s| assert_eq!((s.borrow().verwaist, s.borrow().offen.len()), (1, 0)));
    let ab = std::time::Instant::now();
    while frisch(&w, f).is_none() {
        assert!(ab.elapsed() < Duration::from_secs(60), "keine Antwort");
        std::thread::sleep(Duration::from_millis(5));
    }
    SUCHE.with(|s| assert_eq!(s.borrow().verwaist, 0));
    neues_dorf();
    SUCHE.with(|s| assert!(s.borrow().weiss.is_empty()));
}
/// Whatever house one takes in hand, some place lights up for it, and it can stand there.
#[test]
fn jedes_haus_hat_seine_goldenen_plaetze() {
    use Art::*;
    sofort(true);
    for saat in [1, 2, 3] {
        let mut w = Welt::neu(saat);
        w.offen = regeln::wunsch::REIHE.len() - 1;
        w.rang = regeln::wunsch::Rang::Stadt;
        w.taler = 9999;
        for a in [Wohnhaus, Lager, Forsthuette, Uferhaus, Berghuette, Bauernhof, Muehle, Handwerkerhaus, Taverne, Wachturm, Marktplatz, Wohnhaus, Forsthuette, Uferhaus, Lager] {
            let (l, _) = leuchtet(&w, a).unwrap();
            assert!(!l.is_empty(), "Saat {saat}: {} hat keinen Platz", a.name());
            assert!(l.iter().all(|&(o, d)| w.pruefe(a, o, d).is_ok()), "Saat {saat}: {} passt da nicht", a.name());
            // The second one is asked for as well.
            w.stelle_hin(a, l[0].0, l[0].1);
        }
    }
}
/// Nobody is told to build in the main street. Whoever wants to may do so all the same.
#[test]
fn der_hauptweg_bleibt_in_den_vorschlaegen_frei() {
    use regeln::{Befehl, gruendung::Aufbruch};
    sofort(true);
    let mut erlaubt = 0;
    for saat in 0..4 {
        let mut w = if saat % 2 == 0 { Welt::gegruendet(saat, &Aufbruch::vorschlag(saat)) } else { Welt::neu(saat) };
        w.kenner = true;
        for a in [Art::Forsthuette, Art::Wohnhaus, Art::Bauernhof, Art::Uferhaus, Art::Wohnhaus, Art::Lager, Art::Saege, Art::Holzfaeller, Art::Acker] {
            w.hauptweg_neu();
            assert!(!w.hauptstrasse().is_empty(), "Saat {saat}: kein Hauptweg");
            let l = leuchtet(&w, a).unwrap().0;
            assert!(l.iter().all(|p| !w.auf_dem_hauptweg(a, p.0, p.1)), "Saat {saat}: {a:?} auf dem Hauptweg: {l:?}");
            if let Some(&(ort, dreh)) = l.first() {
                w.stelle_hin(a, ort, dreh);
            }
        }
        let mitte: Vec<Ort> = w.hauptstrasse().iter().flatten().copied().collect();
        if let Some((ort, dreh, _)) = mitte.into_iter().map(|o| setze_hin(&w, Art::Wohnhaus, o, &[])).find(|h| h.2) {
            assert!(w.auf_dem_hauptweg(Art::Wohnhaus, ort, dreh));
            w.befehl(Befehl::Bau { art: Art::Wohnhaus, ort, dreh }).unwrap();
            erlaubt += 1;
        }
    }
    assert!(erlaubt > 0, "nirgends darf man auf den Hauptweg bauen");
}
