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
    // Whoever has to pay counts every single one.
    let f = welt.herrschaften.forderung;
    (f.map(|f| (f.nr, f.taler, f.gebiet, texte::bote::frist(welt.zeit, f.bis))), if f.is_some() { welt.taler } else { welt.taler / 5 }).hash(h);
}
/// The first sum he would probably take, or else the most we have.
fn reicht(welt: &Welt, nr: u8, summen: &[i32], was: impl Fn(i32) -> Angebot) -> Option<(Angebot, f32)> {
    let v: Vec<_> = summen.iter().filter_map(|&t| welt.botenrat(nr, was(t)).ok().map(|r| (was(t), r))).collect();
    v.iter().find(|x| x.1 > 3.).or(v.last()).copied()
}
/// Why our messenger cannot carry this over to them just now.
fn warum_nicht(welt: &Welt, nr: u8, a: Angebot) -> Option<String> {
    let heiratet = || welt.herrschaft(nr).is_some_and(|h| h.heiratsfaehig().is_some());
    let wort = match a {
        // A threat nobody would take seriously is not worth a sign.
        Angebot::Tribut(_) => return None,
        Angebot::Bund if welt.herrschaften.verbuendet(Seite::Wir, Seite::Herr(nr)) => "Mit ihnen bist du schon verbündet.".into(),
        Angebot::Heirat(_) if !heiratet() => "Dort ist gerade niemand alt genug zum Heiraten und noch zu haben.".into(),
        _ if !welt.bote_frei() => "Gerade hat bei uns niemand Zeit für den weiten Weg.".into(),
        Angebot::Geschenk(t) if welt.taler < t => format!("Ein Geschenk kostet {t} Taler, dir fehlen noch {}.", t - welt.taler),
        _ => return None,
    };
    Some(wort)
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
/// What it costs us or brings, and what it takes that they say yes.
fn preis_und_bedingung(welt: &Welt, nr: u8, a: Angebot, r: f32) -> Vec<Zusatz> {
    let gunst = welt.gunst_von(nr, Seite::Wir);
    let mut v = vec![];
    match a {
        Angebot::Geschenk(t) => {
            v.push(Zusatz::neu("ware", "taler", format!("Kostet {t} Taler, wir haben {}.", welt.taler)));
            v.push(Zusatz::neu("grund", "dank", "Danach mögen sie uns ein bisschen lieber."));
            return v;
        }
        Angebot::Frieden(0) | Angebot::Heirat(0) => v.push(Zusatz::neu("ware", "taler", "Kostet keine Taler.")),
        Angebot::Frieden(t) | Angebot::Heirat(t) => v.push(Zusatz::neu("ware", "taler", format!("Kostet {t} Taler, wenn sie ja sagen. Wir haben {}.", welt.taler))),
        Angebot::Bund => v.push(Zusatz::neu("ware", "waffen", "Kostet keine Taler. Aber wenn jemand sie angreift, warten sie auf unsere Leute.")),
        Angebot::Tribut(t) => {
            v.push(Zusatz::neu("ware", "taler", format!("Bringt jede Jahreszeit {t} Taler.")).wie(true));
            v.push(Zusatz::neu("grund", "groll", "Das nehmen sie uns übel, auch wenn sie nein sagen.").wie(false));
        }
        _ => {}
    }
    // As long as they would say no: what is missing.
    v.push(match a {
        _ if r > 0. => Zusatz::neu("grund", "wort", ahnung(r)),
        Angebot::Bund | Angebot::Heirat(_) => {
            let was = if a == Angebot::Bund { "Ein Bündnis" } else { "Eine Hochzeit" };
            Zusatz::neu("grund", "fehlt", format!("{was} geht erst, wenn sie uns {}.", if gunst < -1. { "wieder trauen" } else { "besser kennen" })).wie(false)
        }
        Angebot::Frieden(_) => Zusatz::neu("grund", "fehlt", "Dafür sind sie noch zu wütend. Mehr Taler oder ein Geschenk helfen.").wie(false),
        Angebot::Tribut(_) => Zusatz::neu("grund", "fehlt", "Sie zahlen erst, wenn sie sich vor unseren Leuten fürchten.").wie(false),
        _ => Zusatz::neu("grund", "wort", ahnung(r)),
    });
    v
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
        let mut dazu = |ordner, name, wort: &str, sonst: Angebot, w: Option<(Angebot, f32)>| {
            let Some((a, r)) = w else {
                // It stays where one looks for it and says what is in the way.
                if let Some(grund) = warum_nicht(welt, nr, sonst) {
                    let zusatz = vec![Zusatz::neu("grund", "fehlt", grund).wie(false)];
                    let mut k = self.knopf_mit(bild(ordner, name), 52., false, wort, self.wahlzettel(wort, zusatz), Wunsch::Tu(Befehl::Bote(nr, sonst)));
                    k.set_disabled(true);
                    k.add_theme_color_override("icon_disabled_color", Color::from_rgba(1., 1., 1., 0.4));
                    z.add_child(&k);
                }
                return;
            };
            let fragt = !matches!(a, Angebot::Geschenk(_));
            let mut s = self.stapel(3);
            s.add_child(&self.knopf_mit(bild(ordner, name), 52., false, wort, self.wahlzettel(wort, preis_und_bedingung(welt, nr, a, r)), Wunsch::Tu(Befehl::Bote(nr, a))));
            // How likely it is, seen without reading.
            if fragt {
                s.add_child(&self.balken((0.5 + r / 24.).clamp(0.06, 1.), 48., 7., if r > 3. { WEISS } else { KNAPP }));
            }
            z.add_child(&s);
        };
        dazu("grund", "dank", "Einen Boten mit einem Geschenk schicken.", Angebot::Geschenk(10), reicht(welt, nr, &[10], Angebot::Geschenk));
        // Peace is for those who have a quarrel.
        if welt.gunst_von(nr, Seite::Wir) < -0.5 || welt.feindlich(nr) {
            dazu("grund", "sicher", "Frieden anbieten.", Angebot::Frieden(0), reicht(welt, nr, &[0, 10, 20, 40], Angebot::Frieden));
        }
        dazu("grund", "wort", "Ein Bündnis anbieten. Dann helfen wir einander, wenn jemand angreift.", Angebot::Bund, reicht(welt, nr, &[0], |_| Angebot::Bund));
        let wort = "Um eine Hochzeit bitten. Unsere Häuser werden eine Familie, und ohne andere Erben bekommen wir einmal ihr Land.";
        dazu("grund", "fest", wort, Angebot::Heirat(0), reicht(welt, nr, &[0, 20, 40, 80], Angebot::Heirat));
        // One threatens only whom it might impress.
        dazu("grund", "angst", "Abgaben fordern, ein Jahr lang.", Angebot::Tribut(10), reicht(welt, nr, &[10], Angebot::Tribut).filter(|x| x.1 > -6.));
        (z.get_child_count() > 0).then_some(z)
    }
    /// He has beaten us and wants thalers or land.
    pub(super) fn forderungszeile(&self, welt: &Welt, nr: u8) -> Option<Gd<VBoxContainer>> {
        let f = welt.herrschaften.forderung.filter(|f| f.nr == nr)?;
        let h = welt.herrschaft(nr)?;
        let (land, frist) = (f.gebiet.and_then(|g| welt.land.gebiete.get(g)), texte::bote::frist(welt.zeit, f.bis));
        let mut t = self.stapel(8);
        t.add_child(&self.satz(&texte::bote::forderung(h, f.taler, land.map(|g| g.name.as_str()), welt.taler, &frist), 17, 300.));
        let mut k = self.wortknopf(&format!("{} Taler zahlen", f.taler), 300., Wunsch::Tu(Befehl::Nachgeben(true)));
        if let Some(g) = land.filter(|_| welt.taler < f.taler) {
            k.set_disabled(true);
            k.hinweis(&umbrich(&texte::bote::sonst(h, &g.name, f.taler - welt.taler, &frist)));
        }
        t.add_child(&k);
        if let Some(g) = land {
            let mut k = self.wortknopf(&format!("„{}“ abtreten", g.name), 300., Wunsch::Tu(Befehl::Nachgeben(false)));
            k.hinweis("Das Gebiet leuchtet unten auf der Karte.");
            t.add_child(&k);
        }
        Some(t)
    }
}
