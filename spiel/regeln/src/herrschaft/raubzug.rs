//! A raid of ours. The lord says where, who, when and for what; the way there goes by itself. In sight of the goal they ask once,
//! and once more when somebody is at their heels.
use super::beute::wert;
use super::heerweg::{laenge, punkt};
use super::rotte::{Auftrag, Stand};
use super::zug::{Ausgang, Beutewunsch, Rat, Raubplan, Tageszeit, Zug, Zugart, Zugstand, Zugwort};
use super::{Kunde, Seite, Tat};
use crate::bauen::{Art::*, Nein};
use crate::kasse::Posten;
use crate::leute::{Haltung, Mensch, Rolle};
use crate::welt::{Was, stunde_um, verschoben};
use crate::{Ort, TAG, Welt, abstand};

/// Metres before the goal where they lie down in the grass and look.
const IN_SICHT: f32 = 58.;
/// Seconds they wait for a word there, and with somebody at their heels.
const FRAGT: f64 = 30.;
const FRAGT_KURZ: f64 = 10.;
const HETZT: f32 = 12.;
/// Seconds before setting out in which they come together.
const SAMMELT: f64 = 40.;
/// Metres a second on the way, over meadows and with something on the back.
const HIN: f32 = 2.7;
const HEIM: f32 = 1.6;
/// From so many metres on one meets somebody on the way; he looks at them for so many seconds, and forgets it for so many thalers.
const LANG: f32 = 150.;
const HIRTE: f64 = 15.;
const SCHWEIGEN: i32 = 6;
/// Thalers one of them earns for us in a day at home.
const TAGWERK: i32 = 3;
/// So far the pursuers go before they turn round, seen from their own castle.
pub(super) const VERFOLGEN: f32 = 120.;
/// How far a guard sees by day, and somebody at work, and how near a dog lets one come at any hour.
const WACHE: f32 = 56.;
const LEUTE: f32 = 34.;
/// What is left of that at night, and in rain; and how fast one gets on for the last bit.
const NACHTSICHT: f32 = 0.24;
const TRUEB: f32 = 0.65;
const SCHLEICHT: f32 = 2.;
const HUND: f32 = 13.;
/// How far round the guard one creeps by night.
const BOGEN: f32 = 15.;
/// Seconds until those who slept stand outside.
const STIEFEL: f32 = 11.;
/// So many of theirs stay awake at night, and so many more where one has been robbed.
pub(super) const NACHTWACHE: usize = 2;

impl Tageszeit {
    /// The hours in which they come: from, to.
    fn fenster(self) -> [f32; 2] {
        match self {
            Tageszeit::Morgen => [5., 9.],
            Tageszeit::Mittag => [10., 16.],
            Tageszeit::Abend => [17., 20.],
            Tageszeit::Nacht => [22., 3.],
        }
    }
    fn jetzt(self, h: f32) -> bool {
        let [a, b] = self.fenster();
        if a < b { (a..b).contains(&h) } else { h >= a || h < b }
    }
}
impl Welt {
    /// Some of ours stand before somebody's door right now: that night takes as long as it takes.
    pub(crate) fn raub_vor_ort(&self) -> bool {
        self.herrschaften.zuege.iter().any(|z| matches!(z.stand, Zugstand::InSicht | Zugstand::Kampf | Zugstand::Beute) || z.verfolgt > 0. && z.stand == Zugstand::Rueckweg)
    }
    /// The raid this Rotte is on.
    pub fn im_raub(&self, rotte: u32) -> Option<&Zug> {
        self.herrschaften.zuege.iter().find(|z| z.im_gang() && z.rotten.contains(&rotte))
    }
    /// How much is left of the time in which they wait for a word, 1 to 0. None if nothing is asked.
    pub fn zugfrage(&self, z: &Zug) -> Option<f32> {
        if z.von != Seite::Wir || z.wort.is_some() {
            return None;
        }
        let rest = match z.stand {
            Zugstand::InSicht => 1. - (self.her(z.seit) / if z.bemerkt { FRAGT_KURZ } else { FRAGT }) as f32,
            Zugstand::Rueckweg if z.verfolgt > 0. && wert(&z.beute, z.taler, z.tiere.len() as u16) > 0 => 1. - z.verfolgt / HETZT,
            _ => return None,
        };
        (rest > 0.).then_some(rest.min(1.))
    }
    /// On its way and not seen by anybody yet.
    pub(super) fn heimlich(&self, rotte: u32) -> bool {
        self.im_raub(rotte).is_some_and(|z| !z.bemerkt)
    }
    fn raubziel(&self, p: &Raubplan) -> Result<(u8, Ort, Vec<Ort>), Nein> {
        let gut = |&r: &u32| self.rotte(r).is_some_and(|r| r.seite == Seite::Wir && r.stand != Stand::Sammelt && r.stand != Stand::Flieht) && self.im_raub(r).is_none();
        if p.rotten.is_empty() || !p.rotten.iter().all(gut) {
            return Err(Nein::Gesperrt);
        }
        let (nr, b) = self.fremder_bau(p.ziel).filter(|(nr, b)| self.angreifbar(*nr) && b.wehr.is_none() && b.fertig()).ok_or(Nein::Gesperrt)?;
        let von = self.rotte(p.rotten[0]).unwrap().sammelplatz;
        let hin = self.karte.nah(b.tuer()).map(|f| self.land.ort(f)).ok_or(Nein::KeinWeg)?;
        let weg = self.fernweg(von, hin).ok_or(Nein::KeinWeg)?;
        let weg = if p.tageszeit == Tageszeit::Nacht { self.um_die_wache(nr, weg) } else { weg };
        Ok((nr, hin, weg))
    }
    /// By night one does not walk past the guard at the gate: a bend around him, if there is one that is not much longer.
    fn um_die_wache(&self, nr: u8, gerade: Vec<Ort>) -> Vec<Ort> {
        let Some(tor) = self.herrschaft(nr).map(|h| h.platz.wachplatz(0., 0.)) else { return gerade };
        let nah = |w: &[Ort]| {
            let stueck = |x: &[Ort]| {
                let n = abstand(x[0], x[1]).ceil().max(1.) as i32;
                (0..n).filter(|&k| abstand([0, 1].map(|i| x[0][i] + (x[1][i] - x[0][i]) * k as f32 / n as f32), tor) < BOGEN).count()
            };
            w.windows(2).map(stueck).sum::<usize>() as f32
        };
        let last = |w: &[Ort]| laenge(w) + 12. * nah(w);
        if nah(&gerade) < 2. {
            return gerade;
        }
        let (von, bis) = (gerade[0], *gerade.last().unwrap());
        let ueber = |k: i32| {
            let w = k as f32 * std::f32::consts::TAU / 8.;
            let o = self.karte.nah_ort([tor[0] + 2.2 * BOGEN * w.sin(), tor[1] + 2.2 * BOGEN * w.cos()])?;
            let mut v = self.fernweg(von, o)?;
            v.extend(self.fernweg(o, bis)?.into_iter().skip(1));
            Some(v)
        };
        (0..8).filter_map(ueber).chain([gerade.clone()]).min_by(|a, b| last(a).total_cmp(&last(b))).unwrap_or(gerade)
    }
    /// What can be said before anybody has put on a shoe.
    pub fn raubrat(&self, p: &Raubplan) -> Result<Rat, Nein> {
        let (nr, _, weg) = self.raubziel(p)?;
        let koepfe = p.rotten.iter().filter_map(|&r| self.rotte(r)).map(|r| self.rottenleute(r).count()).sum::<usize>();
        let h = self.herrschaft(nr).unwrap();
        let (beute, taler, tiere) = h.beute_fuer(self.fremder_bau(p.ziel).unwrap().1.art, p.wunsch, koepfe);
        let hin = laenge(&weg) / HIN;
        let ab = self.aufbruch(p.tageszeit, hin);
        let bemerkt = self.wird_bemerkt(nr, &weg, p.tageszeit, self.himmel().faellt(ab));
        let nacht = p.tageszeit == Tageszeit::Nacht;
        let aussicht = bemerkt * self.aussicht_bei(&p.rotten, nr, false, false) + (1. - bemerkt) * self.aussicht_bei(&p.rotten, nr, nacht, true);
        Ok(Rat {
            ab: stunde_um(ab),
            wartet: (-self.her(ab)).max(0.) as f32,
            hin,
            heim: laenge(&weg) / HEIM,
            aussicht,
            bemerkt,
            beute,
            taler,
            tiere,
            wert: wert(&beute, taler, tiere),
            tagwerk: koepfe as i32 * TAGWERK,
        })
    }
    /// When to go so as to be there in those hours: at once, if that fits.
    fn aufbruch(&self, t: Tageszeit, hin: f32) -> f64 {
        if t.jetzt(stunde_um(verschoben(self.zeit, hin as f64))) {
            return self.zeit;
        }
        let tag = TAG as f64;
        let stunde = (t.fenster()[0] as f64 + 0.4) / 24. * tag;
        let mut an = (self.zeit / tag).floor() * tag + stunde;
        while verschoben(an, -hin as f64) < self.zeit {
            an += tag;
        }
        verschoben(an, -hin as f64)
    }
    /// The middle of a long way, where one meets people. A short one leads through our own meadows.
    fn halb(weg: &[Ort]) -> Option<Ort> {
        let ganz = laenge(weg);
        (ganz > LANG).then(|| punkt(weg, ganz / 2.))
    }
    /// The herdsman beside the road. True while they lie in the bushes because of him.
    fn hirte(&mut self, z: &mut Zug, mitte: Ort) -> bool {
        if z.hirte.is_some_and(|o| abstand(o, mitte) < 14.) {
            z.hirte = None;
            (z.gesehen, z.wort) = (Some(self.zeit), None);
            self.zug_meldet(z, Kunde::Hirte);
        }
        let Some(seit) = z.gesehen else { return false };
        let lange = self.her(seit);
        match z.wort.or((lange > HIRTE).then_some(Zugwort::Weiter)) {
            Some(Zugwort::Verstecken) if lange < 2. * HIRTE => return true,
            Some(Zugwort::Schweigegeld) if self.taler >= SCHWEIGEN => {
                self.bucht(Posten::Einkauf, -SCHWEIGEN);
                z.gewarnt = self.herrschaften.wuerfel().zahl() < 0.1;
            }
            Some(Zugwort::Verstecken) => {}
            Some(_) => z.gewarnt = self.herrschaften.wuerfel().zahl() < 0.5,
            None => return false,
        }
        (z.gesehen, z.wort) = (None, None);
        false
    }
    pub(crate) fn raubzug_schicken(&mut self, p: &Raubplan) -> Result<(), Nein> {
        let rat = self.raubrat(p)?;
        let (nr, ziel, weg) = self.raubziel(p)?;
        // The last bend of the way from which one sees the house, or the place they start from.
        let k = weg.iter().position(|&o| abstand(o, ziel) < IN_SICHT).unwrap_or(0);
        let sicht = if k == 0 {
            weg[0]
        } else {
            let (a, b) = (weg[k - 1], weg[k]);
            let t = (0..=20).map(|i| i as f32 / 20.).find(|t| abstand([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], ziel) < IN_SICHT).unwrap_or(1.);
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        };
        let ab = self.aufbruch(p.tageszeit, rat.hin);
        let id = self.herrschaften.nummer();
        self.herrschaften.zuege.push(Zug {
            rotten: p.rotten.clone(),
            ziel: Some(p.ziel),
            ort: ziel,
            aussicht: rat.aussicht,
            hirte: Self::halb(&weg),
            ab: ab.max(verschoben(self.zeit, 5.)),
            weg: rat.hin,
            sicht,
            brand: p.brand.then_some(false),
            ..Zug::neu(id, Seite::Wir, Seite::Herr(nr), Zugart::Raub, self.zeit, p.tageszeit, p.wunsch)
        });
        Ok(())
    }
    pub(crate) fn zugwort(&mut self, id: u32, w: Zugwort) -> Result<(), Nein> {
        let z = self.herrschaften.zuege.iter().find(|z| z.id == id && z.von == Seite::Wir).ok_or(Nein::Gesperrt)?;
        let passt = match w {
            Zugwort::Weiter => z.stand == Zugstand::InSicht || z.gesehen.is_some(),
            Zugwort::NurVieh => z.stand == Zugstand::InSicht,
            Zugwort::Schweigegeld => z.gesehen.is_some() && self.taler >= SCHWEIGEN,
            Zugwort::Verstecken => z.gesehen.is_some(),
            // One can always call them back, as long as there is something to call back from.
            Zugwort::Umkehren => !matches!(z.stand, Zugstand::Rueckweg | Zugstand::Daheim),
            Zugwort::Fallenlassen | Zugwort::Festhalten => z.stand == Zugstand::Rueckweg,
        };
        if !passt {
            return Err(Nein::Gesperrt);
        }
        self.herrschaften.zuege.iter_mut().filter(|z| z.id == id).for_each(|z| z.wort = Some(w));
        Ok(())
    }
    /// The lord has other plans with this one: the raid goes on without it, and if it was the only one the raid is over.
    pub(super) fn aus_dem_zug(&mut self, rotte: u32) {
        let mut zuege = std::mem::take(&mut self.herrschaften.zuege);
        for z in zuege.iter_mut().filter(|z| z.im_gang() && z.rotten.contains(&rotte)) {
            if z.rotten.len() == 1 {
                self.zug_daheim(z);
            }
            z.rotten.retain(|r| *r != rotte);
        }
        self.herrschaften.zuege = zuege;
    }
    pub(crate) fn zuege_sekunde(&mut self) {
        if self.herrschaften.zuege.is_empty() {
            return;
        }
        // Allies in camp must still see the army they came to fight.
        for i in 0..self.herrschaften.zuege.len() {
            if !self.herrschaften.zuege[i].im_gang() {
                continue;
            }
            let mut z = self.herrschaften.zuege.remove(i);
            if z.von == Seite::Wir {
                self.raub_sekunde(&mut z)
            } else {
                self.herrenzug_sekunde(&mut z)
            }
            self.herrschaften.zuege.insert(i, z);
        }
        // For half a day one can still read how it ended.
        self.herrschaften.zuege.retain(|z| z.stand != Zugstand::Daheim || self.zeit - z.seit < TAG as f64 / 2.);
    }
    fn zugleute<'a>(&'a self, z: &'a Zug) -> impl Iterator<Item = &'a Mensch> {
        self.leute.iter().filter(|m| m.rotte.is_some_and(|r| z.rotten.contains(&r)) && m.tauglich() && m.drin.is_none())
    }
    fn zug_stand(&self, z: &mut Zug, s: Zugstand) {
        (z.stand, z.seit, z.wort) = (s, self.zeit, None);
    }
    fn zug_schickt(&mut self, z: &Zug, a: impl Fn(usize, &Welt) -> Auftrag) {
        for (k, &r) in z.rotten.iter().enumerate() {
            let a = a(k, self);
            self.beauftrage(r, a);
        }
    }
    fn zug_meldet(&mut self, z: &Zug, k: Kunde) {
        let Seite::Herr(nr) = z.gegen else { return };
        let ort = self.zugleute(z).next().map_or(self.bauten[0].tuer(), |m| m.ort);
        let name = self.herrschaft(nr).map_or(String::new(), |h| h.name.clone());
        self.melde(Was::Herrschaft(nr, name, k), ort);
    }
    /// To the place from which one sees the goal, side by side.
    fn zug_vor(&mut self, z: &Zug) {
        let quer = |k: usize| k as f32 * 5. - (z.rotten.len() as f32 - 1.) * 2.5;
        let w = (z.ort[0] - z.sicht[0]).atan2(z.ort[1] - z.sicht[1]);
        self.zug_schickt(z, |k, s| {
            let o = [z.sicht[0] + quer(k) * w.cos(), z.sicht[1] - quer(k) * w.sin()];
            Auftrag::Halten(s.karte.nah(o).map_or(z.sicht, |f| s.land.ort(f)))
        });
    }
    fn zug_kehrt(&mut self, z: &mut Zug, ausgang: Ausgang) {
        z.ausgang = ausgang;
        self.zug_schickt(z, |_, _| Auftrag::Zurueck);
        self.zug_stand(z, Zugstand::Rueckweg);
    }
    fn raub_sekunde(&mut self, z: &mut Zug) {
        let Seite::Herr(nr) = z.gegen else { return };
        z.rotten.retain(|&r| self.rotte(r).is_some_and(|r| r.seite == Seite::Wir));
        if z.rotten.is_empty() {
            return self.zug_daheim(z);
        }
        if !self.angreifbar(nr) && z.stand != Zugstand::Rueckweg {
            z.wort = Some(Zugwort::Umkehren);
        }
        let mitte = {
            let v: Vec<Ort> = self.zugleute(z).map(|m| m.ort).collect();
            v.iter().fold([0.; 2], |s, o| [s[0] + o[0] / v.len() as f32, s[1] + o[1] / v.len() as f32])
        };
        let da = self.zugleute(z).count();
        // Nobody left who stands: the others lie in the grass or in bed.
        if da == 0 && z.stand != Zugstand::Ruestet {
            z.ausgang = Ausgang::Geschlagen;
            return self.zug_daheim(z);
        }
        if !matches!(z.stand, Zugstand::Ruestet | Zugstand::Rueckweg) {
            if z.wort == Some(Zugwort::Umkehren) {
                return self.zug_kehrt(z, Ausgang::Umgekehrt);
            }
            let vorgewarnt = z.gewarnt && z.gesehen.is_none() && self.herrschaft(nr).is_some_and(|h| h.platz.fern(mitte) < 75.);
            if !z.bemerkt && (vorgewarnt || self.zug_entdeckt(z, nr)) {
                z.bemerkt = true;
                self.zug_meldet(z, Kunde::Bemerkt);
                if !(6. ..19.).contains(&self.stunde()) {
                    // It takes a while to find a boot in the dark.
                    let ruhe = self.spaeter((STIEFEL * (1. - 0.6 * self.wachsam(nr))) as f64);
                    let h = &mut self.herrschaften.liste[nr as usize];
                    h.dorf.ruhe_bis = h.dorf.ruhe_bis.max(ruhe);
                }
                self.werde_feind(nr, mitte);
            }
        }
        let lange = self.her(z.seit);
        match z.stand {
            Zugstand::Ruestet => {
                if z.wort == Some(Zugwort::Umkehren) {
                    z.ausgang = Ausgang::Umgekehrt;
                    self.zug_schickt(z, |_, _| Auftrag::Zurueck);
                    return self.zug_daheim(z);
                }
                // Nobody goes anywhere while the horn blows at home.
                if self.alarm() || self.verfolgung() || self.zeit < verschoben(z.ab, -SAMMELT) {
                    return;
                }
                let steht = |w: &Welt, r: u32| w.rotte(r).is_some_and(|r| matches!(r.auftrag, Auftrag::Halten(_)));
                if !z.rotten.iter().all(|&r| steht(self, r)) {
                    self.zug_schickt(z, |k, w| Auftrag::Halten(w.rotte(z.rotten[k]).unwrap().sammelplatz));
                    return;
                }
                let bereit = z.rotten.iter().all(|&r| self.rotte(r).is_some_and(|r| r.stand == Stand::Haelt));
                if self.zeit >= z.ab && da > 0 && (bereit || self.her(z.ab) > 60.) {
                    z.koepfe = da as u16;
                    self.zug_vor(z);
                    self.zug_stand(z, Zugstand::Marsch);
                }
            }
            Zugstand::Aufbruch | Zugstand::Marsch => {
                let hier = z.rotten.iter().all(|&r| self.rotte(r).is_some_and(|r| matches!(r.auftrag, Auftrag::Halten(o) if abstand(o, z.sicht) > 20.)));
                if self.hirte(z, mitte) {
                    if !hier {
                        self.zug_schickt(z, |_, w| Auftrag::Halten(w.karte.nah(mitte).map_or(mitte, |f| w.land.ort(f))));
                    }
                    return;
                }
                if hier {
                    self.zug_vor(z);
                }
                let dort = self.zugleute(z).filter(|m| abstand(m.ort, z.sicht) < 11.).count();
                if dort * 10 >= da * 7 || z.bemerkt || lange > z.weg as f64 * 2. + 60. {
                    let nacht = !(5.5..20.).contains(&self.stunde());
                    z.aussicht = self.aussicht_bei(&z.rotten, nr, nacht && !z.bemerkt, !z.bemerkt);
                    self.zug_stand(z, Zugstand::InSicht);
                    self.zug_meldet(z, Kunde::InSicht);
                }
            }
            Zugstand::InSicht => {
                let wort = z.wort.or_else(|| (lange > FRAGT || z.bemerkt && lange > FRAGT_KURZ).then_some(if z.aussicht > 0.45 { Zugwort::Weiter } else { Zugwort::Umkehren }));
                match wort {
                    Some(Zugwort::Umkehren) => self.zug_kehrt(z, Ausgang::Umgekehrt),
                    Some(w) => {
                        if w == Zugwort::NurVieh {
                            z.wunsch = Beutewunsch::Vieh;
                            let stall = self.herrschaft(nr).and_then(|h| {
                                let hin = |b: &&crate::Bau| abstand(b.ort, z.sicht) + if b.art == Weide { 0. } else { 15. };
                                h.dorf.bauten.iter().filter(|b| matches!(b.art, Weide | Bauernhof) && b.fertig()).min_by(|a, b| hin(a).total_cmp(&hin(b))).map(|b| (b.id, b.tuer()))
                            });
                            if let Some((id, tuer)) = stall {
                                (z.ziel, z.ort) = (Some(id), self.karte.nah(tuer).map_or(tuer, |f| self.land.ort(f)));
                            }
                        }
                        let ziel = z.ziel.unwrap_or(0);
                        self.zug_schickt(z, |_, _| Auftrag::Pluendern(ziel));
                        self.zug_stand(z, Zugstand::Kampf);
                    }
                    None => {}
                }
            }
            Zugstand::Lagert | Zugstand::Kampf => {
                let staende: Vec<Stand> = z.rotten.iter().filter_map(|&r| self.rotte(r)).map(|r| if r.im_dienst() { r.stand } else { Stand::Flieht }).collect();
                if staende.iter().all(|s| *s == Stand::Flieht) || lange > 400. {
                    self.zug_kehrt(z, Ausgang::Geschlagen);
                } else if staende.contains(&Stand::Fertig) {
                    self.zug_stand(z, Zugstand::Beute);
                }
            }
            Zugstand::Beute => {
                let leer = self.zug_last(z).is_none();
                let fertig = self.zugleute(z).all(|m| self.beladen(z, m));
                let kampf = self.zugleute(z).any(|m| m.gegner.is_some());
                let brennt = z.brand != Some(false) || self.himmel().nass(self.uhr()) > 0.3;
                if (leer || fertig) && (brennt || lange > 30.) || lange > 45. || kampf && lange > 6. {
                    let ausgang = if wert(&z.beute, z.taler, z.tiere.len() as u16) > 0 { Ausgang::Gelungen } else { Ausgang::Umgekehrt };
                    self.zug_kehrt(z, ausgang);
                }
            }
            Zugstand::Rueckweg => self.raub_heim(z, nr),
            Zugstand::Daheim => {}
        }
    }
    fn raub_heim(&mut self, z: &mut Zug, nr: u8) {
        self.stricke_pruefen(z);
        if z.rotten.iter().filter_map(|&r| self.rotte(r)).all(|r| !r.im_dienst()) || self.her(z.seit) > z.weg as f64 * 3. + 120. {
            return self.zug_daheim(z);
        }
        let last = self.zugleute(z).any(|m| self.beladen(z, m));
        let flieht = z.rotten.iter().filter_map(|&r| self.rotte(r)).any(|r| r.stand == Stand::Flieht);
        // Whoever can think only of running has nothing in his hands any more.
        if flieht && last {
            self.alles_fallen(z);
        }
        let hetzer: Vec<Ort> = self
            .leute
            .iter()
            .filter(|m| m.rolle == Rolle::Nachbar(nr) && self.feindlicher_nachbar(m) && self.zugleute(z).any(|x| abstand(x.ort, m.ort) < 42.))
            .map(|m| m.ort)
            .collect();
        if hetzer.is_empty() {
            z.verfolgt = 0.;
        } else {
            let ort = hetzer[0];
            // As long as they are after us nobody can say it is over.
            self.werde_feind(nr, ort);
            if z.verfolgt == 0. && last {
                z.wort = None;
                z.aussicht = self.aussicht_bei(&z.rotten, nr, false, true);
                self.zug_meldet(z, Kunde::Verfolgt);
            }
            z.verfolgt += 1.;
            let wort = z.wort.or((z.verfolgt >= HETZT).then_some(if z.aussicht < 0.4 { Zugwort::Fallenlassen } else { Zugwort::Festhalten }));
            if last && wort == Some(Zugwort::Fallenlassen) {
                self.alles_fallen(z);
                self.zug_schickt(z, |_, _| Auftrag::Zurueck);
            }
        }
        // What lies there they take back as soon as one of them stands beside it.
        if self.dinge.iter().any(|d| hetzer.iter().any(|&o| abstand(d.ort, o) < 5.)) {
            self.liegengebliebenes(nr, &mut z.tiere);
        }
    }
    /// They are back, or it is over in another way. What they still carry is ours now.
    fn zug_daheim(&mut self, z: &mut Zug) {
        let Seite::Herr(nr) = z.gegen else { return };
        let mut v = crate::Vorrat::default();
        let leute: Vec<u32> = self.leute.iter().filter(|m| m.rotte.is_some_and(|r| z.rotten.contains(&r)) && m.tot().is_none()).map(|m| m.id).collect();
        for m in self.leute.iter_mut().filter(|m| leute.contains(&m.id)) {
            m.treibt = false;
            if let Some((w, n)) = m.traegt().filter(|(w, _)| z.beute[*w] > 0) {
                v[w] += n;
            }
        }
        z.beute = v;
        let burg = self.bauten[0].ort;
        for k in self.vieh.kaelber.iter_mut().filter(|k| z.tiere.contains(&k.id) && abstand(k.gang.ort, burg) < 60.) {
            k.folgt = None;
        }
        let traegt = z.truhe.is_some_and(|t| leute.contains(&t));
        if traegt && z.taler > 0 {
            self.bucht(Posten::Dank, z.taler);
        } else if let Some(h) = self.herrschaften.liste.get_mut(nr as usize) {
            h.buch.taler += std::mem::take(&mut z.taler) as f32;
        }
        self.liegengebliebenes(nr, &mut z.tiere);
        let gewinn = wert(&z.beute, z.taler, z.tiere.len() as u16);
        if leute.is_empty() || gewinn == 0 && z.ausgang == Ausgang::Gelungen {
            z.ausgang = Ausgang::Geschlagen;
        }
        if gewinn > 0 {
            // Who has not been seen is suspected all the same, only not as loudly.
            self.tat_merken(nr, Seite::Wir, Tat::Ueberfall, gewinn as f32 / 60. + if z.bemerkt { 0.2 } else { 0.4 });
        }
        // Those who were there are proud or sore for a day or two. A burnt farm nobody here likes to hear of.
        let haeuser: Vec<u32> = self.leute.iter().filter(|m| leute.contains(&m.id)).map(|m| m.haushalt).collect();
        for h in &mut self.haushalte {
            let dabei = haeuser.contains(&h.id) as u8 as f32;
            let wie = match z.ausgang {
                Ausgang::Gelungen => 0.12,
                Ausgang::Geschlagen => -0.15,
                _ => 0.,
            };
            h.laune = (h.laune + dabei * wie - 0.08 * (z.brand == Some(true)) as u8 as f32).clamp(-1., 1.);
        }
        if z.stand != Zugstand::Ruestet && !leute.is_empty() {
            self.zug_meldet(z, Kunde::Heimgekehrt(gewinn));
        }
        self.zug_stand(z, Zugstand::Daheim);
    }
    /// 0 to 1: how much they look out over there, because we have been there with sacks or torches before.
    pub(super) fn wachsam(&self, nr: u8) -> f32 {
        let Some(h) = self.herrschaft(nr) else { return 0. };
        let taten = h.gedaechtnis.0.iter().filter(|e| e.von == Seite::Wir && matches!(e.was, Tat::Ueberfall | Tat::Brand));
        (-taten.map(|e| e.wiegt(self.tag(), h.wesen.gedaechtnis)).sum::<f32>() / 3.).clamp(0., 1.)
    }
    /// How likely it is in this second that a dog barks at one of these. Where many live, one that barks is told to be quiet.
    fn hunde(&self, nr: u8, wir: &[Ort]) -> f32 {
        let weit = HUND * (1. + 0.4 * self.wachsam(nr));
        let hoefe = self.herrschaft(nr).into_iter().flat_map(|h| &h.dorf.bauten).filter(|b| matches!(b.art, Wohnhaus | Bauernhof) && b.id % 2 == 0);
        hoefe.filter(|b| wir.iter().any(|&o| abstand(o, b.ort) < weit)).count().min(2) as f32 * 0.03
    }
    /// The same for one pair of eyes that sees so far.
    fn auge(&self, von: Ort, wir: &[Ort], weit: f32) -> f32 {
        let Some((d, o)) = wir.iter().map(|&o| (abstand(o, von), o)).min_by(|a, b| a.0.total_cmp(&b.0)) else { return 0. };
        if d < weit && (d < 15. || self.sicht(von, o)) { 0.02 + 0.13 * (1. - d / weit) } else { 0. }
    }
    /// Walks the last part of the way in thought, past the guards, the doors and the dogs.
    fn wird_bemerkt(&self, nr: u8, weg: &[Ort], t: Tageszeit, regen: bool) -> f32 {
        let Some(h) = self.herrschaft(nr) else { return 0. };
        let nacht = t == Tageszeit::Nacht;
        let sicht = if nacht { NACHTSICHT } else { 1. } * if regen { TRUEB } else { 1. };
        let heer = h.buch.heer() as usize;
        // From six on they have bows as well, and those keep a watch of their own.
        let wachen = if nacht { (self.nachtwache(nr) * (1 + (heer >= 6) as usize)).min(heer) } else { heer };
        let tor = h.platz.wachplatz(0., 0.);
        let leute: Vec<Ort> = h.dorf.bauten.iter().filter(|b| !nacht && b.wehr.is_none() && b.id % 2 == 0).map(|b| b.tuer()).collect();
        let sekunde = |o: Ort| {
            let p = self.hunde(nr, &[o]) + wachen as f32 * self.auge(tor, &[o], WACHE * sicht) + leute.iter().map(|&l| self.auge(l, &[o], LEUTE * sicht)).sum::<f32>();
            1. - p.min(0.6)
        };
        let ziel = *weg.last().unwrap();
        // Before a door that is not open yet they stand a good while.
        let mut still = sekunde(ziel).powi(9);
        for w in weg.windows(2) {
            let n = (abstand(w[0], w[1]) / SCHLEICHT).ceil().max(1.);
            for k in 0..n as i32 {
                let o = [w[0][0] + (w[1][0] - w[0][0]) * k as f32 / n, w[0][1] + (w[1][1] - w[0][1]) * k as f32 / n];
                if abstand(o, ziel) < IN_SICHT {
                    still *= sekunde(o).powf(abstand(w[0], w[1]) / n / SCHLEICHT);
                }
            }
        }
        (1. - still).clamp(0.05, 0.98)
    }
    pub(super) fn nachtwache(&self, nr: u8) -> usize {
        NACHTWACHE + (2. * self.wachsam(nr)).round() as usize
    }
    /// Whether somebody over there lifts the head this second. By night the guards see little, but no dog sleeps that well.
    fn zug_entdeckt(&mut self, z: &Zug, nr: u8) -> bool {
        let wir: Vec<Ort> = self.zugleute(z).map(|m| m.ort).collect();
        let h = self.stunde();
        let (auf, ab) = self.sonne();
        let hell = ((h - auf + 0.5).min(ab + 0.5 - h)).clamp(0., 1.);
        let sicht = (NACHTSICHT + (1. - NACHTSICHT) * hell) * if self.himmel().faellt(self.uhr()) { TRUEB } else { 1. };
        let wach = |m: &&Mensch| m.rolle == Rolle::Nachbar(nr) && m.drin.is_none() && m.tauglich() && m.haltung != Haltung::Liegen;
        let augen = self.leute.iter().filter(wach).map(|m| self.auge(m.ort, &wir, if m.waffe { WACHE } else { LEUTE } * sicht)).sum::<f32>();
        let p = augen + self.hunde(nr, &wir);
        p > 0. && self.herrschaften.wuerfel().zahl() < p.min(0.6)
    }
}
