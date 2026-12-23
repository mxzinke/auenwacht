//! Which buildings the household has heard of. This only guides the build
//! menu. The masons accept any order from the very first day.
use super::*;

/// Completed commissions, the building and the words that introduce it.
/// The kind asked for by the next commission is always among the known.
const STAGES: [(usize, Kind, &str); 32] = [
    (0, Kind::Woodcutter, ""),
    (0, Kind::Quarry, ""),
    (0, Kind::House, ""),
    (
        1,
        Kind::Fisher,
        "Der alte Fährmann kennt gute Plätze am Ufer. Gebt ihm ein paar Balken für einen Steg.",
    ),
    (
        2,
        Kind::Hunter,
        "Ein Jäger grüßt vom Waldrand. Er schießt gut, redet wenig und teilt sein Wildbret.",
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
        Kind::Barn,
        "Im Keller stapelt sich alles bis zur Decke. Ein Speicher schafft Platz, und die Katze zieht von selbst ein.",
    ),
    (
        7,
        Kind::Mason,
        "Bruchstein genügt für Mauern. Für alles, was höher hinaus soll, braucht es einen Steinmetz und seine Quader.",
    ),
    (
        8,
        Kind::Mine,
        "Im Fels schimmert es rötlich. Die Kinder sagen Drachenblut, der Steinmetz sagt Eisen.",
    ),
    (
        8,
        Kind::Tower,
        "Oben ist die Aussicht gut und der Pfeil fliegt weiter. Mehr verlangt kein Schütze.",
    ),
    (
        9,
        Kind::Kiln,
        "Der Köhler ist schwarz bis hinter die Ohren und bester Laune. Ohne seine Kohle schmilzt kein Erz.",
    ),
    (
        9,
        Kind::Sheepfold,
        "Ein Schäfer zieht mit seiner Herde vorbei und würde gern bleiben. Die Schafe hat er schon gefragt.",
    ),
    (
        10,
        Kind::Weaver,
        "Die Weberin sagt, ein warmer Rock spart im Winter einen halben Baum. Wolle braucht sie dazu, und Ruhe.",
    ),
    (
        10,
        Kind::Smelter,
        "Erz ist nur ein schwerer Stein. Erst die Schmelzhütte macht daraus Eisen, Kupfer oder gutes Silber.",
    ),
    (
        11,
        Kind::Smithy,
        "Ein Schmied sucht Arbeit. Er bringt den Hammer mit und seine schlechte Laune.",
    ),
    (
        11,
        Kind::Sawmill,
        "Der Säger teilt jeden Stamm in Bretter. An einem Bach hilft ihm das Wasser, sonst nur sein Schwager.",
    ),
    (
        12,
        Kind::Tannery,
        "Ein Gerber macht aus Häuten Sättel und Riemen. Er bittet um einen Platz am Wasser, die Nachbarn bitten um einen weit weg.",
    ),
    (
        12,
        Kind::Drill,
        "Die Wache hält den Spieß am falschen Ende. Ein Übungsplatz könnte helfen.",
    ),
    (
        12,
        Kind::Armoury,
        "Ein Waffenschmied bietet Hellebarden, Armbrüste und Schwerter. Rabatt gibt er keinen, er hat ja die Schwerter.",
    ),
    (
        12,
        Kind::Stable,
        "Ein Pferdehändler lobt seine Rösser. Eure Ritter würden gern standesgemäß sitzen.",
    ),
    (
        13,
        Kind::Church,
        "Die Gemeinde hat für eine Glocke gesammelt. Jetzt fehlen die Kirche darunter und ein Baumeister, der sie aufstellt.",
    ),
    (
        13,
        Kind::Powder,
        "Ein Mann mit versengten Augenbrauen möchte eine Pulvermühle bauen. Bitte nicht neben der Backstube.",
    ),
    (
        13,
        Kind::Hops,
        "Der Hopfen klettert schneller als jeder Lehrling. Im Herbst hängen die Stangen voll.",
    ),
    (
        13,
        Kind::Brewery,
        "Der Braumeister hat nur eine Frage: Wo ist das Korn? Gutes Wasser wäre ihm auch recht.",
    ),
    (
        13,
        Kind::Tavern,
        "Die Leute wollen abends irgendwo über Euch reden. Eine Schenke bringt gute Laune und Zapfgeld.",
    ),
    (
        14,
        Kind::Vineyard,
        "An einem Südhang würde Wein wachsen. Der Winzer hat dort schon einen Stuhl hingestellt.",
    ),
    (
        14,
        Kind::Press,
        "In der Kelter werden die Trauben getreten. Alle melden sich, und keiner hat die Füße gewaschen.",
    ),
    (
        14,
        Kind::Minster,
        "In den großen Städten baut man Münster. Es dauert Jahre, und danach redet man Jahrhunderte davon.",
    ),
];

/// From one round of introductions to the next.
const BREATHER: u32 = 75 * HZ;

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
        // Two new faces at a time, then a while to get to know them. Only
        // the trade the household waits for is let in at once.
        let wanted = GUIDE.get(self.chapter).copied();
        let mut room = if game.tick >= self.learned + BREATHER {
            2
        } else {
            0
        };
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
            if aloud && !stands && !text.is_empty() && wanted != Some(kind) {
                if room == 0 {
                    continue;
                }
                room -= 1;
                self.learned = game.tick;
            }
            self.known.push(kind);
            if aloud && !stands && !text.is_empty() {
                game.note(0, format!("{} · {text}", kind.plan_in(true).name), "build");
            }
        }
    }
}
