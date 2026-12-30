//! The news above the little map: three places at most, each stays where it is, and nothing changes under the mouse.
//! A question hangs there until it is answered, danger pushes the rest aside, small things share one strip.
use super::*;
use std::cell::Cell;

/// What may push what aside.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Rang {
    Kram,
    Kunde,
    Frage,
    Gefahr,
    /// Danger that is still going on.
    Jetzt,
}
impl Rang {
    /// How long it hangs. A question waits for its answer.
    fn dauer(self) -> f32 {
        match self {
            Rang::Kram => 9.,
            Rang::Kunde => 14.,
            Rang::Frage | Rang::Jetzt => f32::MAX,
            Rang::Gefahr => 30.,
        }
    }
}
fn rang(w: &Was) -> Rang {
    match w {
        // Nobody is to blame, and nobody has to run.
        Was::Tot(_, regeln::welt::Tod::Alter) => Rang::Kunde,
        Was::Zurueck(..) => Rang::Jetzt,
        // Whoever has read "3 robbers!" wants to know at once that they have gone.
        Was::Umgekehrt(..) => Rang::Gefahr,
        Was::Fehde(_, regeln::fehde::Kunde::Lager(_) | regeln::fehde::Kunde::Sturm | regeln::fehde::Kunde::Besiegt) => Rang::Gefahr,
        Was::Raeuber(_)
        | Was::Leiter(_)
        | Was::Schleicher
        | Was::Feuerschein(_)
        | Was::Verwundet(_)
        | Was::Truhe(_)
        | Was::Beutelraub(..)
        | Was::Brand(_)
        | Was::Verloren(..)
        | Was::Bruch(_)
        | Was::Hofoffen
        | Was::Diebstahl(..)
        | Was::Tot(..)
        | Was::Abschied(_) => Rang::Gefahr,
        Was::Fertig(_)
        | Was::Verkauf(..)
        | Was::Beute(_)
        | Was::Geliefert(..)
        | Was::Ernte(..)
        | Was::Verdorben(..)
        | Was::Gesund(_)
        | Was::Heil(_)
        | Was::Bleibt(_)
        | Was::Umzug(_)
        | Was::Gehalten(_)
        | Was::Abgabe(_)
        | Was::Standgeld(_) => Rang::Kram,
        _ => Rang::Kunde,
    }
}
/// The same small thing again only counts on.
fn dazu(alt: &mut Was, neu: &Was) -> bool {
    match (alt, neu) {
        (Was::Verkauf(w, n, t), Was::Verkauf(w2, n2, t2)) | (Was::Geliefert(w, n, t), Was::Geliefert(w2, n2, t2)) if w == w2 => (*n, *t) = (*n + n2, *t + t2),
        (Was::Standgeld(n), Was::Standgeld(n2)) | (Was::Abgabe(n), Was::Abgabe(n2)) => *n += n2,
        (Was::Ernte(w, n), Was::Ernte(w2, n2)) | (Was::Verdorben(w, n), Was::Verdorben(w2, n2)) if w == w2 => *n += n2,
        (a, b) => return a == b,
    }
    true
}
/// The same bad luck in another house, or the same number once more.
fn reiht(alt: &Was, neu: &Was) -> bool {
    match (alt, neu) {
        (Was::Mangel(a, _), Was::Mangel(b, _)) => a == b,
        _ => {
            alt != neu
                && std::mem::discriminant(alt) == std::mem::discriminant(neu)
                && matches!(neu, Was::Krank(_) | Was::Koffer(_) | Was::Wegzug(_) | Was::Zuzug(..) | Was::Tot(..) | Was::Verwundet(_))
        }
    }
}
struct Zettelchen {
    rang: Rang,
    /// The story of this person, or whoever waits at the gate.
    frage: Option<u32>,
    /// Each slip has its own number, so that one knows whether the same one still hangs there.
    nr: u64,
    /// The news on it, the latest last, and how often.
    was: Vec<(regeln::welt::Meldung, u32)>,
    rest: f32,
    platz: Option<usize>,
}
impl Zettelchen {
    /// Small things wait until the hands are free again.
    fn wartet(&self) -> bool {
        self.rang < Rang::Frage
    }
}
pub struct Aushang {
    plaetze: [Ecke; PLAETZE],
    liste: Ecke,
    offen: Vec<Zettelchen>,
    gelesen: u64,
    /// The place that was clicked: read is read.
    geklickt: Rc<Cell<Option<usize>>>,
    /// Which slip hangs at each place as it was last written, and where.
    haengt: [(u64, Rect2); PLAETZE],
    naechster: u64,
    /// The older news lie open, and how long the mouse has been away from them.
    nachlese: Option<f32>,
    /// The list tells of the people, not of the village.
    leute: bool,
    geblaettert: bool,
}
const PLAETZE: usize = 3;
/// Above the little map, and how high a place is.
const UNTEN: f32 = 284.;
const HOCH: f32 = 68.;
/// The strip never grows longer than this.
const KRAM: usize = 5;
/// A slip with more letters than this takes a second line.
const LANG: usize = 60;
const GATE: u32 = 0;
/// Far above every person and below the dangers.
const WINTER: u32 = u32::MAX - 1000;
/// Dangers that stay as long as they last: a fire in the wood, robbers in the street, robbers with our beer, a thief, a roof in flames.
const WACH: [u32; 5] = [u32::MAX, u32::MAX - 1, u32::MAX - 2, u32::MAX - 3, u32::MAX - 4];

impl Aushang {
    pub fn neu(wurzel: &mut Gd<Control>) -> Self {
        let ecke = |wurzel: &mut Gd<Control>, k: usize| Ecke::neu(wurzel, LayoutPreset::BOTTOM_RIGHT, -12., -UNTEN - k as f32 * HOCH);
        Self {
            plaetze: std::array::from_fn(|k| ecke(wurzel, k)),
            liste: ecke(wurzel, 0),
            offen: vec![],
            gelesen: 0,
            geklickt: Rc::default(),
            haengt: [(0, Rect2::new(Vector2::ZERO, Vector2::ZERO)); PLAETZE],
            naechster: 0,
            nachlese: None,
            leute: false,
            geblaettert: false,
        }
    }
    pub fn vergiss(&mut self, welt: &Welt) {
        self.gelesen = welt.gemeldet;
        self.offen.clear();
        self.nachlese = None;
    }
    /// Everything is written anew; larger letters need higher places.
    pub fn schrift(&mut self) {
        for (k, e) in self.plaetze.iter_mut().chain([&mut self.liste]).enumerate() {
            e.stempel = 0;
            let y = -UNTEN - (k % PLAETZE) as f32 * HOCH * SCHRIFT.get();
            e.knoten.set_offset(Side::TOP, y);
            e.knoten.set_offset(Side::BOTTOM, y);
        }
    }
    /// Behind an open sheet nothing hangs there: it would lie over the buttons. It waits and loses no time.
    pub fn zeigen(&mut self, an: bool, blatt: bool, baut: bool) {
        for (k, e) in self.plaetze.iter_mut().enumerate() {
            e.knoten.set_visible(an && self.nachlese.is_none() && !blatt && self.offen.iter().any(|z| z.platz == Some(k) && !(baut && z.wartet())));
        }
        self.liste.knoten.set_visible(an && self.nachlese.is_some());
    }
    pub fn blaettern(&mut self, leute: bool) {
        (self.leute, self.geblaettert) = (leute, true);
    }
    pub fn nachlesen(&mut self) {
        self.nachlese = if self.nachlese.is_some() { None } else { Some(0.) };
    }
    pub fn zu(&mut self) {
        self.nachlese = None;
    }
    /// Where slips hang.
    pub fn orte(&self) -> impl Iterator<Item = Rect2> {
        self.plaetze.iter().enumerate().filter(|(k, e)| self.haengt[*k].0 != 0 && e.knoten.is_visible_in_tree()).map(|(_, e)| e.knoten.get_global_rect())
    }
    pub fn liest(&self) -> bool {
        self.nachlese.is_some()
    }
    /// Every picture: time runs, but not while the mouse is near or a sheet lies above.
    pub fn takt(&mut self, dt: f32, maus: Vector2, verdeckt: bool, baut: bool) {
        let nah = self.nah(maus);
        if let Some(t) = &mut self.nachlese {
            *t = if self.liste.knoten.get_global_rect().grow(60.).contains_point(maus) { 0. } else { *t + dt };
            if *t > 9. || verdeckt {
                self.nachlese = None;
            }
        }
        if let Some(k) = self.geklickt.take() {
            for z in self.offen.iter_mut().filter(|z| z.platz == Some(k) && z.frage.is_none()) {
                z.rest = 0.6;
            }
        }
        // What has been read goes even while the mouse still lies on it.
        let steht = nah || verdeckt || self.nachlese.is_some();
        let uhr = Time::singleton().get_ticks_msec() as f32 * 0.005;
        for z in self.offen.iter_mut().filter(|z| !(steht || baut && z.wartet()) || z.rest <= 0.6) {
            if z.frage.is_none() {
                z.rest -= dt;
            }
            if let Some(k) = z.platz {
                let puls = if z.rang >= Rang::Gefahr { 1.12 + 0.2 * uhr.sin() } else { 1. };
                self.plaetze[k].knoten.set_modulate(Color::from_rgba(puls, puls, puls, (z.rest / 0.6).clamp(0., 1.)));
            }
        }
    }
    fn nah(&self, maus: Vector2) -> bool {
        self.offen.iter().filter_map(|z| z.platz).any(|k| self.plaetze[k].knoten.is_visible() && self.plaetze[k].knoten.get_global_rect().grow(40.).contains_point(maus))
    }
    fn fragen(welt: &Welt) -> Vec<(u32, regeln::welt::Meldung)> {
        let letzte = |f: &dyn Fn(&Was) -> bool| welt.meldungen.iter().rev().find(|m| f(&m.was)).cloned();
        let mut v = vec![];
        if let Some(x) = welt.vorfall_fragt()
            && let Some(m) = letzte(&|w| matches!(w, Was::Vorfall(s, _) if *s == x.was))
        {
            v.push((x.mensch, m));
        }
        for g in welt.gelegenheiten() {
            v.push((g.mensch, regeln::welt::Meldung { zeit: welt.zeit, was: Was::Frage(g.was, g.namen.clone()), ort: g.ort, nr: 0 }));
        }
        if let Some(m) = letzte(&|w| matches!(w, Was::Bitte(n) if welt.bitten.iter().any(|b| b.stand == Stand::Offen && b.name == *n))) {
            v.push((GATE, m));
        }
        v.extend(botentafel::zettel(welt));
        // What the winter asks, each on its own slip. Something that only could be done waits on the sheet.
        for o in welt.winterlagen().iter().filter(|o| o.wahl.is_none() && regeln::winterlage::anlass(o.lage).drang > regeln::winterlage::Drang::Kann) {
            v.extend(letzte(&|w| *w == Was::Winterlage(o.lage)).map(|m| (WINTER + o.lage as u32, m)));
        }
        let geruecht = welt.getuschel().or(welt.gehoertes()).is_some_and(|g| matches!(g.was, regeln::nacht::Klatsch::Raeuber(..)));
        let da = [
            geruecht && welt.vorhaben.as_ref().is_some_and(|v| v.koepfe > 0),
            welt.banden.iter().any(|b| b.stuermt() && b.herr.is_none()),
            // As soon as they have it on their backs there is nothing lying there any more.
            feuer(welt).any(|b| b.hort.summe() > 0 || b.truhe > 0),
            welt.banden.iter().any(|b| b.dieb && b.gehoert && !b.gefasst && !b.gemeldet) && welt.leute.iter().any(|m| welt.ist_dieb(m)),
            welt.bauten.iter().any(|b| b.brand() > 0.),
        ];
        let art = |k: usize, w: &Was| match k {
            0 => matches!(w, Was::Feuerschein(_)),
            1 => matches!(w, Was::Raeuber(_)),
            2 => matches!(w, Was::Geraubt(..)),
            3 => matches!(w, Was::Schleicher),
            _ => matches!(w, Was::Brand(a) if welt.bauten.iter().any(|b| b.brand() > 0. && b.art == *a)),
        };
        v.extend((0..WACH.len()).filter(|&k| da[k]).filter_map(|k| {
            let mut m = letzte(&|w| art(k, w))?;
            match &mut m.was {
                // As many as are still on their feet: the same number as on the bar over the fight.
                Was::Raeuber(n) => {
                    *n = welt
                        .leute
                        .iter()
                        .filter(|x| x.tot().is_none() && matches!(x.rolle, Rolle::Raeuber(b) if welt.banden.iter().any(|y| y.id == b && y.stuermt())))
                        .count()
                        .max(1) as u16
                }
                // Two fires in the wood are one slip, with all that lies there.
                Was::Geraubt(n, t) => (*n, *t) = feuer(welt).fold((0, 0), |s, b| (s.0 + b.hort.summe(), s.1 + b.truhe.max(0))),
                _ => {}
            }
            Some((WACH[k], m))
        }));
        v
    }
    /// Takes in what is new, lets go of what is old and gives every slip its place.
    pub(super) fn richte(&mut self, w: &Werk, welt: &Welt, maus: Vector2, frei: f32, baut: bool) {
        let nah = self.nah(maus);
        let neu = (welt.gemeldet - self.gelesen).min(welt.meldungen.len() as u64) as usize;
        self.gelesen = welt.gemeldet;
        // An old invitation cannot announce tonight's feast, even if the pointer held it open overnight.
        let aktuell = |m: &regeln::welt::Meldung| !matches!(m.was, Was::Fest) || (m.zeit / regeln::TAG as f64) as u32 == welt.tag();
        self.offen.retain(|z| aktuell(&z.was[0].0));
        for m in welt.meldungen.iter().skip(welt.meldungen.len() - neu).filter(|m| aktuell(m)) {
            if !matches!(
                m.was,
                Was::Herrschaft(_, _, regeln::herrschaft::Kunde::Bote(_) | regeln::herrschaft::Kunde::Forderung(_))
                    | Was::Bitte(_)
                    | Was::Winterlage(_)
                    | Was::Vorfall(..)
                    | Was::Frage(..)
                    | Was::Feuerschein(_)
                    | Was::Raeuber(_)
                    | Was::Geraubt(..)
                    | Was::Schleicher
                    | Was::Brand(_)
            ) && texte::meldung_hier(m, welt).is_some()
                && !nur_bild(&m.was)
                && !gelesen(welt, &m.was)
            {
                self.nimm(m, nah);
            }
        }
        // As long as it goes on one may still go there, unless other news want the place.
        if !self.offen.iter().any(|z| z.platz.is_none()) {
            let laeuft = |w: &Was| match w {
                Was::Fest => welt.feiert().is_some(),
                _ => false,
            };
            for z in self.offen.iter_mut().filter(|z| laeuft(&z.was[0].0.was)) {
                z.rest = z.rest.max(2.);
            }
        }
        let fragen = Self::fragen(welt);
        for (wer, m) in &fragen {
            match self.offen.iter_mut().find(|z| z.frage == Some(*wer)) {
                Some(z) => z.was = vec![(m.clone(), 1)],
                None => self.offen.push(Zettelchen {
                    rang: if WACH.contains(wer) { Rang::Jetzt } else { Rang::Frage },
                    frage: Some(*wer),
                    was: vec![(m.clone(), 1)],
                    rest: f32::MAX,
                    nr: 0,
                    platz: None,
                }),
            }
        }
        // Nobody warns of those who are gone.
        let vorbei = |w: &Was| match w {
            Was::Fehde(_, regeln::fehde::Kunde::Lager(_)) => welt.fehde().is_none_or(|f| f.stand != regeln::fehde::Stand::Lager),
            Was::Fehde(_, regeln::fehde::Kunde::Sturm) => welt.fehde().is_none_or(|f| f.stand != regeln::fehde::Stand::Sturm),
            Was::Leiter(_) => !welt.banden.iter().any(|b| b.zweite && b.stuermt()),
            Was::Raeuber(_) => !welt.banden.iter().any(|b| b.stuermt()),
            Was::Brand(_) => welt.bauten.iter().all(|b| b.brand() <= 0.),
            Was::Schleicher => !welt.leute.iter().any(|m| welt.ist_dieb(m)),
            // Whoever has begun to build it knows.
            Was::Neu(a) => welt.bauten.iter().any(|b| b.art == *a),
            _ => false,
        };
        self.offen.retain(|z| z.rest > 0. && !vorbei(&z.was[0].0.was));
        if !nah {
            self.offen.retain(|z| z.frage.is_none_or(|f| fragen.iter().any(|x| x.0 == f)));
        }
        // As many places as fit below the steward.
        let da = ((frei / (HOCH * SCHRIFT.get())) as usize).clamp(1, PLAETZE);
        let mut reihe: Vec<usize> = (0..self.offen.len()).filter(|&i| self.offen[i].platz.is_none()).collect();
        reihe.sort_by_key(|&i| std::cmp::Reverse(self.offen[i].rang));
        let mut fort = vec![];
        for i in reihe {
            // Where a slip has just gone from under the mouse no other one slides into the next click.
            let leer = (0..da).find(|&k| self.offen.iter().all(|z| z.platz != Some(k)) && !self.haengt[k].1.contains_point(maus));
            let mut platz = leer;
            // Who gives way: the least important, and of these the one that has hung longest.
            // Robbers do not wait until the mouse has gone: only the slip right under it stays.
            let jetzt = self.offen[i].rang >= Rang::Jetzt;
            if platz.is_none() && (!nah || jetzt) && self.offen[i].rang >= Rang::Frage {
                let ruht = |k: usize| nah && self.haengt[k].1.contains_point(maus);
                let hier = (0..self.offen.len()).filter(|&j| self.offen[j].platz.is_some_and(|k| !ruht(k)) && self.offen[j].rang < self.offen[i].rang);
                if let Some(j) = hier.min_by(|&a, &b| (self.offen[a].rang, self.offen[a].rest).partial_cmp(&(self.offen[b].rang, self.offen[b].rest)).unwrap()) {
                    if self.offen[j].rang < Rang::Frage {
                        fort.push(j);
                    }
                    platz = self.offen[j].platz.take();
                }
            }
            if platz.is_none() && jetzt {
                platz = (0..da).find(|&k| self.offen.iter().all(|z| z.platz != Some(k)));
            }
            self.offen[i].platz = platz;
        }
        fort.sort();
        for j in fort.into_iter().rev() {
            self.offen.remove(j);
        }
        for z in self.offen.iter_mut().filter(|z| z.nr == 0) {
            self.naechster += 1;
            z.nr = self.naechster;
        }
        self.male(w, welt, maus, baut);
        // The list stands still under the mouse: what is new comes in as soon as nobody aims at a line.
        if std::mem::take(&mut self.geblaettert) || self.nachlese.is_none() || !self.liste.knoten.is_visible() || !self.liste.knoten.get_global_rect().contains_point(maus) {
            self.male_liste(w, welt, frei);
        }
    }
    fn nimm(&mut self, m: &regeln::welt::Meldung, nah: bool) {
        let r = rang(&m.was);
        if r == Rang::Kram {
            if let Some(z) = self.offen.iter_mut().find(|z| z.rang == r) {
                z.rest = r.dauer();
                match z.was.iter_mut().find_map(|(x, n)| dazu(&mut x.was, &m.was).then_some((&mut x.ort, n))) {
                    Some((o, n)) => (*o, *n) = (m.ort, *n + 1),
                    None => z.was.push((m.clone(), 1)),
                }
                if z.was.len() > KRAM && !nah {
                    z.was.remove(0);
                }
                return;
            }
        } else if let Some(z) = self.offen.iter_mut().find(|z| z.frage.is_none() && reiht(&z.was[0].0.was, &m.was)) {
            // One house after the other, all on the same slip; a click leads to the last.
            z.rest = r.dauer();
            z.was.push((m.clone(), 1));
            return;
        } else if let Some(z) = self.offen.iter_mut().find(|z| z.frage.is_none() && z.was[0].0.was == m.was) {
            dazu(&mut z.was[0].0.was, &m.was);
            z.rest = r.dauer();
            return;
        }
        // Ten things at once are no news any more, but a crowd.
        if r == Rang::Kunde && self.offen.iter().filter(|z| z.rang == r && z.platz.is_none()).count() >= 3 {
            let i = self.offen.iter().position(|z| z.rang == r && z.platz.is_none()).unwrap();
            self.offen.remove(i);
        }
        self.offen.push(Zettelchen { rang: r, frage: None, was: vec![(m.clone(), 1)], rest: if matches!(m.was, Was::Zurueck(..)) { 40. } else { r.dauer() }, nr: 0, platz: None });
    }
    fn male(&mut self, w: &Werk, welt: &Welt, maus: Vector2, baut: bool) {
        for (k, e) in self.plaetze.iter_mut().enumerate() {
            let z = self.offen.iter().find(|z| z.platz == Some(k));
            let (nr, wo) = &mut self.haengt[k];
            if e.knoten.is_visible_in_tree() && *nr != 0 {
                *wo = e.knoten.get_global_rect();
            }
            // Nothing is rewritten under the mouse, neither the words nor where the click leads.
            if z.is_some_and(|z| z.nr == *nr) && wo.contains_point(maus) {
                continue;
            }
            *nr = z.map_or(0, |z| z.nr);
            let wartende = welt.bitten.iter().filter(|b| b.stand == Stand::Offen).count();
            let st = stempel(|h| {
                if let Some(z) = z {
                    (z.rang as u8, z.frage, baut).hash(h);
                    z.was.iter().for_each(|(m, n)| (format!("{:?}", m.was), n).hash(h));
                    if matches!(z.was[0].0.was, Was::Fest) {
                        welt.tag().hash(h);
                    }
                    (z.frage == Some(GATE)).then(|| (wartende, offene(welt).map(|b| (b.id, antwort::fristen(welt, b).0 as i32)).collect::<Vec<_>>())).hash(h);
                }
            });
            let geklickt = self.geklickt.clone();
            let mut frisch = false;
            e.setze(st | 1, || {
                let z = z?;
                frisch = true;
                let mut b: Gd<Control> = match z.rang {
                    Rang::Kram => w.kram(welt, &z.was, k, &geklickt),
                    _ => w.anschlag(welt, z, wartende, k, &geklickt, baut && z.rang == Rang::Frage).upcast(),
                };
                b.set_h_size_flags(SizeFlags::SHRINK_END);
                Some(b)
            });
            if frisch {
                e.knoten.set_modulate(WEISS);
            }
        }
        // A tall one lifts those above it, but nothing moves away from the mouse.
        if self.nah(maus) {
            return;
        }
        let (platz, mut y) = (HOCH * SCHRIFT.get(), -UNTEN);
        for (k, e) in self.plaetze.iter_mut().enumerate() {
            if e.knoten.get_offset(Side::BOTTOM) != y {
                e.knoten.set_offset(Side::TOP, y);
                e.knoten.set_offset(Side::BOTTOM, y);
            }
            let hoch = if self.haengt[k].0 != 0 { e.knoten.get_combined_minimum_size().y + 6. } else { 0. };
            y -= hoch.max(platz);
        }
    }
    /// The last things that happened, for whoever has missed them.
    fn male_liste(&mut self, w: &Werk, welt: &Welt, frei: f32) {
        let auf = self.nachlese.is_some();
        // It never grows up into the steward. Longer news take two lines.
        let (zeile_hoch, mehr) = (28. + 17. * SCHRIFT.get(), 25. * SCHRIFT.get());
        let passt = ((frei - 86.) / zeile_hoch).clamp(3., 8.) as usize;
        const ZEICHEN: usize = 34;
        let leute = self.leute;
        self.liste.setze(stempel(|h| (auf, leute, passt, auf.then(|| (welt.gemeldet, welt.tag()))).hash(h)) | 1, || {
            auf.then_some(())?;
            let mut s = w.stapel(3);
            let tag = |m: &regeln::welt::Meldung| (m.zeit / regeln::TAG as f64) as u32;
            // The whole of it for the slip, the short of it for the line.
            let mut da: Vec<(&regeln::welt::Meldung, String, String, Option<String>)> = vec![];
            let mut hoch = 0.;
            // A run of the same from house to house is one line, up to the last quarter of a day.
            let mut bis: Option<(&regeln::welt::Meldung, usize)> = None;
            for (i, m) in welt.meldungen.iter().enumerate().rev().filter(|x| von_leuten(&x.1.was) == leute && !nur_bild(&x.1.was)) {
                if let Some((a, k)) = bis
                    && i >= k
                    && std::mem::discriminant(&a.was) == std::mem::discriminant(&m.was)
                {
                    continue;
                }
                let art = |x: &&regeln::welt::Meldung| std::mem::discriminant(&x.was) == std::mem::discriminant(&m.was) && m.zeit - x.zeit < regeln::TAG as f64 / 4.;
                let lauf: Vec<&Was> = welt.meldungen.iter().take(i + 1).filter(art).map(|x| &x.was).collect();
                let zusammen = texte::meldung_viele(&lauf);
                let (viele, was) = (zusammen.is_some(), &m.was);
                if viele {
                    bis = Some((m, welt.meldungen.iter().position(|x| art(&x)).unwrap_or(i)));
                }
                if let Some(wort) = texte::meldung_hier(m, welt).map(|x| zusammen.unwrap_or(x.2))
                    && !da.iter().any(|x| x.1 == wort)
                {
                    let mut zeile = kurz(&wort).to_string();
                    if let Some(n) = wehrtafel::kampfkosten(welt, m) {
                        zeile = format!("{}{} {}", zeile, if zeile.ends_with(['.', '!', '?']) { "" } else { "." }, wehrtafel::nachsatz(n));
                    }
                    let neuer_tag = da.last().is_none_or(|x| tag(x.0) != tag(m));
                    // Another line and the name of a day are lower than a new row.
                    hoch += zeile_hoch + mehr * (zeile.chars().count().div_ceil(ZEICHEN) - 1 + neuer_tag as usize) as f32;
                    if hoch > passt as f32 * zeile_hoch {
                        // Older ones do not slip in for a newer one that is too long.
                        break;
                    }
                    let ganz = texte::meldung_ganz(if viele { &lauf } else { std::slice::from_ref(&was) });
                    da.push((m, wort, zeile, ganz));
                }
            }
            let mut zuletzt = None;
            for (m, wort, zeile, ganz) in da.iter().rev() {
                // Midnight is a line across the page.
                if zuletzt.replace(tag(m)).is_none_or(|t| t != tag(m)) {
                    s.add_child(&w.tagesstrich(match welt.tag().saturating_sub(tag(m)) {
                        0 => "Heute".into(),
                        1 => "Gestern".into(),
                        n => format!("Vor {n} Tagen"),
                    }));
                }
                let (ordner, name, _, schlimm) = texte::meldung_hier(m, welt)?;
                // Many sales in one line show the coin, not the last ware.
                let (ordner, name) = if wort.starts_with(texte::MARKT) { ("ware", "taler".to_string()) } else { (ordner, name) };
                let mut z = w.zeile(8);
                let uhr = (m.zeit / regeln::TAG as f64).fract() * 24.;
                z.add_child(&w.text(&format!("{:02}:{:02}", uhr as u32, ((uhr % 1.) * 6.) as u32 * 10), 16, false));
                z.add_child(&w.bild(bild(ordner, &name), 28., ""));
                let mut l = w.satz(zeile, 17, 250.);
                if schlimm {
                    l.add_theme_color_override("font_color", SCHLECHT);
                }
                z.add_child(&l);
                stumm(&z.clone().upcast());
                let mut b = w.zeilenknopf(&mut z, 0., hin(welt, m));
                if let Some(ganz) = ganz {
                    b.hinweis(&umbrich(ganz));
                } else if kurz(wort) != wort {
                    b.hinweis(&umbrich(wort));
                }
                for (art, hell) in [("normal", 0.), ("hover", 0.5), ("pressed", 0.8)] {
                    let mut f = StyleBoxFlat::new_gd();
                    f.set_bg_color(Color::from_rgba(1., 0.9, 0.65, hell));
                    f.set_corner_radius_all(5);
                    b.add_theme_stylebox_override(art, &f);
                }
                s.add_child(&b);
            }
            if da.is_empty() {
                s.add_child(&w.text("Noch nichts.", 17, false));
            }
            let (kopf, _) = w.kopfbrett("Was war los?", false, Some(Wunsch::Nachlese));
            let mut reiter = w.zeile(6);
            for (l, n, b, sinn) in [(false, "Dorf", ("bau", "burg"), "Bauen, Ernte, Handel, Bitten"), (true, "Leute", ("knopf", "leute"), "Familien und Geschichten")] {
                reiter.add_child(&w.knopf(bild(b.0, b.1), 34., leute == l, sinn, Wunsch::Nachlesen(l)));
                let mut t = w.text(n, 18, false);
                t.set_h_size_flags(godot::classes::control::SizeFlags::EXPAND_FILL);
                t.set_modulate(Color::from_rgba(1., 1., 1., if leute == l { 1. } else { 0.75 }));
                reiter.add_child(&t);
            }
            // Further back than a few days: what was decided, in a sheet of its own.
            reiter.add_child(&w.knopf(bild("knopf", "buch"), 34., false, "Dorfchronik: deine Entscheidungen und was daraus wurde", Wunsch::Blatt(Some(Blatt::Chronik))));
            let mut ganz = w.stapel(8);
            ganz.add_child(&reiter);
            ganz.add_child(&s);
            Some(w.mit_kopf(&kopf, &ganz.upcast(), 16., 300. * SCHRIFT.get().sqrt()).upcast())
        });
    }
}
/// What asks for nothing and changes nothing: one sees it in the village or misses it, but it takes no slip and no line.
fn nur_bild(w: &Was) -> bool {
    match w {
        Was::Szene(..) => true,
        Was::Vorfall(s, _) | Was::Ausgang(s, ..) => !s.nennenswert(),
        _ => false,
    }
}
/// Births, visits and nonsense, as against what was built, reaped, sold and decided.
fn von_leuten(w: &Was) -> bool {
    use Was::*;
    matches!(
        w,
        Vorfall(..)
            | Ausgang(..)
            | Frage(..)
            | Beschluss(..)
            | Szene(..)
            | Zuzug(..)
            | Umzug(_)
            | Wegzug(_)
            | Koffer(_)
            | Bleibt(_)
            | Brueder
            | Muhme(..)
            | Aufgenommen(..)
            | Auszug(_)
            | Krank(_)
            | Gesund(_)
            | Tot(..)
            | Abschied(_)
            | Muede(_)
            | Wiege(_)
            | Geboren(..)
            | Laeuft(_)
            | Erwachsen(..)
            | Zeche(..)
            | Gaense
            | Woelfe
            | Dachbruch
    )
}
/// In the list the first sentence is enough; the rest stands under the mouse.
fn kurz(wort: &str) -> &str {
    wort.match_indices(['.', '!', '?']).map(|x| x.0).find(|&i| i > 12 && wort[i + 1..].starts_with(' ')).map_or(wort, |i| &wort[..=i])
}
fn tat<'a>(welt: &'a Welt, m: &regeln::welt::Meldung) -> Option<&'a regeln::welt::Tat> {
    welt.taten.iter().rev().find(|x| matches!(m.was, Was::Diebstahl(w, _) if w == x.ware) && welt.bau(x.bau).is_some_and(|b| regeln::abstand(b.tuer(), m.ort) < 1.))
}
/// The fires in the wood with our things beside them, those nobody has been sent to first.
fn feuer(welt: &Welt) -> impl Iterator<Item = &regeln::kampf::Bande> {
    let da = |b: &&regeln::kampf::Bande| b.rast && b.gemeldet && !b.verjagt && !b.entlassen;
    welt.banden.iter().filter(move |b| da(b) && !b.verfolgt).chain(welt.banden.iter().filter(move |b| da(b) && b.verfolgt))
}
/// Where a click on this news leads.
fn hin(welt: &Welt, m: &regeln::welt::Meldung) -> Wunsch {
    let da = Wunsch::Hin(m.ort);
    match &m.was {
        Was::Geraubt(..) => {
            let wer = feuer(welt).find_map(|b| welt.leute.iter().find(|m| m.tot().is_none() && m.rolle == Rolle::Raeuber(b.id)));
            wer.map_or(da, |x| Wunsch::Wahl(Wahl::Mensch(x.id)))
        }
        // To them, wherever they are by now: the one in front, seen from the gate they want.
        Was::Raeuber(_) => {
            let b = welt.banden.iter().find(|b| b.stuermt() && b.herr.is_none());
            let ziel = welt.brennpunkt().unwrap_or(m.ort);
            let vorn = b.and_then(|b| {
                welt.leute
                    .iter()
                    .filter(|x| x.tot().is_none() && x.rolle == Rolle::Raeuber(b.id))
                    .map(|x| x.ort)
                    .min_by(|p, q| regeln::abstand(*p, ziel).total_cmp(&regeln::abstand(*q, ziel)))
            });
            vorn.map_or(da, Wunsch::Hin)
        }
        Was::Schleicher => welt.leute.iter().find(|x| welt.ist_dieb(x)).map_or(da, |x| Wunsch::Wahl(Wahl::Mensch(x.id))),
        Was::Feuerschein(_) => welt.getuschel().or(welt.gehoertes()).map_or(da, |g| Wunsch::Wahl(Wahl::Mensch(g.mensch))),
        Was::Vorfall(s, _) => welt.vorfall_offen().filter(|v| v.was == *s).map_or(da, |v| Wunsch::Wahl(Wahl::Mensch(v.mensch))),
        Was::Frage(f, _) => welt.gelegenheiten().iter().find(|g| g.was == *f).map_or(da, |g| Wunsch::Wahl(Wahl::Mensch(g.mensch))),
        Was::Fest | Was::Rang(_) | Was::Frei | Was::Reichstag | Was::Ausgang(regeln::vorfall::Sache::Hochzeit, ..) => welt.feiert().map_or(da, |f| Wunsch::Nah(f.ort)),
        Was::Fehde(..) => Wunsch::Nah(m.ort),
        Was::Herrschaft(nr, _, k) => botentafel::hin(welt, *nr, k).unwrap_or(da),
        // In the camp whoever asks sits at the fire. The castle has a sheet with all of them.
        Was::Bitte(n) if welt.lagerplatz() && offene(welt).count() == 1 => {
            offene(welt).find(|b| b.name == *n).map_or(Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)), |b| Wunsch::Wahl(Wahl::Mensch(b.mensch)))
        }
        Was::Bitte(_) => Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)),
        Was::Winterlage(_) | Was::Nachtwetter(_) => Wunsch::Blatt(Some(Blatt::Winter)),
        Was::Diebstahl(..) => tat(welt, m).map_or(da, |x| Wunsch::Wahl(Wahl::Bau(x.bau))),
        Was::Verkauf(..) | Was::Geliefert(..) | Was::Standgeld(_) if !welt.haendler.is_empty() => Wunsch::Blatt(Some(Blatt::Markt)),
        Was::Kirche(_) | Was::Pilger(_) => welt.kirche().map_or(da, |b| Wunsch::Wahl(Wahl::Bau(b.id))),
        Was::Fuhre(..) => welt.nachbarfuhre.da.as_ref().and_then(|f| f.mensch).map_or(da, |m| Wunsch::Wahl(Wahl::Mensch(m))),
        Was::Vieh(..) => welt.vieh.bulle.as_ref().map_or(da, |b| Wunsch::Wahl(Wahl::Bau(b.weide))),
        Was::Meister(..) => welt.baumeister.da.as_ref().map_or(da, |g| Wunsch::Wahl(Wahl::Mensch(g.mensch))),
        Was::Zeche(..) => welt.gasthaus().map_or(da, |b| Wunsch::Wahl(Wahl::Bau(b.id))),
        Was::Neu(a) => welt.meister_wartet().find(|x| x.art == *a).map_or(da, |x| Wunsch::Wahl(Wahl::Mensch(x.mensch))),
        Was::Fertig(a) => welt.bauten.iter().find(|b| b.art == *a && regeln::abstand(b.tuer(), m.ort) < 1.).map_or(da, |b| Wunsch::Wahl(Wahl::Bau(b.id))),
        _ => da,
    }
}
/// What came of a story already stands in the panel of whoever told it.
fn gelesen(welt: &Welt, w: &Was) -> bool {
    welt.liest.and_then(|id| welt.wer(id)).is_some_and(|m| geht_um(w, &m.name))
}
fn merkt(b: &Gd<Button>, k: usize, geklickt: &Rc<Cell<Option<usize>>>) {
    let g = geklickt.clone();
    b.signals().pressed().connect(move || g.set(Some(k)));
}
/// The button is as wide as what stands on it, also once the letters are measured on the screen.
pub(super) fn umschliesse(b: &mut Gd<Button>, r: &Gd<HBoxContainer>, rand: Vector2, hoch: f32) {
    let passe = move |b: &mut Gd<Button>, r: &Gd<HBoxContainer>| {
        let g = r.get_combined_minimum_size() + rand;
        b.set_custom_minimum_size(Vector2::new(g.x, g.y.max(hoch)));
    };
    passe(b, r);
    b.add_child(r);
    let (mut c, i) = (b.clone(), r.clone());
    r.signals().minimum_size_changed().connect(move || passe(&mut c, &i));
    // Two lines only know how tall they are once they hang on the screen.
    let (mut b, i) = (b.clone(), r.clone());
    r.signals().sort_children().connect(move || passe(&mut b, &i));
}
fn offene(welt: &Welt) -> impl Iterator<Item = &regeln::wunsch::Bitte> {
    welt.bitten.iter().filter(|b| b.stand == Stand::Offen)
}
impl Werk {
    /// The name of a day between two fine lines.
    pub(super) fn tagesstrich(&self, wort: String) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        let strich = || {
            let mut l = ColorRect::new_alloc();
            l.set_color(Color::from_rgba(0.35, 0.2, 0.08, 0.45));
            l.set_custom_minimum_size(Vector2::new(0., 2.));
            l.set_h_size_flags(SizeFlags::EXPAND_FILL);
            l.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            l
        };
        z.add_child(&strich());
        z.add_child(&self.titel(&wort, 15, false));
        z.add_child(&strich());
        z
    }
    /// What is asked for, how much, how long and for what: signs and numbers. With several only what they ask for.
    fn bittzeichen(&self, welt: &Welt, r: &mut Gd<HBoxContainer>, allein: bool) {
        for b in offene(welt).take(3) {
            let (ordner, name) = anliegen(b.was);
            r.add_child(&self.bild(bild(ordner, &name), 34., ""));
            if !allein {
                continue;
            }
            let (_, soll) = welt.bitte_menge(b);
            if soll > 1 {
                r.add_child(&self.text(&format!("{soll}×"), 17, true));
            }
            r.add_child(&self.bild(bild("knopf", "frage"), 26., ""));
            r.add_child(&self.text(&antwort::dauerwort(antwort::fristen(welt, b).0), 17, true));
            if b.lohn > 0 {
                r.add_child(&self.bild(bild("ware", "taler"), 24., ""));
                r.add_child(&self.text(&format!("+{}", b.lohn), 17, true));
            }
        }
    }
    /// A question on the blue board, danger on the red one, news on parchment.
    fn anschlag(&self, welt: &Welt, z: &Zettelchen, wartende: usize, k: usize, geklickt: &Rc<Cell<Option<usize>>>, klein: bool) -> Gd<Button> {
        let m = &z.was.last().unwrap().0;
        let (ordner, name, mut wort, schlimm) = texte::meldung_hier(m, welt).unwrap_or_default();
        let alle: Vec<&Was> = z.was.iter().map(|x| &x.0.was).collect();
        wort = texte::meldung_viele(&alle).unwrap_or(wort);
        if z.frage == Some(GATE) && wartende > 1 {
            wort = format!("{wartende} warten {}", if welt.lagerplatz() { "am Feuer" } else { "am Burgtor" });
        }
        let hell = z.rang >= Rang::Frage;
        // A new trade: the house with a plus, and who will work there.
        let neu = if let Was::Neu(a) = &m.was { welt.meister.iter().find(|x| x.art == *a) } else { None };
        let mut packt_an = String::new();
        if let Some(wer) = neu.and_then(|x| welt.wer(x.mensch)) {
            packt_an = format!("{} packt dort an, sobald es steht", wer.name);
        }
        let mut b = Button::new_alloc();
        self.verdrahte(&mut b, "sprechblase", Wunsch::Ruf(Box::new(hin(welt, m))));
        merkt(&b, k, geklickt);
        let mut r = self.zeile(8);
        // Whoever asks looks at you.
        let allein = || welt.bitten.iter().find(|b| b.stand == Stand::Offen && z.frage == Some(GATE) && wartende == 1).map(|b| b.mensch);
        let kopf = z.frage.filter(|&f| f != GATE).or_else(allein).or(neu.map(|x| x.mensch)).and_then(|f| welt.leute.iter().find(|x| x.id == f)).and_then(gesicht);
        if let Some(t) = kopf.as_ref().filter(|_| packt_an.is_empty()) {
            r.add_child(&self.bild(Some(t.clone()), 46., ""));
        }
        let mut p = self.bild(bild(ordner, &name), if hell { 40. } else { 34. }, "");
        if matches!(m.was, Was::Neu(_)) {
            let mut g = self.bild(bild("knopf", "anbau"), 20., "");
            g.set_size(Vector2::new(20., 20.));
            g.set_position(Vector2::new(18., 17.));
            p.add_child(&g);
        }
        r.add_child(&p);
        let mut lang = 1;
        // Whoever is placing something needs the ground behind it: the face and the sign, the words under the mouse.
        if klein {
            b.hinweis(&umbrich(&wort));
        } else {
            // A long one goes on below instead of across the whole picture.
            let n = wort.chars().count();
            let zeilen = if n > LANG { umbrich_auf(&wort, (n / 2 + 8).clamp(42, 56)) } else { wort };
            let l = self.text(&zeilen, if hell { 19 } else { 17 }, hell);
            lang = zeilen.lines().count();
            r.add_child(&l);
        }
        if let Some(ganz) = texte::meldung_ganz(&alle) {
            b.hinweis(&umbrich(&ganz));
        }
        if let Some(n) = wehrtafel::kampfkosten(welt, m) {
            self.kostenzeichen(&mut r, n);
            b.hinweis(&wehrtafel::nachsatz(n));
        }
        if !packt_an.is_empty() {
            r.add_child(&self.bild(kopf, 38., ""));
            b.hinweis(&umbrich(&packt_an));
        }
        if z.frage == Some(GATE) && !klein {
            self.bittzeichen(welt, &mut r, wartende == 1);
        }
        stumm(&r.clone().upcast());
        if let Some(x) = tat(welt, m) {
            // Why it was so easy stands right behind it.
            for (ja, n, wort) in [(x.warum.voll, "vollesregal", texte::VOLL), (x.warum.dunkel, "dunkel", texte::DUNKEL), (x.warum.unbewacht, "unbewacht", texte::UNBEWACHT)] {
                if ja {
                    // Each sign speaks for itself; the click still belongs to the slip.
                    let mut k = self.bild(bild("grund", n), 34., "");
                    k.hinweis(&umbrich(wort));
                    k.set_mouse_filter(MouseFilter::PASS);
                    r.add_child(&k);
                }
            }
        }
        let rahmen = match z.rang {
            _ if matches!(z.was[0].0.was, Was::Zurueck(..) | Was::Umgekehrt(..)) => "schild",
            Rang::Gefahr | Rang::Jetzt => "schild_rot",
            Rang::Frage => "schild",
            _ => "sprechblase",
        };
        let hoch = (if hell || lang > 1 { 62. } else { 52. } + 22. * lang.saturating_sub(2) as f32) * SCHRIFT.get();
        umschliesse(&mut b, &r, Vector2::new(32., 12.), hoch);
        r.set_anchors_and_offsets_preset_ex(LayoutPreset::FULL_RECT).margin(5).done();
        r.set_offset(Side::LEFT, 15.);
        r.set_offset(Side::RIGHT, -15.);
        for (art, hell) in [("normal", 1.), ("hover", 1.14), ("pressed", 1.25)] {
            let mut k = kasten(rahmen, 6.);
            let rot = if schlimm && rahmen == "sprechblase" { 0.78 } else { 1. };
            k.set_modulate(Color::from_rgb(hell, hell * rot, hell * rot.powf(1.4)));
            b.add_theme_stylebox_override(art, &k);
        }
        b
    }
    /// Small things side by side: a sign, a number, and the words only under the mouse. New ones join on the left.
    fn kram(&self, welt: &Welt, was: &[(regeln::welt::Meldung, u32)], k: usize, geklickt: &Rc<Cell<Option<usize>>>) -> Gd<Control> {
        let mut r = self.rahmen("leiste", 7.);
        let mut z = self.zeile(4);
        for (m, mal) in was.iter().rev() {
            let Some((ordner, name, wort, schlimm)) = texte::meldung_hier(m, welt) else { continue };
            let zahl = match &m.was {
                Was::Verkauf(_, _, t) => format!("+{t}"),
                Was::Geliefert(_, n, _) | Was::Ernte(_, n) => format!("+{n}"),
                Was::Lohn(_, t) | Was::Standgeld(t) | Was::Abgabe(t) => format!("+{t}"),
                Was::Verdorben(_, n) => format!("−{n}"),
                _ if *mal > 1 => format!("{mal}×"),
                _ => String::new(),
            };
            let mut s = self.zeile(2);
            s.add_child(&self.bild(bild(ordner, &name), 32., ""));
            match &m.was {
                Was::Fertig(_) => s.add_child(&self.bild(bild("knopf", "ja"), 20., "")),
                Was::Verkauf(..) | Was::Standgeld(_) | Was::Abgabe(_) => s.add_child(&self.bild(bild("ware", "taler"), 22., "")),
                _ => {}
            }
            if !zahl.is_empty() {
                let mut l = self.text(&zahl, 17, true);
                if schlimm {
                    l.add_theme_color_override("font_color", Color::from_rgb(1., 0.62, 0.5));
                }
                s.add_child(&l);
            }
            stumm(&s.clone().upcast());
            let mut b = Button::new_alloc();
            self.verdrahte(&mut b, "leer", Wunsch::Ruf(Box::new(hin(welt, m))));
            merkt(&b, k, geklickt);
            b.hinweis(&umbrich(&wort));
            for (art, hell) in [("normal", 0.), ("hover", 0.28), ("pressed", 0.45)] {
                let mut f = StyleBoxFlat::new_gd();
                f.set_bg_color(Color::from_rgba(1., 0.85, 0.5, hell));
                f.set_corner_radius_all(5);
                b.add_theme_stylebox_override(art, &f);
            }
            umschliesse(&mut b, &s, Vector2::new(12., 4.), 36. * SCHRIFT.get());
            s.set_anchors_and_offsets_preset_ex(LayoutPreset::FULL_RECT).margin(2).done();
            s.set_offset(Side::LEFT, 5.);
            z.add_child(&b);
        }
        r.add_child(&z);
        r.upcast()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Harvest and rank belong to the village, the cock and the cradle to its people.
    #[test]
    fn dorf_und_leute_sind_zwei_blaetter() {
        use regeln::vorfall::Sache;
        for w in [Was::Fertig(Art::Lager), Was::Rang(regeln::wunsch::Rang::Dorf), Was::Neu(Art::Holzfaeller)] {
            assert!(!von_leuten(&w), "{w:?}");
        }
        for w in [Was::Vorfall(Sache::Fund, "Gisela".into()), Was::Szene(0, "Gisela".into()), Was::Geboren("Trudel".into(), "Kohl".into())] {
            assert!(von_leuten(&w), "{w:?}");
        }
    }
    /// A joke is seen where it happens. A lost child and a real question are told.
    #[test]
    fn spass_ohne_frage_meldet_sich_nicht() {
        use regeln::vorfall::Sache;
        let n = || "Gisela".to_string();
        for w in [Was::Szene(0, n()), Was::Ausgang(Sache::Zecher, n(), 0), Was::Ausgang(Sache::Schlafwandler, n(), 1)] {
            assert!(nur_bild(&w), "{w:?}");
        }
        for w in [Was::Ausgang(Sache::Verlaufen, n(), 0), Was::Ausgang(Sache::Wette, n(), 0), Was::Fertig(Art::Lager)] {
            assert!(!nur_bild(&w), "{w:?}");
        }
    }
}
