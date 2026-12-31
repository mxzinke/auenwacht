//! The purse: every thaler in and out under its own sign, pay for the guards and masons for the castle.
//! None of it before the place holds a market, and never without a warning.
use crate::festbau::Festlast;
use crate::kalender::{JAHR, RUNDE};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::welt::Was;
use crate::wunsch::Rang;
use crate::{Art::*, Ort, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// What it was for, or where it came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Posten {
    Verkauf,
    /// Lords who got what they had asked for.
    Herren,
    /// Kept words, stories, purses in the grass.
    Dank,
    Einkauf,
    /// Land, masters and players.
    Bauen,
    Sold,
    Burg,
    /// The tax from the doors, and the lord's part of every trade.
    Zehnt,
    Markt,
    /// Bread and wood the village could not pay for itself.
    Hilfe,
    /// What others owe us every day, as whoever has been conquered does.
    Abgaben,
}
pub const POSTEN: usize = 11;
impl Posten {
    pub const ALLE: [Posten; POSTEN] =
        [Posten::Zehnt, Posten::Markt, Posten::Verkauf, Posten::Herren, Posten::Dank, Posten::Einkauf, Posten::Bauen, Posten::Sold, Posten::Burg, Posten::Hilfe, Posten::Abgaben];
}
/// Thalers a guard gets on each pay day, for the four days since the last. In the first year guards and masons do it for half, among friends.
pub const SOLD: i32 = 14;
pub const FREUNDSCHAFT: u32 = JAHR;
/// Mortar and tiles: for the castle as it stands, for each step of it, and so many pieces of wall for a thaler.
pub const UNTERHALT: [i32; 3] = [12, 11, 4];
/// Nobody remembers more than so many weeks that he is still owed: a debt that only grows is never paid.
const GEDENKT: u8 = 1;
/// Unpaid so often, one of them hangs up his spear. The time before is for talking.
const LANGMUT: u8 = 2;
/// Days until somebody trusts the lord with his services again.
const GROLL: u32 = 8;
/// The guards sleep until eleven.
const AUF: f32 = 11.2;
const ZU: u32 = 19;
/// So many days one can look back.
const RUECK: usize = 9;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Kasse {
    /// The first pay day, counted from one; 0 as long as everybody guards for nothing.
    #[serde(default)]
    pub ab: u32,
    /// In and out, day by day, today last.
    #[serde(default)]
    #[serde(deserialize_with = "tage")]
    tage: VecDeque<[i32; POSTEN]>,
    #[serde(default)]
    tag: u32,
    /// Guards who came to an empty table. Try them again at closing time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    warten: Vec<u32>,
    /// Whoever will hang up the spear, and on which day.
    #[serde(default)]
    pub geht: Option<(u32, u32)>,
    /// The day on which the masons were last here or should have been, counted from one, and how often nobody has paid them since.
    #[serde(default)]
    maurer: u32,
    #[serde(default)]
    pub bruechig: u8,
    /// Nobody volunteers before that day.
    #[serde(default)]
    misstrauen: u32,
    /// The table before the castle stands, and the chest is on it.
    #[serde(default)]
    pub tisch: bool,
    #[serde(default)]
    pub truhe: bool,
}
/// A page from before there was a tax has fewer columns.
fn tage<'de, D: serde::Deserializer<'de>>(d: D) -> Result<VecDeque<[i32; POSTEN]>, D::Error> {
    let zeile = |v: Vec<i32>| {
        let mut r = [0; POSTEN];
        r.iter_mut().zip(v).for_each(|(a, b)| *a = b);
        r
    };
    Ok(Vec::<Vec<i32>>::deserialize(d)?.into_iter().map(zeile).collect())
}
impl Welt {
    /// The only way in or out of the chest for thalers that come from outside or go there.
    pub(crate) fn bucht(&mut self, was: Posten, n: i32) {
        self.fremdes_geld(n * crate::steuer::PFENNIG);
        self.bucht_innen(was, n);
    }
    /// The same where they stay in the valley: the other hand is one of ours.
    pub(crate) fn bucht_innen(&mut self, was: Posten, n: i32) {
        if n == 0 {
            return;
        }
        self.taler += n;
        self.jahr_bucht(n);
        self.kassentag();
        if let Some(t) = self.kasse.tage.back_mut() {
            t[was as usize] += n;
        }
    }
    fn kassentag(&mut self) {
        let (tag, k) = (self.tag(), &mut self.kasse);
        if k.tage.is_empty() || tag > k.tag + RUECK as u32 {
            k.tage.clear();
            (k.tag, k.tage) = (tag, [[0; POSTEN]].into());
        }
        while k.tag < tag {
            k.tag += 1;
            k.tage.push_back([0; POSTEN]);
            if k.tage.len() > RUECK {
                k.tage.pop_front();
            }
        }
    }
    /// What came and went in the last four days, today included.
    pub fn woche(&self) -> [i32; POSTEN] {
        let mut s = [0; POSTEN];
        let alt = (self.tag() - self.kasse.tag.min(self.tag())) as usize;
        for t in self.kasse.tage.iter().rev().take((RUNDE as usize).saturating_sub(alt)) {
            s.iter_mut().zip(t).for_each(|(s, t)| *s += t);
        }
        s
    }
    /// What came and went yesterday, from midnight to midnight. None if nothing did.
    pub fn kasse_gestern(&self) -> Option<[i32; POSTEN]> {
        let k = &self.kasse;
        // In the first minutes of a day the last page is still that of yesterday.
        let zurueck = (k.tag + 1).checked_sub(self.tag())? as usize;
        let i = k.tage.len().checked_sub(1 + zurueck)?;
        k.tage.get(i).copied().filter(|t| t.iter().any(|n| *n != 0))
    }
    /// What remains to be paid, even while the guards are filing past the table.
    pub fn sold_gesamt(&self) -> i32 {
        let t = self.tag() + self.zahltag_in();
        self.dorf().filter(|m| m.sold != t + 1 && self.im_sold(m)).map(|m| self.lohn_von(m, t)).sum()
    }
    /// A bigger castle and a longer wall crumble in more places.
    pub fn unterhalt(&self) -> i32 {
        let tag = self.tag() + self.zahltag_in();
        if self.kasse.maurer == tag + 1 { 0 } else { self.unterhalt_am(tag) }
    }
    fn unterhalt_am(&self, tag: u32) -> i32 {
        self.unterhalt_mit(tag, 0, 0)
    }
    /// What it would be more on the next pay day with so many more parts of the castle and stages of wall.
    pub fn unterhalt_mehr(&self, burg: i32, mauer: i32) -> i32 {
        let t = self.tag() + self.zahltag_in();
        self.unterhalt_mit(t, burg, mauer) - self.unterhalt_mit(t, 0, 0)
    }
    fn unterhalt_mit(&self, tag: u32, burg: i32, mehr: i32) -> i32 {
        let stein: i32 = self.bauten.iter().filter(|b| b.art.wehr() && b.fertig()).map(|b| 1 + b.stufe as i32).sum();
        (UNTERHALT[0] + UNTERHALT[1] * (burg + self.bauten[0].stufe as i32) + (stein + mehr) / UNTERHALT[2]) * self.lohn_am(tag) / SOLD
    }
    /// Left unpaid once more, every neighbour thinks less of us.
    pub fn unterhalt_ruf(&self) -> bool {
        self.kasse.bruechig % 2 == 1
    }
    /// What a guard gets on that day.
    fn lohn_am(&self, tag: u32) -> i32 {
        if tag + 1 >= self.kasse.ab + FREUNDSCHAFT { SOLD } else { SOLD / 2 }
    }
    pub fn zahlt_sold(&self) -> bool {
        self.kasse.ab > 0
    }
    /// Days until the next pay day, 0 on the day itself.
    pub fn zahltag_in(&self) -> u32 {
        let t = self.tag();
        let fertig = self.kasse.maurer == t + 1 && self.heute_zahltag() && self.dorf().all(|m| m.sold == t + 1 || !self.im_sold(m));
        let vorbei = self.stunde() >= ZU as f32 || fertig;
        let ab = (t + vorbei as u32).max(self.kasse.ab.saturating_sub(1));
        (ab.div_ceil(RUNDE) * RUNDE) - t
    }
    /// One full pay day. The next market may bring in nothing at all.
    pub fn eiserne_taler(&self) -> i32 {
        if self.zahlt_sold() { self.sold_gesamt() + self.unterhalt() } else { 0 }
    }
    /// So many thalers will be missing then, if nothing comes in.
    pub fn sold_fehlt(&self) -> i32 {
        (self.eiserne_taler() - self.taler).max(0)
    }
    fn heute_zahltag(&self) -> bool {
        self.kasse.ab > 0 && self.tag() + 1 >= self.kasse.ab && self.tag() % RUNDE == 0
    }
    pub(crate) fn im_sold(&self, m: &Mensch) -> bool {
        m.tot().is_none() && !m.fort && m.arbeit.and_then(|a| self.bau(a)).is_some_and(|b| b.art == Wachturm)
    }
    /// This week and what he has not got yet.
    fn lohn_von(&self, m: &Mensch, tag: u32) -> i32 {
        self.lohn_am(tag) * (m.offen.min(GEDENKT) as i32 + 1)
    }
    /// Somebody has waited for his thalers in vain: nobody else takes up a spear for that.
    pub fn sold_offen(&self) -> bool {
        self.tag() < self.kasse.misstrauen || self.leute.iter().any(|m| m.offen > 0 && self.im_sold(m))
    }
    /// How many days the book goes back, four at most.
    pub fn kassentage(&self) -> i32 {
        (self.kasse.tage.len() as u32).clamp(1, RUNDE) as i32
    }
    /// Where the pay lies out, and which way whoever counts it looks.
    pub fn zahltisch(&self) -> (Ort, f32) {
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let x = [3.6, -3.6, 5.4].into_iter().find(|&x| self.karte_frei(b.welt([x, l + 2.9]))).unwrap_or(3.6);
        (b.welt([x, l + 1.5]), b.dreh)
    }
    /// Once an hour.
    pub(crate) fn kasse_stunde(&mut self, h: u32) {
        self.kassentag();
        let tag = self.tag();
        if self.rang < Rang::Marktflecken {
            return;
        }
        let wachen = self.dorf().any(|m| self.im_sold(m));
        if self.kasse.ab == 0 {
            // The first guard under market rights: from the pay day after the next one on.
            if h == 9 && wachen {
                self.kasse.ab = (tag / RUNDE + 1) * RUNDE + 1;
                self.kasse.maurer = tag + 1;
                let ort = self.bauten[0].tuer();
                self.melde(Was::Soldbeginn(SOLD / 2), ort);
            }
            return;
        }
        // The year among friends is over, and that is said four days before.
        if h == 9 && wachen && tag + 1 + RUNDE == self.kasse.ab + FREUNDSCHAFT {
            let ort = self.bauten[0].tuer();
            self.melde(Was::Soldbeginn(SOLD), ort);
        }
        if h == ZU && self.heute_zahltag() {
            // Whoever lay in bed, stood on the wall or went away empty gets it brought there.
            self.kasse.warten.clear();
            for i in 0..self.leute.len() {
                if self.leute[i].sold != tag + 1 && self.im_sold(&self.leute[i]) {
                    let mut m = std::mem::take(&mut self.leute[i]);
                    self.auszahlen(&mut m);
                    self.leute[i] = m;
                }
            }
            if self.kasse.maurer != tag + 1 {
                self.unterhalten();
            }
        }
        if h == 13 {
            self.haengt_ihn_auf();
        }
    }
    /// Line up before the castle.
    pub(crate) fn sold_plan(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if m.sold == self.tag() + 1 || !self.heute_zahltag() || !(AUF..ZU as f32 - 0.6).contains(&self.stunde()) || self.alarm() || !self.im_sold(m) || !m.tauglich() {
            return false;
        }
        if self.kasse.warten.contains(&m.id) {
            return false;
        }
        let vor = self.leute.iter().filter(|x| x.id != m.id && x.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Sold)))).count();
        let (tor, dreh) = self.zahltisch();
        let (s, c) = dreh.sin_cos();
        // One at the table, the others behind each other.
        let (q, z) = (0.25 * (vor % 2) as f32, 1.05 + 1.05 * vor as f32);
        let ort = [tor[0] + z * s + q * c, tor[1] + z * c - q * s];
        if abstand(m.ort, ort) > 0.5 {
            p.push_back(Tun::Geh(ort));
        }
        p.push_back(Tun::Schau(tor));
        if self.taler >= self.lohn_von(m, self.tag()) {
            p.extend([Tun::Tu(Haltung::Heben, 1.6, Wirkung::Sold), Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
        } else {
            p.extend([
                Tun::Tu(Haltung::Stehen, 2.5, Wirkung::Sold),
                Tun::Tu(Haltung::Rufen, 1.6, Wirkung::Nichts),
                Tun::Tu(Haltung::Zeigen, 3.26, Wirkung::Nichts),
                Tun::Tu(Haltung::Rufen, 1.6, Wirkung::Nichts),
            ]);
        }
        true
    }
    pub(crate) fn auszahlen(&mut self, m: &mut Mensch) {
        let tag = self.tag() + 1;
        if m.sold == tag {
            return;
        }
        let n = self.lohn_von(m, self.tag());
        // The collectors and the neighbours can still arrive this afternoon.
        if self.taler < n && self.stunde() < ZU as f32 {
            self.kasse.warten.push(m.id);
            return;
        }
        m.sold = tag;
        if self.taler >= n {
            self.bucht_innen(Posten::Sold, -n);
            self.in_den_beutel(m.haushalt, n);
            m.offen = 0;
            if self.kasse.geht.is_some_and(|g| g.0 == m.id) {
                self.kasse.geht = None;
            }
            return;
        }
        m.offen = m.offen.saturating_add(1);
        // One of them says it for all.
        let erster = !self.leute.iter().any(|x| x.sold == tag && x.offen > 0 && x.id != m.id);
        if m.offen >= LANGMUT && self.kasse.geht.is_none() {
            self.kasse.geht = Some((m.id, self.tag() + 1));
            self.melde(Was::Soldlos(m.name.clone(), m.offen), m.ort);
        } else if erster {
            self.melde(Was::Soldlos(m.name.clone(), m.offen), m.ort);
        }
    }
    /// The day after he has said it: paid at last, or the spear lies before the castle.
    fn haengt_ihn_auf(&mut self) {
        let Some((id, tag)) = self.kasse.geht.filter(|g| self.tag() >= g.1) else { return };
        let Some(i) = self.leute.iter().position(|m| m.id == id && m.tot().is_none() && m.offen > 0 && m.arbeit.is_some()) else {
            self.kasse.geht = None;
            return;
        };
        let n = self.lohn_am(self.tag()) * self.leute[i].offen.min(GEDENKT + 1) as i32;
        if self.taler >= n {
            self.bucht_innen(Posten::Sold, -n);
            self.in_den_beutel(self.leute[i].haushalt, n);
            self.leute[i].offen = 0;
            self.kasse.geht = None;
            return;
        }
        if self.alarm() || self.leute[i].hoch > 0. {
            // Not in the middle of a fight. Tomorrow.
            self.kasse.geht = Some((id, tag + 1));
            return;
        }
        self.kasse.geht = None;
        self.kasse.misstrauen = self.tag() + GROLL;
        let turm = self.leute[i].arbeit.take();
        self.leute[i].fest = false;
        self.leute[i].offen = 0;
        let (name, ort) = (self.leute[i].name.clone(), self.leute[i].ort);
        // His spear goes from the rack to the threshold, for everybody to see.
        let waffe = turm.filter(|&t| self.bau(t).is_some_and(|b| self.uebrig(b, Waffen) > 0)).and_then(|t| Some((t, self.bau(t)?.tuer())));
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let (vor, tor) = (b.welt([1.2, l + 2.2]), b.welt([0., l]));
        let mut p = vec![];
        if let Some((t, tuer)) = waffe {
            p.extend([Tun::Geh(tuer), Tun::Tu(Haltung::Heben, 1.4, Wirkung::Nimm(crate::welt::Stelle::Bau(t), Waffen, 1))]);
        }
        p.extend([Tun::Geh(vor), Tun::Schau(tor)]);
        if waffe.is_some() {
            p.push(Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Gib(crate::welt::Stelle::Ding(0), Waffen, 1)));
        }
        p.extend([Tun::Tu(Haltung::Zeigen, 3.26, Wirkung::Nichts), Tun::Tu(Haltung::Rufen, 1.6, Wirkung::Nichts)]);
        self.rufe(id, p);
        self.melde(Was::Abgedankt(name), ort);
    }
    /// Once a second on pay day: somebody with a hammer sees to the castle.
    pub(crate) fn maurer_sekunde(&mut self) {
        if self.kasse.ab > 0 && !self.alarm() {
            self.tisch_sekunde();
        }
        let tag = self.tag() + 1;
        if self.kasse.maurer == tag || !self.heute_zahltag() || !(AUF..17.).contains(&self.stunde()) || self.alarm() || self.taler < self.unterhalt_am(self.tag()) {
            return;
        }
        if self.leute.iter().any(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Unterhalt)))) {
            return;
        }
        let b = &self.bauten[0];
        let l = b.art.plan().mass[1] / 2.;
        let platz = [-3.4, 4.6, -4.6, 3.4].map(|x| (b.welt([x, l + 0.9]), b.welt([x, l]))).into_iter().find(|p| self.karte_frei(p.0));
        let Some((ort, wand)) = platz else { return };
        let Some(id) = self.helfer(ort, &[]).into_iter().next() else { return };
        let klopf = |w| Tun::Tu(Haltung::Haemmern, 12., w);
        self.rufe(
            id,
            vec![
                Tun::Geh(ort),
                Tun::Schau(wand),
                Tun::Tu(Haltung::Suchen, 3., Wirkung::Nichts),
                klopf(Wirkung::Nichts),
                Tun::Tu(Haltung::Stehen, 2., Wirkung::Nichts),
                klopf(Wirkung::Unterhalt),
                Tun::Tu(Haltung::Strecken, 3.7, Wirkung::Nichts),
            ],
        );
    }
    /// Two boards and a chest: carried out, put up, carried in again.
    fn tisch_sekunde(&mut self) {
        let h = self.stunde();
        let zahlt = self.heute_zahltag() && h < ZU as f32;
        let raus = zahlt && h > AUF - 0.7 && !self.kasse.truhe;
        let (ort, dreh) = self.zahltisch();
        if self.kasse.tisch && !raus && (!self.kasse.truhe || zahlt) || !(8.5..22.).contains(&h) {
            return;
        }
        if self.leute.iter().any(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Zahltisch | Wirkung::Zahltruhe(_))))) {
            return;
        }
        let Some(id) = self.helfer(ort, &[]).into_iter().next() else { return };
        let davor = [ort[0] + 0.95 * dreh.sin(), ort[1] + 0.95 * dreh.cos()];
        let (tor, hof) = (self.bauten[0].tuer(), self.bauten[0].ort);
        let plan = if !self.kasse.tisch {
            vec![
                Tun::Geh(tor),
                Tun::Schau(hof),
                Tun::Tu(Haltung::Heben, 1.6, Wirkung::Festlast(Festlast::Bretter)),
                Tun::Geh(davor),
                Tun::Schau(ort),
                Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Festweg),
                Tun::Tu(Haltung::Haemmern, 14., Wirkung::Zahltisch),
                Tun::Tu(Haltung::Suchen, 2.5, Wirkung::Nichts),
            ]
        } else if raus {
            vec![
                Tun::Geh(tor),
                Tun::Schau(hof),
                Tun::Tu(Haltung::Heben, 1.6, Wirkung::Festlast(Festlast::Truhe)),
                Tun::Geh(davor),
                Tun::Schau(ort),
                Tun::Tu(Haltung::Ablegen, 1.4, Wirkung::Zahltruhe(true)),
            ]
        } else {
            vec![
                Tun::Geh(davor),
                Tun::Schau(ort),
                Tun::Tu(Haltung::Heben, 1.4, Wirkung::Zahltruhe(false)),
                Tun::Geh(tor),
                Tun::Schau(hof),
                Tun::Tu(Haltung::Ablegen, 1.6, Wirkung::Festweg),
            ]
        };
        self.rufe(id, plan);
    }
    /// Mortar and tiles are paid, or something comes loose.
    pub(crate) fn unterhalten(&mut self) {
        let tag = self.tag() + 1;
        if self.kasse.maurer == tag {
            return;
        }
        self.kasse.maurer = tag;
        let n = self.unterhalt_am(self.tag());
        if self.taler >= n {
            self.bucht(Posten::Burg, -n);
            self.kasse.bruechig = 0;
            return;
        }
        self.kasse.bruechig = self.kasse.bruechig.saturating_add(1);
        // The neighbours look over the hedge.
        if self.kasse.bruechig % 2 == 0 {
            self.gesunken();
        }
        let ort = self.bauten[0].tuer();
        self.melde(Was::Broeckelt(self.kasse.bruechig), ort);
    }
}
