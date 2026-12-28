//! Villages from before the calendar: their year had sixteen days, four to a season, and began in March. They wake up in the
//! same season, as far into it as they were, and at the same hour. What is still to come stays as many days away as it was,
//! and who is so many years old stays so.
use super::{JAHRESZEIT, RUNDE, im_jahre};
use crate::TAG;
use serde_json::Value;

/// From this number on a save counts by the calendar.
pub(crate) const FASSUNG: u8 = 4;
/// Days of a season back then.
const ALT: u32 = 4;

/// Which day an old one has become.
pub fn neuer_tag(alt: u32) -> u32 {
    let (jahr, zeit, tag) = (alt / (4 * ALT), alt / ALT % 4, alt % ALT);
    let neu = im_jahre(jahr, zeit * JAHRESZEIT + (2 * tag + 1) * JAHRESZEIT / (2 * ALT));
    // The very first spring only begins in April: from there to the end of May it has just as many days as it had.
    if alt < ALT { alt.min(im_jahre(0, JAHRESZEIT) - 1) } else { neu }
}
/// How a day or a moment is carried over. Nought means never and stays.
#[derive(Clone, Copy)]
enum Art {
    /// A moment in seconds: as far from now as it was.
    Moment,
    /// A day, counted from nought or from one: as far from today as it was.
    Tag,
    /// A day long past from which somebody counts the years, or that stands in a book: it keeps its place in the year.
    Alter,
    /// The first pay day. The year among friends begins with it.
    Zahltag,
}
/// Where they are. A star goes through a list.
const STELLEN: &[(Art, &str)] = &[
    (
        Art::Moment,
        "zeit begraben buehne letzte_szene letzter_anlass abbrueche.*.seit anreise.*.1 banden.*.seit bitten.*.bis bitten.*.seit bitten.*.trotz dinge.*.seit \
         feier.ab feier.bis feier.feuer feier.hoch geschichte.bote geschichte.gewerk_seit gespielt.bis gruendung.lehren.dran.1 herrschaften.liste.*.dorf.ruhe_bis herrschaften.liste.*.offen_bis herrschaften.zuege.*.ab herrschaften.zuege.*.seit land.gebiete.*.kauf meister.*.bis meldungen.*.zeit muhme.seit \
         requisiten.*.gerufen staende.*.ab szene.bis vorfall.bis winter.feuer.1 winter.rutsch winter.stuben.1",
    ),
    (
        Art::Tag,
        "baumeister.fort bauten.*.kalt_bis bauten.*.lehre.1 bauten.*.loch.* bauten.*.pflege bauten.*.tenne.heu bauten.*.tenne.huehner bauten.*.tenne.mist bauten.*.tenne.tag \
         fehden.laeuft.ab fehden.laeuft.bis fehden.laeuft.seit fehden.stadt gegengabe.0 geruecht.tag gesucht.2 geschichte.befohlen geschichte.erwischt geschichte.gaben \
         geschichte.letzter_dieb geschichte.letzter_ueberfall geschichte.letztes_fest geschichte.rache geschichte.sieg haushalte.*.besteuert haushalte.*.gegessen haushalte.*.gepackt haushalte.*.gestundet \
         herberge.gefegt herrschaften.liste.*.gedaechtnis.*.tag herren.angebot.bis herren.angebot.seit herren.auftrag.bis herren.auftrag.seit herren.naechster kasse.geht.1 kasse.maurer kasse.misstrauen kasse.tag \
         leben.geht.1 leben.letzte leute.*.gross leute.*.laeuft leute.*.sold leute.*.tagwerk.tag leute.*.uebung nachbarfuhre.da.kommt nachtgast.tag plaene.kirchweih schwung.1 steuer.letzter_fall steuer.runde steuer.tag \
         taten.*.tag verschlafen.*.1 vieh.kaelber.*.tag winter.markt",
    ),
    (
        Art::Alter,
        "bauten.*.kirche.beginn bauten.*.kirche.fertig bauten.*.kirche.zuletzt chronik.*.tag geschichte.frei graeber.*.tag haushalte.*.geburt haushalte.*.kind.tag \
         haushalte.*.seit herren.seit.* jahrbuch.gelesen.komisch.tag jahrbuch.gelesen.seit jahrbuch.seite.komisch.tag jahrbuch.seite.seit leute.*.da szenen.*.2 vorfaelle.*.1",
    ),
    (Art::Zahltag, "kasse.ab"),
];

/// Carries every day and moment in an old save over into the calendar.
pub(crate) fn umrechnen(stand: &mut Value) {
    let Some(zeit) = stand["zeit"].as_f64().filter(|z| (0. ..1e9).contains(z)) else { return };
    let heute = (zeit / TAG as f64) as u32;
    let versatz = neuer_tag(heute) - heute;
    for (art, orte) in STELLEN {
        for ort in orte.split_whitespace() {
            besuche(stand, ort, &mut |v| neu(v, *art, heute, versatz));
        }
    }
}
fn besuche(v: &mut Value, ort: &str, tu: &mut dyn FnMut(&mut Value)) {
    if ort.is_empty() {
        return tu(v);
    }
    let (kopf, rest) = ort.split_once('.').unwrap_or((ort, ""));
    match v {
        Value::Array(a) if kopf == "*" => a.iter_mut().for_each(|x| besuche(x, rest, tu)),
        Value::Array(a) => {
            if let Some(x) = kopf.parse::<usize>().ok().and_then(|i| a.get_mut(i)) {
                besuche(x, rest, tu)
            }
        }
        Value::Object(o) => {
            if let Some(x) = o.get_mut(kopf) {
                besuche(x, rest, tu)
            }
        }
        _ => {}
    }
}
fn neu(v: &mut Value, art: Art, heute: u32, versatz: u32) {
    if let Art::Moment = art {
        if let Some(x) = v.as_f64().filter(|x| *x > 0.) {
            *v = (x + versatz as f64 * TAG as f64).into();
        }
        return;
    }
    let Some(alt) = v.as_u64().and_then(|x| u32::try_from(x).ok()).filter(|x| *x > 0) else { return };
    let gleich_weit = alt.saturating_add(versatz);
    let vorbei = alt <= heute + 1;
    *v = match art {
        Art::Alter if vorbei => neuer_tag(alt - 1) + 1,
        Art::Zahltag => (if vorbei { neuer_tag(alt - 1) } else { gleich_weit - 1 }).next_multiple_of(RUNDE) + 1,
        _ => gleich_weit,
    }
    .into();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kalender::{JAHR, gang, jahr, jahreszeit};
    #[test]
    fn jeder_alte_tag_bleibt_in_seiner_jahreszeit() {
        for alt in 0..10 * 16 {
            let neu = neuer_tag(alt);
            assert!(neu < neuer_tag(alt + 1) && neu >= alt, "Tag {alt} wird {neu}");
            assert_eq!((jahr(neu), jahreszeit(neu)), (alt / 16, alt / 4 % 4), "Tag {alt} wird {neu}");
            // As far into it, but for half a day at noon. The very first spring begins in April.
            let anteil = |g: f32| (g * 4.).fract();
            let (a, b) = (anteil((alt as f32 + 0.5) / 16.), anteil(gang((neu as f64 + 0.5) * TAG as f64)));
            assert!(alt < 4 || (a - b).abs() < 0.6 / JAHRESZEIT as f32, "Tag {alt} wird {neu}: {a} und {b}");
        }
    }
    #[test]
    fn fristen_bleiben_und_alter_waechst_mit() {
        let mut v = serde_json::json!({
            "zeit": 37.5 * 1080., "bitten": [{ "bis": 38.25 * 1080., "trotz": 0. }], "herren": { "auftrag": { "seit": 35, "bis": 41 }, "seit": [0, 22, 38] },
            "haushalte": [{ "seit": 0, "kind": { "tag": 30, "mutter": 7 }, "geburt": 30, "gegessen": 37 }], "leben": { "geht": [12, 39] }, "gegengabe": null,
            "winter": { "stuben": [1.5, 39. * 1080.], "streng": 3 }, "kasse": { "ab": 25 }, "gesucht": ["Kraemer", "Bier", 39]
        });
        umrechnen(&mut v);
        // Day 37 was the second of summer in the third year, and is the third of six now.
        let heute = neuer_tag(37);
        assert_eq!((heute, v["zeit"].as_f64().unwrap()), (im_jahre(2, JAHRESZEIT + 3 * JAHRESZEIT / 8), (heute as f64 + 0.5) * 1080.));
        let n = |p: &str| v.pointer(p).unwrap().as_f64().unwrap();
        assert_eq!(n("/bitten/0/bis") - n("/zeit"), 0.75 * 1080.);
        assert_eq!((n("/bitten/0/trotz"), n("/herren/seit/0"), n("/haushalte/0/seit")), (0., 0., 0.));
        assert_eq!((n("/herren/auftrag/bis") as u32 - heute, n("/leben/geht/1") as u32 - heute, n("/leben/geht/0")), (4, 2, 12.));
        assert_eq!((n("/winter/stuben/1") - n("/zeit"), n("/winter/streng")), (1.5 * 1080., 3.));
        assert_eq!((n("/haushalte/0/gegessen") as u32, n("/haushalte/0/kind/mutter")), (heute, 7.));
        // Half a year old before, half a year old now.
        let alter = heute + 1 - n("/haushalte/0/kind/tag") as u32;
        assert!((alter as f32 / JAHR as f32 - 8. / 16.).abs() < 0.06, "{alter} Tage alt");
        assert_eq!((n("/kasse/ab") as u32 % RUNDE, n("/gesucht/2") as u32 - heute), (1, 2));
    }
}
