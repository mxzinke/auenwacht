//! What floats above one person. The picture, the slip at the mouse and the open panel ask the same question.
use crate::{rat, tafel, texte, truppe};
use regeln::handgriff::{Griff, Handgriff, Weil};
use regeln::leute::Rolle;
use regeln::{Art, Mensch, Welt};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anlass {
    Meister(Art),
    Einzug(bool),
    Haus,
    Bitte,
    Frage(bool),
    Geruecht,
    Wortbruch,
    Taler,
    Krank,
    Handel,
    Dieb,
    Vorschlag(Handgriff),
    Trauer,
    Lehre,
    Antwort(bool),
}
use Anlass::*;

pub fn griffe(welt: &Welt) -> Vec<Handgriff> {
    if welt.lehre().is_some() { vec![] } else { rat::griffe(welt) }
}

pub fn ueber(w: &Welt, m: &Mensch, nah: bool, vorschlaege: &[Handgriff]) -> Option<Anlass> {
    if m.tot().is_some() {
        return None;
    }
    Some(if let Some(x) = w.meister_wartet().find(|x| x.mensch == m.id) {
        Meister(x.art)
    } else if let Some(froh) = w.einzug_freut(m) {
        Einzug(froh)
    } else if w.hausfrage().is_some_and(|f| f.paar.contains(&m.haushalt)) && w.sprecher(m.haushalt) == Some(m.id) {
        Haus
    } else if (w.stunde() > 18. || w.lagerplatz()) && w.bitten.iter().any(|b| b.mensch == m.id && b.stand == regeln::wunsch::Stand::Offen) {
        Bitte
    } else if let Some(v) = w.vorfall_fragt().filter(|v| v.mensch == m.id) {
        Frage(tafel::antwort::blase(v.was) == "anliegen")
    } else if let Some(g) = w.gelegenheiten().iter().find(|g| g.mensch == m.id) {
        Frage(g.rest().is_some_and(|r| r.0 < 0.25 * r.1))
    } else if w.getuschel().is_some_and(|g| g.mensch == m.id) {
        Geruecht
    } else if w.trotzt(m.id) {
        Wortbruch
    } else if w.bitten.iter().any(|b| b.mensch == m.id && b.dank) {
        Taler
    } else if m.krank() {
        Krank
    } else if matches!(m.rolle, Rolle::Haendler(_)) {
        Handel
    } else if w.gehoerter_dieb(m) {
        Dieb
    } else if let Some(&h) = vorschlaege.iter().find(|h| h.wer == m.id) {
        Vorschlag(h)
    } else if nah && m.rolle == Rolle::Dorf && w.haushalt(m.haushalt).is_some_and(|h| h.trauer() > 0.1) {
        Trauer
    } else if nah && m.arbeit.and_then(|a| w.bau(a)).and_then(|b| b.lehre).is_some_and(|l| l.0 == m.id && w.tag() < l.1 + 2) {
        Lehre
    } else {
        return None;
    })
}

impl Anlass {
    pub fn bild(self, w: &Welt) -> (rat::Zeichen, f32) {
        let (ordner, name, px) = match self {
            Meister(a) => return (("bau", tafel::schluessel(a.name())), 46.),
            Einzug(froh) | Antwort(froh) => ("grund", if froh { "dank" } else { "groll" }, 42.),
            Haus => ("bau", "wohnhaus", 44.),
            Bitte => ("knopf", "wunsch", 42.),
            Frage(eilt) => ("knopf", if eilt { "anliegen" } else { "frage" }, 42.),
            Geruecht => ("knopf", "klatsch", 40.),
            Wortbruch => ("grund", "wortbruch", 42.),
            Taler => ("ware", "taler", 32.),
            Krank => ("grund", "krank", 30.),
            Handel => ("knopf", "markt", 36.),
            Dieb => ("knopf", "dieb", if w.gezeigt() { 44. } else { 34. }),
            Vorschlag(h) => return (rat::griffzeichen(w, &h)[1].clone(), 32.),
            Trauer => ("grund", "trauer", 34.),
            Lehre => ("grund", "lehrling", 34.),
        };
        ((ordner, name.into()), px)
    }

    fn satz(self, w: &Welt) -> String {
        match self {
            Meister(a) => return texte::haus("Ich möchte gern {bei} arbeiten.", a),
            Einzug(true) => "Wir haben ein Haus bekommen.",
            Einzug(false) => "Wir müssen noch im Zelt bleiben.",
            Haus => "Wir möchten in das neue Haus ziehen.",
            Bitte => "Ich habe eine Bitte an Euch.",
            Frage(false) => "Ich warte auf Eure Antwort.",
            Frage(true) => "Ich brauche bald Eure Antwort.",
            Geruecht => "Ich habe etwas gehört, das Ihr wissen solltet.",
            Wortbruch => "Ihr habt Euer Wort nicht gehalten.",
            Taler => "Die Taler sind unser Dank für Euer gehaltenes Wort.",
            Krank => "Ich bin krank und brauche Essen und Wärme.",
            Handel => "Ich bin zum Handeln hier.",
            Dieb => "Die Hunde haben den Dieb gehört.",
            Vorschlag(h) => {
                let art = |id| w.bau(id).map_or(Art::Wohnhaus, |b| b.art);
                match h.griff {
                    Griff::Zuerst(b) => return texte::haus("Sollen wir {den} zuerst fertig bauen?", art(b)),
                    Griff::Umsetzen(_, b) => return texte::haus("Soll ich {bei} aushelfen?", art(b)),
                    Griff::Hilf(_) if h.weil == Weil::Kalt => "Wir brauchen daheim Brennholz.",
                    Griff::Hilf(_) => "Wir haben daheim nichts mehr zu essen.",
                }
            }
            Trauer => "Wir trauern um jemanden aus unserer Familie.",
            Lehre => "Ich bin noch in der Lehre.",
            Antwort(true) => "Wir freuen uns über Eure Entscheidung.",
            Antwort(false) => "Eure Entscheidung ärgert uns.",
        }
        .into()
    }
    fn zeile(self, w: &Welt) -> (rat::Zeichen, String) {
        (self.bild(w).0, self.satz(w))
    }
}

/// A reaction can be seen at the same time as a request. The dots and the pennant belong to combat.
pub fn erklaerung(w: &Welt, m: &Mensch) -> Vec<(rat::Zeichen, String)> {
    let mut v = vec![];
    if let Some(a) = ueber(w, m, true, &griffe(w)) {
        v.push(a.zeile(w));
    }
    if m.drin.is_none()
        && let Some(r) = w.regungen().find(|r| r.mensch == m.id)
    {
        v.push(Antwort(r.froh).zeile(w));
    }
    if w.gefecht() && truppe::kaempft(w, m) {
        if let Some((n, feind)) = truppe::lebenspunkte(w, m) {
            v.push((("", String::new()), kraft(n, feind)));
        }
    }
    if let Some(r) = w.unsere_rotten().find(|r| r.leute.contains(&m.id)) {
        v.push((("", String::new()), tafel::rottenwort(r)));
    }
    v
}

fn kraft(n: usize, feind: bool) -> String {
    let farbe = if feind { "roten" } else { "blauen" };
    format!("Die {farbe} Punkte zeigen die Lebenskraft ({n}/3).")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jedes_kopfzeichen_hat_einen_satz() {
        let w = Welt::neu(1);
        let griff = |griff, weil| Vorschlag(Handgriff { wer: 1, griff, weil });
        let haus = w.bauten[0].id;
        for (warum, bild, wort) in [
            (Meister(Art::Schmiede), "schmiede", "Schmiede"),
            (Einzug(true), "dank", "Haus"),
            (Einzug(false), "groll", "Zelt"),
            (Antwort(true), "dank", "freuen"),
            (Antwort(false), "groll", "ärgert"),
            (Haus, "wohnhaus", "ziehen"),
            (Bitte, "wunsch", "Bitte"),
            (Frage(true), "anliegen", "bald"),
            (Frage(false), "frage", "Antwort"),
            (Geruecht, "klatsch", "gehört"),
            (Wortbruch, "wortbruch", "nicht gehalten"),
            (Taler, "taler", "Taler"),
            (Krank, "krank", "krank"),
            (Handel, "markt", "Handeln"),
            (Dieb, "dieb", "Dieb"),
            (griff(Griff::Zuerst(haus), Weil::Fast), "zuerst", "zuerst"),
            (griff(Griff::Umsetzen(1, haus), Weil::Muessig), "leute", "aushelfen"),
            (griff(Griff::Hilf(1), Weil::Kalt), "brennholz", "Brennholz"),
            (griff(Griff::Hilf(1), Weil::Hunger), "kohl", "essen"),
            (Trauer, "trauer", "trauern"),
            (Lehre, "lehrling", "Lehre"),
        ] {
            let ((_, name), satz) = warum.zeile(&w);
            assert_eq!(name, bild);
            assert!(satz.contains(wort) && !satz.contains('{') && satz.ends_with(['.', '?']), "{warum:?} {satz}");
        }
        for n in 1..=3 {
            for feind in [true, false] {
                let s = kraft(n, feind);
                assert!(s.contains(&format!("{n}/3")) && s.contains(if feind { "roten" } else { "blauen" }));
            }
        }
    }

    #[test]
    fn das_muenzzeichen_bleibt_nur_bis_zum_dank() {
        use regeln::wunsch::{Anliegen, Bitte as Wunsch, Stand};
        let mut w = Welt::neu(1);
        let m = w.dorf().find(|m| m.id != 0 && m.tauglich()).unwrap().clone();
        w.bitten.push(Wunsch {
            id: 17,
            mensch: m.id,
            haushalt: m.haushalt,
            name: m.name.clone(),
            was: Anliegen::Dach,
            stand: Stand::Gehalten,
            bis: 0.,
            lohn: 6,
            dank: true,
            trotz: 0.,
            mal: 1,
            besorgt: true,
            seit: 0.,
            still: false,
        });
        assert_eq!(ueber(&w, &m, false, &[]), Some(Taler));
        assert!(erklaerung(&w, &m).contains(&Taler.zeile(&w)));
        w.bitten.last_mut().unwrap().dank = false;
        assert!(!erklaerung(&w, &m).contains(&Taler.zeile(&w)));
    }
}
