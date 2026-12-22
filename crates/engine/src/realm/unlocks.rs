//! Which buildings the household has heard of. This only guides the build
//! menu. The masons accept any order from the very first day.
use super::*;

/// Completed commissions, the building and the words that introduce it.
/// The kind asked for by the next commission is always among the known.
const STAGES: [(usize, Kind, &str); 14] = [
    (0, Kind::Woodcutter, ""),
    (0, Kind::Quarry, ""),
    (0, Kind::House, ""),
    (
        1,
        Kind::Fisher,
        "Der alte Fährmann kennt gute Plätze am Ufer. Gebt ihm ein paar Balken für einen Steg.",
    ),
    (
        3,
        Kind::Farm,
        "Die Familien wollen säen. Auf dunkler Erde steht das Korn am dichtesten.",
    ),
    (
        4,
        Kind::Mill,
        "Korn allein macht niemanden satt. Ein Müller wartet nur noch auf seine Flügel.",
    ),
    (
        5,
        Kind::Bakery,
        "Die Bäckerin hat den Sauerteig schon angesetzt. Nun braucht sie einen Ofen.",
    ),
    (
        6,
        Kind::Market,
        "Händler fragen nach einem Platz für ihre Stände. Auch Eure Träger sparen dort Weg.",
    ),
    (
        6,
        Kind::Gable,
        "Die Zimmerleute können jetzt Haus an Haus setzen, ganze Gassen in einem Zug.",
    ),
    (
        7,
        Kind::Mine,
        "Im Fels schimmert es rötlich. Die Kinder sagen Drachenblut, der Steinmetz sagt Eisen.",
    ),
    (
        7,
        Kind::Tower,
        "Oben ist die Aussicht gut und der Pfeil fliegt weiter. Mehr verlangt kein Schütze.",
    ),
    (
        8,
        Kind::Smithy,
        "Ein Schmied sucht Arbeit. Er bringt den Hammer mit und seine schlechte Laune.",
    ),
    (
        9,
        Kind::Stable,
        "Ein Pferdehändler lobt seine Rösser. Eure Ritter würden gern standesgemäß sitzen.",
    ),
    (
        9,
        Kind::Church,
        "Die Gemeinde hat für eine Glocke gesammelt. Jetzt fehlt die Kirche darunter.",
    ),
];

pub(super) fn catalog() -> serde_json::Value {
    let stage = |s: &(usize, Kind, &str)| json!({"kind":s.1,"chapter":s.0,"text":s.2});
    json!(STAGES.iter().map(stage).collect::<Vec<_>>())
}

impl Realm {
    pub(super) fn valid_known(&self) -> bool {
        self.known.len() <= STAGES.len()
            && self
                .known
                .iter()
                .enumerate()
                .all(|(i, k)| STAGES.iter().any(|s| s.1 == *k) && !self.known[..i].contains(k))
    }
    /// A chronicle from the years before titles and introductions.
    pub(crate) fn unfinished(&self) -> bool {
        self.known.is_empty() || self.standing.name.is_empty()
    }
    /// Commissions introduce new trades aloud. Whatever already stands in
    /// the village needs no introduction.
    pub(crate) fn learn(&mut self, game: &mut Game, aloud: bool) {
        if self.known.len() == STAGES.len() {
            return;
        }
        for (chapter, kind, text) in STAGES {
            if self.known.contains(&kind) {
                continue;
            }
            let stands = game.towns[0]
                .buildings
                .iter()
                .flatten()
                .any(|b| b.kind == kind);
            if !stands && self.chapter < chapter {
                continue;
            }
            self.known.push(kind);
            if aloud && !stands && !text.is_empty() {
                game.note(0, format!("{} · {text}", kind.plan().name), "build");
            }
        }
    }
}
