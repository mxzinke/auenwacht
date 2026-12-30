//! The order in which he thinks of things: what hurts first, what is missing next, what would be nice last.
use super::*;

/// The chest is empty: what is kept from the dealers although plenty of it lies about goes free again, else it is a matter of the tax.
/// Where people pay more than enough already he says nothing.
pub(super) fn geld(welt: &Welt) -> Option<Rat> {
    use regeln::markt::Gast::*;
    let genug = 10 + 2 * welt.haushalte.len() as u32;
    let will = |w: Ware| [Kraemer, Salzfuhrmann, Tuchhaendlerin, Kornhaendler].iter().any(|g| g.will().contains(&w));
    let liegt = |w: &Ware| welt.steuer.gesperrt[*w as usize] && will(*w) && welt.bestand(*w) > genug && welt.uebersaettigt(*w) == 0;
    if let Some(w) = Ware::ALLE.into_iter().filter(liegt).max_by_key(|&w| welt.bestand(w) as i32 * w.wert()) {
        let text = heute(
            welt,
            &[
                "Die Truhe wird leer, und bei uns liegt noch so viel „{w}“ herum. Wollt Ihr den Verkauf wieder erlauben?",
                "Dürfen wir wieder „{w}“ verkaufen? Davon haben wir reichlich, und in der Truhe fehlen die Taler.",
            ],
        )
        .replace("{w}", w.name());
        return Some(Rat { text, warum: ("ware", "taler".into()), was: warenbild(w), art: None, tu: Wunsch::Tu(Befehl::Sperre(w, false)), eilt: false });
    }
    if welt.steuer.satz >= MUTET_ZU {
        return None;
    }
    let text = heute(
        welt,
        &[
            "Wollen wir nachsehen, wie viel Steuer die Leute geben? In der Truhe liegt nicht mehr viel.",
            "Schaut bitte nach der Steuer, uns gehen die Taler aus.",
            "Vielleicht sollten die Leute ein wenig mehr Steuer geben, unsere Truhe ist bald leer.",
        ],
    );
    Some(Rat { text: text.into(), warum: ("ware", "taler".into()), was: ("grund", "steuer".into()), art: None, tu: Wunsch::Blatt(Some(Blatt::Truhe)), eilt: false })
}
/// Up to this rate he thinks people can bear a little more.
const MUTET_ZU: u8 = 15;
/// More goes out than comes in.
fn zahlen_drauf(welt: &Welt) -> bool {
    welt.kassentage() >= regeln::kalender::RUNDE as i32 && welt.woche().iter().sum::<i32>() < 0
}
fn rotes_buch(welt: &Welt) -> Option<Rat> {
    let r = geld(welt).filter(|_| welt.zahlt_sold() && zahlen_drauf(welt))?;
    Some(Rat { text: dazu("Wir geben mehr aus, als wir einnehmen.", &r), ..r })
}
/// Children alone, the dead, the sick and ovens gone cold beside a full store go before everything else.
pub(super) fn not_zuerst(welt: &Welt) -> Option<Rat> {
    let rat = |text: String, warum: &'static str, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: ("grund", warum.into()), was, art: None, tu, eilt: true });
    let suche = || ("knopf", "suche".to_string());
    if welt.nur_kinder_da() {
        let (text, ort) = match welt.muhme.as_ref().and_then(|a| welt.wer(a.mensch)) {
            Some(m) if welt.muhme.as_ref().is_some_and(|a| a.gehen) => (format!("{} geht mit den Kindern fort. Winken wir ihnen zum Abschied.", m.name), m.ort),
            Some(m) => (format!("{} ist auf dem Weg, um die Kinder abzuholen. Ich warte hier bei ihnen.", m.name), m.ort),
            None => ("Nur die Kinder sind noch hier. Ich bleib bei ihnen, bis ihre Tante sie abholt.".into(), welt.dorf().find(|m| m.tot().is_none())?.ort),
        };
        return rat(text, "wort", suche(), Wunsch::Hin(ort));
    }
    if let Some(h) = welt.haushalte.iter().find(|h| h.koffer() && h.hat_genug()) {
        let text = format!("Familie {} ist schon lange unzufrieden. Nun hat sie gepackt und will fort. Schaut Ihr nach, was ihr fehlt?", h.name);
        let tu = h.haus.map_or(Wunsch::Familien(false), |id| Wunsch::Wahl(Wahl::Bau(id)));
        return rat(text, "koffer", if h.haus.is_some() { hausbild(Art::Wohnhaus) } else { ("knopf", "leute".into()) }, tu);
    }
    // Fed, warm and on their way all the same: they do not know whether anybody is at home.
    if let Some(h) = welt.haushalte.iter().find(|h| h.koffer()).filter(|h| welt.verlassen() && h.hunger().max(h.kalt()) < 1.) {
        let text = heute(
            welt,
            &[
                "Seit {t} Tagen warten die Leute auf einen Auftrag von Euch. Gebt ihnen wieder Arbeit, sonst zieht Familie {f} fort.",
                "Familie {f} will nach {t} Tagen ohne Auftrag fort. Gebt den Leuten bitte wieder Arbeit.",
            ],
        )
        .replace("{f}", &h.name)
        .replace("{t}", &welt.allein().to_string());
        return rat(text, "groll", ("knopf", "wunsch".into()), Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)));
    }
    // Only who has been lying for a while, and nobody is on the way.
    let mut liegt = welt.dorf().filter(|m| m.tot().is_some_and(|t| t > 60.) && !m.fort && !welt.tragen.iter().any(|t| t.wen == Some(m.id)));
    let toter = liegt.next().filter(|_| !welt.alarm());
    let traeger = welt.dorf().filter(|m| m.tauglich()).count();
    if let Some(m) = toter {
        let n = 1 + liegt.count();
        if traeger >= 2 {
            let text = if n == 1 && m.drin.is_some() {
                format!("{} ist daheim gestorben. Die Arbeit ruht, wir nehmen gleich Abschied.", m.name)
            } else if n == 1 {
                format!("{} ist gestorben. Die Arbeit ruht, bis wir Abschied genommen haben.", m.name)
            } else {
                format!("Wir müssen {n} Tote begraben. So lange ruht die Arbeit.")
            };
            return rat(text, "trauer", suche(), Wunsch::Hin(m.ort));
        }
    }
    // Nobody can get up any more: telling them to work helps nobody.
    let gross = || welt.dorf().filter(|m| m.tot().is_none() && m.wer != regeln::Wer::Kind);
    if gross().next().is_some() && gross().all(|m| m.krank() || m.wund() > 0) {
        // Whatever runs out sooner is ordered first: with cabbage for a week and cold ovens nobody buys cabbage.
        let mut fehlt = [(Ware::Kohl, welt.essen_reicht() < 4.), (Ware::Brennholz, welt.feuer_reicht() < 4.)];
        if welt.holz_vor_essen() {
            fehlt.reverse();
        }
        if let Some(r) = fehlt.into_iter().filter(|x| x.1).find_map(|x| fuhre(welt, x.0)) {
            return rat(format!("Alle Erwachsenen sind krank oder verletzt. {}", r.text), "krank", r.was, r.tu);
        }
        if welt.zu_helfen().is_none()
            && let Some(r) = kloster(welt)
        {
            return Some(r);
        }
    }
    // Nothing the player could do about it, but nobody lies there unseen.
    let m = toter.filter(|_| traeger < 2)?;
    let text = if welt.beistand.is_empty() {
        "Für die Beerdigung fehlen uns Träger. Vielleicht helfen uns die Brüder vom Kloster."
    } else {
        "Für die Beerdigung fehlen noch Träger. Die Brüder vom Kloster sind schon da."
    };
    rat(text.into(), "trauer", suche(), Wunsch::Hin(m.ort))
}
/// A cold oven beside a full store: somebody is sent there anyway, he only tells of it.
fn hilfe_geht(welt: &Welt) -> Option<Rat> {
    let h = welt.zu_helfen().and_then(|h| welt.haushalt(h))?;
    let text = if welt.liegt_danieder(h.id) {
        heute(
            welt,
            &[
                "Bei Familie {n} kann keiner mehr Vorräte holen. Gleich bringt jemand Holz und Essen hinüber.",
                "Bei Familie {n} liegen alle im Bett. Holz und Suppe sind unterwegs.",
            ],
        )
    } else if h.kalt() >= h.hunger() {
        heute(welt, &["Bei Familie {n} ist es kalt. Es bringt gleich jemand Holz.", "Bei Familie {n} wird es kalt. Das Holz ist schon unterwegs."])
    } else {
        heute(welt, &["Bei Familie {n} reicht das Essen nicht. Es bringt gleich jemand etwas hinüber."])
    };
    let ort = h.haus.and_then(|id| welt.bau(id)).unwrap_or(&welt.bauten[0]).tuer();
    Some(Rat {
        text: text.replace("{n}", &h.name),
        warum: ("grund", if h.kalt() >= h.hunger() { "eiszapfen" } else { "hunger" }.into()),
        was: ("knopf", "suche".into()),
        art: None,
        tu: Wunsch::Hin(ort),
        eilt: false,
    })
}
/// What followed its house by itself has a place now. Whoever wants it elsewhere can still say so.
fn von_allein(welt: &Welt) -> Option<Rat> {
    let b = welt.bauten.iter().find(|b| b.weicht())?;
    Some(Rat { text: texte::kommt_dazu(b.art).into(), warum: wofuer(b.art), was: hausbild(b.art), art: None, tu: Wunsch::Wahl(Wahl::Bau(b.id)), eilt: false })
}
pub(super) fn naechster(welt: &Welt) -> Rat {
    dringend(welt)
        .or_else(|| hilfe_geht(welt).filter(|r| !satt(r)))
        .or_else(|| super::handgriff::handgriff(welt, true).filter(|r| !satt(r)))
        .or_else(|| unmut(welt).filter(|r| !satt(r)))
        .or_else(|| zu_tun(welt))
        .unwrap_or_else(|| zum_rang(welt))
}
/// The strongest grievance first. Offer a tool only if the player can already use it.
fn unmut(welt: &Welt) -> Option<Rat> {
    use regeln::welt::Grund::*;
    if welt.beliebtheit() >= 45. {
        return None;
    }
    let (grund, _) = welt.beliebt_weil().into_iter().find(|g| g.1 < 0.)?;
    let text = match grund {
        Steuer => "Die Leute stöhnen unter der Steuer. Wollt Ihr sie ein wenig senken?",
        Matsch => "Die Leute schimpfen über den Schlamm vor der Tür. Legt Ihr uns einen Weg an?",
        KeinDach => "Wer noch kein eigenes Dach hat, wird langsam ungeduldig. Baut Ihr uns ein Wohnhaus?",
        KeinBier => "Die Leute fragen mich schon, wann es nach der Arbeit wieder ein Bier gibt.",
        Hunger => "Die Leute haben zu wenig zu essen. Schaut bitte nach, wer hungert.",
        Kalt => "In den Stuben ist es kalt. Schaut bitte nach, wer friert.",
        Eintoenig => "Die Leute mögen nicht jeden Tag dasselbe essen.",
        KeinSold => "Die Wachen warten auf ihren Sold. Sie fragen mich schon, wann Ihr sie bezahlt.",
        KeinTuch => "Die Leute zeigen mir die Löcher in ihren Röcken. Sie brauchen neues Tuch.",
        Wortbruch => "Die Leute haben sich auf Euer Wort verlassen. Nun sind sie enttäuscht.",
        Abgewiesen => "Die Leute nehmen es Euch übel, dass Ihr sie mit ihrer Bitte weggeschickt habt.",
        Trauer => "Die Familien trauern noch um ihre Toten.",
        Angst => "Die Leute haben Angst vor den Räubern.",
        Zank => "Die Leute streiten sich mit ihren Nachbarn. Das macht mir Sorgen.",
        Groll => "Einige im Dorf nehmen Euch noch etwas übel. Schaut Ihr nach, wer es ist?",
        Allein => "Die Leute warten schon lange darauf, dass Ihr ihnen wieder Arbeit gebt.",
        _ => return None,
    };
    let mut r = Rat {
        text: text.into(),
        warum: ("grund", crate::tafel::grund(grund)),
        was: ("knopf", "leute".into()),
        art: None,
        tu: Wunsch::Familien(matches!(grund, Hunger | Kalt)),
        eilt: false,
    };
    let bau = match grund {
        Steuer => {
            r.was = ("grund", "steuer".into());
            r.tu = Wunsch::Blatt(Some(Blatt::Truhe));
            None
        }
        Matsch => Some(Art::Weg),
        KeinDach => Some(Art::Wohnhaus),
        KeinBier if !welt.bauten.iter().any(|b| b.art == Art::Taverne) => Some(Art::Taverne),
        _ => None,
    };
    if let Some(a) = bau.filter(|&a| welt.eingefuehrt(a)) {
        r.was = if a == Art::Weg { ("bau", "kiesweg".into()) } else { hausbild(a) };
        r.art = Some(a);
        r.tu = baue(a);
    }
    Some(r)
}
/// Empty plates now, or the day after tomorrow.
fn hungert(welt: &Welt) -> Option<Rat> {
    let ganz = welt.haushalte.len() as u32;
    let essen: u32 = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum();
    let hungrig = welt.haushalte.iter().filter(|h| h.hunger() > 0.).count();
    if hungrig > 0 && essen < 2 * ganz {
        if let Some(r) = essen_her(welt) {
            let text = if hungrig == 1 {
                heute(welt, &["Eine Familie hungert.", "Eine Familie wird nicht satt."])
            } else {
                heute(welt, &["Bei {h} Familien reicht das Essen nicht.", "{h} Familien hungern.", "{h} Familien werden nicht satt."]).replace("{h}", &hungrig.to_string())
            };
            let r = Rat { text: dazu(&text, &r), warum: ("grund", "hunger".into()), eilt: true, ..r };
            if !satt(&r) {
                return Some(r);
            }
        }
    }
    // The last supper but one is the time to speak up, not the first without.
    if hungrig == 0 && essen * 2 < welt.einwohner() as u32 {
        if let Some(r) = essen_her(welt) {
            let text = heute(welt, &["Das Essen wird uns knapp, Herrschaft.", "Wir haben kaum noch was zu essen.", "Wir haben bald nichts mehr zu essen."]);
            let r = Rat { text: dazu(&text, &r), warum: ("grund", "hunger".into()), eilt: essen * 4 < welt.einwohner() as u32, ..r };
            if !satt(&r) {
                return Some(r);
            }
        }
    }
    None
}
/// Cold ovens, and nothing in store to light them with.
fn friert(welt: &Welt) -> Option<Rat> {
    let ganz = welt.haushalte.len() as u32;
    if welt.haushalte.iter().any(|h| h.kalt() > 0.3) && welt.bestand(Ware::Brennholz) < ganz {
        if let Some(r) = holz_her(welt) {
            let r = Rat {
                text: dazu(
                    &heute(
                        welt,
                        &[
                            "Die Leute frieren, und das Brennholz geht zur Neige.",
                            "In den Stuben ist’s kalt, und uns geht das Brennholz aus.",
                            "Wir haben zu wenig Holz, um die Stuben warm zu bekommen.",
                        ],
                    ),
                    &r,
                ),
                warum: ("grund", "kalt".into()),
                eilt: true,
                ..r
            };
            if !satt(&r) {
                return Some(r);
            }
        }
    }
    None
}
/// What hurts now or before the week is over: hunger, cold, a feud, empty hands on the tower, an empty purse.
fn dringend(welt: &Welt) -> Option<Rat> {
    // Whatever ends sooner hurts first, and the purse is there only once.
    let zwei: [fn(&Welt) -> Option<Rat>; 2] = if welt.holz_vor_essen() { [friert, hungert] } else { [hungert, friert] };
    if let Some(r) = zwei.into_iter().find_map(|f| f(welt)) {
        return Some(r);
    }
    // The winter announces itself, unlike the robbers.
    if let Some(r) = winterholz(welt) {
        // The other knee knows nothing about wood.
        let hart: &[&str] =
            &["Uns fehlt noch Brennholz für den strengen Winter.", "Für solch einen Winter reicht unser Brennholz kaum.", "Der Winter wird streng, und uns fehlt Holz zum Heizen."];
        let text = if welt.strenger_winter() { heute(welt, hart) } else { String::new() };
        let text = if !text.is_empty() {
            text
        } else {
            heute(welt, &["Für den Winter brauchen wir noch mehr Brennholz.", "Herrschaft, das Brennholz geht uns zur Neige.", "Wir brauchen mehr Holz zum Heizen."])
        };
        let r = Rat { text: dazu(&text, &r), warum: ("grund", "kalt".into()), eilt: welt.jahreszeit() >= 2, ..r };
        if !satt(&r) {
            return Some(r);
        }
    }
    if let Some(r) = fehde(welt).or_else(|| sold(welt).filter(|r| !satt(r))) {
        return Some(r);
    }
    // Before the first robber comes, not after the eleventh.
    let leer = welt.bauten.iter().any(|b| b.art == Art::Wachturm && welt.unbewaffnet(b) > 0);
    // The dealer brings them by himself, if only the chest can pay for them.
    let arm = welt.bestellt[Ware::Waffen as usize] > 0 && welt.taler - welt.steuer.ruecklage < welt.bestellpreis(Ware::Waffen);
    if let Some(r) = geld(welt).filter(|_| leer && arm) {
        let r = Rat { text: dazu("Für neue Spieße haben wir zu wenig Taler.", &r), eilt: leer, ..r };
        if !satt(&r) {
            return Some(r);
        }
    }
    if let Some(r) = abhilfe(welt, Ware::Waffen, 1).filter(|_| leer && welt.spiesse_fehlen() > 0) {
        let r = Rat { text: dazu("Der Turmwache fehlen Spieße.", &r), eilt: leer, ..r };
        if !satt(&r) {
            return Some(r);
        }
    }
    let markt = welt.bauten.iter().any(|b| b.art == Art::Marktplatz && b.fertig());
    if let Some(r) = geld(welt).filter(|_| markt && welt.taler < welt.steuer.ruecklage && zahlen_drauf(welt)).filter(|r| !satt(r)) {
        return Some(r);
    }
    // For a minute or two the lake is the news of the day.
    let see = |worte: &[&str]| Rat { text: heute(welt, worte), warum: ("zeit", "winter".into()), was: ("lage", "genug".into()), art: None, tu: Wunsch::Rat, eilt: false };
    if (regeln::eis::TRAEGT..regeln::eis::TRAEGT + 0.7).contains(&welt.eis.dick) && welt.eis.tau <= 0. {
        let r = see(&["Das Eis auf dem See ist dick genug. Ihr könnt zu Fuß hinüber.", "Das Eis auf dem See trägt, Herrschaft."]);
        if !satt(&r) {
            return Some(r);
        }
    }
    if (0.12..0.18).contains(&welt.eis.tau) {
        let r = see(&["Kommt bitte vom See herunter, das Eis taut schon!", "Das Eis wird zu dünn, um noch darauf zu laufen."]);
        if !satt(&r) {
            return Some(r);
        }
    }
    None
}
/// What is missing in the village, one house after the other.
fn zu_tun(welt: &Welt) -> Option<Rat> {
    // What was skipped comes before what is new: without an axe the wood runs out first.
    let grund = [Art::Forsthuette, Art::Holzfaeller, Art::Saege, Art::Uferhaus, Art::Fischer];
    if let Some(r) = grund.into_iter().find_map(|a| schritt(welt, a)).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(r) = von_allein(welt).filter(|r| !satt(r)) {
        return Some(r);
    }
    // A site that waits for something nobody brings.
    for b in welt.bauten.iter().filter(|b| !b.fertig() && !b.abriss() && !b.art.reihe() && b.kirche.is_none()) {
        if let Lage::WartetBau(w) = welt.lage(b.id)
            && welt.baustoff_fehlt(b)
            && let Some(r) = abhilfe(welt, w, 2)
        {
            let r = Rat { text: dazu(&format!("Beim Bau „{}“ kommen wir ohne {} nicht weiter.", b.art.name(), w.name()), &r), ..r };
            if !satt(&r) {
                return Some(r);
            }
        }
    }
    if let Some(r) = mehr_holz(welt).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(r) = stau(welt).filter(|r| !satt(r)) {
        return Some(r);
    }
    // Then what the bread still lacks: whoever has passed over the oven for a smithy has corn and nothing to eat in the first winter.
    // Stone right after the first field: castle, mill and oven all wait for it, and a quarry takes its time to fill a store.
    // A hut with no room for its quarry leaves the mill waiting for its first stone.
    let naechste = [Art::Bauernhof, Art::Acker, Art::Berghuette, Art::Steinbruch, Art::Muehle, Art::Backstube]
        .into_iter()
        .filter(|&a| !matches!(a, Art::Berghuette | Art::Steinbruch) || hat_fels(welt));
    if let Some(r) = naechste.into_iter().find_map(|a| schritt(welt, a)).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(r) = super::lehre::burg(welt).filter(|r| !satt(r)) {
        return Some(r);
    }
    // What the rank is waiting for comes before whatever else one could want.
    if let Some(r) = haelt_auf(welt).filter(|r| !satt(r)) {
        return Some(r);
    }
    let neu = REIHE[welt.offen.min(REIHE.len() - 1)];
    if let Some(r) = schritt(welt, neu).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(r) = mauer(welt).or_else(|| hauptstrasse(welt, false)).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(t) = texte::baustelle(welt, None) {
        let b = welt.bauten.iter().find(|b| !b.fertig() && !b.abriss() && !b.art.reihe() && b.kirche.is_none());
        let was = b.map_or(("knopf", "bauen".into()), |b| hausbild(b.art));
        let warum = match b.map(|b| welt.lage(b.id)) {
            Some(Lage::WartetBau(w)) => warenbild(w),
            _ => ("lage", "bau".into()),
        };
        let r = Rat { text: t, warum, was, art: None, tu: b.map_or(Wunsch::Rat, |b| Wunsch::Wahl(Wahl::Bau(b.id))), eilt: false };
        if !satt(&r) {
            return Some(r);
        }
    }
    if welt.werkzeugnot() > 0 && welt.geschichte.gemacht[Ware::Werkzeug as usize] > 0 {
        if let Some(r) = abhilfe(welt, Ware::Werkzeug, 2) {
            let r = Rat { text: dazu("Wir haben zu wenig Werkzeug.", &r), ..r };
            if !satt(&r) {
                return Some(r);
            }
        }
    }
    if let Some(r) = rotes_buch(welt) {
        return Some(r);
    }
    // The mine is empty long before the last bar is used up.
    if let Some(r) = [Ware::Eisen, Ware::Kohle].into_iter().find_map(|w| neue_ader(welt, w)).filter(|r| !satt(r)) {
        return Some(r);
    }
    // A bench that has stood for half a day for want of something only a cart brings.
    let sitzt = |b: &regeln::Bau| b.fertig() && b.rezept().is_some() && b.ruhe > 0.5 * regeln::TAG as f32;
    let entbehrt = |b: &regeln::Bau| if let Lage::Fehlt(w) = welt.lage(b.id) { Some((b.art, w)) } else { None };
    for (art, w) in welt.bauten.iter().filter(|b| sitzt(b)).filter_map(entbehrt).filter(|x| macher(x.1).is_none() || matches!(x.1, Ware::Eisen | Ware::Kohle)) {
        if let Some(r) = abhilfe(welt, w, 0) {
            let text = texte::haus(&heute(welt, &["{Bei} brauchen wir noch {w}.", "{Der} steht still, bis wir wieder {w} haben.", "{Bei} geht’s ohne {w} nicht weiter."]), art)
                .replace("{w}", w.name());
            let r = Rat { text: dazu(&text, &r), ..r };
            if !satt(&r) {
                return Some(r);
            }
        }
    }
    use Art::*;
    let wichtig = [
        Holzfaeller,
        Saege,
        Uferhaus,
        Fischer,
        Berghuette,
        Steinbruch,
        Bauernhof,
        Acker,
        Muehle,
        Backstube,
        Handwerkerhaus,
        Schmiede,
        Marktplatz,
        Taverne,
        Wachturm,
        Karrenschuppen,
        Braukeller,
        Stollen,
        Salzerei,
        Keller,
        Weide,
        Ochsenstall,
        Gaestekammer,
    ];
    if let Some(r) = wichtig.into_iter().find_map(|a| schritt(welt, a)).filter(|r| !satt(r)) {
        return Some(r);
    }
    // A roof before the talk at the gate: most who stand there want just that.
    if welt.haushalte.iter().any(|h| h.haus.is_none()) && welt.eingefuehrt(Wohnhaus) {
        let r = Rat {
            text: heute(
                welt,
                if welt.lagerplatz() {
                    &["Eine Familie wohnt noch im Zelt. Baut ihr bitte ein Wohnhaus.", "Im Zelt zieht’s durch alle Ritzen. Baut Ihr der Familie ein Wohnhaus?"]
                } else {
                    &[
                        "Baut bitte noch ein Wohnhaus, dann hat wieder eine Familie ein Dach überm Kopf.",
                        "Wollt Ihr der Familie ohne eigenes Dach ein Wohnhaus bauen?",
                        "Wie wär’s mit einem Wohnhaus für die Familie, die noch bei uns unterkommen muss?",
                    ]
                },
            ),
            ..neubau(Wohnhaus, false)
        };
        if !satt(&r) {
            return Some(r);
        }
    }
    if let Some(r) = super::handgriff::handgriff(welt, false).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(b) = welt.bitten.iter().find(|b| b.stand == Stand::Offen) {
        let r = Rat {
            text: bittsteller(welt, b),
            warum: crate::tafel::anliegen(b.was),
            was: ("knopf", "wunsch".into()),
            art: None,
            tu: Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)),
            eilt: false,
        };
        if !satt(&r) {
            return Some(r);
        }
    }
    if let Some(r) = auftrag(welt).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(b) = leere_stelle(welt) {
        let r = Rat {
            text: texte::haus(
                &heute(
                    welt,
                    &[
                        "Wer soll bei „{n}“ arbeiten? Teilt dort bitte jemanden ein.",
                        "{Der} braucht noch ein Paar Hände. Wen teilt Ihr ein?",
                        "{Bei} fehlt uns jemand. Klickt auf den freien Platz und teilt jemanden ein.",
                    ],
                ),
                b.art,
            ),
            warum: hausbild(b.art),
            was: ("lage", "keinehand".into()),
            art: None,
            tu: Wunsch::Wahl(Wahl::Bau(b.id)),
            eilt: false,
        };
        if !satt(&r) {
            return Some(r);
        }
    }
    if let Some(r) = vorhaben(welt).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(r) = kirche(welt).filter(|r| !satt(r)) {
        return Some(r);
    }
    if welt.holz_bleibt && welt.kerben[Ware::Brennholz as usize].is_some() {
        let r = Rat {
            text: heute(
                welt,
                &[
                    "Wir behalten das Brennholz lieber selbst. Sonst reicht’s nicht bis zum Frühling.",
                    "Die Händler bekommen kein Brennholz mehr. Im Winter brauchen wir es selbst.",
                ],
            ),
            warum: ("zeit", "winter".into()),
            was: warenbild(Ware::Brennholz),
            art: None,
            tu: Wunsch::Rat,
            eilt: false,
        };
        return Some(r).filter(|r| !satt(r));
    }
    None
}
/// Nothing is missing. Then it is the next rank that has to be waited for, or one may rest.
fn zum_rang(welt: &Welt) -> Rat {
    use Art::*;
    let fehlt = hindernis(welt);
    let rang = |r: regeln::wunsch::Rang| ("rang", schluessel(r.name()));
    let leute = Wunsch::Blatt(Some(Blatt::Leute));
    // Another empty house brings nobody, as long as something keeps them away.
    let leer = welt.leere_haeuser();
    let leeres = welt.bauten.iter().find(|b| b.art == Wohnhaus && b.fertig() && !welt.haushalte.iter().any(|h| h.haus == Some(b.id))).map(|b| b.id);
    let trueb = || welt.haushalte.iter().filter(|h| h.haus.is_some()).min_by(|a, b| a.laune().total_cmp(&b.laune()));
    if (leer > 1 || leer > 0 && welt.zuzug_scheut().is_some()) && fehlt.as_ref().is_some_and(|b| b.was == "leute") {
        let frei = if leer == 1 { "Ein Haus steht leer".to_string() } else { format!("{leer} Häuser stehen leer") };
        let warum = ("rang", schluessel(welt.naechster_rang().unwrap_or(welt.rang).name()));
        let rat = |text: String, was: Zeichen, tu: Wunsch| Rat { text, warum: warum.clone(), was, art: None, tu, eilt: false };
        use regeln::zuzug::Haelt;
        let r = match welt.zuzug_haelt() {
            // The larder is full, only not theirs: he points at the door.
            Some(Haelt::Hunger(v)) => {
                let h = v.first().and_then(|&id| welt.haushalt(id));
                let tu = h.and_then(|h| h.haus).map_or(Wunsch::Blatt(Some(Blatt::Leute)), |b| Wunsch::Wahl(Wahl::Bau(b)));
                let name = h.map_or("", |h| h.name.as_str());
                rat(format!("{frei}. Solange Familie {name} hungert, zieht niemand zu."), ("grund", "hunger".into()), tu)
            }
            Some(Haelt::Vorrat) => {
                let r = essen_her(welt);
                let text = format!("{frei}, weil das Essen für neue Familien nicht reicht. ");
                match r {
                    Some(r) => Rat { text: dazu(&text, &r), warum: ("grund", "hunger".into()), ..r },
                    None => rat(text + "Werft einen Blick in die Speisekammer.", ("grund", "hunger".into()), Wunsch::Blatt(Some(Blatt::Regal))),
                }
            }
            Some(Haelt::Allein) => rat(format!("{frei}. Gebt den Leuten wieder Arbeit, sonst zieht niemand zu uns."), ("bau", "burg".into()), Wunsch::Blatt(Some(Blatt::Leute))),
            Some(_) => {
                let tu = trueb().and_then(|h| h.haus).map_or(Wunsch::Blatt(Some(Blatt::Leute)), |b| Wunsch::Wahl(Wahl::Bau(b)));
                rat(format!("{frei}. Seht nach, wie’s den Familien geht und ob alle ein Dach haben."), ("grund", "groll".into()), tu)
            }
            None => {
                rat(format!("{frei}. Wenn die nächste Familie zu uns kommt, kann sie gleich einziehen."), ("lage", "wartet".into()), Wunsch::Wahl(Wahl::Bau(leeres.unwrap_or(0))))
            }
        };
        if !satt(&r) {
            return r;
        }
    }
    let wann = if welt.naechster_zuzug().0 == 0 { "Heute noch" } else { "Morgen früh" };
    // Free before anything else: that is no rank, only a letter with a seal.
    let ziel = welt.naechster_rang().filter(|r| *r != regeln::wunsch::Rang::Reichsstadt || welt.geschichte.frei > 0);
    let (text, warum, was, art, tu) = match (ziel, fehlt) {
        (r, Some(b)) if b.was == "leute" && leer == 1 => (
            heute(
                welt,
                &[
                    "{w} könnte eine Familie zu uns ziehen. Bauen wir beizeiten noch ein Haus?",
                    "{w} kommen vielleicht neue Leute zu uns. Baut noch ein Haus, damit wir Platz für alle haben.",
                    "{w} können wieder Leute zu uns ziehen. Baut noch Häuser, damit wir von {i} auf {s} Leute kommen.",
                ],
            )
            .replace("{w}", wann)
            .replace("{s}", &b.soll.to_string())
            .replace("{i}", &b.ist.to_string()),
            ("rang", schluessel(r.unwrap_or(welt.rang).name())),
            hausbild(Wohnhaus),
            Some(Wohnhaus),
            baue(Wohnhaus),
        ),
        (Some(r), Some(b)) => match b.was {
            "leute" => (
                heute(
                    welt,
                    &[
                        "Für „{r}“ brauchen wir {s} Leute und sind erst {i}. Baut Wohnhäuser für neue Familien.",
                        "Wir sind {i} Leute, für „{r}“ brauchen wir {s}. Baut noch Wohnhäuser, damit Familien zu uns ziehen können.",
                        "Wir zählen {i} Köpfe. Für „{r}“ müssten es {s} sein. Bauen wir noch ein paar Häuser?",
                    ],
                )
                .replace("{r}", r.name())
                .replace("{s}", &b.soll.to_string())
                .replace("{i}", &b.ist.to_string()),
                rang(r),
                hausbild(Wohnhaus),
                Some(Wohnhaus),
                baue(Wohnhaus),
            ),
            "strasse" => match hauptstrasse(welt, true) {
                Some(x) => (x.text, rang(r), x.was, None, x.tu),
                None => ("Für den nächsten Rang müssen wir vier Fünftel der Hauptstraße befestigen.".into(), rang(r), ("bau", "hauptstrasse".into()), None, Wunsch::Rat),
            },
            "ring" if !welt.ring_fehlt() => {
                let (steht, alle) = welt.wehrfortschritt();
                let text = heute(welt, &["Von den {s} Mauerstücken, die wir brauchen, stehen schon {i}.", "Wir haben erst {i} von {s} Mauerstücken fertig."]);
                let wo = welt.bauten.iter().find(|b| b.wehr.is_some() && !b.fertig());
                (
                    text.replace("{i}", &steht.to_string()).replace("{s}", &alle.to_string()),
                    rang(r),
                    ("knopf", "ring".into()),
                    None,
                    wo.map_or(Wunsch::Rat, |b| Wunsch::Wahl(Wahl::Bau(b.id))),
                )
            }
            "ring" => (
                heute(
                    welt,
                    &["Zieht bitte eine Mauer ums Dorf und lasst uns noch Platz für ein Tor.", "Für den Rang „{r}“ brauchen wir eine Mauer ums ganze Dorf und ein Tor dazu."],
                )
                .replace("{r}", r.name()),
                rang(r),
                ("knopf", "ring".into()),
                Some(Art::Mauer),
                baue(Art::Mauer),
            ),
            "vorhaben" => {
                let baut = welt.bauten.iter().find(|x| x.art.vorhaben() && !x.fertig() && x.kirche.is_none());
                match (baut, grosses(welt)) {
                    (Some(x), _) => (
                        texte::haus(
                            &heute(
                                welt,
                                &["Für „{r}“ brauchen wir noch {den}. Die Leute sind schon bei der Arbeit.", "{Der} muss erst fertig werden, bevor wir den Rang „{r}“ erreichen."],
                            ),
                            x.art,
                        )
                        .replace("{r}", r.name()),
                        rang(r),
                        hausbild(x.art),
                        None,
                        Wunsch::Wahl(Wahl::Bau(x.id)),
                    ),
                    (None, Some(a)) => {
                        let text = heute(
                            welt,
                            &[
                                "Für den Rang „{r}“ würd ich {den} bauen lassen. Das kostet {preis} Taler.",
                                "Wollen wir {den} bauen, um den Rang „{r}“ zu erreichen? Das kostet uns {preis} Taler.",
                            ],
                        );
                        (vorhaben_text(&text, a, r.name()), rang(r), hausbild(a), Some(a), if welt.taler >= a.taler() { baue(a) } else { Wunsch::Blatt(Some(Blatt::Truhe)) })
                    }
                    _ => (
                        heute(
                            welt,
                            &["Uns fehlt noch ein großer Bau zum Aufstieg. Welchen hättet Ihr denn gern?", "Schaut in der Burg nach, welcher große Bau uns zum Aufstieg fehlt."],
                        ),
                        rang(r),
                        ("lage", "wartet".into()),
                        None,
                        leute,
                    ),
                }
            }
            "kirche" => match welt.kirche() {
                None => {
                    ("Wollen wir Reichsstadt werden, brauchen wir eine Stadtkirche.".into(), rang(r), hausbild(Art::Stadtkirche), Some(Art::Stadtkirche), baue(Art::Stadtkirche))
                }
                Some(k) => (
                    heute(
                        welt,
                        &[
                            "An der Stadtkirche wird noch gebaut. Wollt Ihr mal nachsehen, wie weit die Leute sind?",
                            "Zur Reichsstadt können wir erst aufsteigen, wenn unsere Stadtkirche fertig ist.",
                            "Schaut bei der Stadtkirche vorbei und seht nach, wie weit Lotrecht ist.",
                        ],
                    ),
                    rang(r),
                    hausbild(Art::Stadtkirche),
                    None,
                    Wunsch::Wahl(Wahl::Bau(k.id)),
                ),
            },
            "winter" => (
                "Legt für den Winter Essen und Brennholz zurück. Nur wenn alle satt und warm bleiben, steigen wir auf.".into(),
                rang(r),
                ("zeit", "winter".into()),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            "froh" => {
                // Straight to the family that sulks most.
                let h = trueb();
                let tu = h.and_then(|h| h.haus).map_or(leute, |b| Wunsch::Wahl(Wahl::Bau(b)));
                (
                    h.map_or("Die Leute sind unzufrieden. Schaut bitte nach, was ihnen fehlt.".to_string(), |h| {
                        heute(
                            welt,
                            &[
                                "Bei Familie {f} hängt der Haussegen schief. Schaut bitte nach, woran’s liegt.",
                                "Geht doch bei Familie {f} vorbei und hört Euch an, was die Leute bedrückt.",
                                "Familie {f} ist unzufrieden. Seht Ihr nach, was ihr fehlt?",
                            ],
                        )
                        .replace("{f}", &h.name)
                    }),
                    rang(r),
                    ("grund", "groll".into()),
                    None,
                    tu,
                )
            }
            "herrensitz" => (
                heute(
                    welt,
                    &[
                        "Herrschaft, zum Dorf fehlt uns noch die Burg. Ich würd so gern aus dem Zelt ausziehen.",
                        "Ein Dorf braucht eine Burg. Sammeln wir Stein, Stämme und Bretter.",
                    ],
                ),
                rang(r),
                hausbild(Art::Burg),
                None,
                if welt.burg_naechstes() == Some(Art::Burg) { baue(Art::Burg) } else { Wunsch::Wahl(Wahl::Bau(welt.burgbaustelle().map_or(welt.bauten[0].id, |b| b.id))) },
            ),
            "dach" if welt.lagerplatz() => (
                heute(welt, &["Erst wenn jeder ein Haus hat, sind wir ein Hofdorf.", "Noch schlafen einige im Zelt. Baut ihnen bitte Wohnhäuser!"]),
                rang(r),
                hausbild(Wohnhaus),
                Some(Wohnhaus),
                baue(Wohnhaus),
            ),
            "dach" => (
                heute(welt, &["Eine Familie hat noch kein eigenes Haus. Können wir ihr bald eins bauen?", "Baut bitte weiter Wohnhäuser, bis jede Familie ein eigenes Dach hat."]),
                rang(r),
                hausbild(Wohnhaus),
                None,
                leute,
            ),
            "satt" => (
                heute(
                    welt,
                    &[
                        "Erst wenn alle satt werden, steigen wir auf. Seht nach, was wir noch zu essen haben.",
                        "Noch werden nicht alle satt. Schaut ins Lager, wie viel Essen wir haben.",
                    ],
                ),
                rang(r),
                ("grund", "hunger".into()),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            "warm" => (
                heute(
                    welt,
                    &["Für den Aufstieg muss es in allen Stuben warm sein. Schaut nach dem Brennholz.", "Seht bitte nach dem Brennholz, damit es bei allen daheim warm wird."],
                ),
                rang(r),
                warenbild(Ware::Brennholz),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            _ => (
                heute(welt, &["Schaut doch mal nach, was uns zum nächsten Rang noch fehlt.", "Schaut an der Burg nach, was uns zum nächsten Rang noch fehlt."]),
                rang(r),
                ("lage", "wartet".into()),
                None,
                leute,
            ),
        },
        (Some(r), None) => (
            heute(welt, &["Wir haben alles für „{r}“ beisammen! Darf ich endlich mein gutes Hemd anziehen?", "Endlich haben wir alles, was wir für „{r}“ brauchen!"])
                .replace("{r}", r.name()),
            rang(r),
            ("grund", "fest".into()),
            None,
            Wunsch::Rat,
        ),
        // A town looks further: up, out, and over the fence to the neighbours.
        (None, Some(b)) => {
            let stadt = ("rang", schluessel(welt.rang.name()));
            let zur_burg = Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id));
            match b.was {
                "leute" => (
                    heute(
                        welt,
                        &[
                            "Wir sind {i} Leute und brauchen {s} für die Freiheit. Bauen wir noch ein paar Wohnhäuser?",
                            "Für die Freiheit brauchen wir {s} Leute, und wir sind erst {i}. Baut noch ein paar Wohnhäuser.",
                        ],
                    )
                    .replace("{s}", &b.soll.to_string())
                    .replace("{i}", &b.ist.to_string()),
                    stadt,
                    hausbild(Wohnhaus),
                    Some(Wohnhaus),
                    baue(Wohnhaus),
                ),
                "burg" => (
                    heute(
                        welt,
                        &["Damit wir frei werden, müsst Ihr die Burg noch ganz ausbauen.", "Für die Freiheit muss die Burg fertig sein. Lasst die Steinmetze weiterbauen."],
                    ),
                    stadt,
                    hausbild(Art::Burg),
                    None,
                    zur_burg,
                ),
                "vorhaben" => (
                    heute(
                        welt,
                        &[
                            "Für die Freiheit fehlen uns noch große Bauten. Die Liste liegt in der Burg.",
                            "Für unsere Freiheit brauchen wir {s} große Bauten. Davon stehen schon {i}.",
                        ],
                    )
                    .replace("{s}", &b.soll.to_string())
                    .replace("{i}", &b.ist.to_string()),
                    stadt,
                    ("bau", "glockenturm".into()),
                    None,
                    zur_burg,
                ),
                "land" => (
                    heute(
                        welt,
                        &[
                            "Uns gehören {i} von {s} Gebieten. Schaut auf der Karte nach, was uns noch fehlt.",
                            "Schaut auf die Karte, Herrschaft. Damit wir frei werden, muss uns das ganze Tal gehören.",
                        ],
                    )
                    .replace("{s}", &b.soll.to_string())
                    .replace("{i}", &b.ist.to_string()),
                    stadt,
                    ("knopf", "karte".into()),
                    None,
                    Wunsch::Blatt(Some(Blatt::Karte)),
                ),
                _ => (
                    heute(
                        welt,
                        &[
                            "Für unsere Freiheit brauchen wir die Nachbarn. Haltet Wort, wenn ihre Boten kommen.",
                            "Erfüllt Ihr die Aufträge der Nachbarn, dann helfen sie uns, frei zu werden.",
                        ],
                    ),
                    stadt,
                    ("grund", "wort".into()),
                    None,
                    zur_burg,
                ),
            }
        }
        _ if welt.rang == regeln::wunsch::Rang::Reichsstadt => (
            heute(
                welt,
                &[
                    "Wir sind Reichsstadt! Über uns sind nur noch der Kaiser und die Tauben vom Kirchturm.",
                    "Wir sind Reichsstadt, Herrschaft! Einen höheren Rang gibt’s für uns nicht.",
                    "Dass ich das noch erleben darf! Wir sind wahrhaftig Reichsstadt!",
                ],
            ),
            ("rang", schluessel(welt.rang.name())),
            ("lage", "genug".into()),
            None,
            Wunsch::Rat,
        ),
        _ => (
            heute(
                welt,
                &[
                    "Für die Freiheit haben wir alles beisammen. Soll ich dem Kaiser schon schreiben?",
                    "Endlich haben wir alles beisammen, was wir für die Freiheit brauchen!",
                    "Das ganze Tal gehört uns! Zur Freiheit fehlt uns nichts mehr!",
                ],
            ),
            ("rang", schluessel(welt.rang.name())),
            ("lage", "genug".into()),
            None,
            Wunsch::Rat,
        ),
    };
    Rat { text, warum, was, art, tu, eilt: false }
}
/// A bench without hands that somebody could be sent to. Where the master has died it stays cold today.
pub(super) fn leere_stelle(welt: &Welt) -> Option<&regeln::Bau> {
    welt.dorf().find(|m| m.arbeit.is_none() && m.tauglich())?;
    welt.bauten.iter().find(|b| welt.tag() >= b.kalt_bis && matches!(welt.lage(b.id), Lage::KeineHand))
}

// The building formatter reserves {n} for the name. Keep the price separate.
fn vorhaben_text(text: &str, a: Art, rang: &str) -> String {
    texte::haus(text, a).replace("{r}", rang).replace("{preis}", &a.taler().to_string())
}

#[test]
fn vorhaben_nennt_den_preis_in_talern() {
    let a = Art::Glockenturm;
    let t = vorhaben_text("Für „{r}“ kostet {der} {preis} Taler.", a, "Stadt");
    assert_eq!(t, format!("Für „Stadt“ kostet der Glockenturm {} Taler.", a.taler()));
}

#[test]
fn unmut_nennt_den_grund_und_eilt_erst_beim_packen() {
    use regeln::welt::Grund;
    let mut welt = Welt::neu(3);
    for h in &mut welt.haushalte {
        h.gruende_festhalten(vec![(Grund::Satt, 0.2), (Grund::Matsch, -0.05), (Grund::Steuer, -0.15)]);
        h.stelle_stimmung(0., h.dank(), h.verdrossen());
    }
    assert!(unmut(&welt).is_none());
    welt.haushalte.iter_mut().for_each(|h| h.stelle_stimmung(-0.3, h.dank(), h.verdrossen()));
    let r = unmut(&welt).unwrap();
    assert!(!r.eilt && r.text.contains("Steuer") && matches!(r.tu, Wunsch::Blatt(Some(Blatt::Truhe))));
    let h = &mut welt.haushalte[0];
    h.haus = Some(42);
    h.packen(0);
    h.stelle_stimmung(h.laune(), h.dank(), 8);
    let r = not_zuerst(&welt).unwrap();
    assert!(r.eilt && r.text.contains(&welt.haushalte[0].name) && matches!(r.tu, Wunsch::Wahl(Wahl::Bau(42))));
}
