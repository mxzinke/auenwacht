//! How a store gets full again: who makes it, what brings it, what keeps it from arriving.
use super::*;
use regeln::winterlage::Ordnung;

/// Whether a house needs this good at its bench, and whether it makes it.
pub fn kette(b: &regeln::bauen::Bau, w: Ware) -> (bool, bool) {
    use Ware::*;
    if let Some((_, ein, aus)) = b.rezept() {
        let da = |l: &[(Ware, u16)]| l.iter().any(|x| x.0 == w);
        return (da(ein), da(aus));
    }
    match b.art.weise() {
        Weise::Ausschank => (w == Bier, false),
        Weise::Wache => (w == Waffen, false),
        _ => (false, b.macht(w)),
    }
}
/// Who makes a good, if we could build it.
pub(super) fn macher(w: Ware) -> Option<Art> {
    use Ware::*;
    Some(match w {
        Stamm | Brennholz => Art::Holzfaeller,
        Bretter => Art::Saege,
        Stein => Art::Steinbruch,
        Korn => Art::Acker,
        Mehl => Art::Muehle,
        Brot => Art::Backstube,
        Fisch => Art::Fischer,
        Salzfisch => Art::Salzerei,
        Bier => Art::Braukeller,
        Hopfen => Art::Hopfengarten,
        Wolle => Art::Weide,
        Eisen | Kohle => Art::Stollen,
        Werkzeug | Waffen => Art::Schmiede,
        Wein => Art::Kelter,
        Kohl | Salz | Tuch | Glas => return None,
    })
}
/// A whole wagon from the neighbours, when the chest can bear it.
pub(super) fn fuhre(welt: &Welt, w: Ware) -> Option<Rat> {
    let preis = welt.fuhrpreis(w).filter(|p| welt.fuhre_geht() && uebrig(welt) >= p + p / 2)?;
    let text = heute(
        welt,
        &["Bestellt beim Nachbarn einen Wagen voll {w} für {n} Taler, dann ist er übermorgen da.", "Sollen wir beim Nachbarn für {n} Taler einen ganzen Wagen voll {w} bestellen?"],
    )
    .replace("{w}", w.name())
    .replace("{n}", &preis.to_string());
    Some(Rat { text, warum: warenbild(w), was: ("knopf", "karre".into()), art: None, tu: Wunsch::Tu(Befehl::Fuhre(w)), eilt: false })
}
pub fn huette_bei(welt: &Welt, ader: regeln::Ort) -> bool {
    welt.bauten.iter().any(|b| b.art == Art::Berghuette && b.fertig() && regeln::abstand(b.ort, ader) < 40.)
}
/// The mine is worked out: on to the next vein we know of on our land.
pub(super) fn neue_ader(welt: &Welt, w: Ware) -> Option<Rat> {
    let stollen = || welt.bauten.iter().filter(|b| b.art == Art::Stollen && !b.abriss());
    let leer = stollen().find(|b| welt.lage(b.id) == Lage::Leer)?;
    if stollen().any(|b| !b.fertig() || b.schatz == Some(w) && welt.lage(b.id) != Lage::Leer) || leer.schatz.is_some_and(|s| s != w) && stollen().any(|b| b.schatz == Some(w)) {
        return None;
    }
    let (i, a) = welt
        .adern
        .iter()
        .enumerate()
        .filter(|(_, a)| a.menge > 0 && a.was == w && welt.land.gebiete[welt.land.gebiet(a.ort)].eigen)
        .min_by(|a, b| regeln::abstand(a.1.ort, leer.ort).total_cmp(&regeln::abstand(b.1.ort, leer.ort)))?;
    let text = heute(welt, &["Hier gibt’s nichts mehr zu holen, ich zeig Euch die nächste Ader.", "Schaut Euch die nächste Ader an, hier gibt’s nichts mehr zu holen."]);
    // A hut has to stand near it first.
    let art = if huette_bei(welt, a.ort) { Art::Stollen } else { Art::Berghuette };
    Some(Rat { text, warum: warenbild(w), was: hausbild(art), art: None, tu: Wunsch::Wahl(Wahl::Ader(i)), eilt: false })
}
/// The first step out of a shortage: hands, a halted bench, a missing workshop.
/// Nothing if help is on its way already. What nobody here makes the dealers bring by themselves.
pub fn abhilfe(welt: &Welt, w: Ware, tief: u8) -> Option<Rat> {
    let da = |l: Lage| welt.bauten.iter().find(|b| b.fertig() && kette(b, w).1 && std::mem::discriminant(&welt.lage(b.id)) == std::mem::discriminant(&l));
    let rat = |text: String, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: warenbild(w), was, art: None, tu, eilt: false });
    if let Some(b) = da(Lage::KeineHand) {
        let t = texte::haus(
            &heute(
                welt,
                &[
                    "Klickt bei „{n}“ auf den freien Platz, damit dort jemand die Arbeit aufnimmt.",
                    "Klickt {bei} auf den freien Platz und teilt jemanden ein.",
                    "Teilt Ihr {bei} jemanden ein, geht dort die Arbeit weiter.",
                ],
            ),
            b.art,
        );
        return rat(t, ("lage", "keinehand".into()), Wunsch::Wahl(Wahl::Bau(b.id)));
    }
    if let Some(b) = da(Lage::Steht) {
        let t = texte::haus(
            &heute(
                welt,
                &[
                    "Wollt Ihr {den} nach der Pause wieder in Betrieb nehmen?",
                    "Nehmt {den} wieder in Betrieb, dann geht die Arbeit weiter.",
                    "Sollen die Leute {bei} wieder an die Arbeit gehen?",
                ],
            ),
            b.art,
        );
        return rat(t, ("lage", "arbeitet".into()), Wunsch::Tu(Befehl::Betrieb(b.id, Betrieb::Bedarf)));
    }
    if let Some(r) = neue_ader(welt, w) {
        return Some(r);
    }
    let schafft = da(Lage::Arbeitet).or(da(Lage::Feierabend)).is_some();
    if welt.bestellt[w as usize] > 0 || schafft {
        return None;
    }
    // A bench that waits: look for what it waits for.
    let wartet = welt.bauten.iter().filter(|b| b.fertig() && kette(b, w).1).find_map(|b| if let Lage::Fehlt(x) = welt.lage(b.id) { Some(x) } else { None });
    if let Some(r) = wartet.filter(|&x| tief > 0 && x != w && w != Ware::Waffen).and_then(|x| abhilfe(welt, x, tief - 1)) {
        return Some(r);
    }
    // Goods for the guard cannot wait until a smithy stands.
    if let Some(r) = macher(w).filter(|_| w != Ware::Waffen).and_then(|a| schritt(welt, a)) {
        return Some(Rat { warum: warenbild(w), ..r });
    }
    None
}
/// Whoever cannot get up is helped by the monastery, and sooner than by any dealer.
pub(super) fn kloster(welt: &Welt) -> Option<Rat> {
    let wann = ["Um sieben", "Morgen früh", "Übermorgen früh"][(welt.brueder_kommen()?.saturating_sub(welt.tag()) as usize).min(2)];
    let ort = welt.dorf().find(|m| m.tot().is_none() && m.krank())?.ort;
    let text =
        heute(welt, &["{wann} kommen zwei Brüder aus dem Kloster und packen mit an.", "{wann} helfen uns zwei Brüder aus dem Kloster bei der Arbeit."]).replace("{wann}", wann);
    Some(Rat { text, warum: ("grund", "krank".into()), was: ("knopf", "suche".into()), art: None, tu: Wunsch::Hin(ort), eilt: true })
}
/// Firewood for tonight rather than for next week: a free axe, a wagon from the neighbours, the monastery.
pub(super) fn holz_her(welt: &Welt) -> Option<Rat> {
    // By a cold stove nobody waits for a hut either, as long as there is any other way.
    abhilfe(welt, Ware::Brennholz, 0)
        .filter(|r| r.art.is_none())
        .or_else(|| winterholz(welt).filter(|r| r.art.is_none()))
        .or_else(|| fuhre(welt, Ware::Brennholz))
        .or_else(|| abhilfe(welt, Ware::Brennholz, 0))
        .or_else(|| kloster(welt))
        .or_else(|| winterholz(welt))
}
/// Food for more mouths: whoever makes it already gets company as long as there is room.
/// With empty pots nobody waits for a hut: first what the dealer lends or the neighbours bring.
pub(super) fn essen_her(welt: &Welt) -> Option<Rat> {
    if let Some(h) = welt.haendler.iter().find(|h| welt.leiht(h)) {
        let (n, dann) = welt.leihe(h);
        return Some(Rat {
            text: format!("{} leiht uns {n} und will zum Jahrmarkt {dann} Körbe Kohl zurück.", h.gast.name(), n = texte::stueck(n as u32, Ware::Kohl)),
            warum: warenbild(Ware::Kohl),
            was: ("gesicht", texte::gastbild(h.gast).into()),
            art: None,
            tu: Wunsch::Tu(Befehl::Leihen(h.id)),
            eilt: true,
        });
    }
    let leer = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum::<u32>() * 4 < welt.einwohner() as u32;
    let zahl = |a: Art| welt.bauten.iter().filter(|b| b.art == a).count();
    let ganz = welt.haushalte.len();
    let selbst = |auch_bau: bool| [Ware::Fisch, Ware::Brot].into_iter().find_map(|w| abhilfe(welt, w, 2).filter(|r| auch_bau || r.art.is_none()));
    selbst(!leer)
        .or_else(|| fuhre(welt, Ware::Kohl).filter(|_| leer))
        .or_else(|| selbst(true))
        .or_else(|| {
            let a = [(Art::Fischer, 5), (Art::Acker, 6)]
                .into_iter()
                .find(|&(a, je)| welt.eingefuehrt(a) && zahl(a) > 0 && zahl(a) * je < ganz && hat_platz(welt, a) && welt.bauten.iter().all(|b| b.art != a || b.fertig()))?
                .0;
            let wer = if a == Art::Fischer { "Baut noch einen Fischer" } else { "Legt einen weiteren Acker an" };
            Some(Rat { text: format!("{wer}, sonst bekommen wir unsere {ganz} Familien kaum satt."), ..neubau(a, false) })
        })
        .or_else(|| kloster(welt))
        .or_else(|| fuhre(welt, Ware::Kohl))
}
/// The axes are busy and still the sites wait, while others stand about: one more woodcutter.
pub(super) fn mehr_holz(welt: &Welt) -> Option<Rat> {
    // A saw without a trunk is the same want: a roof waits for its boards, and the boards for the axe.
    let fehlt = welt.am_bau_fehlt(Ware::Stamm) + welt.am_bau_fehlt(Ware::Bretter).saturating_sub(welt.bestand(Ware::Bretter) as u16).div_ceil(3);
    let frei = welt.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
    let huetten = welt.bauten.iter().filter(|b| b.art == Art::Holzfaeller).count();
    let besetzt = welt.bauten.iter().filter(|b| b.art == Art::Holzfaeller).all(|b| b.fertig() && !matches!(welt.lage(b.id), Lage::KeineHand | Lage::Steht | Lage::KeinBaum));
    // One hut on the way is enough of an answer.
    let kommt = welt.bauten.iter().any(|b| b.art == Art::Forsthuette && !b.fertig());
    if kommt || fehlt < 2 || welt.bestand(Ware::Stamm) > 2 || frei < 5 || huetten == 0 || !besetzt || huetten > welt.einwohner() as usize / 16 {
        return None;
    }
    let text = heute(
        welt,
        &[
            "Baut noch einen Holzfäller. Uns fehlen rund {k} Stämme, und {f} Leute hätten wir frei.",
            "Mit einem weiteren Holzfäller hätten wir die rund {k} Stämme für die Baustellen schneller beisammen.",
        ],
    )
    .replace("{f}", &frei.to_string())
    .replace("{k}", &fehlt.to_string());
    let art = if hat_platz(welt, Art::Holzfaeller) { Art::Holzfaeller } else { Art::Forsthuette };
    Some(Rat { text, warum: warenbild(Ware::Stamm), ..neubau(art, false) })
}
/// So near a store with room helps, sooner or later somebody carries it over.
const NEBENAN: f32 = 32.;
fn zum_lager(welt: &Welt, b: &Bau) -> f32 {
    welt.bauten.iter().filter(|l| l.art.lager() && l.fertig() && l.frei() >= 8).map(|l| regeln::abstand(l.ort, b.ort)).fold(f32::MAX, f32::min)
}
/// The bench that has stood still longest because nobody carries its goods away, and has no store with room beside it.
pub fn ueberlauf(welt: &Welt) -> Option<&Bau> {
    use Art::*;
    let voll = |b: &&Bau| b.ruhe > 300. && b.fertig() && !b.abriss() && !matches!(b.art, Lager | Burg | Wachturm | Karrenschuppen | Ochsenstall) && welt.lage(b.id) == Lage::Voll;
    welt.bauten.iter().filter(voll).filter(|b| zum_lager(welt, b) > NEBENAN).max_by(|a, b| a.ruhe.total_cmp(&b.ruhe))
}
/// A bench drowns in its own goods because nobody carries them away: a cart, whoever pulls it, or a store beside it.
pub(super) fn stau(welt: &Welt) -> Option<Rat> {
    use Art::*;
    let b = ueberlauf(welt)?;
    let m = zum_lager(welt, b).min(200.);
    let rat =
        |worte: &[&str], r: Rat| Some(Rat { text: texte::haus(&heute(welt, worte), b.art).replace("{m}", &format!("{:.0}", (m / 5.).round() * 5.)), warum: hausbild(b.art), ..r });
    let schuppen: Vec<_> = welt.bauten.iter().filter(|b| b.art == Karrenschuppen).collect();
    if m > 40. {
        if let Some(r) = schritt(welt, Karrenschuppen) {
            return rat(
                &[
                    "{Der} ist voll, und bis zum Lager sind’s rund {m} Meter. Baut uns einen Karrenschuppen.",
                    "Von „{n}“ bis zum Lager ist’s ein weiter Weg. Baut Ihr uns einen Karrenschuppen?",
                ],
                r,
            );
        }
        if let Some(k) = schuppen.iter().find(|k| k.fertig() && welt.lage(k.id) == Lage::KeineHand) {
            return rat(
                &["{Der} ist voll. Teilt bitte jemanden im Karrenschuppen ein."],
                Rat { was: ("lage", "keinehand".into()), art: None, tu: Wunsch::Wahl(Wahl::Bau(k.id)), ..neubau(Karrenschuppen, false) },
            );
        }
    }
    // One on the way is enough of an answer.
    if schuppen.iter().any(|b| !b.fertig()) || welt.bauten.iter().any(|b| b.art == Lager && !b.fertig()) || !welt.eingefuehrt(Lager) || !hat_platz(welt, Lager) {
        return None;
    }
    rat(&["{Der} ist voll. Baut Ihr uns ein Lager gleich in der Nähe?", "{Bei} ist alles voll. Wie wär’s mit einem Lager gleich nebenan?"], neubau(Lager, false))
}
/// What saves the most firewood in this very village, if anything does.
fn ofenrat(welt: &Welt) -> Option<&'static str> {
    let (o, jetzt) = (welt.winterordnung(), welt.winteraussicht().holz);
    let mehr = |o: Ordnung| welt.winteraussicht_bei(o).holz - jetzt;
    let (nah, kuehl) = (mehr(Ordnung { zusammen: true, ..o }), mehr(Ordnung { kinder_zuerst: true, ..o }));
    if welt.jahreszeit() != 3 || nah.max(kuehl) < 0.1 {
        None
    } else if nah >= kuehl {
        Some("Das Holz reicht nicht bis zum Frühling. Sollen die Nachbarn des Abends zusammenrücken und sich einen Ofen teilen?")
    } else {
        Some("Das Holz reicht nicht bis zum Frühling. Sollen alle ohne kleine Kinder etwas sparsamer heizen?")
    }
}
/// Wood for the winter, while there is still time to split it.
pub(super) fn winterholz(welt: &Welt) -> Option<Rat> {
    use regeln::not::Vorsorge::*;
    let rat = |text: &str, was: Zeichen, tu: Wunsch| Some(Rat { text: text.into(), warum: warenbild(Ware::Brennholz), was, art: None, tu, eilt: false });
    match welt.vorsorge()? {
        Hand(b) => rat("Schickt jemanden zum Holzfäller, da ist eine Axt frei.", ("lage", "keinehand".into()), Wunsch::Wahl(Wahl::Bau(b))),
        Weiter(b) => rat("Lasst den Holzfäller bitte wieder an die Arbeit gehen.", ("lage", "arbeitet".into()), Wunsch::Tu(Befehl::Betrieb(b, Betrieb::Bedarf))),
        Wald(b) => {
            rat("Weist dem Holzfäller ein neues Stück Wald zu, damit wir wieder Holz bekommen.", ("lage", "keinbaum".into()), Wunsch::Tu(Befehl::Revier(b, welt.anderer_wald(b)?)))
        }
        Zuerst(b) => rat("Lasst zuerst die Hütte fertigbauen, damit wir Holz schlagen können.", hausbild(welt.bau(b)?.art), Wunsch::Tu(Befehl::Zuerst(b))),
        // In deep winter no hut helps any more, but there may be something the lord can order tonight.
        _ if let Some(text) = ofenrat(welt) => rat(text, ("grund", "warm".into()), Wunsch::Blatt(Some(Blatt::Winter))),
        Huette if !hat_platz(welt, Art::Holzfaeller) => {
            Some(Rat { text: texte::kein_anbau(Art::Holzfaeller, Art::Forsthuette), warum: warenbild(Ware::Brennholz), ..neubau(Art::Forsthuette, false) })
        }
        Huette => Some(Rat { text: "Baut noch einen Holzfäller, uns fehlt Brennholz für die Öfen.".into(), ..neubau(Art::Holzfaeller, false) }),
    }
}
