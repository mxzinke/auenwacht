//! Everything the player can order. The picture changes nothing itself.
use crate::bauen::{Art, Betrieb, Nein};
use crate::leute::{Haltung, Rolle};

use crate::{Ort, Ware, Welt, abstand};

#[derive(Clone, Debug)]
pub enum Befehl {
    Bau {
        art: Art,
        ort: Ort,
        dreh: f32,
    },
    /// Walls and ways along a drawn line.
    Reihe {
        art: Art,
        punkte: Vec<Ort>,
    },
    /// Roads along these lines, bends included.
    Strasse {
        zuege: Vec<Vec<Ort>>,
        decke: crate::Decke,
    },
    /// The stones of this stretch come out again.
    Rueckbau(Vec<Ort>),
    /// A wall along these corners, with its towers and gates; perhaps closed to a ring.
    Zug {
        punkte: Vec<Ort>,
        zu: bool,
    },
    /// The next stage for the whole wall.
    Ausbau,
    /// Not after all, as long as none of it is built.
    AusbauHalt,
    /// Takes back what is staked out; if all of the wall stands, all of it goes.
    MauerWeg,
    /// The castle gets its next part.
    Burg,
    Abriss(u32),
    KapelleVersetzen(Ort, f32),
    /// Lets a site or a demolition rest or goes back on it.
    Betrieb(u32, Betrieb),
    Revier(u32, Ort),
    Waffen(u32, bool),
    Umsetzen {
        mensch: u32,
        bau: Option<u32>,
    },
    Versprich(u32),
    Ablehnen(u32),
    /// Per cent of everything earned and traded, thalers the chest keeps back, and a good that is not for sale.
    Steuersatz(u8),
    Erlass(crate::erlass::Erlass),
    Ruecklage(i32),
    Sperre(Ware, bool),
    /// Which way to go on one of `Welt::anlaesse`.
    Anlass(u32, u8),
    /// Players, guests and dancing for thalers.
    Kirchweih,
    /// The travelling master, for the biggest site.
    Baumeister,
    /// A breeding bull for the pasture.
    Zuchtbulle,
    /// The answer to a letter of feud.
    Fehde(crate::fehde::Antwort),
    /// The answer to the master of the church, and his thalers.
    Kirche(crate::kirche::Wahl),
    /// A whole wagon of it from the neighbours, paid at once.
    Fuhre(Ware),
    /// What the place is called from now on. After the first day a new sign costs thalers, see `umtaufen_preis`.
    Name(String),
    /// Corn from the dealer against a promise for the great market.
    Leihen(u32),
    Schuerfen(u32),
    Gebiet(usize),
    Wache(Vec<u32>, Option<Ort>),
    /// Calls up a Rotte, sends it where one has clicked, sends it home.
    Rotte(crate::herrschaft::rotte::Rottenbefehl),
    /// Sends a raid, and answers what it asks on the way.
    Raubzug(crate::herrschaft::zug::Raubplan),
    Zugwort(u32, crate::herrschaft::zug::Zugwort),
    /// Somebody of ours takes this to that lord; and what we say to one of theirs who waits before the castle.
    Bote(u8, crate::herrschaft::vertrag::Angebot),
    Antwort(u32, bool),
    /// What we want of a lord whose village is in our hands.
    Nachbarhandel(u8, crate::herrschaft::abhaengig::Handel),
    Hochzeit(u8, crate::herrschaft::hochzeit::Mitgift),
    Siegwort(u8, crate::herrschaft::eroberung::Siegwahl),
    /// We have lost: thalers, or land.
    Nachgeben(bool),
    /// These guards go for this robber.
    Greif(Vec<u32>, u32),
    /// What the village does before the band comes.
    /// Two guards after this thief, quietly.
    Stellen(u32),
    /// Hold, or at them; the same again takes it back. The hurt go home, or not.
    Kampfart(crate::gefecht::Kampfart),
    Schonen,
    /// After the band that has our goods; with four pitchforks or without.
    Nachsetzen(u32, bool),
    /// Or let them go with it.
    Ziehen(u32),
    Vorsorge(crate::truppe::Vorsorge),
    Fest,
    /// Listens to what is whispered at the tavern.
    Zuhoeren,
    Schlichten(crate::nacht::Urteil),
    /// What the player says to the one with a story.
    Entscheide(u8),
    /// The way out of this question, see gelegenheit.rs.
    Urteil {
        frage: u32,
        weg: u8,
    },
    /// Stop, thief!
    Haltet(u32),
    /// Brings a site to the front of the row.
    Zuerst(u32),
    /// Wood and soup to this house at once.
    Hilf(u32),
    /// Lights the fire of the camp.
    Anzuenden,
    /// No feuds in this valley, said when the first letter hangs there.
    Frieden,
    /// The one house goes to this family, see stunde.rs.
    Vergib(u32),
    /// One lesson is over, or all of them.
    Lehre {
        alle: bool,
    },
    /// This way out of that trouble of the winter.
    Winterweg(u32, u8),
    /// How the village keeps house in the winter.
    Winterordnung(crate::winterlage::Ordnung),
}
/// Letters of a name, and thalers for a new one.
pub const NAMENSLAENGE: usize = 24;
pub const UMTAUFEN: i32 = 50;
impl Welt {
    pub fn ortsname(&self) -> &str {
        if self.name.is_empty() { "Auenwacht" } else { &self.name }
    }
    /// What another name costs: nothing on the first day, for the sign is not painted yet.
    pub fn umtaufen_preis(&self) -> i32 {
        if self.tag() == 0 { 0 } else { UMTAUFEN }
    }
    pub fn befehl(&mut self, b: Befehl) -> Result<(), Nein> {
        let vorher = self.bauten.len();
        let r = self.ausfuehren(b);
        if r.is_ok() {
            if let Some(b) = self.bauten.get(vorher) {
                self.zum_bau_rufen(b.id);
            }
            self.lehre_pruefen(self.bauten.len() != vorher);
            self.anlass();
            self.geschichte.befohlen = self.tag() + 1;
        }
        r
    }
    /// Whether every place is a place and every number belongs to somebody.
    fn sinnvoll(&self, b: &Befehl) -> bool {
        let ort = |o: &Ort| o.iter().all(|x| x.is_finite() && x.abs() < 1000.);
        let wer = |id: &u32| self.wer(*id).is_some();
        let bau = |id: &u32| self.bau(*id).is_some();
        match b {
            Befehl::Bau { ort: o, dreh, .. } | Befehl::KapelleVersetzen(o, dreh) => ort(o) && dreh.is_finite(),
            Befehl::Reihe { punkte, .. } | Befehl::Zug { punkte, .. } | Befehl::Rueckbau(punkte) => punkte.iter().all(ort),
            Befehl::Strasse { zuege, .. } => zuege.iter().flatten().all(ort),
            Befehl::Abriss(id) | Befehl::Betrieb(id, _) | Befehl::Waffen(id, _) | Befehl::Zuerst(id) => bau(id),
            Befehl::Revier(id, o) => bau(id) && ort(o),
            Befehl::Umsetzen { mensch, bau: b } => wer(mensch) && b.as_ref().is_none_or(bau),
            Befehl::Wache(ids, o) => ids.iter().all(wer) && o.as_ref().is_none_or(ort),
            Befehl::Versprich(id) | Befehl::Ablehnen(id) => self.bitten.iter().any(|b| b.id == *id),
            Befehl::Rotte(crate::herrschaft::rotte::Rottenbefehl::Ziel(_, crate::herrschaft::rotte::Klick::Boden(o))) => ort(o),
            Befehl::Rotte(crate::herrschaft::rotte::Rottenbefehl::Linie(_, a, b)) => ort(a) && ort(b),
            Befehl::Schuerfen(i) => (*i as usize) < self.adern.len(),
            _ => true,
        }
    }
    fn ausfuehren(&mut self, b: Befehl) -> Result<(), Nein> {
        if !self.sinnvoll(&b) {
            return Err(Nein::Gesperrt);
        }
        match b {
            // A gate goes into the wall that is there.
            Befehl::Bau { art: Art::Tor, ort, .. } if self.tor_moeglich(ort).is_some() => return self.tor_setzen(ort),
            Befehl::Zug { punkte, zu } => return self.zug_bauen(&punkte, zu),
            Befehl::Ausbau => return self.ausbauen(),
            Befehl::AusbauHalt => return self.ausbau_halten(),
            Befehl::MauerWeg => return self.mauer_weg(),
            Befehl::KapelleVersetzen(ort, dreh) => return self.kapelle_versetzen(ort, dreh),
            Befehl::Bau { art, ort, dreh } => {
                if self.erlaubt(art) && art.taler() > self.taler {
                    return Err(Nein::Taler);
                }
                let an = self.pruefe(art, ort, dreh)?;
                self.bucht(crate::kasse::Posten::Bauen, -art.taler());
                let id = self.setze(art, ort, dreh, an, false);
                self.ausweichen(id);
            }
            Befehl::Kirche(wahl) => return self.kirche_weiter(wahl),
            Befehl::Strasse { zuege, decke } => return self.strasse_bauen(&zuege, decke),
            Befehl::Rueckbau(zug) => return self.strasse_abtragen(&zug),
            Befehl::Reihe { art: Art::Weg, punkte } => {
                let zug = self.freihand(&punkte);
                return self.strasse_bauen(&[zug], self.beste_decke());
            }
            Befehl::Reihe { art, punkte } => {
                let mut steht = false;
                let mut luecke = None;
                for (ort, dreh) in self.reihe(art, &punkte) {
                    match self.pruefe(art, ort, dreh) {
                        Ok(_) => {
                            let id = self.setze(art, ort, dreh, None, false);
                            self.ausweichen(id);
                            steht = true;
                        }
                        Err(n) => luecke = Some(n),
                    }
                }
                return match luecke {
                    Some(_) if steht => Err(Nein::Luecke),
                    Some(n) => Err(n),
                    None => Ok(()),
                };
            }
            Befehl::Burg => return self.burg_ausbauen(),
            Befehl::Anzuenden => {
                if !self.anzuenden() {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Vergib(h) => {
                if !self.vergib(h) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Lehre { alle } => {
                if !self.lehre_weiter(alle) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Abriss(id) => {
                self.vorhaben_zurueck(id);
                return self.abreissen(id);
            }
            Befehl::Betrieb(id, was) => {
                if let Some(b) = self.bau_mut(id) {
                    b.betrieb = was;
                }
            }
            Befehl::Revier(id, ort) => {
                let mitte = self.bau(id).map_or(ort, |b| b.ort);
                if abstand(mitte, ort) > 90. {
                    return Err(Nein::ZuWeit);
                }
                if let Some(b) = self.bau_mut(id) {
                    b.revier = ort;
                }
            }
            Befehl::Waffen(id, was) => {
                if let Some(b) = self.bau_mut(id) {
                    b.waffen = was;
                }
            }
            Befehl::Umsetzen { mensch, bau } => {
                let Some(ich) = self.leute.iter().position(|m| m.id == mensch && m.tauglich()) else { return Ok(()) };
                // Neither dealers nor robbers take a place here.
                if self.leute[ich].rolle != Rolle::Dorf {
                    return Err(Nein::Gesperrt);
                }
                let vorher = self.leute[ich].arbeit;
                // Nobody is hired where the walls come down.
                if bau.and_then(|id| self.bau(id)).is_some_and(|b| b.abriss()) {
                    return Err(Nein::Gesperrt);
                }
                // Where every place is taken two of them change over. Whoever the lord put there himself goes last.
                let voll = |b: &&crate::Bau| vorher != bau && self.haende(b.id) >= b.stellen();
                if let Some(id) = bau.and_then(|id| self.bau(id)).filter(voll).map(|b| b.id) {
                    let da = self.leute.iter().enumerate().filter(|(_, m)| m.arbeit == Some(id));
                    let Some((geht, _)) = da.min_by_key(|(_, m)| (m.fest, m.tauglich())) else { return Err(Nein::Voll) };
                    self.setze_um(geht, vorher, false);
                }
                self.setze_um(ich, bau, true);
            }
            Befehl::Versprich(id) | Befehl::Ablehnen(id) => {
                self.versprich(id, matches!(b, Befehl::Versprich(_)));
            }
            Befehl::Erlass(e) => return self.verkuende(e),
            Befehl::Steuersatz(n) => self.steuersatz(n),
            Befehl::Ruecklage(n) => self.steuer.ruecklage = n.clamp(0, 9999),
            Befehl::Sperre(w, ja) => {
                self.steuer.gesperrt[w as usize] = ja;
                if ja {
                    self.kerben[w as usize] = None;
                } else if !self.steuer.von_hand {
                    self.verkaufsgrenze(w);
                }
            }
            Befehl::Anlass(id, k) => {
                if !self.anlass_antwort(id, k) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Fuhre(w) => return self.fuhre_bestellen(w),
            Befehl::Name(n) => {
                let n: String = n.trim().chars().take(NAMENSLAENGE).collect();
                if n.is_empty() || n == self.ortsname() {
                    return Err(Nein::Gesperrt);
                }
                let preis = self.umtaufen_preis();
                if preis > self.taler {
                    return Err(Nein::Taler);
                }
                self.bucht(crate::kasse::Posten::Bauen, -preis);
                self.name = n;
            }
            Befehl::Leihen(id) => {
                if !self.leihen(id) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Schuerfen(i) => {
                if let Some(a) = self.adern.get_mut(i as usize) {
                    a.auftrag = !a.auftrag;
                }
            }
            Befehl::Gebiet(g) => {
                if !self.gebiet_kaufen(g) {
                    let teuer = self.land.gebiete.get(g).is_some_and(|x| !x.eigen && x.lager.is_none() && x.preis > self.taler);
                    return Err(if teuer { Nein::Taler } else { Nein::Gesperrt });
                }
            }
            Befehl::Wache(ids, ort) => {
                let ort = ort.map(|o| self.postenplatz(o)).transpose()?;
                self.wache_senden(&ids, ort);
            }
            Befehl::Rotte(b) => self.rottenbefehl(b)?,
            Befehl::Raubzug(p) => self.raubzug_schicken(&p)?,
            Befehl::Zugwort(id, w) => self.zugwort(id, w)?,
            Befehl::Bote(nr, was) => self.bote_senden(nr, was)?,
            Befehl::Antwort(id, ja) => self.boten_antwort(id, ja)?,
            Befehl::Nachbarhandel(nr, was) => self.nachbarhandel(nr, was)?,
            Befehl::Hochzeit(nr, was) => self.hochzeit(nr, was)?,
            Befehl::Siegwort(nr, w) => self.siegwort(nr, w)?,
            Befehl::Nachgeben(zahlt) => self.nachgeben(zahlt)?,
            Befehl::Greif(ids, ziel) => {
                if !self.greife_an(&ids, ziel) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Stellen(id) => {
                if !self.stellen(id) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Kampfart(art) => {
                if !self.kampfart_setzen(art) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Schonen => {
                if !self.schone() {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Ziehen(id) => {
                if !self.ziehen_lassen(id) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Nachsetzen(id, gabeln) => {
                if !self.nachsetzen(id, gabeln) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Vorsorge(was) => {
                if !self.vorsorgen(was) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Fehde(a) => {
                if !self.fehde_antwort(a) {
                    return Err(if a == crate::fehde::Antwort::Suehne { Nein::Taler } else { Nein::Gesperrt });
                }
            }
            Befehl::Frieden => {
                if !self.in_frieden() {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Kirchweih => {
                let teuer = self.vorhaben_preis(crate::vorhaben::Vorhaben::Kirchweih) > self.taler;
                if !self.kirchweih() {
                    return Err(if teuer { Nein::Taler } else { Nein::Gesperrt });
                }
            }
            Befehl::Zuchtbulle => {
                let teuer = self.taler < crate::bulle::PREIS;
                if !self.bulle_kaufen() {
                    return Err(if teuer { Nein::Taler } else { Nein::Gesperrt });
                }
            }
            Befehl::Baumeister => {
                let teuer = self.taler < crate::meister::HANDGELD;
                if !self.meister_rufen() {
                    return Err(if teuer { Nein::Taler } else { Nein::Gesperrt });
                }
            }
            Befehl::Fest => {
                // A barrel of wine for everybody.
                if self.bestand(Ware::Wein) == 0 || self.fest_steht_an() || self.fest > 0. {
                    return Err(Nein::Gesperrt);
                }
                if let Some(b) = self.bauten.iter_mut().find(|b| b.lager[Ware::Wein] > 0) {
                    b.lager[Ware::Wein] -= 1;
                }
                self.verbrauche(Ware::Wein, 1);
                let tag = self.tag();
                self.geschichte.weinfeste.retain(|&t| tag.saturating_sub(t) < crate::kalender::JAHR);
                self.geschichte.weinfeste.push(tag);
                self.feste_feiern(crate::fest::Anlass::Wein);
            }
            Befehl::Zuhoeren => {
                if !self.zuhoeren() {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Schlichten(u) => {
                if !self.schlichten(u) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Entscheide(k) => {
                if !self.entscheide(k) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Urteil { frage, weg } => {
                if !self.richte(frage, weg) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Haltet(id) => {
                if !self.haltet_ihn(id) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Zuerst(id) => {
                self.zuerst = Some(id);
            }
            Befehl::Winterweg(id, k) => {
                if !self.winter_entscheide(id, k) {
                    return Err(Nein::Gesperrt);
                }
            }
            Befehl::Winterordnung(o) => {
                self.regie.knappe_schuesseln = false;
                self.winter_ordnen(o)
            }
            Befehl::Hilf(h) => {
                if !self.hilf(h) {
                    return Err(Nein::Gesperrt);
                }
            }
        }
        Ok(())
    }
    fn setze_um(&mut self, i: usize, bau: Option<u32>, fest: bool) {
        (self.leute[i].arbeit, self.leute[i].fest) = (bau, fest);
        // The load in the hands still goes to its place.
        if self.leute[i].traegt().is_none() && self.leute[i].haltung != Haltung::Liegen {
            let plan = std::mem::take(&mut self.leute[i].plan);
            self.merke(&plan, -1);
            self.leute[i].pfad_verwerfen();
        }
    }
    /// The pieces of a wall or way along a line.
    pub fn reihe(&self, art: Art, punkte: &[Ort]) -> Vec<(Ort, f32)> {
        let l = art.plan().mass[0] - 0.15;
        let mut aus = vec![];
        for p in punkte.windows(2) {
            let d = abstand(p[0], p[1]);
            // Never a gap: rather one piece more that overlaps.
            let n = (d / l - 0.02).ceil().max(1.) as usize;
            let dreh = (p[1][0] - p[0][0]).atan2(p[1][1] - p[0][1]) - std::f32::consts::FRAC_PI_2;
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                aus.push(([p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t], dreh));
            }
        }
        aus
    }
}
