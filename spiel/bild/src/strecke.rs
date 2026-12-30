//! One road tool. The current line is a preview, only releasing the mouse places an order.
use crate::{nebenan::Nebenan, tafel::Hand, texte, zeichen::Zeichen};
use godot::prelude::*;
use regeln::{
    Art, Befehl, Ort, Welt, abstand,
    strasse::{Bruecke, Brueckenfehler, Decke, Wegenetz, gleichmaessig, laenge, naechster},
};
use std::sync::mpsc::{Receiver, Sender, channel};

#[derive(Default, Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Arbeit {
    #[default]
    Ziehen,
    Ausbauen,
    Bruecke,
    Entfernen,
}

/// The raster gives us intersections, but its centre may differ by a metre
/// from the stones. For removal keep the actual centre lines up to those junctions.
#[derive(Default)]
pub struct Netz {
    pfade: Wegenetz,
    fest: Vec<Vec<Ort>>,
}
impl Netz {
    pub fn neu(mut pfade: Wegenetz, strassen: &[regeln::strasse::Strasse]) -> Self {
        pfade.glaetten();
        let knoten: Vec<_> = pfade.knoten.iter().enumerate().filter(|(k, _)| pfade.grad(*k) > 2).map(|(_, p)| *p).collect();
        let mut fest = vec![];
        for s in strassen {
            let z = &s.punkte;
            let l = laenge(z);
            let mut schnitte: Vec<_> = knoten.iter().map(|&p| naechster(z, p)).filter(|&(d, m)| d < 2.5 && m > 2. && m < l - 2.).map(|(_, m)| m).collect();
            schnitte.sort_by(f32::total_cmp);
            let mut ab = 0.;
            for bis in schnitte.into_iter().chain([l]) {
                if bis - ab > 1.2 {
                    fest.push(regeln::strasse::teil(z, ab, bis));
                    ab = bis;
                }
            }
        }
        Self { pfade, fest }
    }
    pub fn stueck(&self, p: Ort, weit: f32, abtrag: bool) -> Option<&Vec<Ort>> {
        // A bridge can break the trail raster into several edges. Both
        // upgrading and lifting use the same uninterrupted built stretch.
        let nah = |z: &Vec<Ort>| naechster(z, p).0;
        let fest = self.fest.iter().map(|z| (nah(z), z)).filter(|(d, _)| *d < weit.min(1.8)).min_by(|a, b| a.0.total_cmp(&b.0));
        if abtrag || fest.is_some() {
            return fest.map(|(_, z)| z);
        }
        self.pfade.kanten.iter().map(|(_, _, z)| (nah(z), z)).filter(|(d, _)| *d < weit).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, z)| z)
    }
}

/// A segment owns one snapshot. Moving the pointer replaces queued destinations.
/// Dropping the sender ends the search when the segment changes.
struct Suche {
    hin: Sender<Ort>,
    her: Receiver<(Ort, Vec<Ort>)>,
    ziel: Option<Ort>,
    da: Option<(Ort, Vec<Ort>)>,
}
impl Suche {
    fn neu(w: &Welt, von: Ort) -> Self {
        let w = w.clone();
        let (hin, empfang) = channel();
        let (antwort, her) = channel();
        std::thread::spawn(move || {
            let mut weg = w.handwege(von);
            while let Ok(p) = empfang.recv() {
                let p = empfang.try_iter().last().unwrap_or(p);
                if antwort.send((p, weg(p))).is_err() {
                    break;
                }
            }
        });
        Self { hin, her, ziel: None, da: None }
    }
    fn bis(&mut self, p: Ort) -> Option<&Vec<Ort>> {
        if self.ziel != Some(p) {
            self.ziel = Some(p);
            let _ = self.hin.send(p);
        }
        if let Some(antwort) = self.her.try_iter().last() {
            self.da = Some(antwort);
        }
        self.da.as_ref().map(|(_, z)| z)
    }
}

pub struct Auftrag {
    ids: Vec<u32>,
    von: Option<Ort>,
    abtrag: bool,
}
impl Auftrag {
    pub fn offen(&self, w: &Welt) -> bool {
        self.ids.iter().any(|&id| w.bau(id).is_some_and(|b| b.art == Art::Weg && b.abriss() == self.abtrag))
    }
}
#[derive(Default)]
pub struct Werkzeug {
    pub arbeit: Arbeit,
    /// Remember the player's choice. Gravel already laid can only be improved with paving.
    pub decke: Decke,
    pub belag: Decke,
    pub start: Option<Ort>,
    pub auftraege: Vec<Auftrag>,
    pub hand: Hand,
    pub ring: Option<Ort>,
    zuletzt: Option<Ort>,
    pub linien: Vec<Vec<Ort>>,
    pub bruecken: Vec<Bruecke>,
    pub auswahl: Vec<Vec<Ort>>,
    suche: Option<Suche>,
}
impl Werkzeug {
    pub fn ansetzen(&mut self, p: Option<Ort>) {
        self.start = p;
        self.zuletzt = None;
        self.suche = None;
        self.auswahl.clear();
    }
    pub fn wechsel(&mut self, a: Arbeit) {
        self.ansetzen(None);
        self.arbeit = a;
    }
    pub fn neu(&mut self, w: &Welt) {
        *self = Self { decke: if w.pflaster_erlaubt() { self.decke } else { Decke::Kies }, ..Self::default() };
    }
    pub fn los(&mut self, w: &mut Nebenan, netz: &Netz, p: Ort, gemalt: &[Ort]) -> &'static str {
        self.vorschau(w, netz, p, gemalt, true);
        let zieht = self.arbeit == Arbeit::Ziehen;
        let ziel = self.ring.unwrap_or(p);
        // Keep the anchor if the player points inside a building. Otherwise
        // the command would leave two half roads on either side of the house.
        if zieht && matches!(self.hand, Hand::Strasse(_, _, _, Some(_))) {
            return "fehler";
        }
        if zieht && self.start.is_none() && self.linien.is_empty() {
            self.ansetzen(Some(ziel));
            return "knopf";
        }
        let vor = w.bauten.len();
        let abtrag = self.arbeit == Arbeit::Entfernen;
        if abtrag {
            for z in &self.linien {
                let _ = w.befehl(Befehl::Rueckbau(z.clone()));
            }
        } else if !self.linien.is_empty() {
            let _ = w.befehl(Befehl::Strasse { zuege: self.linien.clone(), decke: self.belag });
        }
        let ids: Vec<_> = w.bauten.iter().skip(vor).filter(|b| b.art == Art::Weg).map(|b| b.id).collect();
        if ids.is_empty() {
            return "fehler";
        }
        self.auftraege.push(Auftrag { ids, von: self.start, abtrag });
        self.ansetzen(zieht.then_some(ziel));
        self.zuletzt = (!zieht).then_some(p);
        "stone"
    }
    pub fn zurueck(&mut self, w: &mut Nebenan) -> &'static str {
        while let Some(a) = self.auftraege.pop() {
            if !a.offen(w) {
                continue;
            }
            // One order can include several groups. Cancelling one member toggles its whole group.
            for id in a.ids {
                if w.bau(id).is_some_and(|b| b.abriss() == a.abtrag) {
                    let _ = w.befehl(Befehl::Abriss(id));
                }
            }
            self.ansetzen(a.von.filter(|_| self.arbeit == Arbeit::Ziehen));
            return "swipe";
        }
        "fehler"
    }
    pub fn vorschau(&mut self, w: &Welt, netz: &Netz, p: Ort, pinsel: &[Ort], klick: bool) {
        use Arbeit::*;
        self.ring = None;
        self.hand = Hand::Leer;
        self.bruecken.clear();
        self.linien.clear();
        self.belag = self.decke;
        // The freshly placed order must not immediately be reported as an obstruction.
        if !klick && pinsel.is_empty() && self.zuletzt.is_some_and(|o| abstand(o, p) < 0.6) {
            return;
        }
        self.zuletzt = None;
        let mut d = self.decke;
        let fehler = |s: &str| Hand::Strasse(0, vec![], None, Some(s.into()));
        let mut name = None;
        match self.arbeit {
            Bruecke => match w.brueckenvorschlag(p, d) {
                Ok((b, v)) => {
                    self.bruecken.push(b);
                    self.linien = v.zuege;
                    name = Some(if d == Decke::Kies { "Holzsteg" } else { "Steinbrücke" });
                }
                Err(e) => {
                    self.hand = fehler(match e {
                        Brueckenfehler::KeinBach => "Kein Bach",
                        Brueckenfehler::ZuBreit => "Bach zu breit",
                        Brueckenfehler::Grund(n) => texte::kurz(n),
                    });
                    return;
                }
            },
            Ziehen => {
                self.ring = w.weganschluss(&netz.pfade, p);
                let ziel = self.ring.unwrap_or(p);
                if pinsel.first().is_some_and(|&o| abstand(o, p) > 2. || laenge(pinsel) > 2.) {
                    let mut z = pinsel.to_vec();
                    z[0] = w.weganschluss(&netz.pfade, z[0]).unwrap_or(z[0]);
                    z.push(ziel);
                    self.linien.push(w.freihand(&z));
                } else if let Some(von) = self.start {
                    if abstand(von, ziel) < 1.5 {
                        return;
                    }
                    if klick {
                        let z =
                            self.suche.as_ref().and_then(|suche| suche.da.as_ref()).filter(|(q, _)| *q == ziel).map(|(_, z)| z.clone()).unwrap_or_else(|| w.handwege(von)(ziel));
                        self.linien.push(z);
                    } else if let Some(z) = self.suche.get_or_insert_with(|| Suche::neu(w, von)).bis(ziel) {
                        self.linien.push(z.clone());
                    }
                } else {
                    if let Err(n) = w.strasse_frei(ziel) {
                        self.hand = fehler(texte::kurz(n));
                    }
                    return;
                }
            }
            Ausbauen | Entfernen => {
                if !self.auswahl.is_empty() && laenge(pinsel) < 2. && self.auswahl.iter().any(|z| naechster(z, p).0 < 2.) {
                    self.linien.clone_from(&self.auswahl);
                } else {
                    let mut punkte = pinsel.to_vec();
                    punkte.push(p);
                    let orte = if punkte.len() > 1 && laenge(&punkte) > 1. { gleichmaessig(&punkte, 1.) } else { vec![p] };
                    for q in orte {
                        if let Some(z) = netz.stueck(q, 1.8, self.arbeit == Entfernen)
                            && !self.linien.contains(z)
                        {
                            self.linien.push(z.clone());
                        }
                    }
                }
                if self.linien.is_empty() {
                    self.hand = fehler("Kein Weg");
                    return;
                }
                if self.arbeit == Entfernen {
                    let (l, v) = w.weg_ertrag(&self.linien);
                    self.hand = if l < 0.5 {
                        fehler("Kein befestigter Weg")
                    } else {
                        Hand::Strasse(l.round() as u32, v.paare().map(|(w, n)| (w as u8, n, false)).collect(), None, Some("zurück".into()))
                    };
                    return;
                }
            }
        }
        if self.linien.is_empty() {
            return;
        }
        // A single stroke has one price and one surface, including when it crosses both gravel and dirt.
        if self.arbeit == Ausbauen && d == Decke::Kies && w.pflaster_erlaubt() && self.linien.iter().any(|z| z.get(z.len() / 2).is_some_and(|&p| w.land.fest(p) == 1)) {
            d = Decke::Pflaster;
            self.belag = d;
        }
        let v = w.vorschlag(&self.linien, d);
        if name.is_none() {
            self.bruecken = w.wegbruecken(&v);
        }
        let preis = v.kosten.paare().map(|(x, n)| (x as u8, n, w.gezaehlt(x)[0] < n as u32)).collect();
        let nein = self.linien.iter().flatten().find_map(|&p| w.strasse_frei(p).err()).or(v.nein).map(|n| texte::kurz(n).to_owned());
        self.hand = if v.neu.is_empty() {
            fehler(nein.as_deref().unwrap_or("Schon befestigt"))
        } else if let Some(name) = name {
            Hand::Preis(name, preis, None, None)
        } else {
            Hand::Strasse(v.laenge.round() as u32, preis, Some(w.gewinn(&v.neu, d)[0].map(|x| (x * 100.).round() as i32)), nein)
        };
    }
}
/// A veil over the breadth of the road and a bright edge on both sides; red where it cannot go.
pub fn leuchte(zeichen: &mut Zeichen, welt: &Welt, zuege: &[Vec<Ort>], breit: f32, farbe: Color, rot: Color) {
    for z in zuege {
        let mut lauf: Vec<Ort> = vec![];
        let mut geht = true;
        let mut male = |lauf: &[Ort], geht: bool| {
            let f = if geht { farbe } else { rot };
            zeichen.matte(welt, lauf, breit, Color { a: f.a * 0.6, ..f });
            for s in [-0.5, 0.5] {
                zeichen.neben(welt, lauf, breit * s, 0.26, f);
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

#[test]
fn ein_strich_waehlt_jeden_arm_nur_einmal() {
    let w = Welt::neu(1);
    let netz = Wegenetz {
        knoten: vec![[0., 0.], [8., 0.], [16., 0.], [8., 8.]],
        kanten: vec![(0, 1, vec![[0., 0.], [8., 0.]]), (1, 2, vec![[8., 0.], [16., 0.]]), (1, 3, vec![[8., 0.], [8., 8.]])],
    };
    let mut werk = Werkzeug::default();
    werk.wechsel(Arbeit::Ausbauen);
    werk.vorschau(&w, &Netz::neu(netz.clone(), &[]), [2., 0.], &[[2., 0.], [14., 0.]], true);
    assert_eq!(werk.linien.len(), 2);
    assert_eq!(werk.linien[0][0], [0., 0.]);
    assert_eq!(werk.linien[1][0], [8., 0.]);
}

#[test]
fn fuenf_klicks_vier_auftraege_und_wieder_zurueck() {
    let mut w = Welt::neu(1);
    w.offen = regeln::wunsch::REIHE.len() - 1;
    w.schritt();
    let mut werk = Werkzeug::default();
    let netz = Netz::default();
    let z = (-45..45)
        .map(|k| k as f32)
        .find(|&z| {
            (18..=50).all(|x| {
                let o = [x as f32, z];
                w.strasse_frei(o).is_ok() && w.weganschluss(&netz.pfade, o).is_none()
            })
        })
        .unwrap();
    let mut w = Nebenan::neu(w);
    let vorher = w.bauten.len();
    let p = |i: usize| [18. + 8. * i as f32, z];
    for i in 0..=4 {
        let laut = werk.los(&mut w, &netz, p(i), &[p(i)]);
        assert_eq!(laut, if i == 0 { "knopf" } else { "stone" });
        assert_eq!(werk.start, Some(p(i)));
        assert_eq!(werk.auftraege.len(), i);
    }
    let haus = w.bauten[1].ort;
    assert_eq!(werk.los(&mut w, &netz, haus, &[haus]), "fehler");
    assert_eq!(werk.start, Some(p(4)));
    assert_eq!(werk.auftraege.len(), 4);
    for i in (0..4).rev() {
        assert_eq!(werk.zurueck(&mut w), "swipe");
        assert_eq!(werk.start, Some(p(i)));
        assert_eq!(werk.auftraege.len(), i);
    }
    assert_eq!(w.bauten.len(), vorher);
    werk.ansetzen(None);
    assert_eq!(werk.los(&mut w, &netz, p(3), &[p(0), p(1), p(2)]), "stone");
    assert_eq!(werk.start, Some(p(3)));
    assert_eq!(werk.auftraege.len(), 1);
    assert_eq!(werk.zurueck(&mut w), "swipe");
    assert_eq!(w.bauten.len(), vorher);
    assert_eq!(werk.start, None);
}

#[test]
fn ueber_die_bruecke_bis_zur_kreuzung_beim_ausbauen_und_entfernen() {
    // The path raster has a gap over water at x=8. Only x=20 is a junction.
    let netz = Wegenetz {
        knoten: vec![[0., 0.], [6., 0.], [10., 0.], [20., 0.], [20., 8.], [32., 0.]],
        kanten: vec![(0, 1, vec![[0., 0.], [6., 0.]]), (2, 3, vec![[10., 0.], [20., 0.]]), (3, 4, vec![[20., 0.], [20., 8.]]), (3, 5, vec![[20., 0.], [32., 0.]])],
    };
    let n = Netz::neu(netz, &[regeln::strasse::Strasse { punkte: vec![[0., 0.], [32., 0.]], decke: Decke::Kies }]);
    for abtrag in [false, true] {
        assert_eq!(n.stueck([4., 0.], 1.8, abtrag).unwrap(), &vec![[0., 0.], [20., 0.]]);
        assert_eq!(n.stueck([25., 0.], 1.8, abtrag).unwrap(), &vec![[20., 0.], [32., 0.]]);
    }
}
