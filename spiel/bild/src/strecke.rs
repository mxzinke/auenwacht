//! The road one has in mind: it glows on the ground, a click away from being laid.
use crate::tafel::Hand;
use crate::texte;
use crate::zeichen::Zeichen;
use godot::prelude::*;
use regeln::strasse::{Decke, Vorschlag, laenge, naechster, punkt};
use regeln::{Ort, Welt};

#[derive(Clone, Hash)]
pub struct Preis {
    pub decke: Decke,
    pub meter: u32,
    pub preis: Vec<(u8, u16, bool)>,
    /// Percent on foot and on wheels.
    pub trocken: [i32; 2],
    pub nass: [i32; 2],
    /// The one a second click on the ground orders.
    pub erste: bool,
}
/// What the little card beside the stretch shows.
#[derive(Clone, Hash, Default)]
pub struct Angebot {
    pub fest: u32,
    pub kies: Option<Preis>,
    pub pflaster: Option<Preis>,
    /// What the whole main street would take.
    pub haupt: Option<Preis>,
    pub nein: Option<String>,
}
impl Angebot {
    pub fn erste(&self) -> Option<&Preis> {
        [&self.pflaster, &self.kies].into_iter().flatten().find(|p| p.erste)
    }
    pub fn hand(&self) -> Hand {
        match self.erste() {
            Some(p) => Hand::Strasse(p.meter, p.preis.clone(), p.trocken, self.nein.clone()),
            None => Hand::Strasse(0, vec![], [0; 2], self.nein.clone().or(Some(format!("Fertig: {} m", self.fest)))),
        }
    }
}
#[derive(Default)]
pub struct Strecke {
    pub zuege: Vec<Vec<Ort>>,
    pub haupt: bool,
    pub angebot: Angebot,
    bis: f32,
}
impl Strecke {
    pub fn neu(welt: &Welt, zuege: Vec<Vec<Ort>>, haupt: bool) -> Self {
        let mut s = Self { zuege, haupt, ..Self::default() };
        s.rechne(welt);
        s
    }
    /// Prices change with the store, so they are looked up again now and then.
    pub fn frisch(&mut self, welt: &Welt, uhr: f32) {
        if uhr > self.bis || uhr < self.bis - 2. {
            self.bis = uhr + 0.6;
            self.rechne(welt);
        }
    }
    fn rechne(&mut self, welt: &Welt) {
        let kies = welt.vorschlag(&self.zuege, Decke::Kies);
        let pflaster = welt.pflaster_erlaubt().then(|| welt.vorschlag(&self.zuege, Decke::Pflaster));
        let reicht = |v: &Vorschlag| !v.neu.is_empty() && v.kosten.paare().all(|(w, n)| welt.gezaehlt(w)[0] >= n as u32);
        // Stone if we can pay for it, else gravel; if there is gravel already, only stone is left.
        let erste = match &pflaster {
            Some(p) if !p.neu.is_empty() && (reicht(p) || kies.neu.is_empty()) => Decke::Pflaster,
            _ => Decke::Kies,
        };
        // Nothing is laid yet, so nothing has gone wrong yet either.
        let nein = kies.nein.or(pflaster.as_ref().and_then(|p| p.nein)).map(|n| if n == regeln::bauen::Nein::Luecke { "Mit Lücke".into() } else { texte::nein(n).to_string() });
        let zeile = |v: &Vorschlag| {
            let [trocken, nass] = welt.gewinn(&v.neu, v.decke).map(|g| g.map(|x| (x * 100.).round() as i32));
            (!v.neu.is_empty()).then(|| Preis {
                decke: v.decke,
                meter: v.laenge.round() as u32,
                preis: v.kosten.paare().map(|(w, n)| (w as u8, n, welt.gezaehlt(w)[0] < n as u32)).collect(),
                trocken,
                nass,
                erste: v.decke == erste,
            })
        };
        self.angebot = Angebot {
            fest: welt.befestigt(&self.zuege) as u32,
            kies: zeile(&kies),
            pflaster: pflaster.as_ref().and_then(zeile),
            haupt: (!self.haupt && welt.hauptstrasse_fest() < 0.9 && !welt.hauptstrasse().is_empty())
                .then(|| zeile(&welt.vorschlag(welt.hauptstrasse(), welt.beste_decke())))
                .flatten(),
            nein,
        };
    }
    /// How far the point lies from the glowing line.
    pub fn weit(&self, o: Ort) -> f32 {
        self.zuege.iter().map(|z| naechster(z, o).0).fold(f32::MAX, f32::min)
    }
    /// Goes on from here: from an end it makes the same line longer, from the middle a branch.
    pub fn weiter(&mut self, welt: &Welt, gezogen: &[Ort]) {
        let Some(&start) = gezogen.first() else { return };
        let mut neu = welt.freihand(gezogen);
        if let Some(z) = self.zuege.iter_mut().min_by(|a, b| naechster(a, start).0.total_cmp(&naechster(b, start).0)) {
            let (_, s) = naechster(z, start);
            let l = laenge(z);
            if s < 3. || s > l - 3. {
                if s < 3. {
                    z.reverse();
                }
                neu.retain(|p| naechster(z, *p).0 > 1.2);
                let mut alles = std::mem::take(z);
                alles.append(&mut neu);
                *z = welt.freihand(&alles);
                neu = vec![];
            } else if let Some(p) = neu.first_mut() {
                *p = punkt(z, s).0;
            }
        }
        if neu.len() > 1 {
            self.zuege.push(neu);
        }
        self.haupt = false;
        self.rechne(welt);
    }
}
/// A veil over the breadth of the road and a bright edge on both sides; red where it cannot go.
pub fn leuchte(zeichen: &mut Zeichen, welt: &Welt, zuege: &[Vec<Ort>], breit: f32, farbe: Color, rot: Color) {
    for z in zuege {
        let mut lauf: Vec<Ort> = vec![];
        let mut geht = true;
        let mut male = |lauf: &[Ort], geht: bool| {
            let f = if geht { farbe } else { rot };
            zeichen.band(welt, lauf, breit, Color { a: f.a * 0.5, ..f }, false);
            // A dark seam under the bright one, sand is as bright as gold.
            for s in [-0.5, 0.5] {
                zeichen.neben(welt, lauf, breit * s, 0.56, Color::from_rgba(0.13, 0.06, 0.01, 0.5));
                zeichen.neben(welt, lauf, breit * s, 0.32, f);
            }
        };
        for &p in z {
            let frei = welt.strasse_frei(p).is_ok();
            if frei != geht && !lauf.is_empty() {
                male(&lauf, geht);
                lauf = lauf.last().copied().into_iter().collect();
            }
            geht = frei;
            lauf.push(p);
        }
        male(&lauf, geht);
    }
}
/// Length, price and use of a line that is just being drawn.
pub fn hand(welt: &Welt, z: &[Ort]) -> Hand {
    Strecke::neu(welt, vec![z.to_vec()], false).angebot.hand()
}
