//! Whether people can live in a freshly thrown valley, and what there is plenty of.
use crate::bauen::{Nein, STEGE};
use crate::hof::PLATZ;
use crate::{Art, Art::*, Ort, Ware, Welt, abstand, tal::Talart};

/// Metres from the square to where the people of a village still go every day.
const ZU_FUSS: f32 = 90.;
/// What one finds within reach of the first houses.
#[derive(Clone, Debug, Default)]
pub struct Befund {
    pub haeuser: usize,
    pub aecker: usize,
    pub stege: usize,
    pub brueche: usize,
    pub stollen: usize,
    /// Ripe trees within reach of the first woodcutters, on our own land, and in the whole valley.
    pub holz: [usize; 3],
    /// Loads in our own veins and in those of the neighbours.
    pub erz: [u32; 2],
    /// How much corn our own level ground would bear, and that of the granary.
    pub korn: [f32; 2],
    /// Metres of shore we get to.
    pub ufer: usize,
}
impl Befund {
    /// Trees that end in a hearth: our own, and a share of those the neighbours keep.
    fn brennholz(&self) -> f32 {
        self.holz[1] as f32 + 0.25 * (self.holz[2] - self.holz[1]) as f32
    }
}
impl Welt {
    fn stuende(&self, art: Art, o: Ort, dreh: f32) -> bool {
        matches!(self.grund_passt(art, o, dreh), Ok(_) | Err(Nein::OhneHaus | Nein::Voll))
    }
    /// Downhill from here.
    fn hang(&self, o: Ort) -> f32 {
        let y = |x: f32, z: f32| self.land.y([o[0] + x, o[1] + z]);
        (y(-2., 0.) - y(2., 0.)).atan2(y(0., -2.) - y(0., 2.))
    }
    /// How many of these find room side by side, up to `genug`.
    fn plaetze(&self, art: Art, luft: f32, genug: usize, orte: impl Iterator<Item = Ort>) -> usize {
        let mut da: Vec<Ort> = vec![];
        for o in orte {
            if da.iter().any(|d| abstand(*d, o) < luft) {
                continue;
            }
            let hang = self.hang(o);
            if self.stuende(art, o, hang) || !art.anbau() && self.stuende(art, o, hang + 0.8) {
                da.push(o);
                if da.len() >= genug {
                    break;
                }
            }
        }
        da.len()
    }
    /// Robbers can sit here: dry, within reach, and not on our doorstep.
    pub(crate) fn lager_gut(&self, o: Ort) -> bool {
        let nah = self.karte.nah(o).is_some_and(|f| abstand(self.land.ort(f), o) < 3.);
        nah && self.land.y(o) >= 0.5 && !self.land.ist_fels(o) && abstand(o, PLATZ) >= 62. && self.land.wesen.einfahrt.is_none_or(|e| abstand(o, e) >= 30.)
    }
    /// Why nobody could live here, if so.
    pub fn unbewohnbar(&self) -> Option<&'static str> {
        let (l, k) = (&self.land, &self.karte);
        let nah = |p: Ort, weit: f32| k.nah(p).is_some_and(|f| abstand(l.ort(f), p) < weit);
        let Some(ein) = l.wesen.einfahrt else { return None };
        let burg = self.bauten[0].tuer();
        if !nah(burg, 3.) || !self.bauten.iter().all(|b| nah(b.tuer(), 3.)) {
            return Some("Burg oder Haus zu");
        }
        if self.bauten.iter().any(|b| [[-6., 0.], [6., 0.], [0., -6.], [0., 6.]].iter().any(|d| l.y([b.ort[0] + d[0], b.ort[1] + d[1]]) < 0.6)) {
            return Some("Haus am Wasser");
        }
        // The road: from the rim of the valley to the well, without great detours.
        let Some(weg) = nah(ein, 1.4).then(|| k.suche(ein, PLATZ)).flatten() else { return Some("Straße zu") };
        let lang: f32 = weg.windows(2).map(|w| abstand(w[0], w[1])).sum();
        if lang > 1.55 * abstand(ein, PLATZ) {
            return Some("Straße krumm");
        }
        let tor = l.wesen.paesse.first().map_or(0., |w| *w);
        let rand = (0..40).map(|k| [116. + 0.3 * k as f32, tor]).map(|[r, w]| [r * w.sin(), r * w.cos()]).filter(|p| l.feld(*p).is_some()).last();
        if !rand.is_some_and(|p| nah(p, 9.) && k.suche(p, ein).is_some_and(|w| w.windows(2).map(|w| abstand(w[0], w[1])).sum::<f32>() < 90.)) {
            return Some("Pass zu");
        }
        // Everybody gets everywhere, wading if need be.
        let mut feld = vec![[0u32; 2]; l.gebiete.len()];
        let hier = |f: usize| {
            let p = l.ort(f);
            l.raster.xz(f).iter().all(|k| k % 2 == 0).then(|| (l.gebiet(p), (k.kosten[f] > 0) as u32, (!l.nass(p) && !l.fels[f] && l.steil(p) < 0.6) as u32))
        };
        for (g, geht, trocken) in crate::raster::verteilt(l.felder(), hier).into_iter().flatten() {
            feld[g] = [feld[g][0] + geht, feld[g][1] + trocken];
        }
        for (g, x) in l.gebiete.iter().enumerate() {
            let [geht, trocken] = feld[g];
            // In a whole land a wild corner may lie behind rocks, as long as most of it is no riddle.
            let viel = if g == 0 || l.raster.klein() { geht * 3 >= trocken * 2 } else { geht * 5 >= trocken * 2 };
            if geht < 220 || !viel || !nah(x.mitte, 9.) {
                return Some("Gebiet abgeschnitten");
            }
            if x.lager.is_some_and(|o| !self.lager_gut(o)) {
                return Some("Lager schlecht");
            }
        }
        for f in &l.wesen.furten {
            if !nah([(f[0] + f[2]) / 2., (f[1] + f[3]) / 2.], 1.6) || !nah([f[0], f[1]], 4.) || !nah([f[2], f[3]], 4.) {
                return Some("Furt zu");
            }
            // Nothing but gravel and shallow water from bank to bank.
            if (2..=8).map(|k| k as f32 / 10.).any(|t| {
                let p = [f[0] + (f[2] - f[0]) * t, f[1] + (f[3] - f[1]) * t];
                l.feld(p).is_none_or(|i| l.sperrt(p, i))
            }) {
                return Some("Furt zu");
            }
        }
        if self.adern.iter().any(|a| l.nass(a.ort)) {
            return Some("Ader im Wasser");
        }
        let b = self.befund();
        let karg = |a: bool, wort: &'static str| a.then_some(wort);
        // Many mouths on good corn land, and every one of them wants a warm hearth: open country may be short of wood, not without.
        let duenn = l.talart() == Talart::Weiherfeld && b.brennholz() < 440.;
        karg(b.holz[0] < 70 || duenn, "zu wenig Holz")
            .or(karg(b.stollen == 0, "keine Ader"))
            .or(karg(b.stege < 3, "kein Steg"))
            .or(karg(b.brueche < 2, "kein Stein"))
            .or(karg(b.aecker < 7, "kein Acker"))
            .or(karg(b.haeuser < if l.wesen.boden < 0.8 { 20 } else { 24 }, "kein Baugrund"))
    }
    pub fn befund(&self) -> Befund {
        self.befund_bis(f32::INFINITY)
    }
    /// The same, but trees, veins and corn count only this far from the square.
    fn befund_bis(&self, weit: f32) -> Befund {
        let l = &self.land;
        let nah = |p: Ort| abstand(p, PLATZ) < weit;
        let eigen = |p: Ort| l.gebiete[l.gebiet(p)].eigen;
        let ringsum = |weit: f32, schritt: f32| {
            let n = (weit / schritt).powi(2) as usize;
            (0..n).map(move |k| ((k as f32 + 0.5).sqrt() * schritt, k as f32 * 2.399)).map(|(r, a)| [PLATZ[0] + r * a.sin(), PLATZ[1] - 6. + r * a.cos()])
        };
        let mut b = Befund::default();
        for t in l.baeume.iter().filter(|t| t.reif() && nah(t.ort)) {
            let unser = eigen(t.ort);
            b.holz[0] += (unser && abstand(t.ort, PLATZ) < 66.) as usize;
            b.holz[1] += unser as usize;
            b.holz[2] += 1;
        }
        for a in self.adern.iter().filter(|a| nah(a.ort)) {
            let unser = eigen(a.ort);
            b.erz[!unser as usize] += a.menge as u32;
            b.stollen += (unser && self.stollenplatz(a.ort)) as usize;
        }
        let korn = |f: usize| {
            let p = l.ort(f);
            if l.raster.xz(f).iter().any(|k| k % 3 != 0) || !nah(p) || l.steil(p) > 0.25 || l.y(p) < 0.6 {
                return None;
            }
            let g = l.gebiet(p);
            let eigen = l.gebiete[g].eigen;
            (eigen || g == l.wesen.kornkammer).then(|| (eigen, 9. * self.boden(p).max(0.)))
        };
        for (eigen, viel) in crate::raster::verteilt(l.felder(), korn).into_iter().flatten() {
            b.korn[!eigen as usize] += viel;
        }
        let mut ufer: Vec<Ort> = (0..l.felder()).map(|f| l.ort(f)).filter(|&p| (-0.75..-0.25).contains(&l.y(p)) && abstand(p, PLATZ) < 84. && eigen(p)).collect();
        ufer.sort_by(|a, b| abstand(*a, PLATZ).total_cmp(&abstand(*b, PLATZ)));
        b.ufer = ufer.len();
        b.stege = self.plaetze(Fischer, STEGE + 1., 8, ufer.into_iter().step_by(2));
        let fels = ringsum(84., 1.5).filter(|&p| eigen(p) && (0..4).any(|k| l.ist_fels([p[0] + [3., -3., 0., 0.][k], p[1] + [0., 0., 3., -3.][k]])));
        b.brueche = self.plaetze(Steinbruch, 10., 5, fels);
        b.aecker = self.plaetze(Acker, 12., 40, ringsum(62., 2.6).filter(|&p| self.boden(p) > 0.42));
        b.haeuser = self.plaetze(Wohnhaus, 14., 60, ringsum(58., 2.4));
        b
    }
    /// How plenty bread, wood, ore and fish are here, 0 to 1, measured where they lie. In a wide land only what a village can reach on foot counts:
    /// the whole of it has plenty of everything.
    pub fn gaben(&self) -> [(Ware, f32); 4] {
        let b = self.befund_bis(if self.land.raster.klein() { f32::INFINITY } else { ZU_FUSS });
        let voll = |x: f32, viel: f32| (x / viel).clamp(0.06, 1.);
        [
            (Ware::Korn, voll(b.korn[0] + 0.4 * b.korn[1] - 2400., 12000.)),
            (Ware::Stamm, voll(b.brennholz() - 100., 900.)),
            (Ware::Eisen, voll(b.erz[0] as f32 + 0.3 * b.erz[1] as f32, 480.)),
            (Ware::Fisch, voll(b.ufer as f32 - 20., 330.)),
        ]
    }
}
