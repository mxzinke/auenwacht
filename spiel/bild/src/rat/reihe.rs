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
        .filter(|&t| welt.ist_markttag(t))
        .find_map(|t| welt.gaeste(t).into_iter().flat_map(|g| g.will()).copied().filter(|&w| zahlt(w)).max_by_key(|&w| rest(w).max(1) * w.wert()))?;
    Some(Rat {
        text: heute(
            welt,
            &[
                "Der Beutel klimpert nicht mehr, er seufzt. Verkaufen wir {w}! Zehn behalten wir.",
                "Ich hab die Taler gezählt. Es ging schnell. {w} könnten wir verkaufen, bis auf zehn.",
                "Im Geldbeutel wohnt jetzt eine Motte. {w} will der nächste Händler haben.",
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
    if !welt.zahlt_sold() || welt.kassentage() < regeln::JAHRESZEIT as i32 || welt.woche().iter().sum::<i32>() >= 0 {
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
    let kommt = (welt.tag()..welt.tag() + 9).filter(|&t| welt.ist_markttag(t)).flat_map(|t| welt.gaeste(t));
    let w = kommt.flat_map(|g| g.will()).copied().filter(|&w| zahlt(w)).max_by_key(|&w| uebrig(w) as i32 * w.wert())?;
    let k = bleibt(w);
    Some(Rat {
        text: heute(
            welt,
            &[
                "Die Woche hat mehr gekostet als gebracht. Dabei stapelt sich {w} bis unters Dach. Verkaufen wir! {k} bleiben hier.",
                "Ich hab den Beutel gewogen: leichter. Und das Lager: {n} mal {w}. Ich sehe da einen Zusammenhang. {k} behalten wir.",
                "Für so viel {w} müssten wir ein zweites Dorf einladen. Verkaufen ist billiger. {k} bleiben hier.",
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
/// He jokes about the cold. Never about the dead.
pub(super) fn not_zuerst(welt: &Welt) -> Option<Rat> {
    let rat = |text: String, warum: &'static str, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: ("grund", warum.into()), was, art: None, tu, eilt: true });
    let suche = || ("knopf", "suche".to_string());
    if welt.nur_kinder_da() {
        let (text, ort) = match welt.muhme.as_ref().and_then(|a| welt.wer(a.mensch)) {
            Some(m) if welt.muhme.as_ref().is_some_and(|a| a.gehen) => (format!("Sie gehen jetzt. {} hält eine kleine Hand ganz fest. Winken wir ihnen.", m.name), m.ort),
            Some(m) => (format!("{} ist auf dem Weg zu den Kindern. Sie hat Mützen dabei, für jedes eine. Mir hat sie auch eine gegeben.", m.name), m.ort),
            None => (
                "Es sind nur noch die Kinder da. Ich hab ihrer Muhme geschrieben, morgen früh kommt sie. Heut Nacht bleib ich bei ihnen sitzen.".into(),
                welt.dorf().find(|m| m.tot.is_none())?.ort,
            ),
        };
        return rat(text, "wort", suche(), Wunsch::Hin(ort));
    }
    // Fed, warm and on their way all the same: they do not know whether anybody is at home.
    if let Some(h) = welt.haushalte.iter().find(|h| h.koffer).filter(|h| welt.verlassen() && h.hunger.max(h.kalt) < 1.) {
        let text = heute(
            welt,
            &[
                "Familie {f} packt. Satt und warm, aber von Euch seit {t} Tagen kein Wort. Sagt was! Mir glauben sie nicht.",
                "{f} packt die Koffer. Sie sagen, hier wohnt kein Herr mehr. Seit {t} Tagen kein Befehl. Ich hab gewunken, das zählt nicht.",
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
        if welt.zeit >= welt.begraben && traeger >= 2 {
            let text = if n == 1 && m.drin.is_some() {
                format!("{} liegt noch daheim. Ich hab das Fenster geöffnet. Wollen wir heute Abschied nehmen?", m.name)
            } else if n == 1 {
                format!("{} liegt noch draußen. Ich hab meinen Mantel drübergelegt. Heute noch begraben?", m.name)
            } else {
                format!("{n} sind noch nicht unter der Erde. Ich hab die Namen notiert. Lasst die Arbeit ruhen, dann begraben wir sie.")
            };
            return rat(text, "trauer", ("knopf", "ja".into()), Wunsch::Tu(Befehl::Begraben));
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
            return rat(format!("Es liegen alle im Bett. Ich hab die Betten gezählt, dann meins dazu. {}", r.text), "krank", r.was, r.tu);
        }
        if welt.zu_helfen().is_none()
            && let Some(r) = kloster(welt)
        {
            return Some(r);
        }
    }
    let Some(h) = welt.zu_helfen().and_then(|h| welt.haushalt(h)) else {
        // Nothing the player could do about it, but nobody lies there unseen.
        let m = toter.filter(|_| traeger < 2)?;
        let text = if welt.beistand.is_empty() {
            "Es hat keiner mehr die Kraft zu tragen. Ich hab ins Kloster geschickt. Am Morgen kommen zwei Brüder und helfen."
        } else {
            "Die Brüder sind da. Sie machen das gut. Ich bring ihnen etwas Warmes hinaus."
        };
        return rat(text.into(), "trauer", suche(), Wunsch::Hin(m.ort));
    };
    let text = if welt.liegt_danieder(h.id) {
        heute(
            welt,
            &[
                "Bei {n} liegen alle im Bett. Der Hund öffnet. Schickt jemanden mit Holz und Suppe hin!",
                "Bei {n} niest das ganze Haus. Keiner kann zum Lager. Es ist gleich da. Schickt jemanden!",
            ],
        )
    } else if h.kalt >= h.hunger {
        heute(
            welt,
            &[
                "Bei {n} ist der Ofen kalt. Holz haben wir doch! Schickt jemanden mit einem Bündel hin.",
                "Wir haben Holz, und bei {n} bleibt die Suppe kalt. Wer trägt ein Bündel hin?",
            ],
        )
    } else {
        heute(welt, &["Bei {n} ist der Topf leer, im Lager stapelt es sich. Schickt jemanden hinüber!"])
    };
    rat(text.replace("{n}", &h.name), if h.kalt >= h.hunger { "eiszapfen" } else { "hunger" }, ("knopf", "ja".into()), Wunsch::Tu(Befehl::Hilf(h.id)))
}
pub(super) fn naechster(welt: &Welt) -> Rat {
    dringend(welt).or_else(|| zu_tun(welt)).unwrap_or_else(|| zum_rang(welt))
}
/// Empty plates now, or the day after tomorrow.
fn hungert(welt: &Welt) -> Option<Rat> {
    let ganz = welt.haushalte.len() as u32;
    let essen: u32 = Ware::ESSEN.iter().map(|&w| welt.bestand(w)).sum();
    let hungrig = welt.haushalte.iter().filter(|h| h.hunger > 0.).count();
    if hungrig > 0 && essen < 2 * ganz {
        if let Some(r) = essen_her(welt) {
            let text = if hungrig == 1 {
                heute(welt, &["In einem Haus knurrt es, und es ist kein Hund. ", "Eine Familie isst heute Suppe aus heißem Wasser. Ohne was drin. "])
            } else {
                heute(
                    welt,
                    &[
                        "In {h} Häusern knurrt es, und wir haben nur zwei Hunde. ",
                        "{h} Familien kauen auf dem Löffel. Es ist nichts drauf. ",
                        "In {h} Häusern sind die Teller sauber. Seit gestern. ",
                    ],
                )
                .replace("{h}", &hungrig.to_string())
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
            let text = heute(
                welt,
                &[
                    "Das Essen wird knapp, Herrschaft. Ich ess nachher. ",
                    "Ich war im Vorratskeller. Die Maus hat mir was angeboten. ",
                    "Ich hab das Essen gezählt. Es ging schnell. ",
                ],
            );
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
                text: dazu(&heute(welt, &["Der Ofen ist kalt. ", "Ich trag jetzt die Mütze im Bett. ", "Die Leute hauchen ihre Suppe an, damit sie warm bleibt. "]), &r),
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
        let hart: &[&str] = &[
            "Harter Winter, sagt mein Knie. Das linke. Das rechte lügt. ",
            "Die Gänse sind schon weg. Die wissen was. ",
            "Die Zwiebel hat dieses Jahr sieben Häute. Ich hab eine, und die friert. ",
        ];
        let text = if welt.strenger_winter() { heute(welt, hart) } else { String::new() };
        let text = if !text.is_empty() {
            text
        } else {
            heute(
                welt,
                &[
                    "Ich hab die Scheite gezählt und dann die Wintertage. Es gibt mehr Wintertage. ",
                    "Herrschaft, das Holz wird knapp. Lasst mir den Stuhl. ",
                    "Das Holz reicht nicht. Ich sitz schon auf dem letzten Rest. ",
                ],
            )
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
            let r = Rat { text: dazu("Die Spieße sind bestellt, bezahlt sind sie nicht.", &r), eilt: leer, ..r };
            if !satt(&r) {
                return Some(r);
            }
        }
        if let Some(r) = abhilfe(welt, Ware::Waffen, n, 1) {
            let wer = if leer { "Auf dem Turm üben sie mit dem Besen." } else { "Ein Turm ohne Spieße ist nur ein hoher Stuhl." };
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
        let r = see(&["Der See trägt. Ich war drauf. Zurück kam ich auf dem Bauch.", "Der See trägt. Auch mich, beim zweiten Versuch."]);
        if !satt(&r) {
            return Some(r);
        }
    }
    if (0.12..0.18).contains(&welt.eis.tau) {
        let r = see(&["Der See knackt. Alle runter! Mein Hut ist noch draußen.", "Das Eis wird weich. Mein rechter Stiefel weiß es schon."]);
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
    // A site that waits for something nobody brings.
    for b in welt.bauten.iter().filter(|b| !b.fertig() && !b.abriss && !b.art.reihe() && b.kirche.is_none()) {
        if let Lage::WartetBau(w) = welt.lage(b.id)
            && welt.baustoff_fehlt(b)
            && let Some(r) = abhilfe(welt, w, b.fehlt(w), 2)
        {
            let r = Rat { text: dazu(&format!("{}: {} ist aus.", b.art.name(), w.name()), &r), ..r };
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
    if let Some(r) = [Art::Bauernhof, Art::Acker, Art::Muehle, Art::Backstube].into_iter().find_map(|a| schritt(welt, a)).filter(|r| !satt(r)) {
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
            let r = Rat { text: dazu("Die Säge hat noch drei Zähne. Ich auch bald.", &r), ..r };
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
            let text = texte::haus(
                &heute(
                    welt,
                    &[
                        "{Bei} sitzen sie seit gestern auf den Händen: Uns fehlt {w}.",
                        "{Der} steht, und keiner hat geschrien. Kein bisschen {w} mehr da.",
                        "{Bei} polieren sie schon die Türklinke. Ohne {w} geht da nichts.",
                    ],
                ),
                art,
            )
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
                &[
                    "In der Halle schlafen noch welche. Einer redet dabei. Baut ein Haus!",
                    "Ich bin nachts in der Halle über drei Leute gestiegen. Über einen zweimal. Baut ihnen ein Haus!",
                    "Die Familie in der Halle hängt schon Wäsche an die Rüstung. Die brauchen ein Haus.",
                ],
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
                        "{n}: Da arbeitet keiner. Ich hab gerufen, es kam nur mein Echo.",
                        "{Der} sucht jemanden mit zwei Händen. Eine ginge auch.",
                        "{Bei} wohnt nur noch der Staub. Der arbeitet nicht.",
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
                rat(format!("{frei}. Bei {name} knurrt der Magen so laut, da ist die neue Familie samt Ziege wieder umgekehrt."), ("grund", "hunger".into()), tu)
            }
            Some(Haelt::Vorrat) => {
                let r = essen_her(welt);
                let text = format!("{frei}, die Speisekammer leider auch. So was spricht sich herum. ");
                match r {
                    Some(r) => Rat { text: dazu(&text, &r), warum: ("grund", "hunger".into()), ..r },
                    None => rat(text + "Warten wir auf den Fischer.", ("grund", "hunger".into()), Wunsch::Blatt(Some(Blatt::Regal))),
                }
            }
            Some(Haelt::Allein) => rat(
                format!("{frei}. Am Tor fragen sie, ob noch einer regiert. Ich hab genickt. Sagt irgendwem irgendwas, dann stimmt es."),
                ("bau", "burg".into()),
                Wunsch::Blatt(Some(Blatt::Leute)),
            ),
            Some(_) => {
                let tu = trueb().and_then(|h| h.haus).map_or(Wunsch::Blatt(Some(Blatt::Leute)), |b| Wunsch::Wahl(Wahl::Bau(b)));
                rat(format!("{frei}. Wer hier vorbeikommt, sieht unsere Gesichter und geht weiter."), ("grund", "groll".into()), tu)
            }
            None => rat(
                format!("{frei}. Neue Leute sind unterwegs. Sie müssen erst noch ihre Ziege einfangen."),
                ("lage", "wartet".into()),
                Wunsch::Wahl(Wahl::Bau(leeres.unwrap_or(0))),
            ),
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
                    "{w} kommt eine Familie. Ihr Haus ist gefegt. Baut gleich das nächste, sie hat bestimmt Verwandte.",
                    "{w} zieht jemand ein. Ich hab den Schlüssel. Ich hab ihn eben noch gehabt. Baut schon mal das nächste!",
                    "{w} ist das leere Haus voll. Wir sind {i}, wir brauchen {s}. Also: noch eins!",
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
                        "Für „{r}“ brauchen wir {s} Leute. Wir sind {i}. Ich hab die Hühner mal nicht mitgezählt.",
                        "{i} Leute haben wir, {s} braucht „{r}“. Der Rest passt nirgends hin. Baut Häuser!",
                        "Der Schreiber sagt, „{r}“ heißt erst, wer {s} Leute hat. Wir haben {i}. Er zählt mich nur einmal, hab ich gefragt.",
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
                None => ("Die Pflasterer sind dran. Zwei knien, einer zeigt. Der Zeiger bin ich.".into(), rang(r), ("bau", "hauptstrasse".into()), None, Wunsch::Rat),
            },
            "ring" if !welt.ring_fehlt() => {
                let (steht, alle) = welt.wehrfortschritt();
                let text = heute(
                    welt,
                    &[
                        "Die Mauer wächst: {i} von {s}. Ich hab mich schon zweimal auf der falschen Seite wiedergefunden.",
                        "{i} von {s} Stücken stehen. Ich bewach die Lücke. Von hier.",
                    ],
                );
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
                    &[
                        "Herrschaft, zieht eine Mauer ums Dorf. Mit Tor, bitte. Ich bin noch draußen.",
                        "Für „{r}“ will der Schreiber eine Mauer rundum. Mit Tor. Er hat gefragt, ob wir Räuber mögen.",
                    ],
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
                                &[
                                    "Für „{r}“ fehlt nur noch {der}. Ich schau jede Stunde nach. Schneller wird es davon nicht.",
                                    "{Der} wächst. Der Schreiber hat das Pergament für „{r}“ schon glatt gestrichen.",
                                ],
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
                                "Für „{r}“ will der Schreiber was Großes sehen: {den}. Kostet {n} Taler. Verkauft den Händlern was!",
                                "Eine Stadt braucht was zum Zeigen, sagt der Schreiber. {Den} für {n} Taler. Ich wollte mich hinstellen, das zählt nicht.",
                            ],
                        );
                        (
                            texte::haus(&text, a).replace("{r}", r.name()).replace("{n}", &a.taler().to_string()),
                            rang(r),
                            hausbild(a),
                            Some(a),
                            if welt.taler >= a.taler() { baue(a) } else { Wunsch::Blatt(Some(Blatt::Markt)) },
                        )
                    }
                    _ => (
                        heute(welt, &["Fast geschafft. Ich hab schon mal gefegt.", "Es fehlt nicht mehr viel. Ich üb schon die Rede."]),
                        rang(r),
                        ("lage", "wartet".into()),
                        None,
                        leute,
                    ),
                }
            }
            "kirche" => match welt.kirche() {
                None => (
                    "Reichsstadt darf nur heißen, wer eine große Kirche hat, sagt der Kaiser. Eine kleine, die man groß nennt, gilt nicht. Ich hab gefragt.".into(),
                    rang(r),
                    hausbild(Art::Stadtkirche),
                    Some(Art::Stadtkirche),
                    baue(Art::Stadtkirche),
                ),
                Some(k) => (
                    heute(
                        welt,
                        &[
                            "Die Kirche wächst. Ich geh jeden Tag hin und zeig, wo oben ist.",
                            "An der Kirche klopfen sie von früh bis spät. Ich klopf zu Hause mit, dann merk ich es nicht so.",
                            "Lotrecht sagt, die Kirche wird fertig, wenn sie fertig ist. Dafür nimmt er Geld.",
                        ],
                    ),
                    rang(r),
                    hausbild(Art::Stadtkirche),
                    None,
                    Wunsch::Wahl(Wahl::Bau(k.id)),
                ),
            },
            "winter" => (
                "Wenn alle den Winter satt und warm überstehen, reden wir weiter. Legt Holz und Fisch zurück.".into(),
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
                    h.map_or("Die Leute maulen.".to_string(), |h| {
                        heute(
                            welt,
                            &[
                                "Bei {f} hängt der Haussegen schief. Er hing noch nie gerade, aber jetzt fällt er.",
                                "Familie {f} grüßt nicht mehr. Schön ruhig, aber schlecht für uns. Schaut nach.",
                                "Bei {f} knallt die Tür. Und noch mal auf, damit es jeder hört. Schaut nach.",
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
            "dach" => (
                heute(
                    welt,
                    &[
                        "In der Halle schlafen sie wie die Löffel. Erst brauchen wir Holz, dann kriegt jeder ein eigenes Dach.",
                        "Alle unter einem Dach, und das Dach ist die Burg. Ich lieg neben der Tür. Es zieht.",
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
                    &[
                        "Da knurrt ein Magen. Meiner auch, aber der andere war lauter. Es muss was auf den Tisch.",
                        "Einer hat heut noch nichts gegessen. Er schaut mein Brot an. Wir brauchen mehr zu essen.",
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
                    &[
                        "In einer Stube friert jemand, Herrschaft. Holen wir Brennholz. Ich geb den Stuhl her.",
                        "Da friert einer im eigenen Haus. Der Wald steht daneben und schaut zu. Holt Brennholz!",
                    ],
                ),
                rang(r),
                warenbild(Ware::Brennholz),
                None,
                Wunsch::Blatt(Some(Blatt::Regal)),
            ),
            _ => (heute(welt, &["Fast geschafft. Ich hab schon mal gefegt.", "Es fehlt nicht mehr viel. Ich üb schon die Rede."]), rang(r), ("lage", "wartet".into()), None, leute),
        },
        (Some(r), None) => (
            heute(welt, &["Bald sind wir „{r}“. Ich hab schon mein gutes Hemd an.", "Bald heißt es „{r}“. Der Schreiber spitzt schon die Feder. Und den Mund, wegen dem Bier."])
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
                            "Der Kaiser schreibt, ab {s} Leuten sind wir frei. Wir sind {i}. Baut Häuser, ich üb schon das Freisein.",
                            "{i} Leute! Bei {s} muss mich keiner mehr nach dem Zehnten fragen. Es fehlen nur noch Häuser.",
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
                        &["Die Burg ist nicht fertig. Graf Kuno nennt sie einen Stall mit Meinung. Baut weiter!", "An der Burg fehlt noch was. Oben, unten und in der Mitte."],
                    ),
                    stadt,
                    hausbild(Art::Burg),
                    None,
                    zur_burg,
                ),
                "vorhaben" => (
                    heute(welt, &["Uns fehlen große Vorhaben, Herrschaft. In der Burg liegt die Liste.", "{i} von {s} großen Sachen haben wir. Die Nachbarn zählen mit, laut."])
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
                            "{i} von {s} Gebieten gehören uns. Der Rest liegt einfach so herum. Oder es liegt ein Räuber drauf.",
                            "Noch gehört uns nicht das ganze Tal. Ich zeig beim Spazieren trotzdem schon auf alles.",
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
                            "Drei Nachbarn, keiner schreibt zum Geburtstag. Haltet Euer Wort, wenn ihre Boten kommen.",
                            "Helfen wir den Nachbarn, Herrschaft. Sie schicken meine Briefe ungeöffnet zurück.",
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
                    "Reichsstadt! Über uns ist jetzt nur noch der Kaiser. Und die Tauben vom Kirchturm.",
                    "Alles läuft. Ich hab einen Mann eingestellt, der nickt, wenn ich was sage.",
                    "Auf unserem Wappen ist jetzt ein Adler. Mein Vorschlag war eine Ente. Die gibt es hier wenigstens.",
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
                    "Freie Stadt! Ich hab dem Kaiser geschrieben, dass er jetzt auch uns fragen muss.",
                    "Alles läuft. Das macht mich nervös.",
                    "Uns gehört das ganze Tal. Ich hab heut jedem Baum einzeln Guten Morgen gesagt.",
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
