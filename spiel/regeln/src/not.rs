//! Hunger, cold and gladness, field and garden, coming and going.
use crate::bauen::{Art::*, BAHN, Bau, Betrieb, GEGRABEN, MAHD};
use crate::ereignis::Ereignis;
use crate::kalender::{self, ERNTE, JAHR, KOHL, ROGGEN, SAATSCHLUSS, SCHUR as SCHURTAG, WINTER};
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::welt::{Grund, Stelle, Tod, Was};
use crate::winterlage::Ration;
use crate::{JAHRESZEIT, Ort, TAG, Ware, Ware::*, Welt, abstand};
use std::collections::VecDeque;

/// Loads of grain on a field that was tended well.
pub const GARBEN: f32 = 28.;
/// What of it the poorest and the best soil bear.
pub const KARG: f32 = 0.45;
pub const SATT: f32 = 1.15;
/// How much more or less gets done in the best or the worst of moods.
pub const LUST: f32 = 0.15;
/// Loads of cabbage a garden bears in a year, and of wool a pasture.
pub const BEET: u16 = 10;
pub const SCHUR: u16 = 5;
/// A full season, from untended bines on lean ground to tended ones on rich soil.
pub const DOLDEN: [u16; 2] = [25, 65];
pub(crate) const PFLUECKEN: u32 = kalender::am(9, 8);
const RANKEN_AB: u32 = kalender::am(10, 10);
/// How long the wool is by the calendar, 1 on the morning of the shearing.
fn schurlang(tag: u32) -> f32 {
    match (kalender::im_jahr(tag) + JAHR - SCHURTAG) % JAHR {
        0 => 1.,
        n => (1.28 * n as f32 / JAHR as f32).min(0.95),
    }
}
/// The hours at which strangers arrive; small villages see them twice a day.
pub const ANKUNFT: [u32; 2] = [8, 15];
/// From this need on they fall ill, pack, leave; from the last on whoever is ill may die.
pub const FOLGEN: [f32; 4] = [2., 3., 3.6, 3.5];
/// How likely that is on the first such day, and the need from which on it is certain.
const STIRBT: (f32, f32) = (0.35, 5.);
/// Hunger that grows in a day without supper, what a full supper takes away again, and the thaw of a day by the fire.
pub const HUNGERT: f32 = 1.;
pub const ERHOLT: f32 = 2.;
pub const TAUT: f32 = 2.5;
pub const TAUT_IM_WINTER: f32 = 1.2;
/// What small helpings leave of hunger, and how far it grows with half ones: weak enough to fall ill, not to die.
pub const KNURRT: f32 = 0.4;
pub const DARBT: f32 = 2.2;
/// Of what lies too long this part goes to the pigs, one in so many.
pub const VERDIRBT: u16 = 3;
/// Heads one load of food feeds of an evening.
pub const JE_LAST: f32 = 4.;
/// Loads of firewood for a family and a day in the middle of each season, and how cold a day without bites.
pub const HEIZT: [f32; 4] = [0.75, 0.27, 0.8, 9.4];
/// So much of the winter's need comes and goes with the season, the rest only while there is snow: with the thaw it is over.
const MILD: f32 = 2.7;
pub const BISS: [f32; 4] = [0.5, 0., 0.5, 1.2];
/// Days a new coat keeps warm.
pub const TUCH: u32 = 2 * JAHR;
/// Above this mood a family counts as glad.
pub const FROH: f32 = 0.3;
/// Loads of food there have to be for every family before a new one comes, in the warm and in the cold half of the year, in halves.
const SPEISEKAMMER: [usize; 2] = [3, 8];
pub fn speisekammer(kalt: bool) -> f32 {
    SPEISEKAMMER[kalt as usize] as f32 / 2.
}

/// Loads of firewood one woodcutter surely brings home in a day, trunks for roofs and walls aside,
/// and what a household should have left in spring: no two of them burn alike.
const KLAFTER: f32 = 3.;
const REST: f32 = 1.5;
/// What helps against the next winter while there is still time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vorsorge {
    /// A woodcutter's hut with an empty place.
    Hand(u32),
    /// One that was told to stop.
    Weiter(u32),
    /// One that has no tree left, while there is wood elsewhere.
    Wald(u32),
    /// One more woodcutter, or a second forester's lodge if there is no room left beside the first.
    Huette,
    /// It is staked out, but everybody works at something else.
    Zuerst(u32),
}

/// Days without an order until people grumble about it, and until the first of them packs. So many stay whatever happens.
const VERSTIMMT: u32 = 4;
pub const VERLASSEN: u32 = 8;
pub const BLEIBEN: usize = 40;
/// Then the last guests go home.
pub const SPERRSTUNDE: f32 = 23.2;
impl Grund {
    /// What it does to the mood: so much at once, and so much for each of `n` days, dishes or parts.
    pub fn wiegt(self, n: f32) -> f32 {
        let (fest, je) = match self {
            Grund::Hunger => (-0.35, -0.2),
            Grund::Kalt => (-0.3, -0.2),
            Grund::KeinDach => (0., -0.12),
            Grund::KeinSold => (-0.15, -0.15),
            Grund::Abwechslung => (0.1, 0.05),
            Grund::Wort | Grund::Groll => (0., 0.35),
            Grund::Wortbruch => (0., 0.45),
            Grund::Dank => (0., 0.3),
            Grund::Trauer => (0., -0.5),
            Grund::Abgewiesen => (0., -0.2),
            Grund::Schoen => (0., 0.06),
            Grund::Allein => (0., -0.05),
            Grund::Satt | Grund::Bier | Grund::Tuch => (0.2, 0.),
            Grund::Warm | Grund::Strasse => (0.1, 0.),
            Grund::Dach | Grund::Sicher => (0.15, 0.),
            Grund::Fest | Grund::Stolz => (0.25, 0.),
            Grund::Eintoenig | Grund::KeinBier | Grund::KeinTuch | Grund::Matsch => (0., -0.1),
            Grund::Angst | Grund::Zank => (-0.2, 0.),
            // By how much: see `steuerlaune`.
            Grund::Steuer | Grund::Milde | Grund::Erlass | Grund::Fuehrung => (0., 1.),
        };
        fest + je * n
    }
}
impl Welt {
    /// Loads of firewood a household burns in a day right now.
    pub fn heizbedarf(&self) -> f32 {
        self.heizbedarf_am(self.jahresgang()) * self.stuben() * self.himmel().kaelte(self.uhr())
    }
    fn heizbedarf_am(&self, gang: f32) -> f32 {
        let t = gang * 4.;
        // Middle of spring, summer, autumn, winter.
        let m = [HEIZT[0], HEIZT[1], HEIZT[2], MILD * self.ofenlast(gang)];
        let u = (t - 0.5).rem_euclid(4.);
        let (i, f) = (u as usize % 4, u.fract());
        m[i] + (m[(i + 1) % 4] - m[i]) * f + (HEIZT[3] - MILD) * self.ofenlast(gang) * crate::wetter::winter(gang)
    }
    /// Loads of firewood that will be missing before spring if everybody goes on as today.
    pub fn holz_fehlt(&self) -> i32 {
        let ende = JAHR as f32;
        let tage = ende * (1. - self.jahresgang());
        // The fires of a household from now to the first day of spring, a tenth of a day at a time.
        let n = (tage * 10.).ceil().max(1.);
        let braucht: f32 = (0..n as usize).map(|i| self.heizbedarf_am(1. - (i as f32 + 0.5) / n * tage / ende)).sum::<f32>() * tage / n;
        let da = self.alles();
        let hacken: usize = self.hacker().map(|b| b.1).sum();
        let staemme = self.greifbar(tage);
        ((braucht + REST) * self.haushalte.len() as f32 - (da[Brennholz as usize] + 3 * da[Kohle as usize]) as f32 - (KLAFTER * hacken as f32 * tage).min(4. * staemme)) as i32
    }
    /// Once an hour: whoever would freeze before spring sells no firewood, whatever stands at the shelf.
    pub(crate) fn holz_behalten(&mut self) {
        self.holz_bleibt = self.jahresgang() >= 0.375 && self.holz_fehlt() > 0;
    }
    /// Where trees are felled and how many hands do it.
    fn hacker(&self) -> impl Iterator<Item = (Ort, usize)> + '_ {
        self.bauten.iter().filter(|b| b.art == Holzfaeller && b.fertig() && b.betrieb != Betrieb::Steht).map(|b| (b.revier, self.haende(b.id))).filter(|b| b.1 > 0)
    }
    /// Trunks for the axe within so many days. The best one splits nothing where no tree stands, or none that will be ripe in time.
    fn greifbar(&self, tage: f32) -> f32 {
        let huetten: Vec<Ort> = self.hacker().map(|b| b.0).collect();
        let reif = |t: &&crate::Baum| t.gefaellt.is_none() && t.wuchs + crate::land::ZUWACHS * tage > crate::land::REIF;
        let steht = |t: &&crate::Baum| huetten.iter().any(|&b| abstand(b, t.ort) < crate::bauen::REVIER) && self.land.gebiete[self.land.gebiet(t.ort)].eigen;
        self.land.baeume.iter().filter(reif).filter(steht).count() as f32 + self.alles()[Stamm as usize] as f32
    }
    /// Days the firewood lasts if everybody goes on as today, looking so many days ahead; all of them if it does.
    pub(crate) fn brennt_noch(&self, tage: f32, feuer: f32) -> f32 {
        const SCHRITT: f32 = 0.25;
        let da = self.alles();
        let hacken: usize = self.hacker().map(|b| b.1).sum();
        let mut wald = 4. * self.greifbar(tage);
        let mut rest = da[Brennholz as usize] as f32 + 3. * da[Kohle as usize] as f32;
        let brennt = feuer * self.stuben();
        let mut t = 0.;
        while t < tage {
            let gang = self.jahresgang() + (t + SCHRITT / 2.) / JAHR as f32;
            let gehackt = (KLAFTER * hacken as f32 * SCHRITT).min(wald);
            wald -= gehackt;
            let mehr = gehackt - self.heizbedarf_am(gang.min(1.)) * brennt * SCHRITT;
            rest += mehr;
            if rest < 0. {
                // To the hour: whoever saves a little wants to see it.
                return t + SCHRITT * (1. - rest / mehr);
            }
            t += SCHRITT;
        }
        crate::kalender::JAHR as f32
    }
    /// The next step against a cold winter. From the height of summer on, as long as it still helps.
    pub fn vorsorge(&self) -> Option<Vorsorge> {
        if self.jahresgang() < 0.375 || self.holz_fehlt() <= 0 {
            return None;
        }
        let huetten = || self.bauten.iter().filter(|b| b.art == Holzfaeller && !b.abriss);
        if let Some(b) = huetten().find(|b| b.fertig() && b.betrieb == Betrieb::Steht) {
            return Some(Vorsorge::Weiter(b.id));
        }
        if let Some(b) = huetten().find(|b| b.fertig() && self.haende(b.id) < b.art.plan().haende as usize) {
            return Some(Vorsorge::Hand(b.id));
        }
        if let Some(b) = huetten().find(|b| b.fertig() && self.anderer_wald(b.id).is_some()) {
            return Some(Vorsorge::Wald(b.id));
        }
        // One at a time, and none that would only be ready for the thaw.
        match self.bauten.iter().find(|b| matches!(b.art, Holzfaeller | Forsthuette) && !b.fertig() && !b.abriss) {
            Some(b) => (self.zuerst != Some(b.id)).then_some(Vorsorge::Zuerst(b.id)),
            // With an axe for every third hearth it is the trunks that run short, and every further hut takes some more of them.
            None => (self.jahresgang() < 0.94 && huetten().count() <= self.haushalte.len() / 3).then_some(Vorsorge::Huette),
        }
    }
    /// Where a woodcutter without a tree finds the next ones.
    pub fn anderer_wald(&self, id: u32) -> Option<Ort> {
        let b = self.bau(id).filter(|b| self.naechster_baum(b.revier, b.ort).is_none())?;
        self.waldrand(b.ort).filter(|o| abstand(*o, b.ort) <= 90. && abstand(*o, b.revier) > 1.)
    }
    fn kopfzahl(&self, h: u32) -> usize {
        self.leute.iter().filter(|m| m.haushalt == h && m.tot().is_none()).count()
    }
    /// Every hour the fires burn down.
    pub(crate) fn heizen(&mut self) {
        let bedarf = self.heizbedarf() / 24.;
        // A cold spell bites harder, and in winter the walls take longer to get warm again than on a chilly night in April.
        let biss = BISS[self.jahreszeit() as usize] * self.himmel().kaelte(self.uhr()) / 24.;
        let taut = if self.jahreszeit() == 3 { TAUT_IM_WINTER } else { TAUT } / 24.;
        for i in 0..self.haushalte.len() {
            let heim = self.heim(self.haushalte[i].id);
            let warm = self.haushalte[i].tuch > 0.;
            let spart = self.sparfeuer(&self.haushalte[i]);
            let kuehl = self.bleibt_kuehl(&self.haushalte[i]);
            let mut glut = self.haushalte[i].glut - bedarf * spart * if warm { 0.5 } else { 1. };
            if glut <= 0. {
                let b = self.bau_mut(heim).unwrap();
                if b.lager.nimm(Kohle, 1) == 1 {
                    glut += 3.;
                    self.verbrauche(Kohle, 1);
                } else if b.lager.nimm(Brennholz, 1) == 1 {
                    glut += 1.;
                    self.verbrauche(Brennholz, 1);
                }
            }
            let h = &mut self.haushalte[i];
            h.tuch = (h.tuch - 1. / (24. * TUCH as f32)).max(0.);
            h.glut = glut.max(0.);
            h.kalt = match glut > 0. {
                true if kuehl => (h.kalt - taut).max(crate::winterlage::KUEHL.min(h.kalt + biss)),
                true => (h.kalt - taut).max(0.),
                false => h.kalt + biss,
            };
        }
    }
    pub fn hat_rauch(&self, haus: u32) -> bool {
        self.haushalte.iter().any(|h| self.heim(h.id) == haus && h.glut > 0.)
    }
    /// The last log is burning down and there is no other in the house.
    pub fn glimmt_nur(&self, haus: u32) -> bool {
        self.haushalte.iter().any(|h| self.heim(h.id) == haus && h.glut < 1.) && self.bau(haus).is_some_and(|b| b.lager.waerme() == 0)
    }
    pub(crate) fn nur_kinder(&self, h: u32) -> bool {
        let mut da = self.leute.iter().filter(|m| m.haushalt == h && m.tot().is_none()).peekable();
        da.peek().is_some() && da.all(|m| m.wer == Wer::Kind)
    }
    /// Loads a household eats of an evening.
    pub(crate) fn portion(&self, h: u32) -> u16 {
        (self.kopfzahl(h) as f32 / JE_LAST).round().max(1.) as u16
    }
    /// Not a log in the house, none on its way, and the fire about to go out.
    pub(crate) fn ofen_leer(&self, haushalt: u32) -> bool {
        let Some(h) = self.haushalt(haushalt).filter(|h| h.glut < 0.25) else { return false };
        let Some(b) = h.unter.or(h.haus).and_then(|b| self.bau(b)) else { return false };
        self.heizbedarf() > 0. && b.lager.waerme() + self.kommt(b.id, Brennholz) + self.kommt(b.id, Kohle) == 0
    }
    /// The own shelf is bare and nothing is on its way there.
    pub(crate) fn regal_leer(&self, h: u32) -> bool {
        let id = self.heim(h);
        self.bau(id).is_some_and(|b| b.art == Wohnhaus && b.lager.essen() + Ware::ESSEN.iter().map(|&w| self.kommt(id, w)).sum::<u16>() < self.portion(h))
    }
    /// Children without parents do not stay alone: the neighbours take them in.
    fn waisen(&mut self) {
        let allein: Vec<u32> = self.haushalte.iter().filter(|h| !h.zieht_fort).map(|h| h.id).filter(|&h| self.nur_kinder(h)).collect();
        for h in allein {
            let ort = self.bau(self.heim(h)).map_or([0.; 2], |b| b.ort);
            let neu = self
                .haushalte
                .iter()
                .filter(|x| x.id != h && !x.koffer && self.leute.iter().any(|m| m.haushalt == x.id && m.tot().is_none() && m.wer != Wer::Kind))
                .map(|x| (self.kopfzahl(x.id) as f32 * 12. + x.hunger * 20. + abstand(self.bau(self.heim(x.id)).map_or(ort, |b| b.ort), ort), x.id, x.name.clone()))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, neu, familie)) = neu else {
                // Nobody left to take them in: they move into the castle, where shelf and fire are.
                if let Some(x) = self.haushalte.iter_mut().find(|x| x.id == h) {
                    x.haus = None;
                }
                continue;
            };
            let mut namen = vec![];
            for i in 0..self.leute.len() {
                if self.leute[i].haushalt == h && self.leute[i].tot().is_none() {
                    let plan = std::mem::take(&mut self.leute[i].plan);
                    self.merke(&plan, -1);
                    let m = &mut self.leute[i];
                    (m.haushalt, m.drin) = (neu, None);
                    m.pfad.clear();
                    namen.push(m.name.clone());
                }
            }
            self.melde(Was::Aufgenommen(familie, namen.join(" und ")), ort);
        }
    }
    /// Supper: from eight on for everybody who has somebody at home, and at eleven the day is closed.
    pub(crate) fn abendessen(&mut self, stunde: u32) {
        if stunde == 20 {
            self.waisen();
        }
        let vorher: Vec<f32> = self.haushalte.iter().map(|h| h.hunger).collect();
        for i in 0..self.haushalte.len() {
            if self.haushalte[i].gegessen == self.tag() + 1 {
                continue;
            }
            let id = self.haushalte[i].id;
            if stunde >= 23 && self.regal_voll(id) && !self.jemand_daheim(id) {
                // All of them still out: tonight the pot stays cold, and what is on the shelf stays there.
                self.haushalte[i].gegessen = self.tag() + 1;
                self.abend_vorbei(i);
            } else if stunde >= 23 {
                self.tisch(i);
            } else if self.regal_voll(id) {
                if self.jemand_daheim(id) {
                    self.tisch(i);
                }
            } else if self.fest <= 0. || stunde >= 22 {
                self.essen_holen(id);
            }
        }
        if stunde >= 23 {
            let v: Vec<u32> = self.haushalte.iter().zip(vorher).filter(|(h, alt)| h.hunger > *alt).map(|(h, _)| h.id).collect();
            self.mangel_melden(Brot, &v);
            self.launen();
            for h in &mut self.haushalte {
                let ziel = h.gruende.iter().map(|g| g.1).sum::<f32>();
                h.laune = (h.laune + (ziel - h.laune) * 0.6).clamp(-1., 1.);
            }
            self.verdruss();
        }
    }
    /// Somebody of the family sits down at home: now it is taken from the shelf, not before.
    pub(crate) fn setzt_sich(&mut self, m: &Mensch) {
        let Some(i) = self.haushalte.iter().position(|h| h.id == m.haushalt) else { return };
        let daheim = self.bau(self.heim(m.haushalt)).is_some_and(|b| b.drin(m.ort, 2.));
        if daheim && self.stunde() >= 18. && self.haushalte[i].gegessen != self.tag() + 1 && self.regal_voll(m.haushalt) {
            self.tisch(i);
        }
    }
    fn regal_voll(&self, h: u32) -> bool {
        self.bau(self.heim(h)).is_some_and(|b| b.lager.essen() >= self.portion(h))
    }
    fn jemand_daheim(&self, h: u32) -> bool {
        self.bau(self.heim(h)).is_some_and(|b| self.leute.iter().any(|m| m.haushalt == h && m.tot().is_none() && b.drin(m.ort, 2.)))
    }
    /// One household eats.
    fn tisch(&mut self, i: usize) {
        let id = self.haushalte[i].id;
        let heim = self.heim(id);
        let soll = self.portion(id);
        let soll = self.kelle(i, soll);
        let mut da = 0;
        let mut speise = vec![];
        for w in Ware::ESSEN {
            let n = self.bau_mut(heim).map_or(0, |b| b.lager.nimm(w, soll - da));
            if n > 0 {
                self.verbrauche(w, n);
                speise.push(w);
            }
            da += n;
        }
        if da < soll {
            da += self.aus_dem_lager(id, soll - da, &mut speise);
        }
        // Nobody goes hungry a second evening while the neighbours have more on the shelf than they eat tomorrow.
        while da < soll
            && self.haushalte[i].hunger >= HUNGERT
            && let Some(b) = self.nachbar_gibt(id)
        {
            let w = Ware::ESSEN.into_iter().find(|&w| self.bau(b).is_some_and(|b| b.lager[w] > 0)).unwrap();
            self.bau_mut(b).unwrap().lager[w] -= 1;
            self.verbrauche(w, 1);
            if !speise.contains(&w) {
                speise.push(w);
            }
            da += 1;
        }
        // Cloth is cut as soon as it is there.
        if self.haushalte[i].tuch <= 0. && self.bau_mut(heim).is_some_and(|b| b.art == Wohnhaus && b.lager.nimm(Tuch, 1) == 1) {
            self.haushalte[i].tuch = 1.;
            self.verbrauche(Tuch, 1);
        }
        let heute = self.tag() + 1;
        let ration = self.ration();
        let h = &mut self.haushalte[i];
        h.gegessen = heute;
        h.speisen.extend(speise);
        let zuviel = h.speisen.len().saturating_sub(4);
        h.speisen.drain(..zuviel);
        if da >= soll {
            // Smaller helpings leave a hole in the stomach, half ones a larger one every day.
            h.hunger = match ration {
                Ration::Voll => (h.hunger - ERHOLT).max(0.),
                Ration::Knapp => (h.hunger - 0.5 * ERHOLT).max(KNURRT),
                Ration::Not if h.hunger > DARBT => h.hunger - 0.25 * ERHOLT,
                Ration::Not => (h.hunger + 0.35).min(DARBT),
            };
        } else {
            h.hunger += HUNGERT - 0.5 * da as f32 / soll.max(1) as f32;
        }
        self.abend_vorbei(i);
    }
    /// The house with the most to eat beyond the next supper of its own family.
    pub(crate) fn nachbar_gibt(&self, h: u32) -> Option<u32> {
        let mehr = |x: &crate::Haushalt| self.bau(x.haus?).filter(|b| b.lager.essen() > self.portion(x.id)).map(|b| (b.lager.essen() - self.portion(x.id), b.id));
        self.haushalte.iter().filter(|x| x.id != h).filter_map(mehr).max().map(|x| x.1)
    }
    /// What fades from one evening to the next.
    fn abend_vorbei(&mut self, i: usize) {
        let trost = if self.haushalte[i].trauer > 0. && self.hat(Kapelle) { 0.4 } else { 0.25 };
        let h = &mut self.haushalte[i];
        h.bier = (h.bier - 0.3).max(-1.);
        h.trauer = (h.trauer - trost).max(0.);
        h.versprechen *= crate::wunsch::WORT.0;
        h.abgewiesen *= crate::wunsch::ABSAGE.0;
        h.dank *= crate::wirkt::VERBLASST;
    }
    /// The own shelf does not do for tonight: one of the family fetches it from the nearest store and carries it home.
    fn essen_holen(&mut self, h: u32) {
        let heim = self.heim(h);
        let Some(b) = self.bau(heim) else { return };
        let fehlt = self.portion(h).saturating_sub(b.lager.essen() + Ware::ESSEN.iter().map(|&w| self.kommt(heim, w)).sum::<u16>());
        if fehlt == 0 {
            return;
        }
        let von = b.tuer();
        let Some((w, (s, ort, liegt))) = Ware::ESSEN.iter().find_map(|&w| Some((w, self.quelle(von, w, 1, Some(heim))?))) else { return };
        let mut wer: Vec<u32> = self.dorf().filter(|m| m.haushalt == h && m.tauglich() && !self.ist_wache(m)).map(|m| m.id).collect();
        // Whoever is out on a story goes last: the one with the log for the fire was called to the stew halfway there.
        wer.sort_by_key(|&id| self.vorfall.as_ref().is_some_and(|v| v.mensch == id || v.zweiter == Some(id)));
        let mut p = std::collections::VecDeque::new();
        self.hole(&mut p, s, ort, w, liegt.min(fehlt));
        self.bringe(&mut p, heim, w, liegt.min(fehlt));
        p.push_back(Tun::Tu(Haltung::Essen, 12., Wirkung::Abend));
        let p: Vec<Tun> = p.into();
        wer.into_iter().find(|&id| self.rufe(id, p.clone()));
    }
    /// The last hour of the day: where nobody had a hand free to fetch it, the family eats at the store itself.
    fn aus_dem_lager(&mut self, h: u32, soll: u16, speise: &mut Vec<Ware>) -> u16 {
        let heim = self.heim(h);
        let von = self.bau(heim).map_or([0.; 2], |b| b.tuer());
        let mut da = 0;
        for w in Ware::ESSEN {
            while da < soll
                && let Some((s, _, liegt)) = self.quelle(von, w, 1, Some(heim))
            {
                let n = liegt.min(soll - da);
                match s {
                    Stelle::Bau(id) => self.bau_mut(id).unwrap().lager[w] -= n,
                    Stelle::Ding(id) => {
                        self.dinge.iter_mut().find(|d| d.id == id).unwrap().menge -= n;
                        self.dinge.retain(|d| d.menge > 0);
                    }
                }
                self.verbrauche(w, n);
                if !speise.contains(&w) {
                    speise.push(w);
                }
                da += n;
            }
        }
        da
    }
    /// Second on the village clock when this family decides whether to stay.
    fn hauszeit(id: u32) -> u32 {
        let stunde = TAG as u32 / 24;
        6 * stunde + (id.wrapping_mul(2654435761) >> 13) % (16 * stunde)
    }
    /// Slow, then ill, then packed, then gone, and dead only who stayed: one stage a day, and each house has its own hour between morning and night.
    pub(crate) fn folgen(&mut self) {
        // Where no day passes nobody packs.
        if self.steht.is_some() {
            return;
        }
        let jetzt = (self.zeit.round() as u64 % TAG as u64) as u32;
        let faellig = |h: &crate::Haushalt| jetzt == Self::hauszeit(h.id);
        // Children alone are cared for until somebody fetches them.
        if !self.haushalte.iter().any(faellig) || self.nur_kinder_da() {
            return;
        }
        for id in self.haushalte.iter().filter(|h| faellig(h)).map(|h| h.id).collect::<Vec<_>>() {
            self.folge(id);
        }
    }
    fn folge(&mut self, id: u32) {
        let Some(i) = self.haushalte.iter().position(|h| h.id == id) else { return };
        let (ohne_essen, ohne_feuer) = (self.ohne_essen(id), self.ohne_feuer(&self.haushalte[i]));
        let h = &self.haushalte[i];
        // Hunger grows at supper only. In between it is reckoned on, so that the hour of the house makes it neither milder nor harder.
        let seit = (self.stunde() - 23.).rem_euclid(24.) / 24.;
        let hunger = if h.hunger >= 1. && ohne_essen { h.hunger + seit + 0.5 } else { h.hunger };
        let (kalt, gut) = (h.kalt, h.hunger.max(h.kalt) < 1.);
        let not = if gut { 0. } else { hunger.max(kalt) };
        // Clean water: whoever is weak falls ill half as often.
        let rein = if self.hat(Brunnenhaus) { 0.5 } else { 1. };
        for k in 0..self.leute.len() {
            let m = &self.leute[k];
            if m.haushalt != id || m.tot().is_some() {
                continue;
            }
            let (name, ort) = (m.name.clone(), m.ort);
            if gut && m.krank() {
                self.leute[k].genesen();
                self.melde(Was::Gesund(name), ort);
            } else if not >= FOLGEN[0] && !m.krank() && self.zufall.zahl() < (0.25 + 0.2 * (not - 2.)) * rein {
                self.leute[k].erkranken();
                self.melde(Was::Krank(name), ort);
            }
        }
        // The old first, then the children, one a day, and nobody for whom there is a fire or a bowl.
        let woran = [(hunger, ohne_essen, Tod::Hunger), (kalt, ohne_feuer, Tod::Kaelte)].into_iter().filter(|w| w.0 >= FOLGEN[3] && w.1).max_by(|a, b| a.0.total_cmp(&b.0));
        let toter = woran.and_then(|w| {
            let schwach = |m: &&Mensch| if m.alt() { 0 } else { 2 - (m.wer == Wer::Kind) as u8 };
            let wer = self.leute.iter().filter(|m| m.haushalt == id && m.krank() && m.tot().is_none()).min_by_key(schwach)?.id;
            let droht = STIRBT.0 + (1. - STIRBT.0) * (w.0 - FOLGEN[3]) / (STIRBT.1 - FOLGEN[3]);
            (self.zufall.zahl() < droht).then_some((wer, w.2))
        });
        // Even who is ill drags himself to the road.
        let kann = self.leute.iter().any(|m| m.haushalt == id && m.wer != Wer::Kind && m.tot().is_none());
        let ort = self.bau(self.heim(id)).map_or([0.; 2], |b| b.tuer());
        let (heute, koffer, name) = (self.tag() + 1, self.haushalte[i].koffer, self.haushalte[i].name.clone());
        // A few families pack on the same day, but the last two hold out.
        let packen = self.haushalte.iter().filter(|h| h.gepackt == heute).count();
        let platz = packen < 1 + self.haushalte.len() / 4 && self.haushalte.iter().filter(|h| !h.koffer).count() > 2;
        let flieht = self.geht_wegen_steuer(&self.haushalte[i]);
        let unmut = self.geht_aus_unmut(&self.haushalte[i]);
        if (not >= FOLGEN[1] || flieht || unmut || self.geht_aus_verdruss(id)) && kann && !koffer && platz {
            (self.haushalte[i].koffer, self.haushalte[i].gepackt) = (true, heute);
            let ids: Vec<_> = self.dorf().filter(|m| m.haushalt == id && m.rotte.is_some()).map(|m| m.id).collect();
            if !ids.is_empty() {
                self.entlasse(&ids);
            }
            self.melde(Was::Koffer(name), ort);
        } else if gut && koffer && !self.haushalte[i].zieht_fort && !self.verlassen() && !self.steuer_verleidet(&self.haushalte[i]) && !self.haushalte[i].hat_genug() {
            self.haushalte[i].koffer = false;
            self.melde(Was::Bleibt(name), ort);
        }
        if let Some((id, woran)) = toter {
            self.not_im_winter();
            self.sterben(id, woran);
        }
    }
    /// Days without a single order from the castle. A village gets along by itself, but a market town came for its lord:
    /// one word to anybody, even a no at the gate, and he is there again.
    pub fn allein(&self) -> u32 {
        let da = self.rang < crate::wunsch::Rang::Marktflecken || self.ohne_vorfaelle || self.geschichte.befohlen == 0;
        if da { 0 } else { (self.tag() + 1).saturating_sub(self.geschichte.befohlen) }
    }
    pub fn verlassen(&self) -> bool {
        self.allein() >= VERLASSEN
    }
    /// Then one family a season looks for a place where somebody answers: whoever is most out of humour, never more than one at a time,
    /// and never so many that the village dies of it.
    fn geht_aus_verdruss(&self, id: u32) -> bool {
        self.verlassen()
            && self.im_jahr() % JAHRESZEIT == 1
            && self.einwohner() > BLEIBEN
            && self.haushalte.iter().all(|h| !h.koffer)
            // The worst mood can change during the day. A family that has already
            // decided to stay cannot take the turn of one still to be asked.
            && self.haushalte.iter().filter(|h| Self::hauszeit(h.id) >= Self::hauszeit(id) && !self.nur_kinder(h.id)).min_by(|a, b| a.laune.total_cmp(&b.laune)).is_some_and(|h| h.id == id)
    }
    /// So many hearths are cold this morning: said once a day, before anybody is ill.
    pub(crate) fn ofen_kalt(&mut self) {
        let v: Vec<u32> = self.haushalte.iter().filter(|h| h.glut <= 0. && h.kalt > 0.2).map(|h| h.id).collect();
        self.mangel_melden(Brennholz, &v);
    }
    fn mangel_melden(&mut self, w: Ware, v: &[u32]) {
        if let Some(&h) = v.first() {
            let ort = self.bau(self.heim(h)).map_or([0.; 2], |b| b.tuer());
            self.melde(Was::Mangel(w, v.len() as u32), ort);
        }
    }
    /// Refresh the reasons for the display. Only supper advances the mood.
    pub(crate) fn launen(&mut self) {
        let leute = self.einwohner();
        // The bigger the village, the more they expect.
        let klein = crate::beliebt::anspruch(leute);
        let tag = self.tag();
        let dorf = self.rang >= crate::wunsch::Rang::Dorf;
        let allein = self.allein();
        let steuer = crate::steuer::steuerlaune(self.steuer.gefuehlt);
        let schoen = Grund::Schoen.wiegt(self.vorhaben_fertig() as f32)
            + self.kirche().map_or(0., |b| b.kirchenglanz())
            + crate::meister::ZIERDE * self.geschmueckt().min(crate::meister::ZIERDEN) as f32;
        // Shoes: only a matter once somebody could do something about it.
        let wege = self.eingefuehrt(Weg);
        let nass = wege && self.regentag();
        let matsch: Vec<bool> = self.haushalte.iter().map(|h| wege && self.im_matsch(h)).collect();
        let ohne_sold: std::collections::HashMap<u32, u8> = self.leute.iter().filter(|m| m.offen > 0 && self.im_sold(m)).map(|m| (m.haushalt, m.offen)).collect();
        // Between tents nobody envies anybody a roof.
        let laengst = if self.zelt_genuegt() { 1 } else { 4 };
        let (zeit, fuehrung) = (self.uhr(), self.fuehrung());
        for (h, matsch) in self.haushalte.iter_mut().zip(matsch) {
            let mut g = vec![];
            let erlass = self.erlasse.laune(h, tag, zeit);
            if erlass != 0. {
                g.push((Grund::Erlass, erlass));
            }
            if fuehrung != 0. {
                g.push((Grund::Fuehrung, -0.085 * fuehrung));
            }
            // Most things simply are so: once.
            let w = |g: Grund, n: f32| (g, g.wiegt(n));
            g.push(if h.hunger > 0. { w(Grund::Hunger, h.hunger) } else { w(Grund::Satt, 1.) });
            g.push(if h.kalt > 0.3 { w(Grund::Kalt, h.kalt) } else { w(Grund::Warm, 1.) });
            if h.haus.is_some() {
                g.push(w(Grund::Dach, 1.));
            } else {
                g.push(w(Grund::KeinDach, (1 + tag - h.seit).min(laengst) as f32));
            }
            let mut arten = h.speisen.clone();
            arten.sort();
            arten.dedup();
            if arten.len() >= 2 {
                g.push(w(Grund::Abwechslung, arten.len() as f32));
            } else if leute >= 40 {
                g.push(w(Grund::Eintoenig, klein));
            }
            if h.bier > 0. {
                g.push(w(Grund::Bier, 1.));
            } else if dorf {
                g.push(w(Grund::KeinBier, klein));
            }
            // The coat is new for a season, warm for two years.
            if h.tuch > 1. - JAHRESZEIT as f32 / TUCH as f32 {
                g.push(w(Grund::Tuch, 1.));
            } else if h.tuch <= 0. && leute >= 60 {
                g.push(w(Grund::KeinTuch, klein));
            }
            if h.versprechen > crate::wunsch::WORT.1 {
                g.push(w(Grund::Wort, h.versprechen));
            } else if h.versprechen < -crate::wunsch::WORT.1 {
                g.push(w(Grund::Wortbruch, h.versprechen));
            }
            if h.abgewiesen > crate::wunsch::ABSAGE.1 {
                g.push(w(Grund::Abgewiesen, h.abgewiesen));
            }
            if steuer.abs() >= 0.02 {
                g.push((if steuer < 0. { Grund::Steuer } else { Grund::Milde }, steuer));
            }
            if allein >= VERSTIMMT {
                g.push(w(Grund::Allein, (allein / VERSTIMMT).min(6) as f32));
            }
            if h.dank > crate::wirkt::MERKT {
                g.push(w(Grund::Dank, h.dank));
            } else if h.dank < -crate::wirkt::MERKT {
                g.push(w(Grund::Groll, h.dank));
            }
            if h.trauer > 0. {
                g.push(w(Grund::Trauer, h.trauer));
            }
            let fest = self.fest > 0. || self.geschichte.feste > 0 && tag.saturating_sub(self.geschichte.letztes_fest) < 3;
            if fest {
                g.push(w(Grund::Fest, 1.));
            }
            let g_ = &self.geschichte;
            if g_.sieg > 0 && g_.sieg >= g_.letzter_ueberfall && tag.saturating_sub(g_.sieg) < 4 {
                // They came for everything and got nothing.
                g.push(w(Grund::Stolz, 1.));
            } else if g_.letzter_ueberfall > 0 && tag.saturating_sub(g_.letzter_ueberfall) < 3 {
                g.push(w(Grund::Angst, 1.));
            }
            if schoen > 0. {
                g.push((Grund::Schoen, schoen));
            }
            if self.ring.zu || self.geschichte.erwischt > 0 && tag.saturating_sub(self.geschichte.erwischt) < 2 {
                g.push(w(Grund::Sicher, 1.));
            }
            if let Some(n) = ohne_sold.get(&h.id) {
                g.push(w(Grund::KeinSold, (*n).min(3) as f32));
            }
            if h.zank > 0. {
                g.push(w(Grund::Zank, 1.));
            }
            if matsch && nass {
                g.push(w(Grund::Matsch, klein));
            } else if wege && !matsch && h.haus.is_some() {
                g.push(w(Grund::Strasse, 1.));
            }
            g.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
            h.gruende = g;
        }
    }
    pub fn frohe(&self) -> f32 {
        self.haushalte.iter().filter(|h| h.laune > FROH).count() as f32 / self.haushalte.len().max(1) as f32
    }
    /// Relative output per working second. Walking and individual gestures keep their pace.
    pub fn arbeitslust(&self, m: &Mensch) -> f32 {
        (1. + LUST * self.haushalt(m.haushalt).map_or(0., |h| h.laune.clamp(-1., 1.))) * self.arbeitserlass()
    }
    pub(crate) fn arbeitspause(&self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) {
        use Wirkung::*;
        // A catch, shearing and the axe contacts have a fixed animation.
        // The oven keeps its own time, the dough does not: in work of many grips only the long ones stretch.
        let teig = p.iter().position(|t| matches!(t, Tun::Tu(_, _, Werkt(_))));
        let i = match p.back() {
            Some(Tun::Tu(..)) if teig.is_some() => teig.unwrap_or_default(),
            Some(Tun::Tu(Haltung::Scheren, ..)) => return,
            Some(Tun::Tu(_, _, Fang(_))) => p.len() - 2,
            // First the sheaf, then the pause: what lies loose is tied at once.
            Some(Tun::Tu(Haltung::Binden, ..)) => p.len() - 3,
            Some(Tun::Tu(_, _, Rezept(_) | Spalten(_) | Baum(_) | Brocken(_) | Feld(_) | Setzling(_))) => p.len() - 1,
            _ => return,
        };
        let lang = |t: &Tun| matches!(t, Tun::Tu(Haltung::Kneten | Haltung::Schmieden | Haltung::Graben | Haltung::Brechen, _, Werkt(_) | Rezept(_) | Brocken(_)));
        let mut summe = 0.;
        let feld = |t: &Tun| matches!(t, Tun::Tu(Haltung::Graben | Haltung::Jaeten, _, Nichts));
        for (_, t) in p.iter_mut().enumerate().filter(|(k, t)| if teig.is_some() { lang(t) } else { *k == i || feld(t) }) {
            let Tun::Tu(_, dauer, was) = t else { return };
            if !matches!(was, Baum(_)) {
                *dauer /= 1.15;
            }
            summe += *dauer;
        }
        let pause = summe * (1.15 / self.arbeitslust(m) - 1.);
        if pause < 0.1 {
            return;
        }
        let schwatz = self.dorf().any(|a| a.id != m.id && a.arbeit == Some(b.id) && a.tauglich() && abstand(a.ort, b.ort) < 7.);
        let h = if schwatz { Haltung::Reden } else { Haltung::Stehen };
        // Indoor workers rest at the door, where the player can see them.
        let mut i = p.iter().position(|t| matches!(t, Tun::Tu(_, _, Rein(_)))).unwrap_or(i);
        // Whoever talks turns to the other one. Only then does he face his work, or he would strike at the air beside it.
        while i > 0 && matches!(p[i - 1], Tun::Gang(_) | Tun::Schau(_)) {
            i -= 1;
        }
        p.insert(i, Tun::Tu(h, pause, Nichts));
    }
    /// Fresh food does not last, except in the cellar. What came in since last midnight is still good.
    pub(crate) fn verderben(&mut self) {
        for i in 0..self.bauten.len() {
            if self.bauten[i].art == Keller {
                continue;
            }
            for (k, w) in [Fisch, Brot].into_iter().enumerate() {
                let frei = self.uebrig(&self.bauten[i], w).min(self.bauten[i].gestern[k]);
                let n = self.schwindet(frei);
                self.bauten[i].gestern[k] = self.bauten[i].lager[w] - n;
                if n > 0 {
                    self.bauten[i].lager[w] -= n;
                    self.verbrauche(w, n);
                    let ort = self.bauten[i].ort;
                    if n > 2 {
                        self.melde(Was::Verdorben(w, n), ort);
                    }
                }
            }
        }
        for i in 0..self.dinge.len() {
            let d = &self.dinge[i];
            if matches!(d.ware, Fisch | Brot) && self.zeit - d.seit > TAG as f64 {
                let (w, frei) = (d.ware, d.menge.saturating_sub(d.verplant));
                let n = self.schwindet(frei);
                self.dinge[i].menge -= n;
                self.verbrauche(w, n);
            }
        }
        self.dinge.retain(|d| d.menge > 0);
    }
    // Stochastic rounding keeps even the last fish perishable.
    fn schwindet(&mut self, n: u16) -> u16 {
        n / VERDIRBT + (n % VERDIRBT != 0 && self.zufall.unter(VERDIRBT as usize) < (n % VERDIRBT) as usize) as u16
    }
    pub(crate) fn mehl_im_freien(&mut self) {
        for i in (0..self.dinge.len()).rev() {
            let d = &self.dinge[i];
            if d.ware == Mehl && self.zeit - d.seit >= TAG as f64 {
                let d = self.dinge.swap_remove(i);
                self.verbrauche(Mehl, d.menge);
                self.melde(Was::Verdorben(Mehl, d.menge), d.ort);
            }
        }
    }
    // Field, garden, pasture
    /// The sheaves a well kept field bears here in a year.
    pub fn garben(&self, ort: Ort) -> f32 {
        GARBEN * (KARG + (SATT - KARG) * self.boden(ort))
    }
    /// Baskets from a full season. The best ground in the soil view is around 1.17.
    pub fn dolden(&self, ort: Ort, gepflegt: bool) -> u16 {
        let boden = ((self.boden(ort) - 0.45) / 0.72).clamp(0., 1.);
        let [arm, gut] = DOLDEN;
        let karg = arm as f32 / 0.7;
        let voll = karg + (gut as f32 - karg) * boden;
        (voll * if gepflegt { 1. } else { 0.7 }).round() as u16
    }
    /// Days until a fresh field can be sown; 0 while there is still time.
    pub fn saat_in(&self) -> u32 {
        match self.im_jahr() {
            t if t > SAATSCHLUSS && t < ERNTE => ERNTE - t,
            t @ WINTER.. => JAHR - t,
            _ => 0,
        }
    }
    /// The same for this field. One that has never borne anything has a day of grace: its fence was finished in the last afternoon,
    /// and a year's bread must not hang on an hour. It stands thinner for it.
    pub fn saat_fuer(&self, b: &Bau) -> u32 {
        if self.im_jahr() == SAATSCHLUSS + 1 && b.garben == 0 { 0 } else { self.saat_in() }
    }
    /// Days until what is sown now can be cut.
    pub fn ernte_in(&self) -> u32 {
        match self.im_jahr() {
            t @ ..ERNTE => ERNTE - t,
            t => JAHR + ROGGEN - t,
        }
    }
    pub(crate) fn felder_wachsen(&mut self) {
        let (im, tag, winter) = (self.im_jahr(), self.tag(), self.jahreszeit() == 3);
        for b in &mut self.bauten {
            match b.art {
                Hopfengarten if b.fertig() => {
                    if im < PFLUECKEN {
                        b.wuchs = (b.wuchs + 0.1).min(1.);
                    } else if im >= RANKEN_AB {
                        b.ranken_gepflegt = false;
                        (b.wuchs, b.reif, b.garben) = (0., 0, 0);
                    }
                }
                Acker if im < ERNTE && b.besaet() && b.wuchs < 1. && b.reif == 0 => b.wuchs = (b.wuchs + 0.12 * (b.wuchs / 0.3).min(1.)).min(1.),
                // Winter corn sleeps under the snow, what was left standing is lost.
                Acker if winter && b.reif > 0 => (b.wuchs, b.reif, b.garben) = (0.02, 0, 0),
                Acker if winter => b.wuchs = b.wuchs.min(0.35),
                Wohnhaus if im < KOHL && b.fortschritt >= 1. && b.hat_garten() => b.wuchs = (b.wuchs + 0.13).min(1.),
                Wohnhaus if winter => (b.wuchs, b.reif) = (0., 0),
                Weide => {
                    b.wuchs = b.wuchs.max(schurlang(tag));
                    // After June the remaining sheep keep their coats until next May.
                    if !(SCHURTAG..ROGGEN).contains(&im) {
                        b.reif = 0;
                    }
                }
                _ => {}
            }
        }
        if im == PFLUECKEN {
            for i in 0..self.bauten.len() {
                let b = &self.bauten[i];
                if b.art == Hopfengarten && b.fertig() {
                    let ernte = (b.wuchs * self.dolden(b.ort, b.ranken_gepflegt) as f32).round() as u16;
                    let b = &mut self.bauten[i];
                    (b.reif, b.garben) = (ernte, ernte);
                }
            }
        }
        if im == KOHL {
            self.bauten.iter_mut().filter(|b| b.art == Wohnhaus).for_each(|b| b.reif = (BEET as f32 * b.wuchs + 0.3) as u16);
        }
        // Winter corn stands ripe in July, all the rest in August.
        if im == ROGGEN || im == ERNTE {
            let garben: Vec<f32> = self.bauten.iter().map(|b| if b.art == Acker { self.garben(b.ort) } else { 0. }).collect();
            for (b, garben) in self.bauten.iter_mut().zip(garben) {
                match b.art {
                    Acker if b.besaet() && b.reif == 0 && (im == ERNTE || b.wuchs > 0.95) => {
                        b.reif = (garben * b.wuchs + 0.3) as u16;
                        if b.reif > 0 {
                            b.garben = b.reif;
                            b.tenne = Some(Default::default());
                        }
                    }
                    _ => {}
                }
            }
            let feld = self.bauten.iter().filter(|b| b.art == Acker && b.reif > 0).max_by_key(|b| b.reif);
            if let Some(ort) = feld.map(|b| b.ort) {
                let n = self.bauten.iter().filter(|b| b.art == Acker).map(|b| b.reif).sum();
                self.melde(Was::Ernte(Korn, n), ort);
            }
        }
        // Not before the nights are mild: nobody sends a naked sheep out into the last snow.
        if im == SCHURTAG {
            let bulle = self.vieh.bulle.as_ref().map(|b| b.weide);
            for b in self.bauten.iter_mut().filter(|b| b.art == Weide && b.fertig()) {
                b.reif = if bulle == Some(b.id) { crate::bulle::WOLLE } else { SCHUR };
            }
        }
    }
    pub(crate) fn garben_schneiden(b: &mut crate::Bau, n: u16) {
        b.garben = b.ernte();
        b.reif -= n;
        if b.art == Acker {
            b.wuchs = if b.reif == 0 { 0.02 } else { (b.wuchs - n as f32 / (GARBEN + 2.)).max(0.02) };
        }
    }
    /// The farm itself has no posts: its hands are on the field and the pasture.
    pub(crate) fn hopfengang(&mut self, m: &Mensch, arbeit: &Bau, p: &mut VecDeque<Tun>) -> bool {
        let haus = match arbeit.art {
            Braukeller => arbeit.id,
            Acker | Weide if arbeit.reif == 0 => match arbeit.an {
                Some(id) => id,
                None => return false,
            },
            _ => return false,
        };
        let im = self.im_jahr();
        let pflege = im < kalender::JAHRESZEIT;
        if !pflege && !(PFLUECKEN..RANKEN_AB).contains(&im) {
            return false;
        }
        let Some(g) = self.bauten.iter().find(|g| {
            g.an == Some(haus)
                && g.art == Hopfengarten
                && g.fertig()
                && g.heil()
                && (if pflege { g.wuchs > 0. && !g.ranken_gepflegt } else { g.reif > 0 && g.frei() >= g.reif.min(Hopfen.last()) })
                && !self.leute.iter().any(|x| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Feld(i)) if *i == g.id)))
        }) else {
            return false;
        };
        let id = g.id;
        // Walk between the rows, reach into the bine at chest height.
        // Spread the trips over the nine poles, visiting some twice in a good year.
        let nr = 9 * g.garben.saturating_sub(g.reif) / g.garben.max(1);
        let x = (nr / 3) as f32 * 2. - 2.;
        let z = 1.8 - (nr % 3) as f32 * 1.8;
        let ort = g.welt([x + if x > 0. { -0.65 } else { 0.65 }, z]);
        let ziel = g.welt([x, z]);
        if !pflege && self.garten_plan(m, p) {
            return true;
        }
        p.extend([Tun::Geh(ort), Tun::Schau(ziel), Tun::Tu(if pflege { Haltung::Jaeten } else { Haltung::Schirren }, 10.4, Wirkung::Feld(id))]);
        true
    }
    fn hopfen_pfluecken(&mut self, m: &mut Mensch, id: u32) {
        let im = self.im_jahr();
        let Some(b) = self.bau_mut(id).filter(|b| b.fertig()) else { return };
        if im < kalender::JAHRESZEIT {
            b.ranken_gepflegt = true;
            b.wuchs = (b.wuchs + 0.2).min(1.);
        } else if b.reif > 0 && (PFLUECKEN..RANKEN_AB).contains(&im) {
            let n = Hopfen.last().min(b.reif);
            b.reif -= n;
            if let Some((lager, _)) = self.senke(m.ort, Hopfen, n) {
                self.mache(Hopfen, n);
                m.traegt = Some((Hopfen, n));
                let mut p = VecDeque::new();
                self.bringe(&mut p, lager, Hopfen, n);
                self.reserviere(m, &mut p);
                self.merke(&p, 1);
                m.plan.extend(p);
            } else {
                self.ertrag(m, id, Hopfen, n);
            }
        }
    }
    pub(crate) fn feldarbeit(&mut self, m: &mut Mensch, id: u32) {
        let waechst = self.im_jahr() < ERNTE;
        let Some(b) = self.bau_mut(id) else { return };
        if b.art == Hopfengarten {
            return self.hopfen_pfluecken(m, id);
        }
        b.nutze_ab(1.);
        if b.reif > 0 {
            Self::garben_schneiden(b, 1);
            let w = match b.art {
                Acker => Korn,
                Weide => Wolle,
                _ => Kohl,
            };
            if b.art == Acker {
                let feierabend = b.reif == 0;
                return self.garbe(m, id, feierabend);
            }
            if b.art == Weide && b.reif == 0 {
                b.wuchs = 0.;
            }
            self.ertrag(m, id, w, 1);
        } else if b.art == Acker && waechst {
            b.wuchs = (b.wuchs + if b.wuchs < 0.25 { 0.05 } else { 0.015 }).min(1.);
            b.umgraben();
        } else if b.art == Acker {
            b.wuchs = (b.wuchs + 0.05).min(0.3);
            b.umgraben();
        } else {
            b.wuchs = (b.wuchs + 0.005).min(0.95);
        }
    }
    /// How thick the coat of the `nr`th sheep is: 1 before the shears, 0 after them. They come up one by one.
    pub fn wolle(&self, b: &Bau, nr: u32) -> f32 {
        match b.reif {
            // Bought in between, they bring their coat along.
            0 => b.wuchs.max(if self.im_jahr() == SCHURTAG { 0. } else { schurlang(self.tag()) }),
            n => (nr < n as u32 || nr as u16 >= SCHUR) as u32 as f32,
        }
    }
    /// The bound sheaf stays on the stubble. Five are worth the walks to the gate, and the last ones anyway.
    fn garbe(&mut self, m: &mut Mensch, id: u32, feierabend: bool) {
        self.mache(Korn, 1);
        // Where he has tied it (BINDET in bewegung/arbeit.py), and never beyond the fence.
        let b = self.bau(id).unwrap();
        let (s, c) = m.blick.sin_cos();
        let vor = [m.ort[0] + 0.5 * s, m.ort[1] + 0.5 * c];
        let ort = if b.drin(vor, -0.4) { vor } else { m.ort };
        self.lege_hin(ort, Korn, 1);
        // It turns to where he stands, and from there it is lifted again.
        self.dinge.last_mut().unwrap().dreh = m.blick + std::f32::consts::PI;
        let b = self.bau(id).unwrap();
        let mut da: Vec<_> = self.dinge.iter().filter(|d| d.ware == Korn && d.menge > d.verplant && b.drin(d.ort, 0.)).map(|d| (d.id, d.ort)).collect();
        if !feierabend && da.len() < 5 {
            return;
        }
        da.sort_by_key(|d| d.0);
        let Some((o, z)) = b.ausgabe(Korn) else { return };
        let mut p = VecDeque::new();
        for &(d, ort) in da.iter().take(4) {
            self.hole(&mut p, Stelle::Ding(d), ort, Korn, 1);
            p.push_back(Tun::Geh(o));
            p.push_back(Tun::Schau(z));
            p.push_back(Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Gib(Stelle::Bau(id), Korn, 1)));
        }
        self.reserviere(m, &mut p);
        self.merke(&p, 1);
        m.plan.extend(p);
    }
    /// Whether there is anything to dig, sow, weed or cut.
    pub(crate) fn acker_ruft(&self, b: &Bau) -> bool {
        b.reif > 0
            || match b.wuchs {
                w if w < 0.25 => self.saat_fuer(b) == 0,
                w => self.im_jahr() < ERNTE && w < 1.,
            }
    }
    // When the harvest begins, meet the first load instead of starting another job across the village.
    pub(crate) fn erntegang(&self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) -> bool {
        let (art, ware, ertrag) = match b.art {
            Muehle => (Acker, Korn, Mehl),
            Backstube => (Muehle, Mehl, Brot),
            _ => return false,
        };
        if self.bestand(ertrag) > 0 {
            return false;
        }
        let ziel = if self.kommt(b.id, ware) > 0 {
            b.tuer()
        } else {
            let quelle = self
                .bauten
                .iter()
                .filter(|a| a.art == art && self.haende(a.id) > 0 && a.betrieb != Betrieb::Steht)
                .filter(|a| if art == Acker { a.reif > 0 } else { a.lager[Korn] + self.kommt(a.id, Korn) > 0 })
                .min_by(|a, c| abstand(b.ort, a.ort).total_cmp(&abstand(b.ort, c.ort)));
            let Some(a) = quelle else { return false };
            a.ausgabe(ware).unwrap().0
        };
        if abstand(m.ort, ziel) > 3. {
            p.push_back(Tun::Geh(ziel));
        }
        p.push_back(Tun::Tu(Haltung::Stehen, 5., Wirkung::Nichts));
        true
    }
    pub(crate) fn feldtag(&mut self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) -> bool {
        if self.nachlese(b, p) {
            return true;
        }
        let zu_tun = match b.art {
            Acker => self.acker_ruft(b) && (b.wuchs < 0.25 || b.reif > 0 || self.jahreszeit() == 0 || m.id % 2 == self.tag() % 2),
            _ => true,
        };
        if !zu_tun || b.frei() == 0 {
            return false;
        }
        if b.art == Weide && b.reif > 0 {
            let (o, z) = b.werk().unwrap();
            if !self.frei_fuer(m.id, o) {
                return false;
            }
            p.push_back(Tun::Geh(o));
            p.push_back(Tun::Schau(z));
            p.push_back(Tun::Tu(Haltung::Scheren, 14., Wirkung::Feld(b.id)));
            return true;
        }
        if b.art == Acker && b.reif > 0 {
            // Along the edge of the standing corn, two sweeps and a step on.
            let (von, bis) = b.schnitt();
            let schritte = ((bis - von) / 1.1).round().clamp(2., 5.) as usize;
            for k in 0..schritte {
                let (o, blick) = b.mahd(von + (bis - von) * k as f32 / schritte as f32 - 0.35);
                p.push_back(Tun::Geh(o));
                p.push_back(Tun::Schau([o[0] + blick.sin(), o[1] + blick.cos()]));
                p.push_back(Tun::Tu(Haltung::Sicheln, 22. / schritte as f32, Wirkung::Nichts));
                if k + 1 == schritte {
                    // Tied where there is room for it: on the stubble behind him, and at the turn, where the fence is, on the swath before.
                    let vor = |w: f32| [o[0] + 0.5 * w.sin(), o[1] + 0.5 * w.cos()];
                    let hinten = blick + std::f32::consts::PI;
                    let w = if b.drin(vor(hinten), -0.4) { hinten } else { b.dreh - std::f32::consts::FRAC_PI_2 };
                    p.push_back(Tun::Schau(vor(w)));
                    p.push_back(Tun::Tu(Haltung::Binden, 4., Wirkung::Feld(b.id)));
                }
            }
            return true;
        }
        if b.art == Weide && b.an.and_then(|id| self.bau(id)).filter(|h| h.fertig()).is_some_and(|h| self.heu_bringen(m, h, p)) {
            return true;
        }
        let mass = b.art.plan().mass;
        if b.art == Weide && b.reif == 0 {
            // From sheep to sheep: a look at each, a call, a handful of something good.
            let was = [Haltung::Suchen, Haltung::Saeen, Haltung::Rufen, Haltung::Zeigen, Haltung::Stehen];
            let erst = self.zufall.unter(was.len());
            let (mut w, dreh) = (self.zufall.zahl() * std::f32::consts::TAU, self.zufall.zwischen(1.6, 2.6));
            for k in 0..3 {
                let r = self.zufall.zwischen(0.2, 0.36);
                let ort = b.welt([mass[0] * r * w.sin(), mass[1] * r * w.cos()]);
                w += dreh;
                p.push_back(Tun::Geh(ort));
                p.push_back(Tun::Schau(b.welt([mass[0] * 0.1 * w.sin(), mass[1] * 0.1 * w.cos()])));
                p.push_back(Tun::Tu(was[(erst + k * 2) % was.len()], self.zufall.zwischen(4., 7.), if k == 2 { Wirkung::Feld(b.id) } else { Wirkung::Nichts }));
            }
            return true;
        }
        if b.art == Acker {
            self.feldgang(b, p);
            return true;
        }
        let q = [self.zufall.zwischen(-0.42, 0.42) * mass[0], self.zufall.zwischen(-0.42, 0.42) * mass[1]];
        let ort = b.welt(q);
        p.push_back(Tun::Geh(ort));
        p.push_back(Tun::Schau(b.ort));
        let id = b.id;
        if b.reif > 0 {
            p.push_back(Tun::Tu(Haltung::Jaeten, 26., Wirkung::Feld(id)));
        } else {
            p.push_back(Tun::Tu(Haltung::Stehen, 30., Wirkung::Feld(id)));
        }
        true
    }
    /// Dig, sow and weed along the reapers' way, never all the time on one spot. A round takes about 38 seconds.
    fn feldgang(&mut self, b: &Bau, p: &mut VecDeque<Tun>) {
        let vor = |(o, blick): (Ort, f32)| Tun::Schau([o[0] + blick.sin(), o[1] + blick.cos()]);
        let (was, von, n, weit) = match b.wuchs {
            w if w < GEGRABEN => (Haltung::Graben, b.umbruch(), 5, 2.),
            w if w < 0.25 => (Haltung::Saeen, MAHD * ((w - GEGRABEN) / 0.15).max(0.), 10, 2.5),
            _ => (Haltung::Jaeten, self.zufall.zwischen(0.3, MAHD - 5.), 3, 1.6),
        };
        // Round to the next swath before the fence.
        let mahd = |k: i32| {
            let s = (von + weit * k as f32).min(MAHD - 1.);
            b.mahd((s / BAHN).floor() * BAHN + (s % BAHN).clamp(1.3, BAHN - 1.3))
        };
        let start = mahd(0);
        p.extend([Tun::Geh(start.0), vor(start)]);
        if was == Haltung::Saeen {
            p.push_back(Tun::Tu(was, 2.07, Wirkung::Nichts));
            p.extend((1..=n).map(|k| Tun::Geh(mahd(k).0)));
            p.push_back(Tun::Tu(was, 4.14, Wirkung::Feld(b.id)));
            return;
        }
        for k in 0..n {
            let hier = mahd(k);
            if k > 0 {
                p.extend([Tun::Geh(hier.0), vor(hier)]);
            }
            p.push_back(Tun::Tu(was, 36. / n as f32 - 0.9, if k + 1 == n { Wirkung::Feld(b.id) } else { Wirkung::Nichts }));
        }
    }
    /// The cabbage bed beside the own house.
    pub(crate) fn garten_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(b) = self.haushalt(m.haushalt).and_then(|h| h.haus).and_then(|id| self.bau(id)).cloned() else { return false };
        if !b.hat_garten() {
            return false;
        }
        let (stunde, tag) = (self.stunde(), self.tag());
        let pflege = self.im_jahr() < KOHL && b.wuchs < 1. && (stunde as u32 + tag + m.id) % 5 == 0;
        if !(b.reif > 0 && b.frei() > 1 || pflege) || self.leute.iter().any(|x| x.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Feld(i)) if *i == b.id))) {
            return false;
        }
        // On one of the four paths between the rows, bent over the row towards the middle.
        let (pfad, da) = ([-0.3, -0.1, 0.1, 0.3][self.zufall.zwischen(0., 3.99) as usize], self.zufall.zwischen(-0.4, 0.4));
        p.push_back(Tun::Geh(b.garten([pfad, da])));
        p.push_back(Tun::Schau(b.garten([pfad - 0.1_f32.copysign(pfad), da])));
        p.push_back(Tun::Tu(Haltung::Jaeten, 24., Wirkung::Feld(b.id)));
        true
    }
    // Coming and going
    /// Where the road leaves the valley.
    pub fn eingang(&self) -> Ort {
        let nah = |p: Ort| self.karte.nah_ort(p);
        nah(self.eingang_roh()).unwrap_or([0., 40.])
    }
    pub(crate) fn eingang_roh(&self) -> Ort {
        self.einfahrt.unwrap_or(self.land.strasse())
    }
    /// Whoever moves from the hall into a house of their own takes the supper along.
    fn umzug(&mut self, h: u32) {
        if !self.regal_leer(h) {
            return;
        }
        let (haus, burg, soll) = (self.heim(h), self.bauten[0].tuer(), self.portion(h));
        let Some((s, ort, w, n)) = Ware::ESSEN.iter().find_map(|&w| self.quelle(burg, w, 1, Some(haus)).map(|(s, o, n)| (s, o, w, n.min(soll)))) else { return };
        let mut plan = VecDeque::new();
        self.hole(&mut plan, s, ort, w, n);
        self.bringe(&mut plan, haus, w, n);
        let mut wer: Vec<(bool, u32)> = self.dorf().filter(|m| m.haushalt == h && m.tauglich() && !m.buendel && !self.ist_wache(m)).map(|m| (m.arbeit.is_some(), m.id)).collect();
        wer.sort();
        wer.into_iter().find(|&(_, id)| self.rufe(id, plan.iter().cloned().collect()));
    }
    /// Families without a roof move into finished houses.
    pub(crate) fn einziehen(&mut self) {
        let leer: Vec<u32> = self
            .bauten
            .iter()
            .filter(|b| b.art == Wohnhaus && b.fertig() && !self.vergabefrei_halten(b.id) && !self.haushalte.iter().any(|h| h.haus == Some(b.id)))
            .map(|b| b.id)
            .collect();
        // Whoever has the lord's word for a roof goes first, then whoever has waited longest.
        let wort: Vec<u32> = self.bitten.iter().filter(|b| b.was == crate::wunsch::Anliegen::Dach && b.stand == crate::wunsch::Stand::Versprochen).map(|b| b.haushalt).collect();
        for haus in leer {
            let Some(i) = (0..self.haushalte.len())
                .filter(|&i| self.haushalte[i].sucht_dach() && !self.wartet_auf_haus(self.haushalte[i].id) && !self.nur_kinder(self.haushalte[i].id))
                .min_by_key(|&i| {
                    (
                        self.vergeben_an(haus) != Some(self.haushalte[i].id),
                        self.regie.naechstes_haus != Some(self.haushalte[i].id),
                        !wort.contains(&self.haushalte[i].id),
                        self.haushalte[i].seit,
                    )
                })
            else {
                break;
            };
            let h = &mut self.haushalte[i];
            if h.koffer && h.hat_genug() {
                let druck = h.gruende.iter().find(|g| g.0 == Grund::KeinDach).map_or(0., |g| g.1);
                h.laune = (h.laune + Grund::Dach.wiegt(1.) - druck).min(1.);
                if !h.hat_genug() && h.hunger.max(h.kalt) < 1. && !self.verlassen() && !self.steuer_verleidet(&self.haushalte[i]) {
                    self.haushalte[i].koffer = false;
                    self.haushalte[i].verdrossen = 0;
                    self.melde(Was::Bleibt(self.haushalte[i].name.clone()), self.bau(haus).unwrap().tuer());
                }
            }
            let h = &mut self.haushalte[i];
            h.haus = Some(haus);
            h.glut = h.glut.max(0.5);
            let (id, name) = (h.id, h.name.clone());
            self.umzug(id);
            self.launen();
            // Those from the road were announced when they came.
            if self.haushalt(id).is_some_and(|h| h.seit < self.tag()) || self.tag() == 0 {
                let ort = self.bau(haus).unwrap().tuer();
                self.melde(Was::Umzug(name), ort);
            }
        }
        // Whoever still waits for a grave eats nothing, needs no fire and no roof.
        let da: Vec<u32> = self.leute.iter().filter(|m| m.tot().is_none()).map(|m| m.haushalt).collect();
        // What the last of a family leaves behind belongs to everybody.
        self.steuer.kasten += self.haushalte.iter().filter(|h| !da.contains(&h.id)).map(|h| h.beutel).sum::<i32>();
        self.haushalte.retain(|h| da.contains(&h.id));
        self.regie.naechstes_haus = self.regie.naechstes_haus.filter(|&id| self.haushalt(id).is_some_and(|h| h.sucht_dach()) && !self.nur_kinder(id));
    }
    /// A winter without need is one that takes nobody away. A cold night or an empty pot is a fright and no more.
    fn not_im_winter(&mut self) {
        self.geschichte.not_im_winter |= self.jahreszeit() == 3;
    }
    pub(crate) fn familie_hoert(&mut self, e: &Ereignis) {
        match e {
            Ereignis::Gestorben { mensch: m, woran, .. } if m.rolle == crate::leute::Rolle::Dorf => {
                if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == m.haushalt) {
                    h.trauer = if *woran == Tod::Alter { 0.7 } else { 1. };
                }
            }
            Ereignis::Fortgegangen { alle: Some(alle), .. } => {
                let mut gegangen: Vec<_> = alle.iter().filter(|m| m.rolle == crate::leute::Rolle::Dorf && m.tot().is_none()).map(|m| m.haushalt).collect();
                gegangen.dedup();
                for h in gegangen {
                    self.weggezogen(h);
                }
            }
            _ => {}
        }
    }
    /// The last of a family has left the valley on their own feet.
    pub(crate) fn weggezogen(&mut self, h: u32) {
        if let Some(f) = self.haushalte.iter_mut().find(|f| f.id == h && f.koffer) {
            f.zieht_fort = true;
        }
        if self.leute.iter().any(|m| m.haushalt == h && m.tot().is_none()) {
            return;
        }
        let Some(i) = self.haushalte.iter().position(|x| x.id == h) else { return };
        let h = self.haushalte.remove(i);
        self.steuerfreiheit_beenden(h.id);
        self.fremdes_geld(-h.beutel);
        if h.koffer {
            if h.hunger.max(h.kalt) >= 1. {
                self.not_im_winter();
            }
            let ort = self.eingang();
            self.melde(Was::Wegzug(h.name), ort);
        }
    }
    /// When the next family could stand at the edge of the valley: days from now, and the hour.
    pub fn naechster_zuzug(&self) -> (u32, u32) {
        let jetzt = self.stunde();
        ANKUNFT[..1 + (self.klein() || self.zuzug_extra() > 0) as usize].iter().find(|&&h| jetzt < h as f32).map_or((1, ANKUNFT[0]), |&h| (0, h))
    }
    fn klein(&self) -> bool {
        self.rang < crate::wunsch::Rang::Dorf
    }
    /// The first of these days on which a stranger's wagon comes, the last of them if none does.
    fn zugtag(&self) -> bool {
        let t = self.tag();
        let ab = t - t % crate::markt::SPANNE;
        let kommt = |t: u32| self.haendlertag(t) || t % crate::markt::SPANNE == crate::markt::SPANNE - 1;
        kommt(t) && !(ab..t).any(kommt)
    }
    fn platz_fuer_zuzug(&self) -> usize {
        if self.erster_zug_unterwegs() {
            return 0;
        }
        // The crowd comes along with a wagon, once in so many days. One family finds its way on any day,
        // to a small village one in the morning and one in the afternoon.
        let klein = self.klein();
        if self.zuzug_scheut().is_some() || self.steuer_schreckt() <= 0. {
            return 0;
        }
        // Around the fire there is always room for one more tent, as long as they are few.
        let frei = self.leere_haeuser().max(self.platz_am_feuer() as usize);
        if !self.zugtag() {
            return frei.min(1 + self.zuzug_extra());
        }
        let froh = self.frohe();
        if self.steuer_schreckt() < 0.5 {
            return frei.min(1);
        }
        // Whoever has a good word from the neighbours comes besides.
        let n = 1
            + self.zuzug_extra()
            + self.herren.siedler.min(2) as usize
            + (froh > 0.5) as usize
            + (froh > 0.75) as usize
            + self.bauten.iter().filter(|b| matches!(b.art, Gaestekammer | Gaestehaus) && b.fertig()).count().min(1);
        if self.lagerplatz() && self.leere_haeuser() == 0 {
            return frei;
        }
        self.leere_haeuser().min(if klein { n } else { 2 * n })
    }
    /// Newcomers arrive together within two metres of the road. Spread the
    /// searches over the preceding ticks. Each walker still starts precisely
    /// at their own position, and a changed map discards all the routes.
    pub(crate) fn ankunft_vorbereiten(&mut self) {
        // Steps until the hour strikes.
        let schritt = crate::SCHRITT * 24. / TAG * self.uhrgang() as f32;
        let Some(i) = ANKUNFT.iter().map(|&h| ((h as f32 - self.stunde()) / schritt) as i32).find(|i| (0..25).contains(i)) else { return };
        if self.platz_fuer_zuzug() == 0 {
            return;
        }
        let [x, z] = self.eingang();
        self.karte.vormerken([x + (i % 5) as f32 - 2., z + (i / 5) as f32 - 2.], self.bauten[0].tuer());
    }
    pub(crate) fn zuzug(&mut self, h: u32) {
        // Nobody settles where nobody is left to greet them.
        if !ANKUNFT[..1 + (self.klein() || self.zuzug_extra() > 0) as usize].contains(&h) || self.einwohner() == 0 {
            return;
        }
        let n = self.platz_fuer_zuzug();
        self.herren.siedler = self.herren.siedler.saturating_sub(n as u32);
        for _ in 0..n {
            let k = 3 + self.zufall.unter(3);
            self.familie_kommt(self.koepfe_am_feuer(k));
        }
    }
    pub fn familie_kommt(&mut self, koepfe: usize) {
        let von = self.eingang();
        let id = self.familie(koepfe, None, Some(von));
        let name = self.haushalt(id).unwrap().name.clone();
        self.melde(Was::Zuzug(name, koepfe as u32), von);
        self.freischalten();
    }
    /// The suitcase is packed: a day for the player to help, then they go.
    pub(crate) fn auszug(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(h) = self.haushalt(m.haushalt) else { return false };
        if !h.zieht_fort && h.hunger.max(h.kalt) < FOLGEN[2] && !self.verlassen() && !self.steuer_verleidet(h) && !h.hat_genug() || self.nacht() || h.gepackt > self.tag() {
            return false;
        }
        let z = self.eingang();
        p.push_back(Tun::Geh(z));
        p.push_back(Tun::Tu(Haltung::Winken, 3., Wirkung::Fort));
        true
    }
    pub(crate) fn ausschenken(&mut self, haushalt: u32) {
        if let Some(h) = self.haushalte.iter_mut().find(|h| h.id == haushalt) {
            h.bier = 1.;
        }
    }
    /// Who keeps the tavern spends the evening there as long as there is beer, and brings out full mugs, to two guests at a time.
    pub(crate) fn bewirten(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let Some(b) = m.arbeit.and_then(|a| self.bau(a)).filter(|b| b.art == Taverne && b.fertig() && b.lager[Bier] > 0) else { return false };
        if self.schankpause() || !(17. ..SPERRSTUNDE).contains(&self.stunde()) {
            return false;
        }
        let (id, tuer, mitte) = (b.id, b.tuer(), b.ort);
        let gast = |x: &&Mensch| {
            let bleibt =
                matches!(x.plan.front(), Some(Tun::Tu(Haltung::Trinken | Haltung::Reden | Haltung::Anstossen | Haltung::Sitzen, d, _)) if x.plan.len() > 1 || d - x.seit > 5.);
            x.id != m.id && x.wer != Wer::Kind && x.drin.is_none() && bleibt && abstand(x.ort, tuer) < 9.
        };
        let mut gaeste: Vec<Ort> = self.dorf().filter(gast).map(|x| x.ort).collect();
        if gaeste.is_empty() {
            // Behind the bar until somebody comes.
            if m.drin != Some(id) {
                p.extend([Tun::Geh(tuer), Tun::Schau(mitte), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id))]);
            }
            p.push_back(Tun::Tu(Haltung::Stehen, 8., Wirkung::Nichts));
            return true;
        }
        // The one she came to last time comes last.
        gaeste.sort_by(|a, b| abstand(*b, m.ort).total_cmp(&abstand(*a, m.ort)));
        let mut runde = vec![];
        for g in gaeste {
            let l = abstand(g, tuer).max(0.1);
            let o = [g[0] + (tuer[0] - g[0]) * 0.95 / l, g[1] + (tuer[1] - g[1]) * 0.95 / l];
            if runde.len() < 2 && self.karte_frei(o) && self.frei_fuer(m.id, o) && runde.iter().all(|&(x, _)| abstand(x, o) > 0.8) {
                runde.push((o, g));
            }
        }
        if runde.is_empty() {
            return false;
        }
        if m.drin != Some(id) {
            p.extend([Tun::Geh(tuer), Tun::Schau(mitte), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id))]);
        }
        p.push_back(Tun::Tu(Haltung::Stehen, 4., Wirkung::Nichts));
        for (o, g) in runde {
            p.extend([Tun::Geh(o), Tun::Schau(g), Tun::Tu(Haltung::Stehen, 3., Wirkung::Werkt(id))]);
        }
        p.extend([Tun::Geh(tuer), Tun::Schau(mitte), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)), Tun::Tu(Haltung::Stehen, 6., Wirkung::Werkt(id))]);
        true
    }
    /// Whom the lord has promised a beer does not think twice.
    pub(crate) fn wort_bier(&self, m: &Mensch) -> bool {
        self.haushalt(m.haushalt).is_some_and(|h| h.bier <= 0.)
            && self.bitten.iter().any(|b| b.haushalt == m.haushalt && b.was == crate::wunsch::Anliegen::Bier && b.stand == crate::wunsch::Stand::Versprochen)
    }
    /// An evening at the tavern.
    pub(crate) fn schankplatz(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        let h = self.stunde();
        if self.schankpause() || !(17. ..SPERRSTUNDE).contains(&h) || m.wer == Wer::Kind {
            return false;
        }
        let Some(b) = self.bauten.iter().filter(|b| b.art == Taverne && b.fertig() && b.lager[Bier] > 0).min_by(|a, b| abstand(a.ort, m.ort).total_cmp(&abstand(b.ort, m.ort)))
        else {
            return false;
        };
        let (id, tuer, mitte) = (b.id, b.tuer(), b.ort);
        let redet = |x: &Mensch| matches!(x.haltung, Haltung::Stehen | Haltung::Reden | Haltung::Trinken | Haltung::Lachen);
        // In company nobody goes home after the first mug.
        let schon = m.haltung == Haltung::Trinken && m.drin.is_none() && abstand(m.ort, tuer) < 9.;
        let bleibt = redet(m) && abstand(m.ort, tuer) < 9. && self.dorf().any(|x| x.id != m.id && x.drin.is_none() && abstand(x.ort, m.ort) < 1.6 && redet(x));
        if self.zufall.zahl() > if bleibt || schon { 0.88 } else { 0.6 } && !self.wort_bier(m) {
            return false;
        }
        self.tuscheln(m);
        let durstig = self.haushalt(m.haushalt).is_some_and(|h| h.bier < 0.5);
        let zapfen = if durstig { Wirkung::Zapfen(id) } else { Wirkung::Nichts };
        let l = abstand(tuer, mitte).max(0.1);
        let v = [(tuer[0] - mitte[0]) / l, (tuer[1] - mitte[1]) / l];
        // Seven stand in a ring, where there is room for it and nobody's cabbage.
        let ring = |c: Ort, k: u32| {
            let w = k as f32 * 0.898;
            [c[0] + 1.25 * w.sin(), c[1] + 1.25 * w.cos()]
        };
        let kreise = [(3.1, 0.6), (2.5, 2.9), (2.5, -2.9), (5.2, 0.), (4., 3.6), (4., -3.6)]
            .into_iter()
            .map(|(a, q)| [tuer[0] + v[0] * a - v[1] * q, tuer[1] + v[1] * a + v[0] * q])
            .filter(|c| (0..7).map(|k| ring(*c, k)).all(|p| self.karte_frei(p) && !self.bauten.iter().any(|b| b.im_garten(p, 0.3))));
        // Nobody drinks up to the knees in a bush if there is a clear spot.
        let kreis = kreise.min_by_key(|c| (0..7).filter(|&k| !self.karte.gut(ring(*c, k))).count());
        // As long as it is not freezing the fun is in front of the door.
        if let (Some(c), true) = (kreis, m.drin != Some(id) && self.jahreszeit() != 3 && (m.id + self.tag()) % 5 < 4) {
            if durstig || abstand(m.ort, tuer) > 9. {
                // In to the barrel, and out again with a full mug.
                p.push_back(Tun::Geh(tuer));
                p.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)));
                p.push_back(Tun::Tu(Haltung::Stehen, 3.5, zapfen));
            }
            if !bleibt && !schon && self.zufall.zahl() < 0.4 {
                let platz = self.sitzplatz(m.id, tuer, 8.);
                if self.setze_hin(platz, 26., p) {
                    return true;
                }
            }
            // Beside somebody who has a mug already, and the one who comes first begins the ring where he likes.
            let trinkt = |x: &Mensch| x.plan.iter().any(|t| matches!(t, Tun::Tu(Haltung::Trinken, ..)));
            let zecher: Vec<Ort> = self
                .dorf()
                .filter(|x| x.id != m.id && (x.drin.is_none() && redet(x) || trinkt(x)))
                .map(|x| x.plan.iter().find_map(|t| if let Tun::Geh(z) = t { Some(*z) } else { None }).unwrap_or(x.ort))
                .filter(|x| abstand(*x, c) < 1.6)
                .collect();
            let nah = |o: Ort| zecher.iter().map(|z| abstand(*z, o)).fold(f32::MAX, f32::min);
            let hier = abstand(m.ort, c) < 1.6 && nah(m.ort) < 1.5;
            let ort = if hier {
                m.ort
            } else {
                let frei = (0..7).map(|k| ring(c, (m.id + k) % 7)).filter(|&o| self.frei_fuer(m.id, o));
                frei.min_by(|a, b| (!self.karte.gut(*a)).cmp(&!self.karte.gut(*b)).then(nah(*a).total_cmp(&nah(*b)))).unwrap_or_else(|| ring(c, m.id % 7))
            };
            if abstand(m.ort, ort) > 0.4 {
                p.push_back(Tun::Geh(ort));
            }
            p.push_back(Tun::Schau(c));
            let tu = |h: Haltung, t: f32| Tun::Tu(h, t, Wirkung::Nichts);
            // A long evening. Whether there is somebody to talk and to drink to shows when it comes to that, see gegenueber.rs.
            let runde = [
                tu(Haltung::Trinken, 7.),
                tu(Haltung::Reden, 7.),
                tu(Haltung::Anstossen, 2.65),
                tu(Haltung::Trinken, 5.),
                tu(Haltung::Stehen, 4.),
                tu(Haltung::Reden, 6.),
                tu(Haltung::Lachen, 1.84),
            ];
            let mal = self.zufall.unter(runde.len());
            p.extend(runde.iter().cycle().skip(mal).take(runde.len()).cloned());
            return true;
        }
        if m.drin != Some(id) {
            p.push_back(Tun::Geh(tuer));
            p.push_back(Tun::Schau(mitte));
            p.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(id)));
        }
        // A barrel fills more than one mug.
        p.push_back(Tun::Tu(Haltung::Sitzen, 34., zapfen));
        true
    }
}
impl Bau {
    /// The bed lies beside the house; from -0.5..0.5 on both sides to the valley.
    pub fn garten(&self, p: Ort) -> Ort {
        let m = self.art.plan().mass;
        let links = if self.saat % 2 == 0 { 1. } else { -1. };
        self.welt([links * (m[0] / 2. + 2.6) + p[0] * 3.6, p[1] * 6.])
    }
}

#[test]
fn kleine_reste_sind_verderblich_und_mehl_braucht_ein_dach() {
    let mut w = Welt::neu(2);
    let id = w.stelle_hin(Keller, [-18., 23.], 0.);
    for (i, x, n) in [(0, Fisch, 1), (0, Brot, 2), (0, Salzfisch, 3), (0, Mehl, 4), (w.bauten.len() - 1, Fisch, 6)] {
        w.bauten[i].lager[x] += n;
        w.buch.rein[x as usize] += n as i64;
    }
    w.lege_hin([2., 2.], Mehl, 2);
    w.buch.rein[Mehl as usize] += 2;
    w.zeit += TAG as f64 - 1.;
    w.mehl_im_freien();
    assert_eq!(w.alles()[Mehl as usize], 6);
    let mut w = Welt::laden(&w.speichern()).unwrap();
    w.zeit += 1.;
    w.mehl_im_freien();
    assert_eq!(w.alles()[Mehl as usize], 4);
    for _ in 0..40 {
        w.verderben();
        w.bilanz().unwrap();
    }
    assert_eq!(w.bauten[0].lager[Fisch] + w.bauten[0].lager[Brot], 0);
    assert_eq!(w.bauten[0].lager[Salzfisch], 3);
    assert_eq!(w.bau(id).unwrap().lager[Fisch], 6);
}

#[test]
fn arbeitslust_aendert_die_pause_und_nicht_den_schlag() {
    let mut w = Welt::neu(2);
    let id = w.stelle_hin(Steinbruch, [19., 12.], 0.);
    let m = w.dorf().find(|m| m.tauglich()).unwrap().clone();
    for (laune, faktor) in [(-1., 0.85), (0., 1.), (1., 1.15)] {
        w.haushalte.iter_mut().find(|h| h.id == m.haushalt).unwrap().laune = laune;
        let mut p = VecDeque::from([Tun::Tu(Haltung::Graben, 78., Wirkung::Brocken(id))]);
        w.arbeitspause(&m, w.bau(id).unwrap(), &mut p);
        let Some(Tun::Tu(Haltung::Graben, dauer, Wirkung::Brocken(_))) = p.pop_back() else { panic!() };
        assert!((dauer - 78. / 1.15).abs() < 0.001);
        let pause = match p.pop_front() {
            Some(Tun::Tu(Haltung::Reden | Haltung::Stehen, t, Wirkung::Nichts)) => t,
            None => 0.,
            _ => panic!(),
        };
        assert!((78. / (dauer + pause) - faktor).abs() < 0.001);
    }
}

#[test]
fn nach_dem_schwatz_steht_er_wieder_vor_seiner_arbeit() {
    let mut w = Welt::neu(2);
    let id = w.stelle_hin(Steinbruch, [19., 12.], 0.);
    let m = w.dorf().find(|m| m.tauglich()).unwrap().clone();
    let mut p = VecDeque::from([Tun::Geh([17., 12.]), Tun::Schau([16., 12.]), Tun::Tu(Haltung::Brechen, 78., Wirkung::Brocken(id))]);
    w.arbeitspause(&m, w.bau(id).unwrap(), &mut p);
    assert!(matches!(p.make_contiguous(), [Tun::Geh(_), Tun::Tu(Haltung::Reden | Haltung::Stehen, _, Wirkung::Nichts), Tun::Schau(_), Tun::Tu(Haltung::Brechen, ..)]), "{p:?}");
}

#[test]
fn hopfen_nach_korn_und_kohl() {
    let mut w = Welt::neu(1);
    w.offen = crate::wunsch::REIHE.len() - 1;
    let hof = w.stelle_hin(Bauernhof, [25., 26.], 0.);
    let (ort, dreh) = w.anbauplaetze(Hopfengarten)[0];
    let g = w.stelle_hin(Hopfengarten, ort, dreh);
    assert_eq!(w.bau(g).unwrap().an, Some(hof));
    let a = w.stelle_hin(Acker, [40., 26.], 0.);
    let mut feld = w.bau(a).unwrap().clone();
    feld.an = Some(hof);
    let mut m = w.leute[1].clone();
    m.arbeit = Some(a);
    let haus = w.haushalt(m.haushalt).unwrap().haus.unwrap();
    w.bau_mut(haus).unwrap().gartenlos = false;
    let mut p = VecDeque::new();
    w.bau_mut(g).unwrap().wuchs = 0.1;
    assert!(w.hopfengang(&m, &feld, &mut p));
    assert!(matches!(p.back(), Some(Tun::Tu(Haltung::Jaeten, _, Wirkung::Feld(i))) if *i == g));
    w.feldarbeit(&mut m, g);
    assert!(w.bau(g).unwrap().wuchs > 0.25);
    assert!(w.bau(g).unwrap().ranken_gepflegt);
    assert!(!w.hopfengang(&m, &feld, &mut p));
    w.zeit = kalender::im_jahre(0, PFLUECKEN) as f64 * TAG as f64;
    w.bau_mut(g).unwrap().reif = DOLDEN[1];
    feld.reif = 1;
    p.clear();
    assert!(!w.hopfengang(&m, &feld, &mut p));
    feld.reif = 0;
    w.bau_mut(haus).unwrap().reif = 1;
    assert!(w.hopfengang(&m, &feld, &mut p));
    assert!(matches!(p.back(), Some(Tun::Tu(_, _, Wirkung::Feld(i))) if *i == haus));
    p.clear();
    w.bau_mut(haus).unwrap().reif = 0;
    assert!(w.hopfengang(&m, &feld, &mut p));
    assert!(matches!(p.back(), Some(Tun::Tu(Haltung::Schirren, _, Wirkung::Feld(i))) if *i == g));
    w.bilanz().unwrap();
}

#[cfg(test)]
mod todesproben {
    use super::*;
    /// A sick family of three ages in deep cold, and what lies in store for it.
    fn frost(holz: u16) -> (Welt, u32, [u32; 3]) {
        let mut w = Welt::neu(3);
        w.ohne_vorfaelle = true;
        w.zeit = kalender::im_jahre(0, kalender::WINTER + 2) as f64 * TAG as f64;
        for b in &mut w.bauten {
            (b.lager[Kohle], b.lager[Brennholz]) = (0, 0);
        }
        w.dinge.clear();
        w.bauten[0].lager[Brennholz] = holz;
        let id = w.haushalte.iter().map(|h| h.id).find(|&id| w.dorf().filter(|m| m.haushalt == id).count() >= 3 && !w.nur_kinder(id)).unwrap();
        let ids: Vec<u32> = w.dorf().filter(|m| m.haushalt == id).map(|m| m.id).collect();
        let v = [ids[0], ids[1], ids[2]];
        for m in w.leute.iter_mut().filter(|m| m.haushalt == id) {
            m.erkranken();
            (m.wer, m.gesicht) = (if m.id == v[1] { Wer::Kind } else { Wer::Mann }, if m.id == v[2] { 3 } else { 0 });
        }
        let h = w.haushalte.iter_mut().find(|h| h.id == id).unwrap();
        (h.kalt, h.glut) = (5., 0.);
        (w, id, v)
    }
    #[test]
    fn die_alten_zuerst_dann_die_kinder() {
        let (mut w, id, [mann, kind, greis]) = frost(0);
        let lebt = |w: &Welt, i: u32| w.wer(i).is_some_and(|m| m.tot().is_none());
        w.folge(id);
        assert!(!lebt(&w, greis) && lebt(&w, kind) && lebt(&w, mann), "einer am Tag, und der Alte zuerst");
        w.folge(id);
        assert!(!lebt(&w, kind) && lebt(&w, mann));
    }
    #[test]
    fn wo_holz_liegt_erfriert_niemand() {
        let (mut w, id, v) = frost(8);
        for _ in 0..5 {
            w.folge(id);
        }
        assert!(v.iter().all(|&i| w.wer(i).is_some_and(|m| m.tot().is_none())));
    }
    #[test]
    fn frueh_ist_der_tod_nur_moeglich() {
        // Below the limit never, on it every third time, in the end always.
        let (tal, id, v) = frost(0);
        let tote = |kalt: f32| {
            (0..200u64)
                .filter(|&n| {
                    let mut w = tal.clone();
                    w.zufall = crate::Zufall((n + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                    w.haushalte.iter_mut().find(|h| h.id == id).unwrap().kalt = kalt;
                    w.folge(id);
                    v.iter().any(|&i| w.wer(i).is_none_or(|m| m.tot().is_some()))
                })
                .count()
        };
        let [nie, manchmal, immer] = [3.4, 3.5, 5.].map(tote);
        assert!(nie == 0 && (45..95).contains(&manchmal) && immer == 200, "{nie}, {manchmal}, {immer}");
    }
}
#[cfg(test)]
mod unmut_proben {
    use super::*;
    use crate::{
        Befehl,
        herrschaft::rotte::{Rottenbefehl, Truppenart},
    };
    #[test]
    fn stimmungswechsel_nach_der_hauszeit() {
        let mut w = Welt::neu(2);
        while w.einwohner() <= BLEIBEN {
            w.familie_kommt(4);
        }
        w.rang = crate::wunsch::Rang::Marktflecken;
        w.zeit = kalender::im_jahre(1, 1) as f64 * TAG as f64;
        w.geschichte.befohlen = w.tag() + 1 - VERLASSEN;
        let frueh = w.haushalte.iter().min_by_key(|h| Welt::hauszeit(h.id)).unwrap().id;
        let spaet = w.haushalte.iter().max_by_key(|h| Welt::hauszeit(h.id)).unwrap().id;
        for h in &mut w.haushalte {
            h.laune = if h.id == spaet { 0.1 } else { 0.2 };
        }
        assert!(!w.geht_aus_verdruss(frueh));
        w.haushalte.iter_mut().find(|h| h.id == frueh).unwrap().laune = 0.;
        assert!(w.geht_aus_verdruss(spaet));
    }
    fn gepackt() -> (Welt, u32) {
        let mut w = Welt::neu(3);
        w.ohne_vorfaelle = true;
        w.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Landsturm, zahl: 4, zwang: 4 })).unwrap();
        let id = w.wer(w.unsere_rotten().next().unwrap().leute[0]).unwrap().haushalt;
        let h = w.haushalte.iter_mut().find(|h| h.id == id).unwrap();
        h.verdrossen = 5;
        h.laune = -0.7;
        w.folge(id);
        assert!(w.haushalt(id).unwrap().koffer);
        (w, id)
    }
    #[test]
    fn die_ganze_familie_geht_auch_aus_der_rotte() {
        let (mut w, id) = gepackt();
        assert!(w.dorf().filter(|m| m.haushalt == id).all(|m| m.rotte.is_none()));
        let name = w.haushalt(id).unwrap().name.clone();
        let ende = w.tag() + 4;
        while w.tag() < ende && w.haushalt(id).is_some() {
            if let Some(h) = w.haushalte.iter_mut().find(|h| h.id == id) {
                (h.versprechen, h.hunger, h.kalt, h.dank) = (-1., 0., 0., -1.);
            }
            w.schritt();
        }
        assert!(w.haushalt(id).is_none() && w.dorf().all(|m| m.haushalt != id));
        assert!(w.meldungen.iter().any(|m| matches!(&m.was,Was::Wegzug(n) if *n==name)));
    }
    #[test]
    fn rechtzeitig_versoehnt_packt_wieder_aus() {
        let (mut w, id) = gepackt();
        w.haushalte.iter_mut().find(|h| h.id == id).unwrap().laune = 0.1;
        w.folge(id);
        assert!(!w.haushalt(id).unwrap().koffer);
        assert!(w.meldungen.iter().any(|m| matches!(m.was, Was::Bleibt(_))));
    }
    #[test]
    fn ein_dach_trotz_koffer() {
        let mut w = Welt::neu(3);
        let h = &mut w.haushalte[0];
        let id = h.id;
        h.haus = None;
        h.koffer = true;
        h.laune = -0.3;
        h.verdrossen = 5;
        h.gruende = vec![(Grund::KeinDach, -0.48)];
        w.stelle_hin(Wohnhaus, [20., 20.], 0.);
        w.einziehen();
        let h = w.haushalt(id).unwrap();
        assert!(h.haus.is_some() && !h.koffer);
    }
}
