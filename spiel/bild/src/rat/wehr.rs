//! Feuds, pay, spears and walls.
use super::*;

/// Spears that are ours and on no tower yet: in a store, beside the dealer's wagon, in somebody's hands.
pub fn auf_dem_weg(welt: &Welt) -> u16 {
    welt.waffen_unterwegs() - welt.bestellt[Ware::Waffen as usize]
}
/// Pay day comes, and the purse is not up to it. Said two days before, not on the day itself.
pub(super) fn sold(welt: &Welt) -> Option<Rat> {
    let fehlt = welt.sold_fehlt();
    let in_ = welt.zahltag_in();
    if fehlt <= 0 || in_ > 2 {
        return None;
    }
    let warum = ("grund", "keinsold".to_string());
    let text = heute(
        welt,
        &[
            "{w} ist Zahltag, und für die Wache fehlen uns noch {n} Taler.",
            "Um die Wache zu bezahlen, brauchen wir noch {n} Taler.",
            "{w} ist der Sold der Wache fällig, und uns fehlen noch {n} Taler.",
        ],
    );
    let wann = texte::in_tagen(in_);
    let gross = wann[..1].to_uppercase() + &wann[1..];
    let text = text.replace("{w}", &gross).replace("{n}", &fehlt.to_string());
    if let Some(r) = geld(welt) {
        return Some(Rat { text: dazu(&text, &r), warum, eilt: in_ == 0, ..r });
    }
    // Nothing to sell: he says so in the morning, and then there is other work. To repeat it all day brings no thaler.
    (welt.stunde() < 10.).then(|| Rat { text: text.trim().into(), warum, was: ("ware", "taler".into()), art: None, tu: Wunsch::Blatt(Some(Blatt::Truhe)), eilt: false })
}
/// A letter hangs before the castle. He says what he would do, and the choice is somebody else's.
pub(super) fn fehde(welt: &Welt) -> Option<Rat> {
    use regeln::fehde::{Antwort as A, Stand};
    let f = welt.fehde().filter(|f| f.pfahl && f.stand == Stand::Brief && f.antwort.is_none())?;
    let warum = ("grund", crate::tafel::WAPPEN[f.herr as usize].to_string());
    let rat = |text: String, was: Zeichen, a: A| {
        Some(Rat { text: text.replace("{h}", f.herr.name()), warum: warum.clone(), was, art: None, tu: Wunsch::Tu(Befehl::Fehde(a)), eilt: welt.tag() + 1 >= f.bis })
    };
    if let Some(h) = welt.fehdefreund().filter(|_| welt.fehde_geht(A::Hilfe)) {
        let text = heute(
            welt,
            &[
                "{h} droht uns mit einer Fehde. {f} schuldet uns noch einen Gefallen. Bitten wir um Hilfe!",
                "{h} droht uns mit einem Angriff. Vielleicht schickt uns {f} fünf Leute, wenn wir darum bitten.",
                "{h} droht uns mit einer Fehde. Ob uns {f} wohl zu Hilfe kommt?",
            ],
        );
        return rat(text.replace("{f}", h.name()), ("grund", crate::tafel::WAPPEN[h as usize].into()), A::Hilfe);
    }
    let wachen = welt.dorf().filter(|m| welt.ist_wache(m)).count();
    let n = welt.suehne();
    if welt.fehde_geht(A::Suehne) && (wachen < 4 || welt.taler > 3 * n) {
        let text = heute(
            welt,
            &[
                "Geben wir die {n} Taler her, dann beendet {h} die Fehde.",
                "{h} lässt uns in Frieden, wenn wir die {n} Taler zahlen.",
                "{h} will {n} Taler. Bieten wir sie an, dann haben wir Frieden.",
            ],
        );
        return rat(text.replace("{n}", &n.to_string()), ("ware", "taler".into()), A::Suehne);
    }
    rat(
        heute(
            welt,
            &[
                "{h} will angreifen. Ich rate Euch, standzuhalten.",
                "{h} droht uns, Herrschaft. Halten wir stand, ich bleib bei Euch.",
                "{h} droht mit einer Fehde. Verteidigen wir unser Dorf.",
            ],
        ),
        ("knopf", "wache".into()),
        A::Standhalten,
    )
}
/// The wall, one step at a time: the ring, a hole in it, stone, a roof on top.
pub(super) fn mauer(welt: &Welt) -> Option<Rat> {
    let angst = ("grund", "angst".to_string());
    let rat = |text: String, was: Zeichen, tu: Wunsch| Some(Rat { text, warum: angst.clone(), was, art: None, tu, eilt: false });
    let (steht, alle) = welt.wehrfortschritt();
    if let Some(b) = welt.bauten.iter().find(|b| b.wehr.as_ref().is_some_and(|w| w.bruch)) {
        let stoff = if b.stufe == 0 { Ware::Stamm } else { Ware::Stein };
        if welt.bestand(stoff) == 0 {
            return abhilfe(welt, stoff, 1).map(|r| Rat {
                text: dazu(&format!("Unsere Mauer hat ein Loch, und zum Flicken brauchen wir noch {}.", stoff.name()), &r),
                warum: angst.clone(),
                eilt: true,
                ..r
            });
        }
        return None;
    }
    if welt.ring_fehlt() {
        // Roofs come before points.
        let kann = welt.eingefuehrt(Art::Mauer) && alle == 0 && welt.bestand(Ware::Stamm) >= 16 && welt.einwohner() >= 24;
        return kann.then(|| Rat { was: ("knopf", "ring".into()), ..neubau(Art::Mauer, false) });
    }
    if steht < alle {
        return None;
    }
    if !welt.ring.zu {
        return rat(
            heute(welt, &["Lasst die Lücke in unserer Mauer schließen.", "Schließt bitte die Lücke in der Mauer, bevor jemand hindurchkommt."]),
            ("bau", "palisade".into()),
            Wunsch::Luecke,
        );
    }
    let (stufe, _, _) = welt.ausbau()?;
    let (was, soll, text) = if stufe == 1 {
        (Ware::Stein, 20, heute(welt, &["Ich würd die Palisade zur Steinmauer ausbauen lassen.", "Mit einer Mauer aus Stein wären wir besser geschützt. Baut die Palisade aus."]))
    } else {
        (
            Ware::Bretter,
            40,
            heute(welt, &["Wir haben genug Bretter, um der Wache einen Wehrgang auf die Mauer zu bauen.", "Lasst der Wache einen Wehrgang aus Brettern auf die Mauer bauen."]),
        )
    };
    if welt.bestand(was) < soll {
        return None;
    }
    rat(text, ("knopf", "ausbau".into()), Wunsch::Tu(Befehl::Ausbau))
}
/// Robbers and fire: he talks of nothing else, and shows where one can still do something.
pub(super) fn gefahr(welt: &Welt) -> Option<Rat> {
    let raeuber = || ("gesicht", "raeuber".to_string());
    let rat = |text: String, warum: Zeichen, was: Zeichen, tu: Wunsch| Some(Rat { text, warum, was, art: None, tu, eilt: true });
    let suche = || ("knopf", "suche".to_string());
    if welt.alarm() {
        let ort = welt.brennpunkt()?;
        let text = if !welt.dorf().any(|m| welt.ist_wache(m)) {
            heute(
                welt,
                &[
                    "Wir werden angegriffen und haben keine Wache. Hier kommen sie, Herrschaft!",
                    "Unser Dorf wird angegriffen und wir haben keine Wache.",
                    "Wir haben keine Wache, Herrschaft! Hier kommen die Angreifer.",
                ],
            )
        } else if welt.dorf().any(|m| m.gegner.is_some()) {
            heute(welt, &["Im Dorf wird gekämpft. Ich zeig Euch, wo.", "Sie greifen uns an! Hier kämpfen unsere Leute.", "Unsere Leute kämpfen. Schaut hier nach ihnen."])
        } else {
            heute(welt, &["Wir werden angegriffen! Hier kommen sie.", "Sie greifen unser Dorf an! Ich zeig Euch die Stelle."])
        };
        return rat(text, raeuber(), suche(), Wunsch::Hin(ort));
    }
    if let Some(b) = welt.bauten.iter().filter(|b| b.brand() > 0.).max_by(|a, b| a.brand().total_cmp(&b.brand())) {
        let text = texte::haus(&heute(welt, &["{Der} brennt! Ich zeig Euch, wo.", "{n}: Es brennt, Herrschaft! Hier seht Ihr, wo."]), b.art);
        return rat(text, ("grund", "angst".into()), suche(), Wunsch::Hin(b.ort));
    }
    if welt.vorsorge_moeglich() {
        let g = welt.gehoertes().or(welt.getuschel())?.mensch;
        let text = if welt.vorhaben.as_ref().is_some_and(|v| welt.feige(v.koepfe)) {
            heute(
                welt,
                &[
                    "Räuber sind in der Nähe. Lasst die Leute mit Mistgabeln antreten, vielleicht schreckt das die Bande ab.",
                    "Eine kleine Räuberbande ist in der Nähe. Vielleicht schrecken wir sie mit Mistgabeln ab.",
                ],
            )
        } else {
            heute(
                welt,
                &[
                    "Ein Überfall droht. Hört Euch an, was die Leute gesehen haben, und entscheidet, wie wir uns schützen.",
                    "Man hat Räuber gesehen. Hört Euch erst an, was die Leute erzählen. Wie wollen wir das Dorf schützen?",
                ],
            )
        };
        return rat(text, raeuber(), ("knopf", "leute".into()), Wunsch::Wahl(Wahl::Mensch(g)));
    }
    if let Some(b) = welt.banden.iter().find(|b| b.rast && b.gemeldet && !b.verfolgt && !b.verjagt && !b.entlassen)
        && welt.nachsetzen_moeglich()
        && let Some(m) = welt.leute.iter().find(|m| m.tot().is_none() && m.rolle == regeln::leute::Rolle::Raeuber(b.id))
    {
        let text = heute(welt, &["Die Räuber rasten noch im Wald. Schicken wir die Wache hinterher?", "Die Räuber machen Rast. Sollen unsere Wachen ihnen nachsetzen?"]);
        return rat(text, raeuber(), ("knopf", "wache".into()), Wunsch::Wahl(Wahl::Mensch(m.id)));
    }
    let g = &welt.geschichte;
    let turm = welt.bauten.iter().any(|b| b.art == Art::Wachturm);
    if g.ueberfaelle > 0 && welt.tag() < g.letzter_ueberfall + 3 && !turm && welt.eingefuehrt(Art::Wachturm) && welt.haushalte.iter().all(|h| h.hunger() <= 0.) {
        let text = heute(
            welt,
            &["Baut einen Wachturm, Herrschaft. Die Räuber kennen den Weg zu uns.", "Lasst uns einen Wachturm bauen, damit wir die Räuber beim nächsten Mal früher sehen."],
        );
        return Some(Rat { text, eilt: false, ..neubau(Art::Wachturm, false) });
    }
    None
}
