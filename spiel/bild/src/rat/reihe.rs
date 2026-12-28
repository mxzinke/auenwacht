//! The order in which he thinks of things: what hurts first, what is missing next, what would be nice last.
use super::*;

/// Coins come from the dealers: what one of the next guests takes and we can spare or make.
/// Nothing if something is for sale already.
pub(super) fn geld(welt: &Welt) -> Option<Rat> {
    let macht = |w: Ware| welt.bauten.iter().any(|b| b.fertig() && kette(b, w).1);
    // The first notch may stand on what the benches will bring, the next ones need something to spare.
    let erste = welt.kerben.iter().all(|k| k.is_none());
    let knapp = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum::<u32>() < 5 * welt.haushalte.len() as u32;
    let rest = |w: Ware| welt.bestand(w) as i32 - 10;
    // Enough lies ready for them already.
    if Ware::ALLE.iter().map(|&w| welt.kerben[w as usize].filter(|_| welt.uebersaettigt(w) == 0).map_or(0, |k| (welt.bestand(w) as i32 - k as i32).max(0) * w.wert())).sum::<i32>()
        > 40
    {
        return None;
    }
    let zahlt = |w: Ware| {
        welt.kerben[w as usize].is_none()
            && welt.uebersaettigt(w) == 0
            && !matches!(w, Ware::Brennholz | Ware::Korn | Ware::Brot)
            && (rest(w) > 0 || erste && macht(w))
            && !(knapp && Ware::ESSEN.contains(&w))
    };
    let w = (welt.tag()..welt.tag() + 9)
        .filter(|&t| welt.haendlertag(t))
        .find_map(|t| welt.gaeste(t).into_iter().flat_map(|g| g.will()).copied().filter(|&w| zahlt(w)).max_by_key(|&w| rest(w).max(1) * w.wert()))?;
    Some(Rat {
        text: heute(
            welt,
            &[
                "Verkauft von „{w}“ alles bis auf zehn Stück, uns geht das Geld aus.",
                "Wenn Ihr von „{w}“ alles bis auf zehn Stück verkauft, kommt wieder Geld ins Haus.",
                "Wir brauchen Geld, aber zehn Stück von „{w}“ würd ich beim Verkaufen zurückbehalten.",
            ],
        )
        .replace("{w}", w.name()),
        warum: ("ware", "taler".into()),
        was: warenbild(w),
        art: None,
        tu: Wunsch::Tu(Befehl::Kerbe(w, Some(10))),
        eilt: false,
    })
}
/// More has gone out this week than has come in, and in the store lies something nobody has ever put up for sale.
fn rotes_buch(welt: &Welt) -> Option<Rat> {
    if !welt.zahlt_sold() || welt.kassentage() < regeln::kalender::RUNDE as i32 || welt.woche().iter().sum::<i32>() >= 0 {
        return None;
    }
    let essen = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum::<u32>();
    let familien = welt.haushalte.len() as u32;
    // Of food everybody keeps his share, and a good deal has to be there altogether.
    let bleibt = |w: Ware| if Ware::ESSEN.contains(&w) { 10 + 2 * familien } else { 10 };
    let uebrig = |w: Ware| welt.bestand(w).saturating_sub(bleibt(w));
    let zahlt = |w: Ware| {
        welt.kerben[w as usize].is_none()
            && welt.uebersaettigt(w) == 0
            && !matches!(w, Ware::Brennholz | Ware::Korn | Ware::Brot)
            && uebrig(w) >= 15
            && (essen >= 5 * familien || !Ware::ESSEN.contains(&w))
    };
    let kommt = (welt.tag()..welt.tag() + 9).filter(|&t| welt.haendlertag(t)).flat_map(|t| welt.gaeste(t));
    let w = kommt.flat_map(|g| g.will()).copied().filter(|&w| zahlt(w)).max_by_key(|&w| uebrig(w) as i32 * w.wert())?;
    let k = bleibt(w);
    Some(Rat {
        text: heute(
            welt,
            &[
                "Diese Woche zahlen wir drauf. Verkauft „{w}“ bis auf {k} Stück.",
                "Von „{w}“ haben wir {n} Stück. Verkauft alles bis auf {k}, damit wir wieder Geld einnehmen.",
                "Wir geben mehr aus, als wir einnehmen. Verkauft von „{w}“ alles bis auf {k} Stück.",
            ],
        )
        .replace("{w}", w.name())
        .replace("{k}", &k.to_string())
        .replace("{n}", &welt.bestand(w).to_string()),
        warum: ("ware", "taler".into()),
        was: warenbild(w),
        art: None,
        tu: Wunsch::Tu(Befehl::Kerbe(w, Some(k as u16))),
        eilt: false,
    })
}
/// Children alone, the dead, the sick and ovens gone cold beside a full store go before everything else.
pub(super) fn not_zuerst(welt: &Welt) -> Option<Rat> {
    let rat = |text: String, warum: &'static str, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: ("grund", warum.into()), was, art: None, tu, eilt: true });
    let suche = || ("knopf", "suche".to_string());
    if welt.nur_kinder_da() {
        let (text, ort) = match welt.muhme.as_ref().and_then(|a| welt.wer(a.mensch)) {
            Some(m) if welt.muhme.as_ref().is_some_and(|a| a.gehen) => (format!("{} geht mit den Kindern fort. Winken wir ihnen zum Abschied.", m.name), m.ort),
            Some(m) => (format!("{} ist auf dem Weg, um die Kinder abzuholen. Ich warte hier bei ihnen.", m.name), m.ort),
            None => ("Jetzt sind nur noch die Kinder hier. Ihre Tante holt sie ab, bis dahin bleib ich bei ihnen.".into(), welt.dorf().find(|m| m.tot.is_none())?.ort),
        };
        return rat(text, "wort", suche(), Wunsch::Hin(ort));
    }
    // Fed, warm and on their way all the same: they do not know whether anybody is at home.
    if let Some(h) = welt.haushalte.iter().find(|h| h.koffer).filter(|h| welt.verlassen() && h.hunger.max(h.kalt) < 1.) {
        let text = heute(
            welt,
            &[
                "Familie {f} will fort, seit {t} Tagen kam kein Auftrag von Euch. Gebt den Leuten wieder Arbeit.",
                "Familie {f} will nach {t} Tagen ohne Auftrag fort. Gebt den Leuten bitte wieder Arbeit.",
            ],
        )
        .replace("{f}", &h.name)
        .replace("{t}", &welt.allein().to_string());
        return rat(text, "groll", ("knopf", "wunsch".into()), Wunsch::Wahl(Wahl::Bau(welt.bauten[0].id)));
    }
    // Only who has been lying for a while, and nobody is on the way.
    let mut liegt = welt.dorf().filter(|m| m.tot.is_some_and(|t| t > 60.) && !m.fort && !welt.tragen.iter().any(|t| t.wen == Some(m.id)));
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
    let gross = || welt.dorf().filter(|m| m.tot.is_none() && m.wer != regeln::Wer::Kind);
    if gross().next().is_some() && gross().all(|m| m.krank || m.wund > 0) {
        // Whatever runs out sooner is ordered first: with cabbage for a week and cold ovens nobody buys cabbage.
        let mut fehlt = [(Ware::Kohl, welt.essen_reicht() < 4.), (Ware::Brennholz, welt.feuer_reicht() < 4.)];
        if welt.holz_vor_essen() {
            fehlt.reverse();
        }
        let wagen = |w| wagen(welt, w, 24.max(2 * welt.haushalte.len() as u16)).filter(|r| matches!(r.tu, Wunsch::Tu(Befehl::Bestelle(..))) && !zu_spaet(welt, r));
        if let Some(r) = fehlt.into_iter().filter(|x| x.1 && welt.bestellt[x.0 as usize] == 0).find_map(|x| wagen(x.0)) {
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
            &["Bei Familie {n} kann keiner mehr Vorräte holen. Es bringt gleich jemand Holz und Essen.", "Bei Familie {n} liegen alle im Bett. Holz und Suppe sind unterwegs."],
        )
    } else if h.kalt >= h.hunger {
        heute(welt, &["Bei Familie {n} ist es kalt. Es bringt gleich jemand Holz.", "Bei Familie {n} wird es kalt. Das Holz ist schon unterwegs."])
    } else {
        heute(welt, &["Bei Familie {n} reicht das Essen nicht. Es bringt gleich jemand etwas hinüber."])
    };
    let ort = h.haus.and_then(|id| welt.bau(id)).unwrap_or(&welt.bauten[0]).tuer();
    Some(Rat {
        text: text.replace("{n}", &h.name),
        warum: ("grund", if h.kalt >= h.hunger { "eiszapfen" } else { "hunger" }.into()),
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
        .or_else(|| zu_tun(welt))
        .unwrap_or_else(|| zum_rang(welt))
}
/// Empty plates now, or the day after tomorrow.
fn hungert(welt: &Welt) -> Option<Rat> {
    let ganz = welt.haushalte.len() as u32;
    let essen: u32 = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum();
    let hungrig = welt.haushalte.iter().filter(|h| h.hunger > 0.).count();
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
            let text = heute(welt, &["Das Essen wird knapp, Herrschaft.", "Wir haben kaum noch was zu essen.", "Wir haben bald nichts mehr zu essen."]);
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
    if welt.haushalte.iter().any(|h| h.kalt > 0.3) && welt.bestand(Ware::Brennholz) < ganz {
        if let Some(r) = holz_her(welt) {
            let r = Rat {
                text: dazu(
                    &heute(
                        welt,
                        &[
                            "Die Leute frieren und das Brennholz wird knapp.",
                            "In den Häusern ist’s kalt und uns geht das Brennholz aus.",
                            "Für die kalten Stuben haben wir zu wenig Holz.",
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
            &["Uns fehlt noch Brennholz für den strengen Winter.", "Für so einen Winter reicht unser Brennholz kaum.", "Der Winter wird streng und wir haben zu wenig Holz."];
        let text = if welt.strenger_winter() { heute(welt, hart) } else { String::new() };
        let text = if !text.is_empty() {
            text
        } else {
            heute(welt, &["Für den Winter brauchen wir noch mehr Brennholz.", "Herrschaft, uns geht das Brennholz aus.", "Wir brauchen mehr Holz zum Heizen."])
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
    let n = welt.spiesse_fehlen();
    let teuer: i32 = Ware::ALLE.iter().map(|&w| welt.bestellt[w as usize] as i32 * (w.wert() + 1)).sum();
    let leer = welt.bauten.iter().any(|b| b.art == Art::Wachturm && welt.unbewaffnet(b) > 0);
    if n > 0 && (leer || welt.bauten.iter().any(|b| b.art == Art::Wachturm && !b.fertig())) {
        if let Some(r) = geld(welt).filter(|_| teuer > welt.taler) {
            let r = Rat { text: dazu("Für die Bestellungen reicht unser Geld wohl nicht.", &r), eilt: leer, ..r };
            if !satt(&r) {
                return Some(r);
            }
        }
        if let Some(r) = abhilfe(welt, Ware::Waffen, n, 1) {
            let wer = if leer { "Der Turmwache fehlen Spieße." } else { "Wir brauchen Spieße für die Wache." };
            let r = Rat { text: dazu(wer, &r), eilt: leer, ..r };
            if !satt(&r) {
                return Some(r);
            }
        }
    }
    let markt = welt.bauten.iter().any(|b| b.art == Art::Marktplatz && b.fertig());
    if let Some(r) = geld(welt).filter(|_| markt && welt.taler < 30.max(teuer)).filter(|r| !satt(r)) {
        return Some(r);
    }
    // For a minute or two the lake is the news of the day.
    let see = |worte: &[&str]| Rat { text: heute(welt, worte), warum: ("zeit", "winter".into()), was: ("lage", "genug".into()), art: None, tu: Wunsch::Rat, eilt: false };
    if (regeln::eis::TRAEGT..regeln::eis::TRAEGT + 0.7).contains(&welt.eis.dick) && welt.eis.tau <= 0. {
        let r = see(&["Jetzt ist das Eis auf dem See dick genug, um darauf zu laufen.", "Das Eis auf dem See trägt jetzt."]);
        if !satt(&r) {
            return Some(r);
        }
    }
    if (0.12..0.18).contains(&welt.eis.tau) {
        let r = see(&["Geht bitte vom See, das Eis taut schon!", "Das Eis wird zu dünn, um noch darauf zu laufen."]);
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
    for b in welt.bauten.iter().filter(|b| !b.fertig() && !b.abriss && !b.art.reihe() && b.kirche.is_none()) {
        if let Lage::WartetBau(w) = welt.lage(b.id)
            && welt.baustoff_fehlt(b)
            && let Some(r) = abhilfe(welt, w, b.fehlt(w), 2)
        {
            let r = Rat { text: dazu(&format!("{}: Zum Bauen fehlt uns noch {}.", b.art.name(), w.name()), &r), ..r };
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
    let naechste = [Art::Bauernhof, Art::Acker, Art::Berghuette, Art::Muehle, Art::Backstube].into_iter().filter(|&a| a != Art::Berghuette || hat_fels(welt));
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
    if let Some(r) = super::handgriff::handgriff(welt, false).filter(|r| !satt(r)) {
        return Some(r);
    }
    if let Some(t) = texte::baustelle(welt, None) {
        let b = welt.bauten.iter().find(|b| !b.fertig() && !b.abriss && !b.art.reihe() && b.kirche.is_none());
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
        if let Some(r) = abhilfe(welt, Ware::Werkzeug, welt.werkzeugnot().min(6) as u16, 2) {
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
        if let Some(r) = abhilfe(welt, w, 12, 0) {
            let text =
                texte::haus(&heute(welt, &["{Bei} fehlt uns {w}.", "{Der} wartet auf Nachschub an {w}.", "{Bei} geht’s ohne {w} nicht weiter."]), art).replace("{w}", w.name());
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
                    &["Eine Familie wohnt noch im Zelt. Baut ihr bitte ein Wohnhaus.", "Im Zelt zieht es. Könnt Ihr der Familie ein Wohnhaus bauen?"]
                } else {
                    &[
                        "Baut bitte noch ein Wohnhaus, damit auch die Familie ohne eigenes Dach einziehen kann.",
                        "Könnt Ihr ein Wohnhaus für die Familie bauen, die noch keins hat?",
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
    if let Some(b) = welt.bitten.iter().find(|b| b.stand == Stand::Offen) {
        let r = Rat {
            text: bittsteller(b),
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
                        "{n}: Könnt Ihr hier jemanden zum Arbeiten einteilen?",
                        "{Der} braucht noch jemanden zum Arbeiten, wen teilt Ihr ein?",
                        "{Bei} fehlt jemand zum Arbeiten, könnt Ihr dort jemanden einteilen?",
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
                &["Unser Brennholz bleibt jetzt hier. Sonst reicht es nicht bis zum Frühling.", "Die Händler bekommen kein Brennholz mehr. Im Winter brauchen wir es selbst."],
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
    let trueb = || welt.haushalte.iter().filter(|h| h.haus.is_some()).min_by(|a, b| a.laune.total_cmp(&b.laune));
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
                    None => rat(text + "Schaut mal in die Speisekammer.", ("grund", "hunger".into()), Wunsch::Blatt(Some(Blatt::Regal))),
                }
            }
            Some(Haelt::Allein) => {
                rat(format!("{frei}. Die Leute warten auf einen Auftrag von Euch, bevor wieder jemand zuzieht."), ("bau", "burg".into()), Wunsch::Blatt(Some(Blatt::Leute)))
            }
            Some(_) => {
                let tu = trueb().and_then(|h| h.haus).map_or(Wunsch::Blatt(Some(Blatt::Leute)), |b| Wunsch::Wahl(Wahl::Bau(b)));
                rat(format!("{frei}. Schaut nach, ob jede Familie ein Dach hat und wie’s ihr geht."), ("grund", "groll".into()), tu)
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
                    "{w} könnte eine Familie zu uns ziehen. Bauen wir schon mal ein Haus für sie?",
                    "{w} kommen vielleicht neue Leute zu uns. Baut doch ein Haus, damit wir ihnen eins anbieten können.",
                    "{w} können wieder Leute zu uns ziehen. Wir brauchen noch Häuser, um von {i} auf {s} Leute zu kommen.",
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
                        "Wir sind {i} Leute, für „{r}“ brauchen wir {s}. Baut Häuser für den Rest.",
                        "Wir sind jetzt {i} Leute, für „{r}“ müssten es {s} sein. Können wir noch ein paar Häuser bauen?",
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
                None => ("Damit wir aufsteigen, müssen wir vier Fünftel der Hauptstraße befestigen.".into(), rang(r), ("bau", "hauptstrasse".into()), None, Wunsch::Rat),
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
                    &["Zieht bitte eine Mauer ums Dorf und lasst uns noch Platz für ein Tor.", "Wenn wir „{r}“ werden wollen, brauchen wir eine Mauer mit Tor ums ganze Dorf."],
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
                                &["Für „{r}“ brauchen wir noch {den}, aber daran arbeiten die Leute schon.", "{Der} muss erst fertig werden, bevor wir den Rang „{r}“ erreichen."],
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
                        let text = heute(welt, &["Für „{r}“ schlage ich {den} für {preis} Taler vor.", "Für den Rang „{r}“ würde ich {den} bauen, das kostet uns {preis} Taler."]);
                        (vorhaben_text(&text, a, r.name()), rang(r), hausbild(a), Some(a), if welt.taler >= a.taler() { baue(a) } else { Wunsch::Blatt(Some(Blatt::Markt)) })
                    }
                    _ => (
                        heute(
                            welt,
                            &[
                                "Für den Aufstieg brauchen wir noch einen großen Bau. Was würdet Ihr denn gern bauen lassen?",
                                "Schaut in der Burg nach, welcher große Bau uns zum Aufstieg fehlt.",
                            ],
                        ),
                        rang(r),
                        ("lage", "wartet".into()),
                        None,
                        leute,
                    ),
                }
            }
            "kirche" => match welt.kirche() {
                None => (
                    "Wenn wir Reichsstadt werden wollen, brauchen wir eine Stadtkirche.".into(),
                    rang(r),
                    hausbild(Art::Stadtkirche),
                    Some(Art::Stadtkirche),
                    baue(Art::Stadtkirche),
                ),
                Some(k) => (
                    heute(
                        welt,
                        &[
                            "An der Stadtkirche wird noch gebaut. Wollt Ihr mal nachsehen, wie weit die Leute sind?",
                            "Zur Reichsstadt können wir erst aufsteigen, wenn unsere Stadtkirche fertig ist.",
                            "Schaut doch mal bei der Stadtkirche vorbei, wie weit Lotrecht inzwischen gekommen ist.",
                        ],
                    ),
                    rang(r),
                    hausbild(Art::Stadtkirche),
                    None,
                    Wunsch::Wahl(Wahl::Bau(k.id)),
                ),
            },
            "winter" => (
                "Für den Aufstieg müssen alle satt und warm durch den Winter kommen. Legt Essen und Holz zurück.".into(),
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
                                "Schaut doch mal bei Familie {f} vorbei und hört Euch an, was sie bedrückt.",
                                "Familie {f} ist unzufrieden. Könnt Ihr nachsehen, was der Familie fehlt?",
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
                heute(welt, &["Alles da für ein Dorf, nur keine Burg. Ich wohne im Zelt.", "Ein Dorf braucht eine Burg. Sammeln wir Stein, Stämme und Bretter."]),
                rang(r),
                hausbild(Art::Burg),
                None,
                if welt.burg_naechstes().is_some() { Wunsch::Tu(Befehl::Burg) } else { Wunsch::Wahl(Wahl::Bau(welt.burgbaustelle().map_or(welt.bauten[0].id, |b| b.id))) },
            ),
            "dach" if welt.lagerplatz() => (
                heute(welt, &["Erst wenn jeder ein Haus hat, sind wir ein Hofdorf.", "Noch schlafen welche im Zelt. Baut Häuser!"]),
                rang(r),
                hausbild(Wohnhaus),
                Some(Wohnhaus),
                baue(Wohnhaus),
            ),
            "dach" => (
                heute(
                    welt,
                    &[
                        "Eine Familie hat noch kein eigenes Haus. Können wir ihr bald eins bauen?",
                        "Ich würde so viele Wohnhäuser bauen, dass jede Familie ein eigenes Zuhause hat.",
                    ],
                ),
                rang(r),
                hausbild(Wohnhaus),
                None,
                leute,
            ),
            "satt" => (
                heute(
                    welt,
                    &["Erst müssen alle satt werden, dann steigen wir auf. Schaut nach dem Essen.", "Noch werden nicht alle satt. Schaut ins Lager, wie viel Essen wir haben."],
                ),
                rang(r),
                ("grund", "hunger".into()),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            "warm" => (
                heute(
                    welt,
                    &["Für den Aufstieg muss es in allen Stuben warm sein. Schaut nach dem Brennholz.", "Schaut bitte nach dem Brennholz, damit es bei allen zu Hause warm wird."],
                ),
                rang(r),
                warenbild(Ware::Brennholz),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            _ => (
                heute(
                    welt,
                    &["Schaut doch mal nach, was uns zum nächsten Rang noch fehlt.", "Könnt Ihr an der Burg nachsehen, wie weit wir noch vom nächsten Rang entfernt sind?"],
                ),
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
                            "Wir sind {i} Leute, bei {s} kommen wir der Freiheit näher. Baut Wohnhäuser.",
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
                    heute(welt, &["Damit wir frei werden, müsst Ihr die Burg noch ganz ausbauen.", "Für die Freiheit muss die Burg fertig sein. Lasst die Steinmetze wieder ran."]),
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
                            "Für unsere Freiheit haben wir schon {i} von {s} großen Bauvorhaben geschafft.",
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
                            "Schaut doch mal auf die Karte, für unsere Freiheit müssen wir das ganze Tal besitzen.",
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
                            "Wenn Ihr die Aufträge der Nachbarn erfüllt, helfen sie uns auf dem Weg in die Freiheit.",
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
                    "Mit dem Rang einer Reichsstadt sind wir so weit gekommen, wie man es nur schaffen kann!",
                    "Ich hätt nie gedacht, dass ich das noch erlebe, wir sind tatsächlich Reichsstadt!",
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
                    "Jetzt haben wir endlich alles beisammen, was wir für die Freiheit brauchen!",
                    "Uns gehört das ganze Tal und zur Freiheit fehlt uns jetzt gar nichts mehr!",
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
