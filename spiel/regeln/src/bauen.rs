//! What can be built: sizes, prices, places for hands and what they make.
pub mod anbauten;
mod art;
mod dach;
mod geruest;
mod pruefen;
mod setzen;
mod stand;
#[cfg(test)]
mod tests;
use crate::strasse::{Decke, naechster};
use crate::{Land, Ort, Vorrat, Ware, Ware::*, Welt, abstand};
use Art::*;
pub use art::{ANBAUTEN, Art, BURGKELLER, Betrieb, Dach, KLETTERT, Lage, NABE, Plan, REVIER, RUTE, STEGE, STEIGT, Weise, fluegel_tief};
pub use geruest::{Geruest, LAGEN};
use serde::{Deserialize, Serialize};
pub use stand::{HOPFENSUD, Rezept, WAFFENREZEPT, Warten};

#[derive(Clone, Serialize, Deserialize)]
pub struct Bau {
    pub id: u32,
    pub art: Art,
    pub ort: Ort,
    pub dreh: f32,
    pub saat: u64,
    /// The house it leans on.
    pub an: Option<u32>,
    /// 0 staked out, 1 done.
    pub fortschritt: f32,
    pub lager: Vorrat,
    /// What of the price is already in its walls.
    pub verbaut: Vorrat,
    pub betrieb: Betrieb,
    /// Where the woodcutter goes to, moved with the mouse.
    pub revier: Ort,
    /// Tools wear down; below zero the work goes slowly.
    pub geschirr: f32,
    /// Growth on field, garden and pasture; ore left in the mountain.
    pub wuchs: f32,
    /// Loads that stand ripe.
    pub reif: u16,
    /// How many it bore when it got ripe. Zero again as soon as the stubble is dug over.
    #[serde(default)]
    pub garben: u16,
    #[serde(default)]
    pub ranken_gepflegt: bool,
    #[serde(default, skip_serializing_if = "crate::wein::Weinbau::leer")]
    pub wein: crate::wein::Weinbau,
    /// Finished brews today, daily mean and days since the last brew.
    #[serde(default)]
    pub sude: u16,
    #[serde(default)]
    pub sude_am_tag: Option<f32>,
    #[serde(default)]
    pub braupause: u32,
    /// Number of days behind the mean, capped at two seasons.
    #[serde(default)]
    pub brautage: u32,
    /// How many things of its yard stand already, the garden last. ALLES once nothing is missing.
    #[serde(default = "alles")]
    pub hof_steht: u8,
    /// Metres the rear fence has moved into this garden.
    #[serde(default)]
    pub zaunversatz: f32,
    /// The basket behind the anglers: 0 none, 1 empty, then one more for each fish in it.
    #[serde(default)]
    pub korb: u8,
    /// Fish and bread that already lay here at midnight.
    #[serde(default)]
    pub(crate) gestern: [u16; 2],
    pub schatz: Option<Ware>,
    /// The smith makes weapons instead of tools.
    pub waffen: bool,
    /// The guard has empty hands: weapons first, whatever the switch says.
    #[serde(default)]
    pub eilig: bool,
    /// On a field: somebody has been told to put up a scarecrow, see `faelle::KRAEHEN`.
    #[serde(default)]
    pub scheuche: bool,
    pub abriss: bool,
    #[serde(default)]
    pub dach: Option<Dach>,
    #[serde(default)]
    pub schmuck: Option<crate::meister::Schmuck>,
    /// Seconds since somebody last worked here.
    pub ruhe: f32,
    #[serde(default)]
    pub kalt_bis: u32,
    /// Successor and first working day.
    #[serde(default)]
    pub lehre: Option<(u32, u32)>,
    /// How far the castle has grown, 0 to 4.
    #[serde(default)]
    pub stufe: u8,
    /// The middle line of a road, what it is made of, and whether it crosses a brook.
    #[serde(default)]
    pub zug: Vec<Ort>,
    #[serde(default)]
    pub decke: Decke,
    #[serde(default)]
    pub bruecke: bool,
    #[serde(default)]
    pub wehr: Option<crate::ring::Wehr>,
    /// The castle of another lord: which one it is.
    #[serde(default)]
    pub burg: Option<crate::herrschaft::burgplan::Fremdburg>,
    /// The day, counted from one, on which each angler last chopped his hole.
    #[serde(default)]
    pub loch: [u32; 2],
    /// How high the flames are, how much the fire has eaten, and boards that lie ready to mend it.
    #[serde(default)]
    pub brand: f32,
    #[serde(default)]
    pub schaden: f32,
    #[serde(default)]
    pub(crate) bretter: u16,
    /// What tree each trunk of the pile comes from, see Ding.
    #[serde(default)]
    pub hoelzer: Vec<u8>,
    #[serde(default)]
    pub tenne: Option<crate::tenne::Tenne>,
    #[serde(default)]
    pub stube: Option<crate::stube::Stube>,
    /// The wash hangs on the line.
    #[serde(default)]
    pub waesche: bool,
    /// Where ox and wagon stood when they were last unhitched, and the day the axles were last greased.
    #[serde(default)]
    pub gespann: Option<[crate::Ort; 2]>,
    #[serde(default)]
    pub pflege: u32,
    #[serde(default)]
    pub kirche: Option<crate::kirche::Kirchenbau>,
    /// Nobody ordered it: it followed its house, see `folgt`.
    #[serde(default)]
    pub selbst: bool,
    /// The first building of a village without a castle: fire, tents and cart, see `gruendung`.
    #[serde(default)]
    pub zeltlager: bool,
    /// Squeezed in where no bed finds room.
    #[serde(default)]
    pub gartenlos: bool,
    /// Stands on a slope: its ground is dug level with the first spades.
    #[serde(default)]
    pub am_hang: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ausgeblendet: Vec<Art>,
    /// A click while the main house is still under construction.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vorgemerkt: Vec<(Art, Ort, f32)>,
}
/// From here on the yard of an open workshop has its dry stone wall.
pub(crate) const HOFMAUER: f32 = 0.07;
/// Until then it is easily given up again.
pub(crate) const GRUBE: f32 = 0.14;
/// Until then they dig, and that takes no goods: the lowest stones lie from there on.
pub const GRABEN: f32 = 0.085;
/// So far the spades get while the last trees still stand on the plot.
pub(crate) const UNTER_BAEUMEN: f32 = 0.1;
impl Bau {
    /// Whether this good leaves the house as its work.
    pub fn macht(&self, w: Ware) -> bool {
        if let Some((_, _, aus)) = self.rezept() {
            return aus.iter().any(|x| x.0 == w);
        }
        match self.art.weise() {
            Weise::Wald => matches!(w, Stamm | Brennholz),
            Weise::Angeln => w == Fisch,
            Weise::Acker => w == Korn,
            Weise::Keine if self.art == Kelter => w == Wein,
            Weise::Keine if self.art == Hopfengarten => w == Hopfen,
            Weise::Weide => w == Wolle,
            Weise::Bruch => w == Stein,
            Weise::Stollen => self.schatz == Some(w),
            _ => false,
        }
    }
    /// Another trunk on top of the pile.
    pub(crate) fn stapelt(&mut self, holz: u8) {
        self.hoelzer.resize((self.lager[Stamm] as usize).saturating_sub(1), 0);
        self.hoelzer.push(holz);
    }
    /// The one just taken off the pile.
    pub(crate) fn oberster(&mut self) -> u8 {
        self.hoelzer.resize(self.lager[Stamm] as usize + 1, 0);
        self.hoelzer.pop().unwrap()
    }
    pub(crate) fn hofmauer(&self) -> bool {
        matches!(self.art, Holzfaeller | Saege | Foerster | Steinbruch) && self.fortschritt > HOFMAUER
    }
    pub fn fertig(&self) -> bool {
        self.fortschritt >= 1. && !self.abriss
    }
    /// From the frame of the house to the valley.
    pub fn welt(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        [self.ort[0] + p[0] * c + p[1] * s, self.ort[1] - p[0] * s + p[1] * c]
    }
    pub fn tuer(&self) -> Ort {
        let m = self.mass();
        self.welt(match self.art {
            // Between the cart and fire, in the lane kept clear between the tents.
            Burg if self.zeltlager => [0., 21.],
            // Within the wall: whoever goes there goes through the gate.
            Burg if self.burg.is_some() => crate::herrschaft::burgplan::HOF,
            // Loads for a wall are laid down on our side of it.
            Mauer | Tor | Eckturm if self.wehr.is_some() => [0., -m[1] / 2. - 0.9],
            Marktplatz => [0., 2.8],
            Acker | Weide | Weg => [0., 0.],
            Fischer => [0., -m[1] / 2. - 0.6],
            // Where the carpenters have hung the door, and at the foot of its steps.
            Wohnhaus => match self.gesicht() {
                1 => [-1.25, m[1] / 2. + 1.7],
                2 => [1.25, m[1] / 2. + 0.9],
                _ => [-1.25, m[1] / 2. + 0.9],
            },
            Handwerkerhaus => [1.93, m[1] / 2. + 1.1],
            Gaestehaus => [crate::gasthaus::KAMMERN[1], m[1] / 2. + 0.9],
            Bauernhof => [2.49, m[1] / 2. + 1.1],
            Berghuette => [1.68, m[1] / 2. + 2.2],
            // The west door, or the one in the boards that close the nave as long as there is no tower.
            Stadtkirche if !self.im_turm() => [0., 6.3],
            Stadtkirche => [0., m[1] / 2. + 1.],
            _ => [0., m[1] / 2. + 0.9],
        })
    }
    /// Which of the eight faces the carpenters give this home (zimmerei::haus::plan).
    pub(crate) fn gesicht(&self) -> usize {
        ((self.saat % 8 * 7919 + self.art as u64) % 8) as usize
    }
    /// Two of them have a turret that stands on the ground, at the front corner towards the garden.
    pub fn eckturm(&self) -> bool {
        self.art == Wohnhaus && matches!(self.gesicht(), 0 | 4)
    }
    /// Up the steps, an arm's length from the leaf, and where to look from there.
    pub(crate) fn klopfplatz(&self) -> [Ort; 2] {
        // How far out the leaf hangs, and the fist from the shoulder.
        const BLATT: [f32; 8] = [3.95, 4.11, 4.37, 4.04, 4.29, 3.97, 4.22, 4.29];
        let k = self.gesicht();
        let x = if k == 2 { 1.29 } else { -1.21 } - 0.19;
        [BLATT[k] + 0.58, 0.].map(|z| self.welt([x, z]))
    }
    /// On the square every good has its own spot along two edges, and the way it lies there. It stays free if there is none.
    /// Before a dwelling each has its own place in the row beside the door, so nothing jumps when something is added.
    fn stapel(&self, w: Ware) -> Option<(Ort, f32)> {
        if self.art == Wohnhaus && self.fertig() {
            // Two rows of baskets along the wall. Cloth, tools and whatever else would suffer stands in the parlour.
            const DRAUSSEN: [Ware; 6] = [Kohl, Fisch, Brot, Salzfisch, Bier, Korn];
            let k = DRAUSSEN.into_iter().position(|x| x == w)?;
            let m = self.mass();
            // Beside a bench there is room for two abreast.
            let (n, weit, tief) = if self.hausbank() { (2, 0.95, 0.85) } else { (3, 1.25, 0.9) };
            // The place in the corner is taken where a turret stands: closer together, or one further.
            let (k, weit, ecke) = match (self.eckturm(), self.hausbank()) {
                (true, true) => (k + 1, weit, 0.8),
                (true, false) => (k, 0.95, 1.75),
                _ => (k, weit, 0.8),
            };
            let p = [(m[0] / 2. - ecke - weit * (k % n) as f32) * self.reihe(), m[1] / 2. + 0.75 + tief * (k / n) as f32];
            return Some((self.welt(p), self.dreh + std::f32::consts::PI));
        }
        if self.art != Marktplatz || !self.fertig() {
            return None;
        }
        // The long goods lie at the ends, and nothing that gets a sheet lies next to the boards. The ends are pulled out a little.
        const REIHE: [Ware; crate::WAREN] =
            [Korn, Tuch, Bier, Bretter, Brot, Kohl, Fisch, Stamm, Werkzeug, Salzfisch, Stein, Mehl, Wolle, Eisen, Salz, Wein, Brennholz, Kohle, Waffen, Glas, Hopfen];
        let k = REIHE.iter().position(|x| *x == w)?;
        let (entlang, aussen) = (8.1 - [0., 1.7, 3.4, 5.4][k % 4], 9.75 + 1.7 * (k / 8) as f32);
        let (p, w) = if k / 4 % 2 == 0 { ([entlang, aussen], 0.) } else { ([aussen, entlang], std::f32::consts::FRAC_PI_2) };
        Some((self.welt(p), self.dreh + w))
    }
    /// Where a good lies while the house is going up, seen from its middle: every kind on one heap in the row beside the entrance.
    /// Each kind keeps its place whatever else is brought. Those who carry and the picture both ask here.
    pub fn baustapel(&self, w: Ware) -> Option<Ort> {
        if self.fertig() || self.wehr.is_some() || matches!(self.art, Burg | Weg) {
            return None;
        }
        // What it is built of comes first, anything else behind that.
        let preis = self.preis();
        let k = Ware::ALLE.into_iter().filter(|&x| (preis[x] == 0, x as usize) < (preis[w] == 0, w as usize)).count();
        let (m, r) = (self.art.plan().mass, self.reihe());
        let je = if r < 0. || self.art == Wohnhaus { 3 } else { 4 };
        // Trunks are longer than their place: past the corner is room, over the boards is none.
        let x = m[0] / 2. - 0.4 - (k % je) as f32 * 1.25 + if w == Stamm { 0.6 } else { 0. };
        // The second row before a church lies nearer to the crane, not further out in the grass.
        let tief = (k / je) as f32 * if self.kirche.is_some() { -1.1 } else { 0.9 };
        // Round a turret, not through it.
        let turm = if self.eckturm() { 1. } else { 0. };
        Some([x * r, m[1] / 2. + 0.75 + tief + turm])
    }
    /// Where one stands to put it on that heap, best first. Timber lies along the wall: one stands beside it and looks along it.
    /// Far along: whoever has to stand aside for another carrier still lays it down parallel.
    fn am_baustapel(&self, w: Ware) -> Option<[(Ort, Ort); 2]> {
        let [x, z] = self.baustapel(w)?;
        if matches!(w, Stamm | Bretter) {
            // The trunk comes down where the next one is due: the first beside the wall, the others further out.
            let (hin, reihe) = if w == Stamm { (-0.29, [-0.28, 0., 0.28][self.lager[Stamm].min(2) as usize]) } else { (0., 0.) };
            let [o, u] = [x + hin, z + reihe + 0.41];
            return Some([(self.welt([o, u]), self.welt([o - 40., u])), (self.welt([x, z + 0.95]), self.welt([x, z]))]);
        }
        Some([(self.welt([x, z + 0.95]), self.welt([x, z])), (self.welt([x, z + 0.65]), self.welt([x, z]))])
    }
    /// No walls on the empty hill or while woodcutters still need to reach the middle of the site.
    pub(crate) fn burg_ohne_mauer(&self) -> bool {
        self.zeltlager || self.art == Burg && self.fortschritt < UNTER_BAEUMEN
    }
    pub fn drin(&self, p: Ort, rand: f32) -> bool {
        // The camp has no castle walls. Its tents, cart and fire have their own footprints in im_lager.
        if self.zeltlager {
            return false;
        }
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        // Half the diagonal of the largest building, plus the rotated margin.
        if d[0].abs().max(d[1].abs()) > 19. + 1.5 * rand.max(0.) {
            return false;
        }
        if !self.zug.is_empty() {
            return naechster(&self.zug, p).0 <= self.decke.breite() / 2. + rand;
        }
        let (s, c) = self.dreh.sin_cos();
        let m = self.mass();
        (d[0] * c - d[1] * s).abs() <= m[0] / 2. + rand && (d[0] * s + d[1] * c).abs() <= m[1] / 2. + rand
    }
    /// The point of its plot nearest to another place.
    pub(crate) fn am_rand(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        let (d, m) = ([p[0] - self.ort[0], p[1] - self.ort[1]], self.mass());
        let q = [d[0] * c - d[1] * s, d[0] * s + d[1] * c];
        self.welt([0, 1].map(|k| q[k].clamp(-m[k] / 2., m[k] / 2.)))
    }
    /// Once round the walls, 0 to 1.
    pub(crate) fn umriss(&self, t: f32) -> Ort {
        let [x, z] = self.mass().map(|m| m / 2.);
        let t = t.fract() * 4.;
        let u = t.fract() * 2. - 1.;
        self.welt(match t as u32 {
            0 => [u * x, -z],
            1 => [x, u * z],
            2 => [-u * x, z],
            _ => [-x, -u * z],
        })
    }
    /// A line that runs between two houses without touching their walls: its direction from this one to the other,
    /// the room between the walls, and how far either roof reaches into it. The line with the most room for the roofs.
    fn zwischenraum(&self, b: &Bau) -> Option<(Ort, f32, [f32; 2])> {
        let (u, v) = (self.art.traufe()?, b.art.traufe()?);
        let achsen = |b: &Bau| {
            let (s, c) = b.dreh.sin_cos();
            [[c, -s], [s, c]]
        };
        let reicht = |b: &Bau, d: Ort, u: [f32; 4]| {
            let (m, a) = (b.mass(), achsen(b));
            [0, 1].iter().fold((0., 0.), |(w, t), &k| {
                let x = a[k][0] * d[0] + a[k][1] * d[1];
                (w + x.abs() * m[k] / 2., t + x.abs() * u[2 * k + (x > 0.) as usize])
            })
        };
        let weg = [b.ort[0] - self.ort[0], b.ort[1] - self.ort[1]];
        achsen(self)
            .into_iter()
            .chain(achsen(b))
            .map(|a| {
                let l = a[0] * weg[0] + a[1] * weg[1];
                let d = if l < 0. { [-a[0], -a[1]] } else { a };
                let ((w1, t1), (w2, t2)) = (reicht(self, d, u), reicht(b, [-d[0], -d[1]], v));
                (d, l.abs() - w1 - w2, [t1, t2])
            })
            .filter(|x| x.1 > 0.)
            .max_by(|a, b| (a.1 - a.2[0] - a.2[1]).total_cmp(&(b.1 - b.2[0] - b.2[1])))
    }
    /// Does the roof of one run into the roof of the other?
    pub fn dach_stoesst_an(&self, b: &Bau) -> bool {
        self.art.traufe().is_some() && b.art.traufe().is_some() && self.zwischenraum(b).is_none_or(|(_, frei, [a, b])| a + b > frei)
    }
    /// Too close even for shortened eaves? Neighbours may saw off half of what they reach out, see `enge_dachraender`;
    /// the castle and the walk along the wall do not give way. More room than that would cost the village its square.
    pub(crate) fn dach_zu_nah(&self, b: &Bau) -> bool {
        if self.zeltlager || b.zeltlager || self.art.traufe().is_none() || b.art.traufe().is_none() {
            return false;
        }
        let starr = [self, b].iter().any(|h| h.art.wehr() || h.art == Burg);
        self.zwischenraum(b).is_none_or(|(_, frei, [u, v])| (u + v) * if starr { 1. } else { 0.5 } > frei)
    }
    /// Where the goods stand in rows that found no room inside.
    pub(crate) fn vor_der_wand(&self, p: Ort) -> bool {
        let (s, c) = self.dreh.sin_cos();
        let (d, m) = ([p[0] - self.ort[0], p[1] - self.ort[1]], self.mass());
        let (x, z) = ((d[0] * c - d[1] * s) * self.reihe(), d[0] * s + d[1] * c);
        !self.zeltlager && self.fertig() && !self.art.reihe() && (-5. ..0.2).contains(&(x - m[0] / 2.)) && (0. ..2.2).contains(&(z - m[1] / 2.))
    }
    /// Where the sails of a mill sweep.
    pub fn im_fluegel(&self, p: Ort, rand: f32) -> bool {
        let (s, c) = self.dreh.sin_cos();
        let (x, z) = (p[0] - self.ort[0], p[1] - self.ort[1]);
        self.art == Muehle && (x * c - z * s).abs() < RUTE + 0.15 + rand && (3.4 - rand..5.2 + rand).contains(&(x * s + z * c))
    }
    /// Room to turn a cart on the village side of the gate.
    pub(crate) fn vor_dem_burgtor(&self, p: Ort) -> bool {
        if self.zeltlager || self.art != Burg {
            return false;
        }
        let (s, c) = self.dreh.sin_cos();
        let (x, z) = (p[0] - self.ort[0], p[1] - self.ort[1]);
        (x * c - z * s).abs() < 3.2 && (0. ..self.mass()[1] / 2. + 8.).contains(&(x * s + z * c))
    }
    /// What grows here has to go for the house, and before a gate for the road as well.
    pub fn im_weg_steht(&self, p: Ort) -> bool {
        if self.art == Tor {
            let (s, c) = self.dreh.sin_cos();
            let (x, z) = (p[0] - self.ort[0], p[1] - self.ort[1]);
            if (x * c - z * s).abs() < 2.8 && (x * s + z * c).abs() < 9. {
                return true;
            }
        }
        // The crown is wider than the trunk.
        self.vor_dem_burgtor(p) || self.im_fluegel(p, 2.) || self.drin(p, if self.art == Weg { 0.2 } else { 1.2 })
    }
    /// The same for a tree with all its branches: none of them hangs through the battlements or over the walk.
    /// Nor once it has grown: what is cleared must not depend on when somebody looks.
    pub fn baum_stoert(&self, t: &crate::Baum) -> bool {
        self.im_weg_steht(t.ort) || self.wehr.is_some() && self.drin(t.ort, crate::land::KRONE)
    }
    /// A piece of wall is as long as it was drawn.
    pub fn mass(&self) -> [f32; 2] {
        let m = self.art.plan().mass;
        match &self.wehr {
            Some(w) if self.art != Eckturm => [abstand(w.a, w.b), m[1]],
            _ => m,
        }
    }
    pub(crate) fn nutze_ab(&mut self, arbeit: f32) {
        self.geschirr -= arbeit * self.art.abnutzung().unwrap_or(0.);
    }
    pub fn preis(&self) -> Vorrat {
        Vorrat::von(&self.posten())
    }
    /// How far the walls could rise with what lies here. A hole in the ground needs nothing but spades, so they dig before the first trunk is there.
    pub fn deckel(&self) -> f32 {
        let grube = self.stufe == 0
            && self.kirche.is_none()
            && self.wehr.is_none()
            && !self.art.burgteil()
            && !matches!(self.art, Weg | Acker | Weide | Hopfengarten | Weinberg)
            && !self.abriss;
        self.gedeckt().max(if grube { GRABEN } else { 0. })
    }
    fn gedeckt(&self) -> f32 {
        let (mut da, mut ganz) = (0, 0);
        let mut luecke = false;
        for &(w, n) in self.posten().iter() {
            ganz += n;
            let hier = (self.verbaut[w] + self.lager[w]).min(n);
            if !luecke {
                da += hier;
            }
            luecke |= hier < n;
        }
        if ganz == 0 { 1. } else { da as f32 / ganz as f32 }
    }
    pub fn fehlt(&self, w: Ware) -> u16 {
        self.preis()[w].saturating_sub(self.verbaut[w] + self.lager[w])
    }
    /// Puts into the walls what the progress has reached.
    pub(crate) fn verbauen(&mut self) -> Vorrat {
        let plan = self.posten();
        let ganz: u16 = plan.iter().map(|p| p.1).sum();
        let mut soll = (self.fortschritt * ganz as f32 - 1e-3).ceil().max(0.) as u16;
        let mut weg = Vorrat::default();
        for &(w, n) in plan.iter() {
            let t = n.min(soll);
            soll -= t;
            if t > self.verbaut[w] {
                let k = self.lager.nimm(w, t - self.verbaut[w]);
                self.verbaut[w] += k;
                weg[w] += k;
            }
        }
        weg
    }
    /// Not one stone of it is set.
    pub fn unberuehrt(&self) -> bool {
        self.fortschritt <= 0. && self.verbaut.summe() == 0
    }
    /// Pegs, strings and a hole in the ground, but no wall yet.
    pub fn baugrube(&self) -> bool {
        self.fortschritt < GRUBE && self.stufe == 0 && self.kirche.is_none() && self.wehr.as_ref().is_none_or(|w| w.steht.is_none())
    }
    /// Takes out again what is built in, down to so many pieces, and tells what of it is still whole: two thirds of the wood can be used again.
    pub(crate) fn heraus(&mut self, bleibt: u16) -> Vec<Ware> {
        let mut heil = vec![];
        while self.verbaut.summe() > bleibt {
            let (w, _) = self.verbaut.paare().last().unwrap();
            self.verbaut[w] -= 1;
            if self.verbaut.summe() % 3 != 0 {
                self.lager[w] += 1;
                heil.push(w);
            }
        }
        heil
    }
    /// Loads that fit in; a grown castle has deeper cellars.
    pub fn raum(&self) -> u16 {
        self.art.platz() + BURGKELLER * self.stufe as u16
    }
    /// The stubble goes under with the first spade, bed by bed.
    pub(crate) fn umgraben(&mut self) {
        if self.wuchs >= 0.2 {
            self.garben = 0;
        }
    }
    /// The reapers' way through the field, in metres from the first stalk: up one swath and down the next.
    pub fn mahd(&self, s: f32) -> (Ort, f32) {
        let s = s.clamp(0.3, MAHD - 0.3);
        let k = (s / BAHN).floor();
        let (rest, hin) = (s - k * BAHN, if k as i32 % 2 == 0 { 1. } else { -1. });
        (self.welt([(k + 0.5) * SCHWAD - FELD[0], hin * (rest - BAHN / 2.)]), self.dreh + if hin > 0. { 0. } else { std::f32::consts::PI })
    }
    /// The sheaves of this year. Older saves do not know them, but how low the field is.
    pub fn ernte(&self) -> u16 {
        if self.garben > 0 || self.reif == 0 { self.garben } else { self.reif + (30. * (0.97 - self.wuchs)).max(0.) as u16 }
    }
    /// Where on that way a place is.
    pub fn mahd_bei(&self, ort: Ort) -> f32 {
        let (s, c) = self.dreh.sin_cos();
        let d = [ort[0] - self.ort[0], ort[1] - self.ort[1]];
        let (x, z) = (d[0] * c - d[1] * s, d[0] * s + d[1] * c);
        let k = ((x + FELD[0]) / SCHWAD).floor().clamp(0., 4.);
        k * BAHN + BAHN / 2. + if k as i32 % 2 == 0 { z } else { -z }
    }
    /// How far along that way the corn has been cut, and how far it will be with the next sheaf.
    pub fn schnitt(&self) -> (f32, f32) {
        let ganz = self.ernte().max(1) as f32;
        let ab = ganz - self.reif as f32;
        (ab / ganz * MAHD, (ab + 1.).min(ganz) / ganz * MAHD)
    }
    /// How far along that way the stubble is dug in. What comes after is sowing.
    pub fn umbruch(&self) -> f32 {
        MAHD * ((self.wuchs - 0.02) / (GEGRABEN - 0.02)).clamp(0., 1.)
    }
    /// Digging ends at 0.12 on stubble or 0.15 on a new field. Only a pass with seed takes it further.
    pub fn besaet(&self) -> bool {
        self.wuchs > 0.15
    }
    pub fn frei(&self) -> u16 {
        self.raum().saturating_sub(self.lager.summe())
    }
}
/// A yard that is complete, as in every older save.
pub const ALLES: u8 = u8::MAX;
fn alles() -> u8 {
    ALLES
}
/// Half of what is sown of a field, the breadth of one swath, its length, and all of them.
pub const FELD: [f32; 2] = [5.5, 7.5];
pub const SCHWAD: f32 = 2.2;
pub const BAHN: f32 = 2. * FELD[1];
pub const MAHD: f32 = 5. * BAHN;
/// The field is dug over and waits for the seed.
pub const GEGRABEN: f32 = 0.12;
/// Why a house cannot stand here.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nein {
    Fremd,
    Wasser,
    Hang,
    ZuFlach,
    Schatten,
    Belegt,
    /// A house stands there already.
    Haus,
    /// The walls would find room, the roofs would not.
    Dach,
    Garten,
    Fluegel,
    Strasse,
    Burgtor,
    Brunnen,
    Grab,
    /// Tents, fire and cart of the first days.
    Lager,
    /// Nobody would get in at this door, or at that of a neighbour any more.
    Tuer,
    Steg,
    Fels,
    /// Across the water or behind the cliff: nobody gets there.
    KeinWeg,
    KeinWasser,
    KeinFels,
    KeineAder,
    /// The house it belongs to is missing.
    OhneHaus,
    ZuWeit,
    Voll,
    Gesperrt,
    Taler,
    /// Built, but not all of the line.
    Luecke,
    /// A road meets a wall where there is no gate.
    Mauer,
    /// Not enough weapons in the store, or nobody left who could carry them.
    Waffen,
    MehrZwang,
    Leute,
}
/// What is in the way, where on the ground, and whose fault it is.
#[derive(Clone, PartialEq, Debug)]
pub struct Hindernis {
    pub nein: Nein,
    pub stellen: Vec<Ort>,
    pub bau: Option<u32>,
}
impl Land {
    /// The floor of a house: high enough that no grass grows through it.
    pub fn boden_unter(&self, art: Art, ort: Ort, dreh: f32) -> f32 {
        if art == Fischer {
            return 0.5;
        }
        if art == Burg {
            // On a plinth above its levelled ground (`Land::burgplatz`), so that the ramp before the gate meets the street.
            return self.y(ort) + 0.2;
        }
        let m = art.plan().mass;
        let (s, c) = dreh.sin_cos();
        let (mut tief, mut hoch) = (f32::MAX, f32::MIN);
        for (x, z) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0., 0.)] {
            let (x, z) = (x * m[0], z * m[1]);
            let y = self.y([ort[0] + x * c + z * s, ort[1] - x * s + z * c]);
            (tief, hoch) = (tief.min(y), hoch.max(y));
        }
        // An open workshop has no walls to hide the hill that would lie on its floor. It rather stands on a higher terrace.
        let hinauf = if matches!(art, Holzfaeller | Saege | Foerster) { 1.2 } else { 0.75 };
        hoch.min(tief + hinauf).max((tief + hoch) / 2.) + 0.04
    }
}
impl Welt {
    /// Houses that stand closer than their roofs are wide share the room between them: how far each may still reach over its walls,
    /// left, right, behind and at the front. Whoever has room all around is not in the list.
    pub fn enge_dachraender(&self) -> std::collections::HashMap<u32, [f32; 4]> {
        let mut eng = std::collections::HashMap::new();
        let haeuser: Vec<&Bau> = self.bauten.iter().filter(|b| !b.zeltlager && b.art.traufe().is_some()).collect();
        for (i, a) in haeuser.iter().enumerate() {
            for b in &haeuser[i + 1..] {
                let weite = |b: &Bau| crate::laenge(b.mass()[0], b.mass()[1]) / 2. + 1.9;
                if a.art.wehr() && b.art.wehr() || abstand(a.ort, b.ort) > weite(a) + weite(b) || !a.dach_stoesst_an(b) {
                    continue;
                }
                let Some((d, frei, u)) = a.zwischenraum(b) else { continue };
                let frei = (frei - 0.05).max(0.);
                // Walls and the castle do not give way.
                let starr = |b: &Bau| b.art.wehr() || b.art == Burg;
                let (fa, fb) = match (starr(a), starr(b)) {
                    (true, _) => (1., (frei - u[0]).max(0.) / u[1].max(0.01)),
                    (_, true) => ((frei - u[1]).max(0.) / u[0].max(0.01), 1.),
                    _ => (frei / (u[0] + u[1]).max(0.01), frei / (u[0] + u[1]).max(0.01)),
                };
                for (h, d, f) in [(a, d, fa), (b, [-d[0], -d[1]], fb)] {
                    if starr(h) || f >= 1. {
                        continue;
                    }
                    let voll = h.art.traufe().unwrap();
                    let (s, c) = h.dreh.sin_cos();
                    let e = eng.entry(h.id).or_insert(voll);
                    for (k, x) in [d[0] * c - d[1] * s, d[0] * s + d[1] * c].into_iter().enumerate() {
                        if x.abs() > 0.05 {
                            let k = 2 * k + (x > 0.) as usize;
                            e[k] = e[k].min(voll[k] * f);
                        }
                    }
                }
            }
        }
        eng
    }
    /// Where two fields touch, one fence is enough: the stretches each of them leaves out, one bit for each,
    /// front, back, left, right, in the order the carpenter puts them up. A meadow keeps its own, for the sheep's sake.
    pub fn doppelte_zaeune(&self) -> std::collections::HashMap<u32, u32> {
        // Middle of each stretch and where it looks out. The gate is in the middle of the front.
        let felder = |b: &Bau| {
            let [m, t] = b.mass();
            let mut alle: Vec<(Ort, Ort, bool)> = vec![];
            for (l, d, u) in [(m, t, [1f32, 0f32]), (m, t, [-1., 0.]), (t, m, [0., 1.]), (t, m, [0., -1.])] {
                let (n, aus) = ((l / 2.) as i32, [-u[1], u[0]]);
                for i in 0..n {
                    let a = (l - 0.156) / n as f32 * (i as f32 + 0.5 - n as f32 / 2.);
                    let ort = [aus[0] * (d / 2. - 0.078) + u[0] * a, aus[1] * (d / 2. - 0.078) + u[1] * a];
                    // With an odd number the gate takes the middle one and half of either neighbour.
                    let k = 2 * i + 1 - n;
                    let halb = u[0] == 1. && k.abs() == 2;
                    let ort = if halb { [ort[0] + 0.5 * k as f32 * 0.5 * l / 2. / n as f32, ort[1]] } else { ort };
                    alle.push((ort, aus, u[0] == 1. && k.abs() < 2));
                }
            }
            alle
        };
        let zaun: Vec<&Bau> = self.bauten.iter().filter(|b| matches!(b.art, Acker | Weide)).collect();
        let mut ohne = std::collections::HashMap::new();
        for a in &zaun {
            // Only a finished fence can stand in for another.
            let nachbarn: Vec<&&Bau> = zaun.iter().filter(|b| b.fertig() && (b.art == Weide, a.id) > (a.art == Weide, b.id) && abstand(a.ort, b.ort) < 24.).collect();
            let mut weg = 0;
            for (k, (p, aus, tor)) in felder(a).into_iter().enumerate() {
                let (s, c) = a.dreh.sin_cos();
                let welt = |v: Ort| [v[0] * c + v[1] * s, v[1] * c - v[0] * s];
                let (q, blick) = (welt(p), welt(aus));
                let q = [a.ort[0] + q[0], a.ort[1] + q[1]];
                let steht = nachbarn.iter().any(|b| {
                    let (s, c) = b.dreh.sin_cos();
                    let hin = |v: Ort| [v[0] * c - v[1] * s, v[0] * s + v[1] * c];
                    let (r, blick) = (hin([q[0] - b.ort[0], q[1] - b.ort[1]]), hin(blick));
                    felder(b).into_iter().any(|(f, aus, tor)| {
                        let (x, z) = (r[0] - f[0], r[1] - f[1]);
                        let (quer, laengs) = (x * aus[0] + z * aus[1], x * aus[1] - z * aus[0]);
                        !tor && aus[0] * blick[0] + aus[1] * blick[1] < -0.95 && (-0.3..1.1).contains(&quer) && laengs.abs() < 1.05
                    })
                });
                weg |= u32::from(!tor && steht) << k;
            }
            if weg != 0 {
                ohne.insert(a.id, weg);
            }
        }
        ohne
    }
    /// Where a good lies on the square: beside the stall that sells it, or in its own spot.
    /// Before a dwelling nothing stands on the road, in somebody's cabbage or in the wet: then it goes inside.
    pub fn stapel(&self, b: &Bau, w: Ware) -> Option<(Ort, f32)> {
        if b.zeltlager {
            return self.lagergriff(w);
        }
        let platz = b.stapel(w)?;
        let p = platz.0;
        let im_weg = |h: &Bau| h.id != b.id && !matches!(h.art, Weg | Marktplatz) && (h.drin(p, 0.4) || h.im_garten(p, 0.4));
        // Nor where one would have to stand in a wall or in the neighbour's house to reach them.
        let zugestellt = || !self.karte.frei(davor(platz));
        if b.art == Wohnhaus && (self.land.fest(p) > 0 || self.land.nass(p) || self.land.am_bach(p, 0.4) || self.bauten.iter().any(im_weg) || zugestellt()) {
            return None;
        }
        let Some(s) = self.staende.iter().find(|s| s.ware == w && b.art == Marktplatz) else { return Some(platz) };
        let v = (s.blick[0] - s.platz[0]).atan2(s.blick[1] - s.platz[1]);
        let (x, z) = v.sin_cos();
        Some(([s.platz[0] + 0.7 * x + 1.95 * z, s.platz[1] + 0.7 * z - 1.95 * x], v))
    }
    /// Where one stands to put a good down or to pick it up, and where it lies.
    pub(crate) fn griff(&self, b: &Bau, w: Ware) -> (Ort, Ort) {
        if let Some(g) = b.am_baustapel(w).and_then(|g| g.into_iter().find(|g| self.karte.frei(g.0) && !self.land.nass(g.0))) {
            return g;
        }
        match self.stapel(b, w) {
            Some(s) => (davor(s), s.0),
            // A wall is served from our side of it, unless only the other one can be reached.
            None if b.wehr.is_some() => {
                let [innen, aussen] = [b.tuer(), [2. * b.ort[0] - b.tuer()[0], 2. * b.ort[1] - b.tuer()[1]]];
                (if !self.karte.frei(innen) && self.karte.frei(aussen) { aussen } else { innen }, b.ort)
            }
            None => b.eingabe(w).filter(|_| b.fertig()).unwrap_or((b.tuer(), b.ort)),
        }
    }
    pub fn bau(&self, id: u32) -> Option<&Bau> {
        self.bauten.binary_search_by_key(&id, |b| b.id).ok().map(|i| &self.bauten[i])
    }
    pub fn bau_mut(&mut self, id: u32) -> Option<&mut Bau> {
        self.bauten.binary_search_by_key(&id, |b| b.id).ok().map(|i| &mut self.bauten[i])
    }
}
/// Where one stands to lift what is stacked at this spot, seen in this direction.
pub(crate) fn davor((p, v): (Ort, f32)) -> Ort {
    [p[0] - 0.95 * v.sin(), p[1] - 0.95 * v.cos()]
}
impl crate::Raster {
    /// Rasterise a rotated rectangle. Compute the axes once per wall.
    pub(crate) fn wand(&self, felder: &mut [bool], ort: Ort, dreh: f32, mass: Ort, rand: f32) {
        let n = self.n();
        let (s, c) = dreh.sin_cos();
        let [x, y] = mass.map(|l| l * 0.5 + rand);
        let [u, v] = self.ab_ecke(ort).map(|a| a - 0.5);
        let bereich = |a: f32, r: f32| ((a - r).floor() as usize).min(n)..((a + r).ceil() as usize + 1).min(n);
        let spalten = bereich(u, x * c.abs() + y * s.abs());
        for j in bereich(v, x * s.abs() + y * c.abs()) {
            let dz = self.ort(j * n)[1] - ort[1];
            for i in spalten.clone() {
                let dx = self.ort(i)[0] - ort[0];
                if (dx * c - dz * s).abs() <= x && (dx * s + dz * c).abs() <= y {
                    felder[j * n + i] = true;
                }
            }
        }
    }
}
