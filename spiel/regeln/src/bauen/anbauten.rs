//! The two plots shown beside each house. A proposal never occupies land.
use crate::{Art, Art::*, Bau, Befehl, Ort, Welt};

pub fn daneben(haus: Art) -> &'static [Art] {
    match haus {
        Forsthuette => &[Holzfaeller, Saege],
        Bauernhof => &[Acker, Weide],
        Uferhaus => &[Fischer, Salzerei],
        Berghuette => &[Steinbruch, Stollen],
        Handwerkerhaus => &[Backstube, Schmiede],
        _ => &[],
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Platz {
    pub haus: u32,
    pub art: Art,
    pub ort: Ort,
    pub dreh: f32,
}

impl Platz {
    pub fn trifft(self, o: Ort) -> bool {
        let (s, c) = self.dreh.sin_cos();
        let (x, z) = (o[0] - self.ort[0], o[1] - self.ort[1]);
        let [w, t] = self.art.plan().mass;
        (x * c - z * s).abs() <= w / 2. && (x * s + z * c).abs() <= t / 2.
    }
}

impl Welt {
    pub fn hat_daneben(&self, haus: u32, art: Art) -> bool {
        self.bauten.iter().any(|b| b.an == Some(haus) && b.art == art && !b.abriss)
    }
    /// Only consider this house, even when another farm is closer to the mouse.
    /// Search on a copy. Each proposal leaves room for the previous one.
    pub fn abstecken(&self, hand: Option<(Art, Ort, f32)>) -> Vec<Platz> {
        if self.gefecht() {
            return vec![];
        }
        Abstecken::neu(self).plaetze(hand)
    }
    /// A stale marker cannot order a duplicate or send it to the house next door.
    pub fn anbau_klick(&mut self, p: Platz, weg: bool) -> bool {
        let Platz { haus, art, ort, dreh } = p;
        let Some(b) = self.bau(haus) else { return false };
        if !ort.iter().all(|v| v.is_finite()) || !dreh.is_finite() {
            return false;
        }
        if self.gefecht() || b.abriss || self.wird_abgerissen(haus) || !daneben(b.art).contains(&art) || b.ausgeblendet.contains(&art) || self.hat_daneben(haus, art) {
            return false;
        }
        if weg {
            let b = self.bau_mut(haus).unwrap();
            b.vorgemerkt.retain(|v| v.0 != art);
            b.ausgeblendet.push(art);
            return true;
        }
        if !self.erlaubt(art) {
            return false;
        }
        if !b.fertig() {
            if b.vorgemerkt.iter().any(|v| v.0 == art) {
                return false;
            }
            self.bau_mut(haus).unwrap().vorgemerkt.push((art, ort, dreh));
            return true;
        }
        self.pruefe(art, ort, dreh) == Ok(Some(haus)) && self.befehl(Befehl::Bau { art, ort, dreh }).is_ok()
    }
    pub(crate) fn vormerkungen_bauen(&mut self) {
        if !self.bauten.iter().any(|b| !b.vorgemerkt.is_empty() && b.fertig()) || self.gefecht() {
            return;
        }
        let mut bauen = vec![];
        for b in self.bauten.iter_mut().filter(|b| !b.vorgemerkt.is_empty() && b.fertig()) {
            bauen.extend(b.vorgemerkt.drain(..).map(|(art, ort, dreh)| Platz { haus: b.id, art, ort, dreh }));
        }
        for p in bauen {
            self.anbau_klick(p, false);
        }
    }
}

/// Only a private working copy ever contains a fictitious house. Reused across mouse movements.
pub struct Abstecken(Welt);
impl Abstecken {
    pub fn neu(welt: &Welt) -> Self {
        Self(welt.clone())
    }

    pub fn plaetze(&mut self, hand: Option<(Art, Ort, f32)>) -> Vec<Platz> {
        let w = &mut self.0;
        let vorher = w.bauten.len();
        let mut aus = vec![];
        let haeuser = if let Some((art, ort, dreh)) = hand {
            let Some(id) = w.bauten.last().and_then(|b| b.id.checked_add(1)) else { return vec![] };
            w.bauten.push(Bau { id, ort, dreh, fortschritt: 1., ..w.leer(art) });
            vec![id]
        } else {
            w.bauten.iter().filter(|b| !daneben(b.art).is_empty() && !b.abriss && !w.wird_abgerissen(b.id)).map(|b| b.id).collect()
        };
        // Include future trades in the preview, but never grant them to the player.
        w.kenner = true;
        w.rang = crate::wunsch::Rang::Stadt;
        for haus in haeuser {
            let Some(b) = w.bau_mut(haus) else { continue };
            let (haupt, alt) = (b.art, b.fortschritt);
            b.fortschritt = 1.;
            for &art in daneben(haupt) {
                if w.hat_daneben(haus, art) {
                    continue;
                }
                let b = w.bau(haus).unwrap();
                let fest = b.vorgemerkt.iter().find(|p| p.0 == art).map(|p| (p.1, p.2));
                let weg = b.ausgeblendet.contains(&art);
                // Even an invisible automatic site will take up space beside its sister.
                if weg && crate::folgt::eltern(art).is_none() {
                    continue;
                }
                let Some((ort, dreh)) = fest.or_else(|| w.bester_anbau(art, Some(haus))) else { continue };
                if fest.is_some() && w.grund_passt(art, ort, dreh) != Ok(Some(haus)) {
                    continue;
                }
                if !weg {
                    aus.push(Platz { haus, art, ort, dreh });
                }
                let Some(id) = w.bauten.last().and_then(|b| b.id.checked_add(1)) else { break };
                let selbst = fest.is_none() && w.kommt_von_allein(art);
                w.bauten.push(Bau { id, ort, dreh, an: Some(haus), selbst, ..w.leer(art) });
            }
            w.bau_mut(haus).unwrap().fortschritt = alt;
        }
        w.bauten.truncate(vorher);
        aus
    }
}
