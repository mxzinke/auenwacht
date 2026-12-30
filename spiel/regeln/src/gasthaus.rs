//! The guest house. Whoever comes from outside sleeps in a chamber of his own: up the stair, along the gallery, boots
//! before the door. He pays in the morning, and in the evening he knows what goes on elsewhere.
use crate::leute::{Fuhre, Haltung, Rolle, Tun, Wer, Wirkung};
use crate::welt::Was;
use crate::{Art::*, Bau, Mensch, Ort, Ware, Ware::*, Welt, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// As the carpenters build it, see `zimmerei::gasthof`: doors along the gallery, its height, the line one walks on, the
/// stair from bottom to top, and the wall behind.
pub const KAMMERN: [f32; 4] = [0.425, -1.225, -2.875, -4.525];
pub const HOCH: f32 = 2.9;
pub const MITTE: f32 = 3.72;
pub const TREPPE: [f32; 2] = [4.7, 1.3];
pub const WAND: f32 = 3.;

/// What comes onto the table, best first.
pub const SPEISE: [Ware; 4] = [Brot, Fisch, Salzfisch, Bier];
/// Thalers for a bed: pilgrim, messenger, dealer.
pub const BETT: [i32; 3] = [3, 4, 5];
/// Thalers more for whoever had supper.
pub const ZEHRUNG: i32 = 2;
/// The foot of the stair, on the paving and on the street.
const ANTRITT: [Ort; 2] = [[5.1, MITTE], [5.1, 5.5]];
/// Before these doors the innkeeper stops to sweep, and to put out the bedding.
const FEGT: [usize; 3] = [0, 2, 3];
/// One keeps to the right: up along the rail, down along the wall.
const AUFWAERTS: f32 = MITTE + 0.2;
const ABWAERTS: f32 = MITTE - 0.16;

/// Who is on the road and wants a bed: name, who, face. The dress follows from the face.
const REISENDE: [(&str, Wer, u8); 12] = [
    ("Vetter Umweg", Wer::Mann, 200),
    ("Schwester Wanderblase", Wer::Frau, 63),
    ("Eilbote Schleich", Wer::Mann, 203),
    ("Bruder Nimmersatt", Wer::Mann, 61),
    ("Pilgerin Dauerlauf", Wer::Frau, 66),
    ("Bote Ohnebrief", Wer::Mann, 201),
    ("Bruder Schnarchius", Wer::Mann, 64),
    ("Gevatter Fußlahm", Wer::Mann, 204),
    ("Frau Siebenkoffer", Wer::Frau, 65),
    ("Kurier Dreimalwo", Wer::Mann, 202),
    ("Bruder Beinahe", Wer::Mann, 67),
    ("Vetter Zugluft", Wer::Mann, 205),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Zimmer {
    pub mensch: u32,
    pub kammer: u8,
    /// The pack is upstairs.
    pub da: bool,
    pub satt: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Herberge {
    pub zimmer: Vec<Zimmer>,
    /// Nights paid for since the house stands, and the thalers for them.
    pub naechte: u32,
    pub verdient: i32,
    /// The day on which the gallery was last swept, counted from one.
    pub gefegt: u32,
    /// Whose turn it is on the road.
    pub reihe: u8,
}

fn tu(h: Haltung, sek: f32) -> Tun {
    Tun::Tu(h, sek, Wirkung::Nichts)
}
impl Bau {
    /// The outer benches at the tables before the tavern belong to its walls; one looks at the house from them.
    pub(crate) fn tischbaenke(&self) -> impl Iterator<Item = Ort> + '_ {
        [-3.13, 3.13].into_iter().filter(|_| self.art == Taverne && self.fertig()).map(|x| self.welt([x, 7.72]))
    }
    pub(crate) fn hier(&self, p: Ort) -> Ort {
        let (s, c) = self.dreh.sin_cos();
        let d = [p[0] - self.ort[0], p[1] - self.ort[1]];
        [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
    }
    /// Before the door of a chamber, where the boots stand.
    pub fn kammertuer(&self, k: u8) -> Ort {
        self.welt([KAMMERN[k as usize % 4], WAND + 0.42])
    }
}
impl Welt {
    pub fn gasthaus(&self) -> Option<&Bau> {
        self.bauten.iter().find(|b| b.art == Gaestehaus && b.fertig() && !b.abriss())
    }
    /// Boards of the gallery or a step of its stair under this point: how high, and how much of that is already climbed.
    pub fn laube(&self, p: Ort) -> Option<(f32, f32)> {
        let b = self.gasthaus().filter(|b| abstand(b.ort, p) < 9.)?;
        let [x, z] = b.hier(p);
        if x.abs() > 5.6 || !(WAND - 0.1..ANTRITT[1][1] + 0.1).contains(&z) || z > 4.45 && x < TREPPE[0] {
            return None;
        }
        let y = 0.04 + (HOCH - 0.04) * ((TREPPE[0] - x) / (TREPPE[0] - TREPPE[1])).clamp(0., 1.);
        Some((self.land.boden_unter(b.art, b.ort, b.dreh) + y, ((ANTRITT[1][1] - 0.4 - z) / 0.8).clamp(0., 1.)))
    }
    /// From wherever one stands up there down to the street.
    pub(crate) fn laubenweg(&self, p: Ort) -> Option<Vec<Tun>> {
        self.laube(p)?;
        let b = self.gasthaus()?;
        let [x, z] = b.hier(p);
        let mut v = vec![];
        if z < 4.45 {
            v.extend([TREPPE[1], TREPPE[0]].into_iter().filter(|&t| x < t).map(|t| [t, ABWAERTS]));
            v.push(ANTRITT[0]);
        }
        v.push(ANTRITT[1]);
        Some(v.into_iter().map(|q| Tun::Gang(b.welt(q))).collect())
    }
    /// Up to a door on the gallery.
    fn hinauf(&self, m: &Mensch, b: &Bau, k: u8, p: &mut VecDeque<Tun>) {
        let [x, z] = b.hier(m.ort);
        let oben = m.hoch > 0. && self.laube(m.ort).is_some() && z < 4.45;
        if !oben {
            p.extend([Tun::Geh(b.welt(ANTRITT[1])), Tun::Gang(b.welt(ANTRITT[0]))]);
        }
        p.extend(TREPPE.into_iter().filter(|&t| !oben || x > t).map(|t| Tun::Gang(b.welt([t, AUFWAERTS]))));
        p.extend([Tun::Gang(b.welt([KAMMERN[k as usize % 4], AUFWAERTS])), Tun::Gang(b.kammertuer(k))]);
    }
    pub fn zimmer(&self, id: u32) -> Option<&Zimmer> {
        self.herberge.zimmer.iter().find(|z| z.mensch == id)
    }
    /// Who sleeps or rests behind which door right now.
    pub fn in_kammer(&self, k: u8) -> bool {
        self.gasthaus().is_some_and(|b| self.herberge.zimmer.iter().any(|z| z.kammer == k && self.wer(z.mensch).is_some_and(|m| m.drin == Some(b.id))))
    }
    /// The room somebody has, or a free one.
    pub(crate) fn einquartieren(&mut self, id: u32) -> Option<u8> {
        self.gasthaus()?;
        if let Some(z) = self.zimmer(id) {
            return Some(z.kammer);
        }
        let k = (0..4).map(|i| ((id + i) % 4) as u8).find(|k| self.herberge.zimmer.iter().all(|z| z.kammer != *k))?;
        self.herberge.zimmer.push(Zimmer { mensch: id, kammer: k, da: false, satt: false });
        Some(k)
    }
    /// To bed, up again, a stretch at the rail, and the bill. None if there is no bed.
    pub(crate) fn nachtquartier(&mut self, m: &Mensch, bis: Option<f32>) -> Option<VecDeque<Tun>> {
        let k = self.einquartieren(m.id)?;
        let b = self.gasthaus()?.clone();
        let mut p = VecDeque::new();
        if m.drin != Some(b.id) {
            self.hinauf(m, &b, k, &mut p);
            p.push_back(Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)));
        }
        p.push_back(Tun::Bis(Haltung::Liegen, bis.unwrap_or(6.2 + 0.3 * k as f32)));
        if bis.is_none() {
            let x = KAMMERN[k as usize % 4];
            p.extend([Tun::Gang(b.welt([x, AUFWAERTS])), Tun::Schau(b.welt([x, 12.])), tu(Haltung::Strecken, 3.7)]);
            self.abmelden(&b, &mut p);
        }
        Some(p)
    }
    fn abmelden(&self, b: &Bau, p: &mut VecDeque<Tun>) {
        p.extend([Tun::Geh(b.tuer()), Tun::Schau(b.ort), Tun::Tu(Haltung::Kaufen, 2., Wirkung::Zeche)]);
    }
    /// Whoever would have to go on into the evening stays, if there is a bed.
    pub(crate) fn herbergsgast_plan(&mut self, m: &Mensch) -> Option<VecDeque<Tun>> {
        // The lord's carter leaves with his load. Neither wheels nor boards go up the stairs.
        if m.fuhre != Fuhre::Hand {
            return None;
        }
        let b = self.gasthaus()?.clone();
        let h = self.stunde();
        if self.zimmer(m.id).is_none() && ((3. ..14.5).contains(&h) || self.alarm()) {
            return None;
        }
        let k = self.einquartieren(m.id)?;
        if !(6. ..20.3).contains(&h) {
            return self.nachtquartier(m, None);
        }
        let mut p = VecDeque::new();
        if h < 14. {
            self.abmelden(&b, &mut p);
            return Some(p);
        }
        let i = self.herberge.zimmer.iter().position(|z| z.mensch == m.id)?;
        let x = KAMMERN[k as usize % 4];
        if !self.herberge.zimmer[i].da {
            // The pack upstairs first, then a look over the rail at what the village has to offer.
            self.herberge.zimmer[i].da = true;
            self.hinauf(m, &b, k, &mut p);
            p.extend([Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id)), tu(Haltung::Stehen, 12.)]);
            p.extend([Tun::Gang(b.welt([x, AUFWAERTS])), Tun::Schau(b.welt([x, 12.])), tu(Haltung::Staunen, 5.), tu(Haltung::Stehen, 6.)]);
            return Some(p);
        }
        let essen = h > 18. && !self.herberge.zimmer[i].satt && SPEISE.iter().any(|w| b.lager[*w] > 0);
        if let Some((o, blick)) = self.sitzplatz(m.id, b.tuer(), 6.)
            && (essen || self.zufall.zahl() < 0.6)
        {
            p.extend([Tun::Geh(o), Tun::Schau(blick)]);
            p.extend(if essen {
                vec![tu(Haltung::Hinsetzen, 1.85), Tun::Tu(Haltung::Essen, 15., Wirkung::Abendbrot), tu(Haltung::Aufstehen, 1.6)]
            } else {
                vec![tu(Haltung::Sitzen, 18.)]
            });
            return Some(p);
        }
        // Up and down before the house, or over to where the others drink.
        let wirt = self.bauten.iter().find(|b| b.art == Taverne && b.fertig()).filter(|_| h > 17. && !essen && self.zufall.zahl() < 0.5).map(|b| b.tuer());
        let platz = wirt.unwrap_or(b.welt([-1.2, 7.4]));
        let w = self.zufall.zwischen(0., 6.28);
        let o = [platz[0] + 2.6 * w.sin(), platz[1] + 2.6 * w.cos()];
        p.push_back(Tun::Geh(self.karte.nah_ort(o).unwrap_or(o)));
        p.push_back(if essen { Tun::Tu(Haltung::Essen, 15., Wirkung::Abendbrot) } else { tu([Haltung::Reden, Haltung::Staunen, Haltung::Stehen][self.zufall.unter(3)], 12.) });
        Some(p)
    }
    pub(crate) fn abendbrot(&mut self, m: &Mensch) {
        let Some(id) = self.gasthaus().map(|b| b.id) else { return };
        let b = self.bau_mut(id).unwrap();
        let Some(w) = SPEISE.into_iter().find(|w| b.lager[*w] > 0) else { return };
        b.lager[w] -= 1;
        self.verbrauche(w, 1);
        if let Some(z) = self.herberge.zimmer.iter_mut().find(|z| z.mensch == m.id) {
            z.satt = true;
        }
        self.erzaehlen(m);
    }
    /// What a night costs him.
    pub fn zeche(&self, m: &Mensch) -> i32 {
        // The lord has called him, the lord puts him up.
        if self.ist_meister(m.id) {
            return 0;
        }
        let bett = match (m.rolle, m.gesicht) {
            (Rolle::Haendler(_), _) => BETT[2],
            (_, 61..=67) => BETT[0],
            _ => BETT[1],
        };
        bett + if self.zimmer(m.id).is_some_and(|z| z.satt) { ZEHRUNG } else { 0 }
    }
    pub(crate) fn bezahlen(&mut self, m: &mut Mensch) {
        if self.zimmer(m.id).is_none() {
            return;
        }
        let mut n = self.zeche(m);
        if let Rolle::Haendler(id) = m.rolle
            && let Some(h) = self.haendler.iter_mut().find(|h| h.id == id)
        {
            n = n.min(h.taler.max(0));
            h.taler -= n;
            // Overnight he has sold on half of it at the door: there is room on the wagon again.
            h.gehandelt.iter_mut().for_each(|g| *g /= 2);
        } else {
            m.buendel = true;
        }
        self.herberge.zimmer.retain(|z| z.mensch != m.id);
        self.gastgeld(n);
        self.herberge.naechte += 1;
        if self.herberge.naechte == 1 {
            self.melde(Was::Zeche(m.name.clone(), n), m.ort);
        }
    }
    /// The one place where the house earns.
    fn gastgeld(&mut self, n: i32) {
        self.bucht(crate::kasse::Posten::Verkauf, n);
        self.herberge.verdient += n;
    }
    /// Travellers a day, without those who come to us anyway.
    pub fn reisende_am_tag(&self) -> f32 {
        let pflaster = self.land.strassen.iter().any(|s| s.decke == crate::Decke::Pflaster);
        let zieht =
            0.5 + 0.4 * pflaster as u8 as f32 + 0.3 * self.hat(Glockenturm) as u8 as f32 + 0.5 * self.hat(Stadtkirche) as u8 as f32 + 0.15 * self.geschmueckt().min(3) as f32;
        zieht * if self.jahreszeit() == 3 { 0.4 } else { 1. }
    }
    /// Once an hour: somebody comes up the road as long as it is light.
    pub(crate) fn gasthaus_stunde(&mut self, h: u32) {
        let da = |w: &Welt, z: &Zimmer| w.wer(z.mensch).is_some_and(|m| m.tot().is_none() && !m.fort && !matches!(m.rolle, Rolle::Raeuber(_)));
        let weg: Vec<u32> = self.herberge.zimmer.iter().filter(|z| !da(self, z)).map(|z| z.mensch).collect();
        self.herberge.zimmer.retain(|z| !weg.contains(&z.mensch));
        if self.gasthaus().is_none() || !(14..18).contains(&h) || self.nacht() || self.alarm() {
            return;
        }
        // The dealers come first.
        let voll = self.herberge.zimmer.len() + self.haendler.iter().filter(|h| !h.geschlafen).count();
        if voll >= 4 || self.zufall.zahl() > self.reisende_am_tag() / 4. {
            return;
        }
        let mut wahl = (0..REISENDE.len()).map(|i| REISENDE[(self.herberge.reihe as usize + i) % REISENDE.len()]);
        let Some((name, wer, gesicht)) = wahl.find(|r| self.leute.iter().all(|m| m.name != r.0)) else { return };
        self.herberge.reihe = (self.herberge.reihe + 1) % REISENDE.len() as u8;
        let von = self.eingang();
        let id = self.mensch(name, wer, 0, Rolle::Fremder, von, gesicht);
        if let Some(m) = self.leute.iter_mut().find(|m| m.id == id) {
            m.buendel = true;
        }
    }
    /// The innkeeper: something for the pot as long as there are guests, and a broom for the gallery.
    pub(crate) fn herbergsarbeit(&mut self, m: &Mensch, b: &Bau, p: &mut VecDeque<Tun>) -> bool {
        let da: u16 = SPEISE.iter().map(|w| b.lager[*w] + self.kommt(b.id, *w)).sum();
        if da < 1 + self.herberge.zimmer.len() as u16 {
            // Only what the village can spare.
            let uebrig = |w: &&Ware| self.bestand(**w) > self.haushalte.len() as u32;
            for &w in SPEISE.iter().filter(uebrig) {
                if let Some((s, ort, _)) = self.quelle(b.ort, w, 1, Some(b.id)) {
                    self.hole(p, s, ort, w, 1);
                    self.bringe(p, b.id, w, 1);
                    return true;
                }
            }
        }
        let tag = self.tag() + 1;
        if self.herberge.gefegt == tag || self.stunde() < 8. || m.fuhre != Fuhre::Hand || m.traegt().is_some() {
            return false;
        }
        self.herberge.gefegt = tag;
        self.hinauf(m, b, FEGT[0] as u8, p);
        p.extend([Tun::Schau(b.welt([KAMMERN[FEGT[0]], 12.])), tu(Haltung::Fegen, 9.)]);
        for &k in &FEGT[1..] {
            p.extend([Tun::Gang(b.welt([KAMMERN[k], MITTE])), Tun::Schau(b.welt([KAMMERN[k] - 3., 9.])), tu(Haltung::Fegen, 9.)]);
        }
        true
    }
    /// What the innkeeper can put on the table: portions in the house or on the way, and if there are none, what there is most of
    /// in the village with how much of it and how much would have to be there before he may take any.
    pub fn kueche(&self, b: &Bau) -> (u16, Option<(Ware, u32, u32)>) {
        let da: u16 = SPEISE.iter().map(|w| b.lager[*w] + self.kommt(b.id, *w)).sum();
        let soll = self.haushalte.len() as u32 + 1;
        let meist = SPEISE.into_iter().map(|w| (w, self.bestand(w), soll)).max_by_key(|x| x.1);
        (da, meist.filter(|x| da == 0 && x.1 < soll))
    }
    /// How many quilts hang over the rail: one more at each place where the innkeeper has swept. In again before the dew,
    /// and when it rains.
    pub fn bettzeug(&self) -> usize {
        let Some(b) = self.gasthaus() else { return 0 };
        if self.herberge.gefegt != self.tag() + 1 || self.stunde() > 15.5 || self.jahreszeit() == 3 || self.himmel().faellt(self.zeit) {
            return 0;
        }
        let fegt = |m: &Mensch| m.plan.iter().filter(|t| matches!(t, Tun::Tu(Haltung::Fegen, ..))).count();
        let offen: usize = self.leute.iter().filter(|m| m.arbeit == Some(b.id)).map(fegt).sum();
        FEGT.len().saturating_sub(offen)
    }
    /// The house comes down: everybody out onto the street.
    pub(crate) fn herberge_raeumen(&mut self, id: u32) {
        let Some(b) = self.bau(id).filter(|b| b.art == Gaestehaus).cloned() else { return };
        self.herberge.zimmer.clear();
        for i in 0..self.leute.len() {
            let m = &self.leute[i];
            if m.id == 0 || m.drin != Some(id) && !(m.hoch > 0. && b.drin(m.ort, 1.)) {
                continue;
            }
            let platz = self.daneben(m.id, b.tuer()).unwrap_or(b.tuer());
            let m = &mut self.leute[i];
            (m.drin, m.hoch, m.ort) = (None, 0., platz);
            let plan = std::mem::take(&mut m.plan);
            m.pfad_verwerfen();
            self.merke(&plan, -1);
        }
    }
}
/// A guest who has slept well trades longer.
pub(crate) fn haendlertag(gasthaus: bool) -> f32 {
    if gasthaus { 17. } else { 12. }
}

#[test]
fn dauerlauf_fuhrmann_bleibt_mit_brettern_auf_der_strasse() {
    let mut w = Welt::neu(1);
    w.zeit = 16. * crate::TAG as f64 / 24.;
    w.stelle_hin(Gaestehaus, [23., 20.], 0.);
    w.nach_dem_laden();
    let b = w.gasthaus().unwrap();
    let mut m = Mensch::default();
    (m.id, m.rolle, m.fuhre, m.ort) = (4074, Rolle::Fremder, Fuhre::Karre, b.welt([5.1, 4.5]));
    m.aufnehmen(Bretter, 10);
    m.hoch = w.laube(m.ort).unwrap().1;
    assert!(matches!(w.fremder_plan(&mut m).back(), Some(Tun::Tu(_, _, Wirkung::Fort))));
    assert!(w.zimmer(m.id).is_none());
    // On the stairs already in an old save, with the cart facing the wall.
    m.blick = std::f32::consts::PI;
    m.plan = w.laubenweg(m.ort).unwrap().into();
    w.leute.push(m);
    for _ in 0..50 {
        w.schritt();
        if w.wer(4074).unwrap().hoch == 0. {
            return;
        }
    }
    panic!("still on the stairs");
}
