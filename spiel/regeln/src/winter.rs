//! Every third winter or so is a hard one, never the first. Who can read the signs of autumn has the wood for it.
use crate::kalender::{self, HERBST, WINTER};
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Ort, TAG, Welt, abstand};
use serde::{Deserialize, Serialize};

/// How much more the ovens want in the middle of such a winter, and how much harder it freezes.
pub const OFEN: f32 = 1.25;
const FROST: f32 = 1.9;
/// Hours a skein of geese needs across the valley, and when the next one follows.
const ZUG: f32 = 0.85;
const FOLGE: f32 = 0.55;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Winter {
    /// The last year with a hard winter, counted from one. Known from the first day of its autumn.
    #[serde(default)]
    streng: u32,
    /// Where something went around the last house tonight, from the wood and back into it.
    #[serde(default)]
    pub faehrte: Vec<Ort>,
    /// Heard for the first time in this year, counted from one.
    #[serde(default)]
    gehoert: u32,
    /// First day under market rights, counted from one.
    #[serde(default)]
    markt: u32,
    /// How the ovens are fed and until when, see winterfrage.rs.
    #[serde(default)]
    pub(crate) stuben: Option<(f32, f64)>,
    /// Fires beside the stages, and until when.
    #[serde(default)]
    pub(crate) feuer: (Vec<Ort>, f64),
    /// Free access to the well until it freezes over again, and the fire beside it if one was lit.
    #[serde(default)]
    pub(crate) brunnen: (f64, Option<Ort>),
    #[serde(default)]
    pub(crate) rutsch: f64,
    /// What the lord has ordered for the winter, see winterlage.rs.
    #[serde(default)]
    pub(crate) ordnung: crate::winterlage::Ordnung,
    #[serde(default)]
    pub(crate) lagen: Vec<crate::winterlage::Offen>,
    #[serde(default)]
    pub(crate) zuletzt: Vec<(crate::winterlage::Lage, u32)>,
    #[serde(default)]
    pub(crate) letzte: f64,
    #[serde(default)]
    pub(crate) waldruhe: f64,
    /// How much of the snow is off the ways, and until when.
    #[serde(default)]
    pub(crate) geraeumt: (f32, f64),
    #[serde(default)]
    pub(crate) gestuetzt: Vec<u32>,
    /// Until this day those who quarrelled keep to their own hearth.
    #[serde(default)]
    pub(crate) getrennt: u32,
    #[serde(default)]
    pub(crate) tief: f32,
}
/// One in every three years, and never two in a row.
pub fn faellig(saat: u64, jahr: u32) -> bool {
    let welches = |b: u32| (saat as u32 ^ b.wrapping_mul(2654435761).rotate_left(9)).wrapping_mul(0x85eb_ca6b) >> 16;
    let Some(j) = jahr.checked_sub(1) else { return false };
    let (b, k) = (j / 3, j % 3);
    // The last of one three and the first of the next would be neighbours.
    let platz = |b: u32| if b > 0 { 1 + welches(b) % 2 } else { welches(b) % 3 };
    k == platz(b)
}
impl Welt {
    /// The weather of this village, from the first day to the last.
    pub fn himmel(&self) -> crate::wetter::Himmel {
        crate::wetter::Himmel(self.saat)
    }
    /// From the first signs until New Year.
    pub fn strenger_winter(&self) -> bool {
        self.winter.streng == self.jahr() + 1
    }
    /// The hard one that is just thawing counts until the middle of spring.
    pub(crate) fn ofenlast(&self, gang: f32) -> f32 {
        if self.winter.streng == self.jahr() + (gang >= 0.125) as u32 { OFEN } else { 1. }
    }
    /// The ice of a moment, now or soon.
    pub fn eis_um(&self, zeit: f64) -> crate::wetter::Eis {
        let winter = kalender::jahr((zeit / TAG as f64) as u32) + (kalender::gang(zeit) > 0.5) as u32;
        self.himmel().eis(zeit, if winter > 0 && self.winter.streng == winter { FROST } else { 1. })
    }
    /// How far each skein of geese has come across the valley, 0 to 1, and where it flies to. Early in a hard year.
    pub fn gaensezug(&self) -> impl Iterator<Item = (u32, f32, f32)> + '_ {
        let (t, h) = (self.im_jahr(), self.stunde());
        const SPAETER: u32 = HERBST + 1;
        const MARTINI: u32 = kalender::am(11, 11);
        let ab = match t {
            _ if self.rang < Rang::Marktflecken => None,
            HERBST..=SPAETER if self.strenger_winter() => Some(if h < 12. { 7.2 } else { 16.4 }),
            MARTINI if !self.strenger_winter() => Some(15.5),
            _ => None,
        };
        let hin = 0.6 + (self.saat % 7) as f32 * 0.09;
        ab.into_iter().flat_map(move |ab| (0..3).map(move |k| (k, (h - ab - k as f32 * FOLGE) / ZUG, hin + 0.12 * k as f32))).filter(|x| (0. ..1.).contains(&x.1))
    }
    /// Once an hour.
    pub(crate) fn winter_stunde(&mut self, h: u32) {
        let (t, jahr) = (self.im_jahr(), self.jahr());
        // In a hard winter every night, else only when it freezes hard.
        if h == 3 && self.rang >= Rang::Hofdorf {
            self.winter.faehrte = if t > WINTER && (self.strenger_winter() || self.himmel().kaelte(self.uhr()) > 1.25) { self.faehrte() } else { vec![] };
            if !self.winter.faehrte.is_empty() && self.winter.gehoert != jahr + 1 {
                self.winter.gehoert = jahr + 1;
                let ort = self.winter.faehrte[self.winter.faehrte.len() / 2];
                self.melde(Was::Woelfe, ort);
            }
        }
        if self.rang < Rang::Marktflecken {
            return;
        }
        if self.winter.markt == 0 {
            self.winter.markt = self.tag() + 1;
        }
        // Whoever has only just got market rights, or begun to pay his guards, has enough on his mind.
        if t == HERBST && h == 0 && faellig(self.saat, jahr) && self.tag() + 1 >= self.winter.markt.max(self.kasse.ab) + kalender::RUNDE {
            self.winter.streng = jahr + 1;
        }
        if t == HERBST && h == 8 && self.strenger_winter() {
            let ort = self.bauten[0].ort;
            self.melde(Was::Gaense, ort);
        }
    }
    /// Out of the wood, along the outermost house and away again. Nobody has seen who it was.
    fn faehrte(&self) -> Vec<Ort> {
        let mut best = vec![];
        for k in 0..12u32 {
            let w = (self.tag() * 5 + k * 7) as f32 * 0.5236;
            let (d, q) = ([w.sin(), w.cos()], [w.cos(), -w.sin()]);
            let Some(b) = self
                .bauten
                .iter()
                .filter(|b| b.fertig() && b.art != crate::Art::Weg && !b.art.wehr())
                .max_by(|a, b| (a.ort[0] * d[0] + a.ort[1] * d[1]).total_cmp(&(b.ort[0] * d[0] + b.ort[1] * d[1])))
            else {
                continue;
            };
            let ort = |vor: f32, quer: f32| [b.ort[0] + d[0] * vor + q[0] * quer, b.ort[1] + d[1] * vor + q[1] * quer];
            let rand = b.art.plan().mass[1].max(b.art.plan().mass[0]) / 2. + 2.6;
            let halt = [ort(rand + 34., -13.), ort(rand + 15., -8.), ort(rand + 1.5, -6.), ort(rand, 0.), ort(rand + 1.5, 5.), ort(rand + 13., 9.), ort(rand + 34., 8.)];
            let mut v = vec![];
            for i in 0..halt.len() - 1 {
                let l = abstand(halt[i], halt[i + 1]);
                let (n, da) = ((l / 0.9) as usize, v.len());
                // Not as if drawn with a ruler.
                v.extend((0..n).map(|j| {
                    let (t, s) = (j as f32 / n as f32, (da + j) as f32 * 0.33);
                    let p = [halt[i][0] + (halt[i + 1][0] - halt[i][0]) * t, halt[i][1] + (halt[i + 1][1] - halt[i][1]) * t];
                    [p[0] + 0.45 * s.sin() * q[0], p[1] + 0.45 * s.sin() * q[1]]
                }));
            }
            // It ends where nothing walks.
            let mitte = v.len() / 2;
            let frei = |p: &Ort| self.karte_frei(*p) && self.land.y(*p) > 0.1;
            let ab = v[..mitte].iter().rposition(|p| !frei(p)).map_or(0, |i| i + 1);
            let bis = v[mitte..].iter().position(|p| !frei(p)).map_or(v.len(), |i| mitte + i);
            if bis > ab && bis - ab > best.len() {
                best = v[ab..bis].to_vec();
            }
        }
        if best.len() < 20 { vec![] } else { best }
    }
}
