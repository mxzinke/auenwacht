//! The two promises which need a separate order, and the main street.
use regeln::{
    strasse::Decke,
    wunsch::{Anliegen, Bitte, Stand},
    *,
};
fn weg(w: &Welt, b: &Bitte) -> Option<Befehl> {
    let h = w.haushalt(b.haushalt)?;
    if !w.im_matsch(h) {
        return None;
    }
    let haus = w.bau(h.haus?)?;
    let t = haus.tuer();
    if w.bauten.iter().any(|b| b.art == Art::Weg && abstand(t, b.ort) < 7.) {
        return None;
    }
    for i in 0..48 {
        let dreh = haus.dreh + i as f32 * 2.399;
        let r = 1. + i as f32 * 0.1;
        let ort = [t[0] + r * dreh.sin(), t[1] + r * dreh.cos()];
        if w.pruefe(Art::Weg, ort, dreh).is_ok() {
            return Some(Befehl::Bau { art: Art::Weg, ort, dreh });
        }
    }
    None
}
/// The street from the castle over the market to the store: gravel first, stone when there is enough.
#[allow(dead_code)]
pub fn hauptstrasse(w: &Welt) -> Option<Befehl> {
    let da = |a| w.bauten.iter().any(|b| b.art == a && b.fertig());
    if !w.erlaubt(Art::Weg) || !da(Art::Steinbruch) || w.bauten.iter().any(|b| b.art == Art::Weg) {
        return None;
    }
    // Until there is a market, first just from the gate to the well. Where none finds a place, the rest as well.
    let zuege = w.hauptstrasse();
    let brunnen = &zuege[..zuege.len().min(1)];
    let zuege = if da(Art::Marktplatz) || w.tag() > 16 && w.vorschlag(brunnen, Decke::Kies).laenge <= 3. { zuege } else { brunnen };
    let stein = w.bestand(Ware::Stein);
    [Decke::Pflaster, Decke::Kies].into_iter().find_map(|decke| {
        let v = w.vorschlag(zuege, decke);
        // A full yard is enough to begin with: the rest comes while they lay it.
        let reicht = v.kosten[Ware::Stein] as u32 * 3 / 2 < stein || stein * 5 > w.ziel(Ware::Stein) * 4;
        let gut = v.laenge > 3. && reicht && (decke == Decke::Kies || da(Art::Marktplatz) && w.hauptstrasse_fest() > 0.9);
        gut.then(|| Befehl::Strasse { zuege: v.zuege, decke })
    })
}
pub fn moeglich(w: &Welt, b: &Bitte) -> bool {
    match b.was {
        Anliegen::Weg => w.bestand(Ware::Stein) > 0 && weg(w, b).is_some(),
        Anliegen::Fest => w.bestand(Ware::Wein) > 0 || wein(w).is_some(),
        _ => false,
    }
}
fn wein(w: &Welt) -> Option<Befehl> {
    let h = w.haendler.iter().find(|h| h.da && h.wagen[Ware::Wein] > 0 && w.taler >= w.kaufpreis(h, Ware::Wein) && w.bau(w.marktort()).unwrap().frei() > 0)?;
    Some(Befehl::Kaufe { haendler: h.id, ware: Ware::Wein, menge: 1 })
}
pub fn einloesen(w: &Welt) -> Option<Befehl> {
    w.bitten.iter().filter(|b| b.stand == Stand::Versprochen).find_map(|b| match b.was {
        Anliegen::Weg if (w.zeit / 20.).round() as u64 % 3 == 0 => weg(w, b),
        Anliegen::Fest if w.fest <= 0. => {
            if w.bestand(Ware::Wein) > 0 {
                Some(Befehl::Fest)
            } else if w.bau(w.marktort()).unwrap().lager[Ware::Wein] == 0 {
                wein(w)
            } else {
                None
            }
        }
        _ => None,
    })
}
