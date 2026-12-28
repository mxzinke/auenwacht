//! Every craft stays in the village once enough people have lived here together.
//! The two halves of a workshop open together. A castle still has its own site.
use crate::{Art, Art::*, Welt};
use serde::{Deserialize, Serialize};

pub const STUFEN: [usize; 8] = [8, 12, 16, 22, 30, 40, 55, 80];

impl Art {
    pub fn ab_einwohnern(self) -> usize {
        match self {
            Wohnhaus | Forsthuette | Holzfaeller | Saege | Uferhaus | Fischer | Bauernhof | Acker => 8,
            Berghuette | Steinbruch | Lager | Weg => 12,
            Burg | Wachturm | Bergfried | Palas | Rundtuerme | Stadtburg => 16,
            Muehle | Backstube | Foerster | Marktplatz | Pranger | Garten | Festplatz | Kapelle => 22,
            Schmiede | Taverne | Handwerkerhaus => 30,
            Mauer | Tor | Eckturm | Braukeller | Salzerei | Karrenschuppen => 40,
            Vorposten | Keller | Weide | Ochsenstall => 55,
            Stollen | Gaestekammer | Gaestehaus | Brunnenhaus | Glockenturm | Marktkreuz | Stadtkirche => 80,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Ausbau {
    stufe: usize,
    vorher: usize,
    seit: u64,
    /// What a particular old save had already been offered, even after a loss of people.
    behalten: Vec<Art>,
}
impl Ausbau {
    pub(crate) fn neu() -> Self {
        Self { stufe: 8, vorher: 8, ..Self::default() }
    }
}

impl Welt {
    pub fn baustufe(&self) -> Option<usize> {
        self.gruendung.as_ref()?.ausbau.as_ref().map(|a| a.stufe)
    }
    pub fn bau_frei(&self, art: Art) -> bool {
        self.gruendung.as_ref().and_then(|g| g.ausbau.as_ref()).is_none_or(|a| a.stufe >= art.ab_einwohnern() || a.behalten.contains(&art))
    }
    pub fn eben_frei(&self, art: Art) -> bool {
        self.gruendung
            .as_ref()
            .and_then(|g| g.ausbau.as_ref())
            .is_some_and(|a| self.takt.saturating_sub(a.seit) < 120 && a.vorher < art.ab_einwohnern() && art.ab_einwohnern() <= a.stufe && !a.behalten.contains(&art))
    }
    fn erreichte_stufe(&self) -> usize {
        let n = self.einwohner();
        STUFEN.into_iter().rev().find(|&k| n >= k).unwrap_or(8)
    }
    pub(crate) fn freischalten(&mut self) {
        let Some(alt) = self.baustufe() else { return };
        let neu = self.erreichte_stufe();
        if neu > alt
            && let Some(a) = self.gruendung.as_mut().and_then(|g| g.ausbau.as_mut())
        {
            (a.vorher, a.stufe, a.seit) = (alt, neu, self.takt);
        }
    }
    pub(crate) fn alte_baurechte(&mut self) {
        if self.gruendung.is_none() || self.baustufe().is_some() {
            return;
        }
        // Query the old rules before switching them off. The camp itself has the type Burg.
        let stufe = self.erreichte_stufe();
        let behalten = Art::ALLE
            .into_iter()
            .filter(|&art| art.ab_einwohnern() > stufe && (self.erlaubt(art) || self.bauten.iter().any(|b| !b.zeltlager && b.art == art) || self.burg_naechstes() == Some(art)))
            .collect();
        self.gruendung.as_mut().unwrap().ausbau = Some(Ausbau { stufe, vorher: stufe, seit: 0, behalten });
    }
}
