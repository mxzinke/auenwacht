//! What goes to and fro between us and the other lords: their messengers with the two answers, ours with what he is to say, and what
//! a lord wants who has beaten us.
use super::*;
use regeln::herrschaft::boten::{Bote, Botenstand};
use regeln::herrschaft::vertrag::Angebot;
use regeln::herrschaft::{Herrschaft, Kunde, Seite};

/// Those who stand before our castle and wait for a word.
pub(super) fn wartende(welt: &Welt) -> impl Iterator<Item = (&Herrschaft, &Bote)> {
    let da = |b: &&Bote| b.an == Seite::Wir && b.stand == Botenstand::Wartet && b.antwort.is_none();
    welt.herrschaften.boten.iter().filter(da).filter_map(|b| match b.von {
        Seite::Herr(n) => welt.herrschaft(n).map(|h| (h, b)),
        Seite::Wir => None,
    })
}
/// What hangs at the edge of the picture until it has been answered: a messenger, or a lord who has beaten us.
pub(super) fn zettel(welt: &Welt) -> Vec<(u32, regeln::welt::Meldung)> {
    let meldung = |h: &Herrschaft, k, ort| regeln::welt::Meldung { zeit: welt.zeit, was: Was::Herrschaft(h.nr, h.name.clone(), k), ort, nr: 0 };
    let mut v: Vec<_> = wartende(welt).filter_map(|(h, b)| b.mensch.map(|m| (m, meldung(h, Kunde::Bote(b.was), b.wo)))).collect();
    if let Some((f, h)) = welt.herrschaften.forderung.and_then(|f| Some((f, welt.herrschaft(f.nr)?))) {
        v.push((FORDERUNG, meldung(h, Kunde::Forderung(f.taler), h.platz.ort)));
    }
    v
}
/// Far above every person, below the winter.
const FORDERUNG: u32 = u32::MAX - 2000;
/// Where a click on news of another lord leads: to whoever waits here, or to the sheet of their castle.
pub(super) fn hin(welt: &Welt, nr: u8, k: &Kunde) -> Option<Wunsch> {
    match k {
        Kunde::Bote(_) => wartende(welt).find(|(h, _)| h.nr == nr).and_then(|(_, b)| b.mensch).map(|m| Wunsch::Wahl(Wahl::Mensch(m))),
        Kunde::Forderung(_) | Kunde::Besiegt | Kunde::Antwort(..) | Kunde::Gaert => welt.herrschaft(nr)?.dorf.bauten.first().map(|b| Wunsch::Wahl(Wahl::Nachbar(b.id))),
        _ => None,
    }
}
pub(super) fn stempel(welt: &Welt, h: &mut impl std::hash::Hasher) {
    for b in &welt.herrschaften.boten {
        (b.id, b.stand as u8, b.antwort, b.mensch).hash(h);
    }
    (welt.herrschaften.forderung.map(|f| (f.nr, f.taler)), welt.taler / 5).hash(h);
}
/// The first sum he would probably take, or else the most we have.
fn reicht(welt: &Welt, nr: u8, summen: &[i32], was: impl Fn(i32) -> Angebot) -> Option<(Angebot, f32)> {
    let v: Vec<_> = summen.iter().filter_map(|&t| welt.botenrat(nr, was(t)).ok().map(|r| (was(t), r))).collect();
    v.iter().find(|x| x.1 > 3.).or(v.last()).copied()
}
/// Nobody knows, but one has a feeling.
fn ahnung(r: f32) -> &'static str {
    if r > 3. {
        "Sie sagen wahrscheinlich ja."
    } else if r > -6. {
        "Es kann gut sein, dass sie ablehnen."
    } else {
        "Sie lehnen wahrscheinlich ab."
    }
}
impl Werk {
    /// What the messenger has to say, and yes or no.
    pub(super) fn botenfrage(&self, welt: &Welt, mensch: u32) -> Option<Gd<PanelContainer>> {
        let (h, b) = wartende(welt).find(|(_, b)| b.mensch == Some(mensch))?;
        let mut r = self.rahmen("sprechblase", 11.);
        let mut t = self.stapel(8);
        let mut z = self.zeile(10);
        z.add_child(&self.bild(crate::wappen::schild(crate::wappen::von(&h.wappen), 54.), 54., &format!("Das Wappen von {}", h.name)));
        z.add_child(&self.satz(&texte::bote::spruch(h, &b.was), 17, 220.));
        t.add_child(&z);
        let kostet = if let Angebot::Handel(_, _, n) | Angebot::Tribut(n) = b.was { n } else { 0 };
        for (ja, wort) in [(true, texte::bote::ja(&b.was)), (false, texte::bote::nein(&b.was))] {
            let mut k = self.wortknopf(wort, 282., Wunsch::Tu(Befehl::Antwort(b.id, ja)));
            if ja && welt.taler < kostet {
                k.set_disabled(true);
                k.hinweis("Dafür reichen deine Taler nicht.");
            }
            t.add_child(&k);
        }
        r.add_child(&t);
        Some(r)
    }
    /// What one of ours could carry over to them; or he is on his way already.
    pub(super) fn botenzeile(&self, welt: &Welt, nr: u8) -> Option<Gd<HBoxContainer>> {
        let mut z = self.zeile(10);
        if let Some(b) = welt.herrschaften.boten.iter().find(|b| b.von == Seite::Wir && b.an == Seite::Herr(nr)) {
            let wort = if b.stand == Botenstand::Zurueck { "Dein Bote ist mit der Antwort auf dem Heimweg." } else { "Dein Bote ist noch zu ihnen unterwegs." };
            if let Some(m) = b.mensch.and_then(|m| welt.wer(m)) {
                z.add_child(&self.kopfknopf(m, 46., false, &m.name));
            }
            z.add_child(&self.satz(wort, 16, 230.));
            return Some(z);
        }
        let mut dazu = |ordner, name, wort: String, w: Option<(Angebot, f32)>| {
            let Some((a, r)) = w else { return };
            let ahnt = if matches!(a, Angebot::Geschenk(_)) { "" } else { ahnung(r) };
            let mut s = self.stapel(3);
            s.add_child(&self.knopf(bild(ordner, name), 52., false, format!("{wort} {ahnt}").trim(), Wunsch::Tu(Befehl::Bote(nr, a))));
            // How likely it is, seen without reading.
            if !ahnt.is_empty() {
                s.add_child(&self.balken((0.5 + r / 24.).clamp(0.06, 1.), 48., 7., if r > 3. { WEISS } else { KNAPP }));
            }
            z.add_child(&s);
        };
        let mit = |a: Option<(Angebot, f32)>| match a {
            Some((Angebot::Frieden(t) | Angebot::Heirat(t), _)) if t > 0 => format!(" Dein Bote nimmt {t} Taler mit."),
            _ => String::new(),
        };
        dazu("grund", "dank", "Einen Boten mit 10 Talern als Geschenk schicken.".into(), reicht(welt, nr, &[10], Angebot::Geschenk));
        // Peace is for those who have a quarrel.
        if welt.gunst_von(nr, Seite::Wir) < -0.5 || welt.feindlich(nr) {
            let a = reicht(welt, nr, &[0, 10, 20, 40], Angebot::Frieden);
            dazu("grund", "sicher", format!("Frieden anbieten.{}", mit(a)), a);
        }
        dazu("grund", "wort", "Ein Bündnis anbieten. Dann helft ihr euch, wenn jemand angreift.".into(), reicht(welt, nr, &[0], |_| Angebot::Bund));
        let a = reicht(welt, nr, &[0, 20, 40, 80], Angebot::Heirat);
        dazu("grund", "fest", format!("Um eine Hochzeit bitten. Eure Häuser werden eine Familie, und ohne andere Erben bekommst du einmal ihr Land.{}", mit(a)), a);
        // One threatens only whom it might impress.
        dazu("grund", "angst", "Abgaben fordern: 10 Taler jede Jahreszeit. Das nehmen sie dir übel.".into(), reicht(welt, nr, &[10], Angebot::Tribut).filter(|x| x.1 > -6.));
        (z.get_child_count() > 0).then_some(z)
    }
    /// He has beaten us and wants thalers or land.
    pub(super) fn forderungszeile(&self, welt: &Welt, nr: u8) -> Option<Gd<VBoxContainer>> {
        let f = welt.herrschaften.forderung.filter(|f| f.nr == nr)?;
        let mut t = self.stapel(8);
        t.add_child(&self.satz("Sie haben gewonnen und verlangen etwas dafür, dass sie abziehen.", 17, 300.));
        let mut k = self.wortknopf(&format!("{} Taler zahlen", f.taler), 300., Wunsch::Tu(Befehl::Nachgeben(true)));
        if welt.taler < f.taler && f.gebiet.is_some() {
            k.set_disabled(true);
            k.hinweis("Dafür reichen deine Taler nicht.");
        }
        t.add_child(&k);
        if let Some(g) = f.gebiet.and_then(|g| welt.land.gebiete.get(g)) {
            t.add_child(&self.wortknopf(&format!("„{}“ abtreten", g.name), 300., Wunsch::Tu(Befehl::Nachgeben(false))));
        }
        Some(t)
    }
}
