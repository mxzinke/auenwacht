//! Feuds, pay, spears and walls.
use super::*;

/// Spears missing in all towers together, and the empty places and the sites counted in:
/// the dealer only comes every few days.
pub fn spiesse(welt: &Welt) -> u16 {
    let tuerme = welt.bauten.iter().filter(|b| b.art == Art::Wachturm && !b.abriss);
    let soll: u16 = tuerme.map(|b| (b.art.plan().haende as u16).saturating_sub(b.lager[Ware::Waffen])).sum();
    soll.saturating_sub(auf_dem_weg(welt))
}
/// Spears that are ours and on no tower yet: in a store, beside the dealer's wagon, in somebody's hands.
pub fn auf_dem_weg(welt: &Welt) -> u16 {
    let liegt: u16 = welt.bauten.iter().filter(|b| b.art != Art::Wachturm).map(|b| b.lager[Ware::Waffen]).sum();
    let steht: u16 = welt.dinge.iter().filter(|d| d.ware == Ware::Waffen).map(|d| d.menge).sum();
    let getragen: u16 = welt.dorf().filter_map(|m| m.traegt).filter(|t| t.0 == Ware::Waffen).map(|t| t.1).sum();
    liegt + steht + getragen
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
            "{w} ist Zahltag, und es fehlen {n}. Die Wache kann zählen, ich hab es ihr leider beigebracht. ",
            "Für den Sold fehlen {n} Taler. Ich hab in den Beutel gerufen, es hallte. ",
            "{w} will die Wache Geld sehen. {n} mehr, als wir haben. ",
        ],
    );
    let wann = texte::in_tagen(in_);
    let gross = wann[..1].to_uppercase() + &wann[1..];
    let text = text.replace("{w}", &gross).replace("{n}", &fehlt.to_string());
    if let Some(r) = geld(welt) {
        return Some(Rat { text: dazu(&text, &r), warum, eilt: in_ == 0, ..r });
    }
    // Nothing to sell: he says so in the morning, and then there is other work. To repeat it all day brings no thaler.
    (welt.stunde() < 10.).then(|| Rat { text: text.trim().into(), warum, was: ("ware", "taler".into()), art: None, tu: Wunsch::Blatt(Some(Blatt::Beutel)), eilt: false })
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
                "{h} will Streit. {f} schuldet uns einen Gefallen. Lassen wir die zwei miteinander reden!",
                "Allein gegen {h}? Bitten wir {f} um fünf Leute. Ich zeig ihnen, wo vorn ist.",
                "Schreiben wir {f}! Ich habe schon angefangen. Bis „Hilfe“ bin ich gekommen.",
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
                "{n} Taler, und {h} ist wieder nett. Für das Geld bekommt man keine zwei neuen Zähne. Zahlen wir!",
                "Zahlen wir, Herrschaft. Ich hab eben den Helm probiert. Er geht nicht mehr ab.",
                "Zahlen wir die {n}. Danach gibt es ein Fest, und {h} bringt nie etwas mit.",
            ],
        );
        return rat(text.replace("{n}", &n.to_string()), ("ware", "taler".into()), A::Suehne);
    }
    rat(
        heute(
            welt,
            &[
                "{h} kommt mit Leuten, wir haben eine Mauer und mich. Das muss reichen. Standhalten!",
                "Standhalten, Herrschaft! Ich bleib bei Euch. Könntet Ihr ein Stück zurücktreten?",
                "Soll {h} doch kommen. Ich hab das Tor geölt. Nein, wartet, das war verkehrt.",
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
            return abhilfe(welt, stoff, 4, 1).map(|r| Rat {
                text: dazu(&format!("In der Mauer ist ein Loch, und zum Flicken fehlt {}.", stoff.name()), &r),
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
            heute(
                welt,
                &["Die Gans ist viermal durchs Loch in der Mauer. Macht es zu, Herrschaft!", "Vorn ein Tor mit drei Riegeln, hinten steht alles offen. Zieht den Ring zu!"],
            ),
            ("bau", "palisade".into()),
            Wunsch::Luecke,
        );
    }
    let (stufe, _, _) = welt.ausbau()?;
    let (was, soll, text) = if stufe == 1 {
        (
            Ware::Stein,
            20,
            heute(
                welt,
                &["Der Pfahl wackelt. Ich halt ihn. Baut Ihr so lang die Mauer aus Stein?", "Der Specht sitzt in unserer Mauer und klopft. Mit Stein passiert das nur einmal."],
            ),
        )
    } else {
        (
            Ware::Bretter,
            40,
            heute(
                welt,
                &[
                    "Ein Dach über den Wehrgang, bitte! Sonst läuft mir beim nächsten Regen der Helm voll.",
                    "Oben auf der Mauer zieht es. Die Wache trägt schon drei Hüte. Bretter drüber!",
                ],
            ),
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
                    "Ich zähle null Spieße. Mich hab ich gar nicht erst mitgezählt.",
                    "Wir haben keine Wache. Ich hab laut gebellt. Sie haben zurückgebellt.",
                    "Keiner da, der sie aufhält. Ich hab die Tür zugemacht. Von innen.",
                ],
            )
        } else if welt.dorf().any(|m| m.gegner.is_some()) {
            heute(
                welt,
                &[
                    "Sie prügeln sich! Ich halte die Mäntel.",
                    "Ich seh nichts, ich steh hinter dem Fass. Wie steht es?",
                    "Der eine hat einen Topf auf dem Kopf. Zielt daneben, der Topf ist unserer!",
                ],
            )
        } else {
            heute(welt, &["Räuber! Die Wachen laufen schon. Ich laufe auch, nur anders herum.", "Da sind sie! Ich hab ins Horn geblasen. Es war die Gießkanne."])
        };
        return rat(text, raeuber(), suche(), Wunsch::Hin(ort));
    }
    if let Some(b) = welt.bauten.iter().filter(|b| b.brand > 0.).max_by(|a, b| a.brand.total_cmp(&b.brand)) {
        let text = texte::haus(
            &heute(
                welt,
                &["{Der} brennt! Alle mit Eimern unterwegs. Ich halte die Leiter. Wo ist die Leiter?", "{n} brennt! Ich hab meinen Tee draufgeschüttet. Es war zu wenig Tee."],
            ),
            b.art,
        );
        return rat(text, ("grund", "angst".into()), suche(), Wunsch::Hin(b.ort));
    }
    if welt.vorsorge_moeglich() {
        let g = welt.gehoertes().or(welt.getuschel())?.mensch;
        let text = if welt.vorhaben.as_ref().is_some_and(|v| welt.feige(v.koepfe)) {
            heute(
                welt,
                &[
                    "Räuber am Waldfeuer, Herrschaft. Vier Mistgabeln dürften reichen. Ich zähl von hier aus.",
                    "Da draußen brät einer Wurst, und keiner von uns. Vier Mistgabeln an die Gasse, dann überlegen sie es sich!",
                ],
            )
        } else {
            heute(
                welt,
                &[
                    "Feuer im Wald, und es singt. Heute Nacht kommen sie. Mistgabeln, Topfdeckel oder alles in die Burg?",
                    "Die Räuber packen schon die leeren Säcke ein. Herrschaft, Eure Befehle?",
                ],
            )
        };
        return rat(text, raeuber(), ("knopf", "leute".into()), Wunsch::Wahl(Wahl::Mensch(g)));
    }
    if let Some(b) = welt.banden.iter().find(|b| b.rast && b.gemeldet && !b.verfolgt && !b.verjagt && !b.entlassen)
        && welt.nachsetzen_moeglich()
        && let Some(m) = welt.leute.iter().find(|m| m.tot.is_none() && m.rolle == regeln::leute::Rolle::Raeuber(b.id))
    {
        let text = heute(
            welt,
            &[
                "Rauch im Wald! Sie schlafen auf unseren Säcken. Bis zum Abend sitzen sie da, dann sind sie weg.",
                "Der Rauch da drüben riecht nach unserem Speck. Holen wir ihn zurück? Bis zum Abend geht es noch.",
            ],
        );
        return rat(text, raeuber(), ("knopf", "wache".into()), Wunsch::Wahl(Wahl::Mensch(m.id)));
    }
    let g = &welt.geschichte;
    let turm = welt.bauten.iter().any(|b| b.art == Art::Wachturm);
    if g.ueberfaelle > 0 && welt.tag() < g.letzter_ueberfall + 3 && !turm && welt.eingefuehrt(Art::Wachturm) && welt.haushalte.iter().all(|h| h.hunger <= 0.) {
        let text = heute(welt, &["Die kommen wieder. Sie kennen den Weg. Baut einen Wachturm!", "Ich hab von drinnen Wache gehalten. Baut uns einen Wachturm, Herrschaft!"]);
        return Some(Rat { text, eilt: false, ..neubau(Art::Wachturm, false) });
    }
    None
}
