//! Something the lord may decide: who comes with it, where, for how long, the ways out of it with what they cost, and what comes of them.
//! Every module may register one with `Welt::anmelden`; when it is shown the director decides, see regisseur.rs.
//! Here are only numbers. The words stand under the same `Fall` in bild/src/texte/gelegenheit.rs.
use crate::dank::Zug;
use crate::wirkt::{Nachhall, UNSICHTBAR, Wen};
use crate::{Ort, Ware, Welt};
use serde::{Deserialize, Serialize};

/// What it is about: the module it comes from, and its number there. Saves remember the numbers, so new ones go to the end.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Fall {
    /// Among the people here, see faelle.rs.
    Dorf(u8),
    Markt(u8),
    Winter(u8),
    Land(u8),
    Herrschaft(u8),
    Einleitung(u8),
    /// What our own people get up to, see vergehen.rs.
    Vergehen(u8),
}
/// How much it hurries. The later ones come first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
pub enum Drang {
    /// May wait for a quiet minute.
    #[default]
    Ruhig,
    /// Today still.
    Bald,
    /// As soon as there is a place.
    Jetzt,
}
/// What people say of the lord. Two and two pull at the same rope.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Ruf {
    Streng,
    Mild,
    Geizig,
    Freigebig,
    Gerecht,
    Parteiisch,
}
impl Ruf {
    /// Which rope, and which way.
    fn seil(self) -> (usize, f32) {
        match self {
            Ruf::Streng => (0, 1.),
            Ruf::Mild => (0, -1.),
            Ruf::Geizig => (1, 1.),
            Ruf::Freigebig => (1, -1.),
            Ruf::Gerecht => (2, 1.),
            Ruf::Parteiisch => (2, -1.),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Seite {
    /// Who comes with it.
    Er,
    /// The other one.
    Sie,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Folge {
    Taler(i32),
    Ware(Ware, i32),
    /// Thanks to the lord, or a grudge against him, in this house; in every house.
    Dank(Seite, f32),
    DankAllen(f32),
    /// The two houses like each other better, or less.
    Bund(f32),
    Ruf(Ruf),
    /// After so many whole days this comes of it, with the same people.
    Spaeter(Fall, f32),
    /// The module it comes from does the rest, see `Welt::eigene_folge`.
    Eigen(u16),
}
/// One way out of it.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Weg {
    pub taler: i32,
    pub ware: Option<(Ware, u16)>,
    pub folgen: Vec<Folge>,
}
impl Weg {
    pub fn neu(folgen: &[Folge]) -> Self {
        Self { folgen: folgen.to_vec(), ..Self::default() }
    }
    pub fn kostet(self, taler: i32) -> Self {
        Self { taler, ..self }
    }
    pub fn gibt(self, w: Ware, n: u16) -> Self {
        Self { ware: Some((w, n)), ..self }
    }
}
impl Weg {
    /// What it costs and brings right away, one sign each.
    pub fn zuege(&self) -> Vec<Zug> {
        let (mut taler, mut waren) = (-self.taler, self.ware.map_or(vec![], |(w, n)| vec![(w, -(n as i32))]));
        for f in &self.folgen {
            match *f {
                Folge::Taler(n) => taler += n,
                Folge::Ware(w, n) => match waren.iter_mut().find(|x| x.0 == w) {
                    Some(x) => x.1 += n,
                    None => waren.push((w, n)),
                },
                _ => {}
            }
        }
        let taler = Some(Zug::Taler(taler)).filter(|_| taler != 0);
        taler.into_iter().chain(waren.into_iter().filter(|x| x.1 != 0).map(|(w, n)| Zug::Ware(w, n))).collect()
    }
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Gelegenheit {
    pub id: u32,
    pub was: Fall,
    /// Who shows it, and who else it is about.
    pub mensch: u32,
    pub zweiter: Option<u32>,
    /// Their names, for the words afterwards too.
    pub namen: String,
    pub ort: Ort,
    pub drang: Drang,
    /// Real seconds for an answer, if it hurries. Without it people wait for minutes, see `GEDULDIG`. It rests in a fight, and while the lord
    /// reads or builds.
    pub frist: Option<f32>,
    /// So many of them are gone.
    #[serde(default)]
    pub steht: f32,
    pub wege: Vec<Weg>,
    /// What comes of it if nobody answers. It never costs the lord his name: silence offends nobody.
    pub sonst: Vec<Folge>,
    /// Not shown before, and never any more after this. By `Welt::spielzeit`, for the calendar runs away at night. Until it is registered
    /// both count from now.
    pub ab: f64,
    pub verfaellt: f64,
    /// The occasion in anlass.rs behind it. Then the ways here are only signs, and the answer goes there.
    #[serde(default)]
    pub quelle: Option<u32>,
    /// What in the village is behind it.
    #[serde(default)]
    pub woran: Option<crate::faelle::Woran>,
}
impl Gelegenheit {
    pub fn neu(was: Fall, mensch: u32) -> Self {
        Self {
            id: 0,
            was,
            mensch,
            zweiter: None,
            namen: String::new(),
            ort: [0.; 2],
            drang: Drang::Ruhig,
            frist: None,
            steht: 0.,
            wege: vec![],
            sonst: vec![],
            ab: 0.,
            verfaellt: f64::MAX,
            quelle: None,
            woran: None,
        }
    }
    /// Real seconds left, and all there were.
    pub fn rest(&self) -> Option<(f32, f32)> {
        self.frist.map(|f| ((f - self.steht).max(0.), f))
    }
    pub fn mit(self, zweiter: u32) -> Self {
        Self { zweiter: Some(zweiter), ..self }
    }
    pub fn bei(self, ort: Ort) -> Self {
        Self { ort, ..self }
    }
    pub fn drang(self, drang: Drang) -> Self {
        Self { drang, ..self }
    }
    pub fn frist(self, sekunden: f32) -> Self {
        Self { frist: Some(sekunden), ..self }
    }
    pub fn weg(mut self, w: Weg) -> Self {
        self.wege.push(w);
        self
    }
    pub fn sonst(self, folgen: &[Folge]) -> Self {
        Self { sonst: folgen.to_vec(), ..self }
    }
    /// Real seconds from now: not before, and never any more after that.
    pub fn von_bis(self, ab: f32, verfaellt: f32) -> Self {
        Self { ab: ab as f64, verfaellt: verfaellt as f64, ..self }
    }
}
/// What was decided, and when: for what follows from it, and so that nothing comes twice.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Urteil {
    pub was: Fall,
    /// None if nobody answered.
    pub weg: Option<u8>,
    /// By `Welt::spielzeit`.
    pub zeit: f64,
}
/// One step on a rope of the name.
const SCHRITT: f32 = 0.2;
/// From here on people say so.
pub const BEKANNT: f32 = 0.35;
/// From here on two houses are friends, or cannot stand each other.
pub const FREUNDE: f32 = 0.4;
/// So much of a verdict against somebody is swallowed if the lord is known to be just.
const VERTRAUEN: f32 = 0.5;

/// What people say of the lord: strict, tight-fisted, just; each from -1 to 1.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Leumund(pub [f32; 3]);
impl Leumund {
    pub fn gilt(&self, r: Ruf) -> bool {
        let (k, s) = r.seil();
        self.0[k] * s >= BEKANNT
    }
    /// The old name fades a little with every new deed.
    pub(crate) fn zieh(&mut self, r: Ruf) {
        let (k, s) = r.seil();
        self.0[k] = (self.0[k] * 0.95 + s * SCHRITT).clamp(-1., 1.);
    }
    /// What he is known for most.
    pub fn vor_allem(&self) -> Option<Ruf> {
        use Ruf::*;
        let staerke = |r: Ruf| {
            let (k, s) = r.seil();
            self.0[k] * s
        };
        [Streng, Mild, Geizig, Freigebig, Gerecht, Parteiisch].into_iter().filter(|&r| self.gilt(r)).max_by(|a, b| staerke(*a).total_cmp(&staerke(*b)))
    }
}
impl Welt {
    /// How two houses stand to each other: 1 good friends .. -1 not a word.
    pub fn bund(&self, a: u32, b: u32) -> f32 {
        let p = (a.min(b), a.max(b));
        self.regie.bande.iter().find(|x| (x.0, x.1) == p).map_or(0., |x| x.2)
    }
    pub(crate) fn verbinde(&mut self, a: u32, b: u32, wie: f32) {
        if a == b || wie == 0. {
            return;
        }
        let p = (a.min(b), a.max(b));
        match self.regie.bande.iter_mut().find(|x| (x.0, x.1) == p) {
            Some(x) => x.2 = (x.2 + wie).clamp(-1., 1.),
            None => self.regie.bande.push((p.0, p.1, wie.clamp(-1., 1.))),
        }
    }
    /// The best friends of this house, or those it cannot stand.
    pub fn verbunden(&self, haus: u32, freunde: bool) -> impl Iterator<Item = u32> {
        let zaehlt = move |x: f32| if freunde { x >= FREUNDE } else { x <= -FREUNDE };
        self.regie.bande.iter().filter(move |x| (x.0 == haus || x.1 == haus) && zaehlt(x.2)).map(move |x| x.0 + x.1 - haus)
    }
    /// Every question that is open just now.
    pub fn gelegenheiten(&self) -> &[Gelegenheit] {
        &self.regie.offen
    }
    pub fn leumund(&self) -> crate::gelegenheit::Leumund {
        self.regie.leumund
    }
    pub fn gelegenheit(&self, id: u32) -> Option<&Gelegenheit> {
        self.regie.offen.iter().find(|g| g.id == id)
    }
    /// What this one has on their mind, or is part of.
    pub fn gelegenheit_von(&self, mensch: u32) -> Option<&Gelegenheit> {
        let v = &self.regie.offen;
        v.iter().find(|g| g.mensch == mensch).or_else(|| v.iter().find(|g| g.zweiter == Some(mensch)))
    }
    /// Who is pleased with this way and who is not, the one who asks first.
    pub fn weg_nachhall(&self, g: &Gelegenheit, k: usize) -> Vec<Nachhall> {
        let Some(w) = g.wege.get(k) else { return vec![] };
        let summe = |wen: Option<Seite>| {
            w.folgen
                .iter()
                .map(|f| match (*f, wen) {
                    (Folge::Dank(s, x), Some(wen)) if s == wen => self.geschluckt(x),
                    (Folge::DankAllen(x), _) => x,
                    _ => 0.,
                })
                .sum::<f32>()
        };
        let eins = |wer: Wen, x: f32| Nachhall { wer, wie: [x, x] };
        let mut v = vec![eins(Wen::Mensch(g.mensch), summe(Some(Seite::Er)))];
        v.extend(g.zweiter.map(|z| eins(Wen::Mensch(z), summe(Some(Seite::Sie)))));
        v.push(match summe(None) {
            // It was him, or it was not.
            x if self.urteil_wackelt(g, k) => Nachhall { wer: Wen::Dorf, wie: [crate::vergehen::IRRTUM, 0.04f32.max(x)] },
            x => eins(Wen::Dorf, x),
        });
        v.retain(|n| n.wie[0].abs() >= UNSICHTBAR);
        v
    }
    /// Whoever trusts the verdict swallows half of it.
    fn geschluckt(&self, wie: f32) -> f32 {
        if wie < 0. && self.regie.leumund.gilt(Ruf::Gerecht) { wie * VERTRAUEN } else { wie }
    }
    /// Whether the purse and the stores are up to this way.
    pub fn weg_moeglich(&self, g: &Gelegenheit, k: u8) -> bool {
        if let Some(q) = g.quelle {
            return self.anlaesse().iter().any(|a| a.id == q && self.anlass_wege(a).get(k as usize).is_some_and(|w| w.geht));
        }
        self.vergehen_moeglich(g, k)
            && g.wege.get(k as usize).is_some_and(|w| {
                w.taler <= self.taler.max(0) && w.ware.is_none_or(|(w, n)| if g.was == crate::stunde::KRAEMER { self.verkaufbar(w, n) } else { self.bestand(w) >= n as u32 })
            })
    }
    pub(crate) fn richte(&mut self, id: u32, k: u8) -> bool {
        let Some(i) = self.regie.offen.iter().position(|g| g.id == id) else { return false };
        if !self.weg_moeglich(&self.regie.offen[i], k) {
            return false;
        }
        if let Some(q) = self.regie.offen[i].quelle {
            return self.anlass_antwort(q, k);
        }
        let g = self.regie.offen.remove(i);
        let w = g.wege[k as usize].clone();
        if w.taler != 0 {
            self.bucht(crate::kasse::Posten::Dank, -w.taler);
        }
        if let Some((w, n)) = w.ware {
            self.nimm_irgendwo(w, n);
        }
        if crate::vollzug::art(g.was, k).0 == crate::vollzug::Art::Gleich {
            self.folgen_tragen(&g, &w.folgen);
            if matches!(g.was, crate::stunde::KRAEMER | crate::stunde::GRUSS) {
                self.gast_verabschieden(&g, k);
            }
            self.beschlossen(&g, Some(k));
            return true;
        }
        // What has to be done first comes when it is done, see vollzug.rs.
        let jetzt: Vec<Folge> = w.folgen.iter().copied().filter(|f| !crate::vollzug::erst_getan(f)).collect();
        self.folgen_tragen(&g, &jetzt);
        let bund = self.sogleich(&g, Some(k));
        self.vollzug_beginnt(&g, k, bund);
        true
    }
    pub(crate) fn folgen_tragen(&mut self, g: &Gelegenheit, folgen: &[Folge]) {
        let haus = |w: &Self, s: Seite| w.wer(if s == Seite::Er { Some(g.mensch) } else { g.zweiter }?).map(|m| m.haushalt);
        let (er, sie) = (haus(self, Seite::Er), haus(self, Seite::Sie));
        for f in folgen {
            match *f {
                Folge::Taler(n) => self.bucht(crate::kasse::Posten::Dank, n),
                Folge::Ware(w, n) if n < 0 => self.nimm_irgendwo(w, n.unsigned_abs() as u16),
                Folge::Ware(w, n) => {
                    // It lies where it is about, and somebody carries it to the store.
                    self.mache(w, n as u16);
                    self.lege_dazu(g.ort, w, n as u16);
                }
                Folge::Dank(s, wie) => {
                    let wie = self.geschluckt(wie);
                    if let Some(h) = if s == Seite::Er { er } else { sie } {
                        self.geholfen(h, wie);
                    }
                }
                Folge::DankAllen(wie) => self.haushalte.iter_mut().for_each(|h| h.entscheidung(|h| h.dank = (h.dank + wie).clamp(-1., 1.))),
                Folge::Bund(wie) => {
                    if let (Some(a), Some(b)) = (er, sie) {
                        self.verbinde(a, b, wie);
                    }
                }
                Folge::Ruf(r) => self.regie.leumund.zieh(r),
                Folge::Spaeter(was, tage) => self.spaeter_mehr(g, was, tage),
                Folge::Eigen(n) => self.eigene_folge(g, n),
            }
        }
        self.launen();
    }
    /// Here every module hooks in what only it can do.
    fn eigene_folge(&mut self, g: &Gelegenheit, n: u16) {
        match g.was {
            Fall::Herrschaft(_) => self.nachbar_merkt(g, n),
            Fall::Dorf(crate::faelle::KRAEHEN) => {
                // On the field of whoever asked, or on the nearest one if they have changed their trade since.
                let acker = |b: &&crate::Bau| b.art == crate::Art::Acker && b.fertig();
                let seiner = self.wer(g.mensch).and_then(|m| m.arbeit).and_then(|id| self.bau(id)).filter(acker);
                let nah = || self.bauten.iter().filter(acker).min_by(|a, b| crate::abstand(a.ort, g.ort).total_cmp(&crate::abstand(b.ort, g.ort)));
                if let Some(id) = seiner.or_else(nah).map(|b| b.id) {
                    self.bau_mut(id).unwrap().scheuche = true;
                }
            }
            Fall::Vergehen(_) => self.vergehen_folge(g, n),
            Fall::Dorf(_) | Fall::Markt(_) | Fall::Winter(_) | Fall::Land(_) | Fall::Einleitung(_) => {}
        }
    }
}
