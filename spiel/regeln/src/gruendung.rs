//! The founding: two families, a cart and a fire before a hill without a castle. The first building of the village is this
//! camp until the first castle is finished. Its stock and household keep the same building id.
use crate::bauen::{Art::*, Bau};
use crate::ereignis::Ereignis;
use crate::lagerstapel::{HERRENZELT, Kasten, ZELT, auf_dem_karren, drin, getrennt, ladeplatz, von};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::{Ort, Ware, Ware::*, Welt, Zufall, abstand};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Two of these go on the cart besides what everybody takes along.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Kiste {
    Essen,
    Bretter,
    Werkzeug,
    Saatkorn,
}
impl Kiste {
    pub const ALLE: [Kiste; 4] = [Kiste::Essen, Kiste::Bretter, Kiste::Werkzeug, Kiste::Saatkorn];
    pub fn inhalt(self) -> &'static [(Ware, u16)] {
        match self {
            Kiste::Essen => &[(Kohl, 6), (Salzfisch, 6)],
            Kiste::Bretter => &[(Bretter, 8)],
            Kiste::Werkzeug => &[(Werkzeug, 4)],
            Kiste::Saatkorn => &[(Korn, 8)],
        }
    }
}
/// Who sets out, and with what.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Aufbruch {
    pub kisten: [Kiste; 2],
    /// Another number, other families.
    pub gruppe: u64,
    /// The neighbours trade, marry and quarrel, but never send a letter of feud.
    #[serde(default)]
    pub friedlich: bool,
}
impl Aufbruch {
    /// What stands there before anybody has chosen.
    pub fn vorschlag(saat: u64) -> Self {
        Self { kisten: [Kiste::Essen, Kiste::Bretter], gruppe: saat, friedlich: false }
    }
    /// Another crate goes on the cart, and the one that has been there longer comes off.
    pub fn lade(&mut self, k: Kiste) {
        if !self.kisten.contains(&k) {
            self.kisten = [self.kisten[1], k];
        }
    }
}
/// What everybody takes along: trunks for a forester's hut with its woodcutter and saw, for a first house, for what they want to live on
/// and for one more site of the player's own choice. The boards, even with the crate of them, are only just enough for that and one house.
const LADUNG: [[(Ware, u16); 5]; 3] = [
    [(Stamm, 24), (Bretter, 6), (Brennholz, 8), (Kohl, 16), (Werkzeug, 2)],
    [(Stamm, 26), (Bretter, 6), (Brennholz, 8), (Kohl, 15), (Werkzeug, 2)],
    [(Stamm, 24), (Bretter, 6), (Brennholz, 11), (Kohl, 17), (Werkzeug, 2)],
];
const FAMILIEN: [[usize; 2]; 3] = [[4, 4], [5, 3], [3, 5]];
/// So many families live around the fire at most, and so many of a small camp may still wait for a roof when the next one comes.
pub const AM_FEUER: usize = 5;
const OHNE_DACH: usize = 3;
/// Before the gate, seen from the middle of the castle: where the fire burns. The way from the gate down to the square stays free.
const FEUER: [Ort; 3] = [[-9., 24.5], [9., 24.5], [0., 29.]];
/// The cart stands across from it, its drawbar turned away from the way, with room for everything that lies beside it.
const LADESTELLE: Ort = [10., 19.3];
/// Room between two tents, and between a tent and whatever else is there.
const GASSE: f32 = 1.5;
/// Logs around the fire, and how far from it.
const SITZE: usize = 8;
const SITZKREIS: f32 = 2.3;
/// So many find room to stand around the logs.
const WARTENDE: usize = 16;
/// Fits the village as long as it grows out of the camp.
const PLAETZE: usize = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Burgstand {
    Lager,
    Bau(f32),
    Steht(u8),
}
#[derive(Clone, PartialEq, Debug)]
pub struct Karren {
    pub ort: Ort,
    pub dreh: f32,
    pub ladung: Vec<(Ware, u16)>,
    /// So much of it lies on the cart itself. The rest is in `lagerstapel`.
    pub oben: Vec<(Ware, u16)>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Zelt {
    pub haushalt: u32,
    pub ort: Ort,
    pub dreh: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Feuerstelle {
    pub ort: Ort,
    pub brennt: bool,
}
/// Where the camp stands, and who sleeps in which tent.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Gruendung {
    pub(crate) feuer: Ort,
    pub(crate) karren: (Ort, f32),
    pub(crate) schlaf: (Ort, f32),
    pub(crate) plaetze: Vec<(Ort, f32)>,
    /// Household and place.
    pub(crate) belegt: Vec<(u32, u8)>,
    pub angezuendet: bool,
    #[serde(default)]
    pub(crate) ausbau: Option<crate::freischalten::Ausbau>,
    #[serde(default)]
    pub lehren: crate::einleitung::Lehren,
    #[serde(default)]
    pub(crate) stunde: crate::stunde::Stunde,
}
impl Welt {
    /// No castle yet, also while it is being built.
    pub fn lagerplatz(&self) -> bool {
        self.bauten[0].zeltlager
    }
    /// The site has the kind and the place of the castle, but is a building of its own.
    pub fn burgbaustelle(&self) -> Option<&Bau> {
        self.bauten.iter().skip(1).find(|b| b.art == Burg)
    }
    pub fn burgstand(&self) -> Burgstand {
        match self.burgbaustelle() {
            Some(b) => Burgstand::Bau(b.fortschritt()),
            None if self.lagerplatz() => Burgstand::Lager,
            None => Burgstand::Steht(self.bauten[0].stufe),
        }
    }
    pub(crate) fn lager_da(&self) -> Option<&Gruendung> {
        self.gruendung.as_ref().filter(|_| self.lagerplatz())
    }
    pub fn karren(&self) -> Option<Karren> {
        let (ort, dreh) = self.lager_da()?.karren;
        let mit = |menge: fn(Ware) -> u16| Ware::ALLE.into_iter().map(|w| (w, self.bauten[0].lager()[w].min(menge(w)))).filter(|x| x.1 > 0).collect();
        Some(Karren { ort, dreh, ladung: mit(|_| u16::MAX), oben: mit(auf_dem_karren) })
    }
    pub fn zelte(&self) -> Vec<Zelt> {
        let Some(g) = self.lager_da() else { return vec![] };
        let ohne = |h: u32| self.haushalt(h).is_some_and(|h| h.haus.is_none());
        g.belegt.iter().filter(|x| ohne(x.0)).filter_map(|&(haushalt, k)| g.plaetze.get(k as usize).map(|&(ort, dreh)| Zelt { haushalt, ort, dreh })).collect()
    }
    pub fn feuerstelle(&self) -> Option<Feuerstelle> {
        let g = self.lager_da()?;
        let glut = self.haushalte.iter().any(|h| h.haus.is_none() && h.glut() > 0.05);
        Some(Feuerstelle { ort: g.feuer, brennt: g.angezuendet && (glut || self.bauten[0].lager()[Brennholz] > 0) })
    }
    /// Where one sits around it: on logs, looking into the flames.
    pub fn feuersitze(&self) -> Vec<(Ort, f32)> {
        let Some(g) = self.lager_da() else { return vec![] };
        let sitz = |k: usize| {
            let w = (k as f32 + 0.5) * TAU / SITZE as f32;
            ([g.feuer[0] + SITZKREIS * w.sin(), g.feuer[1] + SITZKREIS * w.cos()], w + TAU / 2.)
        };
        (0..SITZE).map(sitz).collect()
    }
    /// Where whoever wants something from the lord waits as long as there is no gate: on the grass behind the logs, eyes on the fire.
    pub(crate) fn wartet_am_feuer(&self, k: usize) -> Option<(Ort, Ort)> {
        let (f, tor) = (self.feuerstelle()?.ort, self.bauten[0].tuer());
        let vorn = (tor[0] - f[0]).atan2(tor[1] - f[1]);
        let platz = |i: usize| {
            let w = vorn + if i % 2 == 0 { 1. } else { -1. } * i.div_ceil(2) as f32 * TAU / WARTENDE as f32;
            [f[0] + (SITZKREIS + 1.4) * w.sin(), f[1] + (SITZKREIS + 1.4) * w.cos()]
        };
        let frei: Vec<Ort> = (0..WARTENDE).map(platz).filter(|&o| self.karte.frei(o)).collect();
        (!frei.is_empty()).then(|| (frei[k % frei.len()], f))
    }
    /// Where one finds the lord: at the fire, later behind the gate of the castle.
    pub fn beim_herrn(&self) -> Ort {
        self.feuerstelle().map_or(self.bauten[0].tuer(), |f| f.ort)
    }
    /// In the evening whoever lives in a tent sits down there, on the nearest free log.
    pub(crate) fn ans_feuer(&mut self, m: &Mensch, p: &mut VecDeque<Tun>) -> bool {
        if !self.feuerstelle().is_some_and(|f| f.brennt) || self.haushalt(m.haushalt).is_none_or(|h| h.haus.is_some()) {
            return false;
        }
        let mitte = self.feuerstelle().map(|f| f.ort);
        let hin = |o: Ort| self.karte.nah_ort(o).is_some_and(|f| abstand(f, o) < 2.);
        let frei = |o: &Ort| self.frei_fuer(m.id, *o) && hin(*o);
        let platz = self.feuersitze().into_iter().map(|s| s.0).filter(frei).min_by(|a, b| abstand(*a, m.ort).total_cmp(&abstand(*b, m.ort)));
        self.setze_hin(platz.zip(mitte), 20., p)
    }
    /// Where the lord and his steward lie.
    pub fn schlafplatz(&self) -> Option<(Ort, f32)> {
        self.lager_da().map(|g| g.schlaf)
    }
    /// Another family may come although it finds no house yet: it pitches a tent.
    pub(crate) fn platz_am_feuer(&self) -> bool {
        self.lagerplatz() && self.haushalte.len() < AM_FEUER && self.ohne_dach() < OHNE_DACH
    }
    fn ohne_dach(&self) -> usize {
        self.haushalte.iter().filter(|h| h.haus.is_none() && !h.koffer()).count()
    }
    /// Nobody is ashamed of a tent as long as there is no castle, and only few live in one.
    pub(crate) fn zelt_genuegt(&self) -> bool {
        self.lagerplatz() && self.haushalte.len() <= AM_FEUER && self.ohne_dach() <= OHNE_DACH
    }
    /// Whoever has no roof gets a tent and keeps it. Whoever has moved into a house gives the place back.
    pub(crate) fn zelte_pruefen(&mut self) {
        if !self.lagerplatz() {
            return;
        }
        let ohne: Vec<u32> = self.haushalte.iter().filter(|h| h.haus.is_none()).map(|h| h.id).collect();
        let Some(g) = &mut self.gruendung else { return };
        let vorher = g.belegt.clone();
        g.belegt.retain(|x| ohne.contains(&x.0));
        for h in ohne {
            if g.belegt.iter().any(|x| x.0 == h) {
                continue;
            }
            // Later ones find no place of their own and crawl in with the others.
            let Some(k) = (0..g.plaetze.len() as u8).find(|k| !g.belegt.iter().any(|x| x.1 == *k)) else { break };
            g.belegt.push((h, k));
        }
        if g.belegt != vorher {
            self.hof_geaendert();
        }
    }
    /// Gather at separate spots around the fire. Whoever is already at work can finish their load.
    pub(crate) fn anzuenden(&mut self) -> bool {
        let Some(g) = self.gruendung.as_mut().filter(|g| !g.angezuendet) else { return false };
        g.angezuendet = true;
        let feuer = g.feuer;
        if !self.lagerplatz() || self.alarm() || self.bauten.iter().any(|b| b.brand() > 0.) {
            return true;
        }
        for h in &mut self.haushalte {
            h.entscheidung(|h| h.danken(0.32));
        }
        self.launen();
        let mut leute: Vec<_> = self.dorf().filter(|m| !m.buendel && !m.krank() && !Self::beauftragt(m)).map(|m| (m.id, m.ort)).collect();
        let mut frei: Vec<_> = (0..WARTENDE).filter_map(|k| self.wartet_am_feuer(k).map(|p| p.0)).collect();
        for (id, von) in leute.drain(..) {
            let Some(k) = (0..frei.len()).min_by(|&a, &b| abstand(frei[a], von).total_cmp(&abstand(frei[b], von))) else { break };
            let ort = frei.swap_remove(k);
            self.rufe(id, vec![Tun::Geh(ort), Tun::Schau(feuer), Tun::Tu(Haltung::Jubeln, 2.5, Wirkung::Nichts), Tun::Tu(Haltung::Stehen, 7., Wirkung::Nichts)]);
        }
        true
    }
    pub(crate) fn burg_hoert(&mut self, e: &Ereignis) {
        let Ereignis::HausFertig { id, art, .. } = *e else { return };
        if art == Burg {
            self.burg_steht(id);
        }
        if art.burgteil() {
            // The yard is cleared, its stones stand in the castle.
            self.bauten_fort(&[id]);
            self.bauten[0].stufe += 1;
        }
    }
    /// The castle stands: tents and cart are gone, and what lay on the cart lies in its cellar.
    pub(crate) fn burg_steht(&mut self, baustelle: u32) {
        let Some(b) = self.bau(baustelle) else { return };
        let (ort, dreh) = (b.ort, b.dreh);
        self.bauten_fort(&[baustelle]);
        let burg = &mut self.bauten[0];
        (burg.ort, burg.revier, burg.dreh) = (ort, ort, dreh);
        burg.zeltlager = false;
        burg.alles_verbauen();
        let (id, tor) = (burg.id, burg.tuer());
        for m in &mut self.leute {
            if m.drin == Some(id) {
                m.ort = tor;
            }
            // Loads already promised stay promised. Change just the last steps to the cart or tent,
            // even if someone has already reached it and is about to put the load down.
            for i in (0..m.plan().len()).rev() {
                use crate::welt::Stelle;
                let Tun::Tu(_, _, Wirkung::Rein(z) | Wirkung::Gib(Stelle::Bau(z), ..) | Wirkung::Nimm(Stelle::Bau(z), ..)) = m.plan()[i] else { continue };
                if z != id {
                    continue;
                }
                let mut j = i;
                if j > 0 && matches!(m.plan()[j - 1], Tun::Schau(_)) {
                    j -= 1;
                    m.schritt_ersetzen(j, Tun::Schau(ort));
                }
                if j > 0 && matches!(m.plan()[j - 1], Tun::Geh(_) | Tun::Renn(_)) {
                    j -= 1;
                    m.schritt_ersetzen(j, Tun::Geh(tor));
                } else {
                    m.einschieben(j, Tun::Geh(tor));
                }
                if j == 0 {
                    m.weg_abbrechen();
                    m.seit = 0.;
                }
            }
        }
        self.herrschaften.wege.clear();
        self.sammelplaetze_verlegen();
        self.raub.take();
        self.gestelle_pruefen();
        self.hof_geaendert();
        self.hauptweg_planen();
    }
    /// A place before the gate that is dry, level and wide enough for all tents. Three are tried, beginning with the one of this group.
    fn lager_waehlen(&self, zuerst: usize) -> Gruendung {
        let burg = &self.bauten[0];
        let gut = |o: Ort, r: f32| {
            let rund = (0..8).map(|k| k as f32 * TAU / 8.).map(|w| [o[0] + r * w.sin(), o[1] + r * w.cos()]).chain([o]);
            let (mut tief, mut hoch, mut frei) = (f32::MAX, f32::MIN, true);
            for p in rund {
                let y = self.land.y(p);
                (tief, hoch) = (tief.min(y), hoch.max(y));
                frei &= self.land.feld(p).is_some() && y > 0.5 && !self.land.ist_fels(p) && !self.land.am_bach(p, 0.8) && self.land.fest(p) == 0;
            }
            frei && hoch - tief < 0.55 * r
        };
        let trocken = |k: Kasten| {
            let punkt = |i: usize| von((k.0, k.1), [((i % 6) as f32 / 5. - 0.5) * k.2[0], ((i / 6) as f32 / 5. - 0.5) * k.2[1]]);
            (0..36)
                .map(punkt)
                .filter(|&p| self.land.feld(p).is_some() && self.land.y(p) > 0.4 && !self.land.ist_fels(p) && !self.land.am_bach(p, 0.6) && self.land.fest(p) == 0)
                .count()
                >= 34
        };
        // Where everybody will walk: from the gate to the green, and on to the road.
        let gang: Vec<Ort> = [(burg.tuer(), crate::hof::PLATZ), (crate::hof::PLATZ, self.eingang())]
            .into_iter()
            .filter_map(|(a, b)| self.karte.suche(a, b))
            .flat_map(|p| {
                p.windows(2)
                    .flat_map(|q| (0..=8).map(|i| i as f32 / 8.).map(|t| [q[0][0] + (q[1][0] - q[0][0]) * t, q[0][1] + (q[1][1] - q[0][1]) * t]).collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            })
            .filter(|&o| abstand(o, burg.ort) < 60.)
            .collect();
        let bauplan = |k: usize| {
            let f = FEUER[k];
            let feuer = burg.welt(f);
            let seite = if f[0] == 0. { 1. } else { -f[0].signum() };
            let karren = (burg.welt([LADESTELLE[0] * seite, LADESTELLE[1]]), burg.dreh + FRAC_PI_2 * seite);
            // Clear of the castle that is to come with its scaffold, and of the way down from the gate.
            let mut belegt: Vec<Kasten> = vec![(burg.ort, burg.dreh, [28.4, 28.4]), (burg.welt([0., 18.]), burg.dreh, [3.6, 11.]), ladeplatz(karren), (feuer, 0., [7.2, 7.2])];
            let ringe: Vec<(f32, f32)> =
                [7.2f32, 7.8, 8.5, 9.3, 10.2, 11.2, 12.3, 13.5, 14.8, 16.].into_iter().flat_map(|r| (0..36).map(move |i| (r, i as f32 * TAU / 36.))).collect();
            let mut stelle = |mass: Ort, rand: f32| {
                let platz: Vec<_> = ringe
                    .iter()
                    .map(|&(r, w)| burg.welt([f[0] + (r + rand) * w.sin(), f[1] + (r + rand) * w.cos()]))
                    .map(|o| (o, (feuer[0] - o[0]).atan2(feuer[1] - o[1])))
                    .collect();
                // Well off the way, or close beside it where the ground is narrow.
                let (o, d) = [2.6, 1.5].into_iter().find_map(|weit| {
                    let frei = |&&(o, d): &&(Ort, f32)| {
                        belegt.iter().all(|&b| getrennt((o, d, mass), b, GASSE)) && gut(o, mass[1] / 2.) && gang.iter().all(|&p| !drin((o, d, mass), p, weit))
                    };
                    platz.iter().find(frei).copied()
                })?;
                belegt.push((o, d, mass));
                Some((o, d))
            };
            let herr = stelle(HERRENZELT, 0.4);
            let plaetze: Vec<(Ort, f32)> = (0..PLAETZE).map_while(|_| stelle(ZELT, 0.)).collect();
            (herr.is_some() && gut(feuer, 2.2) && gut(karren.0, 1.8) && trocken(ladeplatz(karren)), feuer, karren, herr.unwrap_or(karren), plaetze)
        };
        let plaene: Vec<_> = (0..3).map(|k| bauplan((zuerst + k) % 3)).collect();
        let bester = plaene.iter().position(|p| p.0 && p.4.len() >= AM_FEUER).or_else(|| (0..3).rev().max_by_key(|&k| (plaene[k].0, plaene[k].4.len()))).unwrap_or(0);
        let (_, feuer, karren, schlaf, plaetze) = plaene.into_iter().nth(bester).unwrap();
        Gruendung { feuer, karren, schlaf, plaetze, ausbau: Some(crate::freischalten::Ausbau::neu()), stunde: crate::stunde::Stunde::neu(), ..Default::default() }
    }
    /// A village that begins with nothing but what a cart holds. The valley is the same as in `neu`.
    pub fn gegruendet(saat: u64, wie: &Aufbruch) -> Self {
        Self::leeres_tal(&Self::riss(saat), saat, true).gruenden(wie)
    }
    /// The cart arrives in an empty land.
    pub(crate) fn gruenden(self, wie: &Aufbruch) -> Self {
        let mut w = self;
        let mut wahl = Zufall(wie.gruppe.wrapping_mul(0x9e3779b97f4a7c15).wrapping_add(w.saat) | 1);
        for _ in 0..3 {
            wahl.zahl();
        }
        w.karte_pruefen();
        w.einfahrt_waehlen();
        let g = w.lager_waehlen(wahl.unter(3));
        w.land.baeume.retain(|b| !g.kaesten().any(|k| drin(k, b.ort, 1.5)) && abstand(b.ort, g.feuer) > 6.);
        w.gruendung = Some(g);
        w.roden_ringsum();
        w.nach_dem_laden();
        w.hof_geaendert();
        w.karte_pruefen();
        w.adern_erreichbar();
        // The same people for the same group, whatever the valley has thrown before.
        w.zufall = wahl;
        let koepfe = FAMILIEN[w.zufall.unter(FAMILIEN.len())];
        for n in koepfe {
            w.familie(n, None, None);
        }
        w.zelte_pruefen();
        w.friedlich = wie.friedlich;
        let ladung = LADUNG[w.zufall.unter(LADUNG.len())];
        for &(ware, n) in ladung.iter().chain(wie.kisten.iter().flat_map(|k| k.inhalt())) {
            w.bauten[0].einlagern(ware, n);
            w.buch.rein[ware as usize] += n as i64;
        }
        w.gestelle_pruefen();
        w.zufahrt_anlegen();
        w.gelaende_neu = true;
        w.hof_geaendert();
        w.karte_pruefen();
        w
    }
}
