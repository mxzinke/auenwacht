//! A wall in the making: corner after corner, closed to a ring, moved about until it fits.
use crate::texte;
use crate::zeichen::{Zeichen, ton};
use godot::prelude::*;
use landschaft::profil::faden;
use regeln::ring::{Rast, Zug};
use regeln::{Art, Ort, Welt, abstand};
use std::sync::{
    Arc,
    mpsc::{Receiver, channel},
};
use std::time::Instant;

/// How near the mouse has to be to take hold of a corner.
const GRIFF: f32 = 2.6;

#[derive(Default)]
pub struct Entwurf {
    pub punkte: Vec<Ort>,
    pub zu: bool,
    /// The line is whole; now its corners can be moved.
    pub bereit: bool,
    pub greift: Option<usize>,
    wege: Arc<Vec<Vec<Ort>>>,
    pub zug: Option<Zug>,
    /// How many fields it leaves the farm worst off, if it takes any.
    felder: Option<usize>,
    stand: Option<(Vec<[i32; 2]>, bool, usize)>,
    /// Long lines are worked out aside, on a copy of the valley that is good for a while.
    laeuft: Option<Receiver<(Zug, Option<usize>, f64)>>,
    abbild: Option<(Arc<Welt>, Instant)>,
    /// What the last one took, in milliseconds.
    dauer: f64,
    /// The ring the steward has drawn: worked out aside, so that nobody waits for it.
    rechnet: Option<Receiver<Option<Vec<Ort>>>>,
    vorschlag: Option<Vec<Ort>>,
    /// He shows it by himself as soon as it is ready, once, unless the player has begun his own.
    zeigt: bool,
}
/// What pointer and bar say about it.
#[derive(Clone, PartialEq, Hash, Default)]
pub struct Zugstand {
    pub meter: i32,
    pub preis: Vec<(u8, u16, bool)>,
    pub tage: i32,
    pub nein: Option<String>,
    /// So many fields are left to a farm that wants two.
    pub felder: Option<usize>,
    pub zu: bool,
    /// More red than green.
    pub versperrt: bool,
    pub bereit: bool,
    pub ecken: usize,
    /// 0 nothing to propose, 1 still thinking, 2 there it is.
    pub ring: u8,
}
impl Entwurf {
    pub fn neu(welt: &Welt) -> Self {
        let mut aus = Self { wege: Arc::new(welt.wege_hinaus()), ..Self::default() };
        if welt.ring_fehlt() {
            let (hin, her) = channel();
            let w = Arc::new(welt.clone());
            aus.abbild = Some((w.clone(), Instant::now()));
            std::thread::spawn(move || hin.send(w.ring_vorschlag()));
            aus.rechnet = Some(her);
            aus.zeigt = true;
        }
        aus
    }
    fn vorschlag(&mut self) -> Option<&Vec<Ort>> {
        if let Some(x) = self.rechnet.as_ref().and_then(|r| r.try_recv().ok()) {
            (self.vorschlag, self.rechnet) = (x, None);
        }
        self.vorschlag.as_ref()
    }
    /// The proposed ring lies there, ready to be pulled into shape.
    pub fn schlage_vor(&mut self) -> bool {
        let Some(p) = self.vorschlag().cloned() else { return false };
        (self.punkte, self.zu, self.bereit, self.greift) = (p, true, true, None);
        true
    }
    /// True in the one moment when the steward unrolls his drawing.
    pub fn entrollt(&mut self) -> bool {
        self.zeigt &= self.punkte.is_empty();
        if self.zeigt && self.schlage_vor() {
            self.zeigt = false;
            return true;
        }
        false
    }
    /// The corner under the mouse, or a fresh one in the middle of a side.
    fn ecke(&self, o: Ort) -> Option<usize> {
        let nah = (0..self.punkte.len()).map(|i| (abstand(self.punkte[i], o), i)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        (nah.0 < GRIFF).then_some(nah.1)
    }
    fn seite(&self, o: Ort) -> Option<usize> {
        let n = self.punkte.len();
        (0..if self.zu { n } else { n.saturating_sub(1) }).find(|&i| {
            let (a, b) = (self.punkte[i], self.punkte[(i + 1) % n]);
            let (d, p) = ([b[0] - a[0], b[1] - a[1]], [o[0] - a[0], o[1] - a[1]]);
            let l = d[0].hypot(d[1]).max(0.01);
            let (laengs, quer) = ((p[0] * d[0] + p[1] * d[1]) / l, (p[0] * d[1] - p[1] * d[0]) / l);
            (3. ..l - 3.).contains(&laengs) && quer.abs() < 2.
        })
    }
    /// The button went down: a corner in the hand, or nothing.
    pub fn fasse(&mut self, o: Ort) -> bool {
        if !self.bereit {
            return false;
        }
        self.greift = self.ecke(o).or_else(|| {
            let i = self.seite(o)? + 1;
            self.punkte.insert(i, o);
            Some(i)
        });
        self.greift.is_some()
    }
    /// It came up again.
    pub fn lass_los(&mut self) -> bool {
        self.greift.take().is_some()
    }
    pub fn ziehe(&mut self, welt: &Welt, o: Ort) {
        if let Some(i) = self.greift {
            let ende = !self.zu && (i == 0 || i + 1 == self.punkte.len());
            self.punkte[i] = if ende { welt.rastet(o, &[]).0 } else { o };
        }
    }
    /// The next corner. False if nothing came of it.
    pub fn klick(&mut self, welt: &Welt, o: Ort) -> bool {
        if self.bereit {
            return false;
        }
        let (p, rast) = welt.rastet(o, &self.punkte);
        match (rast, self.punkte.last()) {
            (Rast::Schluss, _) => (self.zu, self.bereit) = (true, true),
            // Once more on the last corner: that is the end of it.
            (_, Some(&l)) if abstand(l, p) < 2. => {
                if self.punkte.len() < 2 {
                    return false;
                }
                self.bereit = true;
            }
            (r, l) => {
                let mitten = l.is_some();
                self.punkte.push(p);
                self.bereit = mitten && r != Rast::Frei;
            }
        }
        true
    }
    /// One corner back; false if there is nothing left to take back.
    pub fn zurueck(&mut self) -> bool {
        self.greift = None;
        if self.bereit && self.zu && self.vorschlag.as_ref().is_some_and(|v| v.len() == self.punkte.len()) {
            (self.punkte, self.bereit, self.zu) = (vec![], false, false);
            return true;
        }
        if self.bereit {
            (self.bereit, self.zu) = (false, false);
            return true;
        }
        self.punkte.pop().is_some()
    }
    /// Lays the line out anew when mouse or corners have moved.
    pub fn rechne(&mut self, welt: &Welt, maus: Option<Ort>) {
        let mut p = self.punkte.clone();
        let mut zu = self.zu;
        if !self.bereit
            && let Some(o) = maus
            && !p.is_empty()
        {
            let (o, rast) = welt.rastet(o, &p);
            if rast == Rast::Schluss {
                zu = true;
            } else if abstand(o, p[p.len() - 1]) > 1.5 {
                p.push(o);
            }
        }
        let stand = (p.iter().map(|p| p.map(|x| (x * 4.) as i32)).collect(), zu, welt.bauten.len());
        if let Some((zug, felder, dauer)) = self.laeuft.as_ref().and_then(|l| l.try_recv().ok()) {
            (self.zug, self.felder, self.dauer, self.laeuft) = (Some(zug), felder, dauer, None);
        }
        if p.len() < 2 {
            (self.zug, self.felder, self.laeuft, self.stand) = (None, None, None, Some(stand));
            return;
        }
        // While one is on its way the old line stays, the newest wish follows it.
        if self.stand.as_ref() == Some(&stand) || self.laeuft.is_some() {
            return;
        }
        let neu = self.stand.as_ref().is_some_and(|s| s.2 != stand.2);
        self.stand = Some(stand);
        // Looking for fields takes longer than a picture may: with a farm that could want one everything goes aside.
        let hof = welt.bauten.iter().any(|b| b.art == Art::Bauernhof);
        if p.len() < 5 && self.dauer < 3. && !hof {
            let anfang = faden();
            let zug = welt.zug(&p, zu, &self.wege);
            (self.felder, self.zug) = (None, Some(zug));
            self.dauer = faden() - anfang;
            return;
        }
        if neu || self.abbild.as_ref().is_none_or(|a| a.1.elapsed().as_secs_f32() > 3.) {
            self.abbild = Some((Arc::new(welt.clone()), Instant::now()));
        }
        let (w, wege) = (self.abbild.as_ref().unwrap().0.clone(), self.wege.clone());
        let (hin, her) = channel();
        self.laeuft = Some(her);
        std::thread::spawn(move || {
            let anfang = faden();
            let zug = w.zug(&p, zu, &wege);
            let felder = w.felder_nach(&zug);
            hin.send((zug, felder, faden() - anfang))
        });
    }
    pub fn stand(&mut self, welt: &Welt) -> Zugstand {
        let ring = if self.vorschlag().is_some() { 2 } else { self.rechnet.is_some() as u8 };
        let mut s = Zugstand { ring, bereit: self.bereit, ecken: self.punkte.len(), ..Zugstand::default() };
        if let Some(z) = &self.zug {
            s.meter = z.laenge.round() as i32;
            s.preis = z.preis.paare().map(|(w, n)| (w as u8, n, welt.gezaehlt(w)[0] < n as u32)).collect();
            s.tage = z.tage.ceil() as i32;
            s.nein = z.nein.map(|n| texte::nein(n).to_string());
            s.zu = z.zu;
            s.felder = self.felder;
            s.versperrt = z.versperrt();
        }
        s
    }
    /// Gates and towers of the line, for the signs above them.
    pub fn tore(&self) -> impl Iterator<Item = Ort> {
        self.zug.iter().flat_map(|z| z.stuecke.iter()).filter(|s| s.art == Art::Tor && !s.natur && s.nein.is_none()).map(|s| s.ort)
    }
    pub fn zeichne(&self, welt: &Welt, z: &mut Zeichen, maus: Option<Ort>, uhr: f32) {
        let puls = 0.75 + 0.25 * (uhr * 3.4).sin();
        let stuecke = || self.zug.iter().flat_map(|z| z.stuecke.iter());
        // A single short piece hides behind a roof: a wide ring round it shows where it sticks. Of many red ones one sees enough.
        let wenige = stuecke().filter(|s| s.nein.is_some() && !s.natur).count() < 3;
        for s in stuecke() {
            let (farbe, hoch) = match (s.nein, s.art) {
                _ if s.natur => (Color::from_rgba(0.55, 0.85, 1., 0.5), 0.7),
                (Some(_), _) => (Color::from_rgba(0.9, 0.03, 0.02, 0.95), 5.5),
                (None, Art::Tor) => (Color::from_rgba(1., 0.4, 0.02, 0.98), 4.2),
                (None, Art::Eckturm) => (Color::from_rgba(0.3, 0.72, 0.05, 0.95), 4.6),
                _ => (Color::from_rgba(0.16, 0.62, 0.03, 0.9), 3.),
            };
            if wenige && s.nein.is_some() && !s.natur {
                z.ring(welt, s.ort, 3.2 + 0.5 * (uhr * 3.4).sin(), 0.5, ton::ROT);
            }
            if s.art == Art::Eckturm {
                z.trommel(welt, s.ort, 1.6, hoch, farbe);
            } else {
                z.vorhang(welt, s.a, s.b, hoch, farbe);
            }
        }
        let gold = |a: f32| Color { a, ..ton::GOLD };
        if self.bereit {
            let hier = self.greift.or(maus.and_then(|o| self.ecke(o)));
            for (i, p) in self.punkte.iter().enumerate() {
                let an = hier == Some(i);
                z.ring(welt, *p, if an { 2.4 } else { 1.9 }, if an { 0.5 } else { 0.3 }, gold(if an { 1. } else { puls }));
            }
            return;
        }
        for p in &self.punkte {
            z.ring(welt, *p, 1., 0.3, gold(0.9));
        }
        if let Some(o) = maus {
            let (o, rast) = welt.rastet(o, &self.punkte);
            // It catches: a wide ring where the line will hold.
            if rast == Rast::Frei { z.ring(welt, o, 0.8, 0.2, ton::GRUEN) } else { z.ring(welt, o, 2.2, 0.45, gold(puls)) }
        }
    }
    /// What the pointer shows: a hand over a corner, a hammer else.
    pub fn greifbar(&self, o: Ort) -> bool {
        self.greift.is_some() || self.bereit && (self.ecke(o).is_some() || self.seite(o).is_some())
    }
}
