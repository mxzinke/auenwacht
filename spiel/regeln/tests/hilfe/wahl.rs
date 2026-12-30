//! Sample actual choices. A lasting offer counts as open, not as a fresh event.
use regeln::{
    Art::*,
    Ware::*,
    wunsch::{REIHE, Stand},
    *,
};

#[derive(Default, Debug, Clone)]
pub struct Luecke {
    pub ab: f64,
    pub dauer: f64,
    pub warum: String,
}

#[derive(Default)]
pub struct Wahl {
    pub anfang: Luecke,
    pub ganz: Luecke,
    pub ohne_erkunden: Luecke,
    pub luecken: Vec<Luecke>,
    /// Every wait of more than three minutes, however late in the game: from when, how long, seconds.
    pub lang: Vec<(f64, f64)>,
    seit: Option<f64>,
    start: f64,
    ab: Option<f64>,
    warum: String,
    stand: (usize, usize, u32, usize),
    plaetze: Vec<(Art, bool)>,
}
/// Seconds in front of the screen: at night the clock goes faster than those.
fn echt(w: &Welt) -> f64 {
    w.takt as f64 * SCHRITT as f64
}
impl Wahl {
    pub fn neu(w: &Welt) -> Self {
        Self { start: echt(w), ..Self::default() }
    }
    fn platz(&mut self, w: &Welt, art: Art) -> bool {
        let stand = (w.bauten.len(), w.bauten.iter().filter(|b| b.fertig()).count(), w.land.gestalt, w.land.gebiete.iter().filter(|g| g.eigen).count());
        if self.stand != stand {
            self.stand = stand;
            self.plaetze.clear();
        }
        if let Some((_, ja)) = self.plaetze.iter().find(|p| p.0 == art) {
            return *ja;
        }
        let ja = if art.anbau() {
            !w.anbauplaetze(art).is_empty()
        } else {
            (0..1800).any(|i| {
                let (s, c) = (i as f32 * 2.399).sin_cos();
                let r = 6. + (i as f32).sqrt() * 1.9;
                w.pruefe(art, [r * s, r * c - 6.], (-s).atan2(-c)).is_ok()
            })
        };
        self.plaetze.push((art, ja));
        ja
    }
    fn offen(&mut self, w: &Welt) -> bool {
        // The player awards houses and passes judgements too. Count a case
        // only if at least two of the answers are still possible.
        if w.hausfrage().is_some() || w.gelegenheiten().iter().any(|g| (0..g.wege.len() as u8).filter(|&k| w.weg_moeglich(g, k)).nth(1).is_some()) {
            return true;
        }
        if w.vorfall_fragt().is_some() || w.bitten.iter().any(|b| b.stand == Stand::Offen) || w.getuschel().is_some() || w.banden.iter().any(|b| b.dieb && !b.flieht) {
            return true;
        }
        if w.land.gebiete.iter().any(|g| !g.eigen && g.lager.is_none() && g.preis > 0 && w.taler >= g.preis) {
            return true;
        }
        // Two sites compete for the next load even when the stores are bare.
        if w.bauten.iter().filter(|b| !b.fertig() && !b.abriss()).take(2).count() == 2 {
            return true;
        }
        if w.haendler.iter().any(|h| h.da && (w.leiht(h) || w.bau(w.marktort()).unwrap().frei() > 0 && h.wagen.paare().any(|(x, _)| w.taler >= w.kaufpreis(h, x)))) {
            return true;
        }
        if w.bauten.iter().any(|b| b.fertig() && w.lage(b.id) == Lage::KeineHand)
            && w.dorf().any(|m| m.tauglich() && m.arbeit.is_none_or(|id| matches!(w.lage(id), Lage::Genug | Lage::Voll | Lage::Fehlt(_) | Lage::Winterruhe)))
        {
            return true;
        }
        if w.burg_naechstes().is_some_and(|a| kann(w, a)) {
            return true;
        }
        gewerke(w).any(|a| self.fehlt(w, a))
    }
    /// Everything that is missing, can be paid for and finds a place. The castle too.
    #[allow(dead_code)]
    pub fn baubar(&mut self, w: &Welt) -> Vec<Art> {
        let burg = w.burg_naechstes().filter(|&a| kann(w, a));
        burg.into_iter().chain(gewerke(w).filter(|&a| self.fehlt(w, a))).collect()
    }
    fn fehlt(&mut self, w: &Welt, a: Art) -> bool {
        gebraucht(w, a) && kann(w, a) && self.platz(w, a)
    }
    /// Why nothing at all can be built right now.
    #[allow(dead_code)]
    pub fn sperre(&mut self, w: &Welt) -> String {
        let fehlt: Vec<Art> = w.burg_naechstes().into_iter().chain(gewerke(w).filter(|&a| gebraucht(w, a))).collect();
        let Some(&erstes) = fehlt.first() else {
            if w.baustufe().is_some() {
                return w.naechste_baustufe().map_or_else(|| "alles steht".into(), |n| format!("die nächste Baustufe braucht {n} Einwohner"));
            }
            return if w.offen + 1 == REIHE.len() {
                "alles steht"
            } else if w.offen + 1 >= w.rang.reicht() {
                "alles Erlaubte steht, das Nächste wartet auf den Rang"
            } else {
                "alles Erlaubte steht, das Nächste wartet auf den Meister"
            }
            .into();
        };
        if fehlt.iter().any(|&a| kann(w, a)) {
            return "kein Platz".into();
        }
        let x = erstes.plan().preis.iter().find(|&&(x, n)| frei(w, x) < n as u32);
        format!("es fehlt an {:?}", x.unwrap().0)
    }
    pub fn schau(&mut self, w: &Welt) {
        let grenze = echt(w).min(self.start + 7200.);
        if let Some(ab) = self.seit {
            if grenze - ab > 180.001 && echt(w) < self.start + 7206. {
                if self.luecken.last().is_none_or(|l| l.ab != ab) {
                    self.luecken.push(Luecke { ab, ..Luecke::default() });
                }
                let l = self.luecken.last_mut().unwrap();
                let grund = w.vorfall.as_ref().map(|v| format!("{:?} {:?}", v.was, v.stand)).unwrap_or_else(|| w.vorfall_wartet().to_owned());
                if !l.warum.contains(&grund) {
                    if l.warum.is_empty() {
                        let bau: Vec<_> = w.bauten.iter().filter(|b| !b.fertig()).map(|b| (b.art, w.lage(b.id))).collect();
                        l.warum = format!("bis {:?}, nach 3 min {:?}, {} Stämme, {} Bretter", REIHE[w.offen], bau, w.bestand(Stamm), w.bestand(Bretter));
                    }
                    l.warum.push_str(&format!(", {grund}"));
                }
                l.dauer = grenze - ab;
            }
            self.ohne_erkunden.merke(ab, grenze, &self.warum);
        }
        if let Some(ab) = self.ab {
            if echt(w) - ab > 180. {
                match self.lang.last_mut() {
                    Some(l) if l.0 == ab => l.1 = echt(w) - ab,
                    _ => self.lang.push((ab, echt(w) - ab)),
                }
            }
            self.anfang.merke(ab, grenze, &self.warum);
            self.ganz.merke(ab, echt(w), &self.warum);
        }
        if self.offen(w) {
            self.ab = None;
            self.seit = None;
            return;
        }
        if self.seit.is_none() {
            self.seit = Some(echt(w));
            let baut: Vec<_> = w.bauten.iter().filter(|b| !b.fertig()).map(|b| (b.art, w.lage(b.id))).collect();
            let wartet = if w.offen + 1 == REIHE.len() {
                "alle Gewerke"
            } else if w.offen + 1 >= w.rang.reicht() {
                "Rang"
            } else {
                "Meister"
            };
            self.warum = format!(
                "Geschichte: {} {:?}. {:?} bis {:?}, {}. Baustellen {:?}, {} Stämme, {} Bretter",
                w.vorfall_wartet(),
                w.vorfall.as_ref().map(|v| (v.was, v.stand)),
                w.rang,
                REIHE[w.offen],
                wartet,
                baut,
                w.bestand(Stamm),
                w.bestand(Bretter)
            );
        }

        // A prospector can cross the border, even before the first mine.
        if w.adern.iter().any(|a| !a.auftrag && a.wissen != gebiet::Wissen::Sicher) && w.dorf().any(|m| m.tauglich() && m.arbeit.is_none()) {
            self.ab = None;
            return;
        }
        self.ab.get_or_insert(echt(w));
    }
}
/// A newly founded village learns by population. Only the old succession
/// of masters advances the index into REIHE.
fn gewerke(w: &Welt) -> impl Iterator<Item = Art> + '_ {
    let stufen = w.baustufe().is_some();
    let bis = if stufen { REIHE.len() - 1 } else { w.offen };
    REIHE[1..=bis].iter().copied().filter(move |&a| !stufen || w.erlaubt(a))
}
/// Deduct outstanding construction costs before offering a second site.
fn frei(w: &Welt, x: Ware) -> u32 {
    w.bestand(x).saturating_sub(w.bauten.iter().filter(|b| !b.fertig()).map(|b| b.fehlt(x) as u32).sum())
}
fn kann(w: &Welt, a: Art) -> bool {
    a.plan().preis.iter().all(|&(x, n)| frei(w, x) >= n as u32)
}
/// The first shop, shelter for arriving families, or more capacity for a shortage.
fn gebraucht(w: &Welt, a: Art) -> bool {
    let n = w.bauten.iter().filter(|b| b.art == a).count();
    match a {
        Wohnhaus => n < w.haushalte.len() + 2,
        // Two woodcutters and the saw can fill all three plots. A second
        // hut is useful only if we can afford the missing workshop as well.
        Forsthuette => {
            n == 0
                || n == 1
                    && w.bauten.iter().any(|b| b.art == Forsthuette && b.fertig() && !b.abriss())
                    && [Saege, Foerster].into_iter().any(|anbau| {
                        let huette = Vorrat::von(Forsthuette.plan().preis);
                        w.erlaubt(anbau) && !w.nimmt_auf(anbau) && gebraucht(w, anbau) && anbau.plan().preis.iter().all(|&(x, menge)| frei(w, x) >= u32::from(menge + huette[x]))
                    })
        }
        Saege => n == 0 || n < 2 && frei(w, Bretter) < w.ziel(Bretter),
        Holzfaeller => n == 0 || n < 2 && frei(w, Stamm) < w.ziel(Stamm),
        Acker => n == 0 || n < 3 && frei(w, Korn) < w.ziel(Korn),
        Fischer => n == 0 || n < 2 && frei(w, Fisch) < w.ziel(Fisch),
        Weg | Mauer | Tor | Vorposten => false,
        _ => n == 0,
    }
}
impl Luecke {
    fn merke(&mut self, ab: f64, bis: f64, warum: &str) {
        if bis - ab > self.dauer {
            *self = Self { ab, dauer: bis - ab, warum: warum.to_owned() };
        }
    }
    pub fn ort(&self) -> String {
        if self.dauer == 0. {
            return "durchgehend eine Wahl".into();
        }
        format!("{:.1} min ab Minute {:.1}, {}", self.dauer / 60., self.ab / 60., self.warum)
    }
}
