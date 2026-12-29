//! Every craft stays in the village once enough people have lived here together, and nothing but their number opens anything: no rank, no season,
//! no other house. What a village needs is open before it suffers for want of it. The two halves of a workshop open together.
use crate::{Art, Art::*, Welt};
use serde::{Deserialize, Serialize};

pub const STUFEN: [usize; 8] = [8, 12, 16, 20, 30, 40, 55, 80];

impl Art {
    pub fn ab_einwohnern(self) -> usize {
        match self {
            Wohnhaus | Forsthuette | Holzfaeller | Saege | Uferhaus | Fischer | Bauernhof | Acker | Weg => 8,
            Berghuette | Steinbruch | Lager | Foerster | Garten | Festplatz | Pranger => 12,
            // Whoever wants to fight, or to be safe, need not wait for bread.
            Burg | Wachturm | Mauer | Tor | Eckturm => 16,
            // Five families find room around the fire. Whoever is slow with houses stays at twenty for days, and shall have something to do.
            Muehle | Backstube | Marktplatz | Handwerkerhaus | Kapelle => 20,
            // The well before forty, for from then on people fall ill without it.
            Schmiede | Taverne | Braukeller | Hopfengarten | Brunnenhaus | Vorposten | Bergfried => 30,
            Salzerei | Keller | Karrenschuppen | Weide | Ochsenstall | Stollen | Palas | Weinberg | Kelter => 40,
            Gaestekammer | Gaestehaus | Glockenturm | Rundtuerme => 55,
            Marktkreuz | Stadtkirche | Stadtburg => 80,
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
    /// With how many people there is something new to build again.
    pub fn naechste_baustufe(&self) -> Option<usize> {
        let da = self.baustufe()?;
        STUFEN.into_iter().find(|&k| k > da)
    }
    pub fn bau_frei(&self, art: Art) -> bool {
        self.gruendung.as_ref().and_then(|g| g.ausbau.as_ref()).is_none_or(|a| a.stufe >= art.ab_einwohnern() || a.behalten.contains(&art))
    }
    /// Only a village from before the founding still waits for its rank. Everywhere else a rank is an honour and locks nothing.
    pub fn rang_reicht(&self, r: crate::wunsch::Rang) -> bool {
        self.baustufe().is_some() || self.rang >= r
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
