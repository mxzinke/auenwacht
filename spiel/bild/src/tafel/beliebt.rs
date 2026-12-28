//! How popular the lord is and how healthy the village, always in sight. A touch says why, and what comes of it.
use super::*;

/// Less than this is no arrow: the mood always breathes a little.
const REGT_SICH: f32 = 1.5;
/// Below this he is no longer liked.
const MITTE: f32 = 40.;

/// 1 it rises, -1 it falls.
fn zieht(welt: &Welt) -> i8 {
    let x = welt.beliebtheit_zieht();
    if x.abs() < REGT_SICH { 0 } else { x.signum() as i8 }
}
/// All that the two numbers and their slips show.
pub(super) fn gunststempel(welt: &Welt) -> u64 {
    stempel(|h| {
        (welt.beliebtheit().round() as i32, zieht(welt), welt.gesundheit().round() as i32, welt.verschweigen().count()).hash(h);
        (welt.haushalte.iter().filter(|h| h.koffer).count(), welt.freiwillige(), welt.aufgebot().len(), ehrlich(welt)).hash(h);
        for (g, n) in welt.beliebt_weil().into_iter().take(5) {
            (g as u8, n.round() as i32).hash(h);
        }
    })
}
/// The colour of a value between 0 and 100.
fn farbe(punkte: f32) -> Color {
    launenfarbe(punkte / 50. - 1.)
}
fn ehrlich(welt: &Welt) -> bool {
    welt.haushalte.iter().all(|h| h.zahlt() == 1.) && regeln::steuer::ehrlich(welt.steuer.gefuehlt) == 1.
}
/// What being liked does right now: taxes, volunteers, and who is leaving.
fn wirkung(welt: &Welt, gern: usize, da: usize) -> Vec<Zusatz> {
    let alle = welt.haushalte.len();
    let mut v = vec![match welt.verschweigen().count() {
        0 if ehrlich(welt) => Zusatz::neu("ware", "taler", "Alle zahlen ihre Steuer ehrlich.").wie(true),
        0 => Zusatz::neu("ware", "taler", "Wer dich mag, gibt mehr von seinem Verdienst an."),
        1 => Zusatz::neu("ware", "taler", "Eine Familie versteckt Geld vor dem Eintreiber.").wie(false),
        n if n == alle => Zusatz::neu("ware", "taler", "Alle Familien verstecken Geld vor dem Eintreiber.").wie(false),
        n => Zusatz::neu("ware", "taler", format!("{n} von {alle} Familien verstecken Geld vor dem Eintreiber.")).wie(false),
    }];
    if da > 0 {
        let wort = if gern == da {
            "Wenn du Truppen aufstellst, kommen alle freiwillig.".into()
        } else {
            format!("Wenn du Truppen aufstellst, kommen {gern} von {da} Leuten freiwillig.")
        };
        v.push(Zusatz { gut: (gern == da || 2 * gern < da).then_some(gern == da), ..Zusatz::neu("knopf", "helm", wort) });
    }
    match welt.haushalte.iter().filter(|h| h.koffer).count() {
        0 => {}
        1 => v.push(Zusatz::neu("grund", "koffer", "Eine Familie will wegziehen.").wie(false)),
        n => v.push(Zusatz::neu("grund", "koffer", format!("{n} Familien wollen wegziehen.")).wie(false)),
    }
    v
}
/// What makes people ill, or that nothing does.
fn befinden(welt: &Welt) -> Vec<Zusatz> {
    let familien = |n: usize, einzahl: &str, mehrzahl: &str| if n == 1 { format!("Eine Familie {einzahl}.") } else { format!("{n} Familien {mehrzahl}.") };
    let mut v = vec![];
    let krank = welt.dorf().filter(|m| m.krank && m.tot.is_none()).count();
    let wund = welt.dorf().filter(|m| m.wund > 0 && m.tot.is_none()).count();
    let zahl = |n: usize, wort: &str| if n == 1 { format!("Einer im Dorf ist {wort}.") } else { format!("{n} Leute sind {wort}.") };
    if krank > 0 {
        v.push(Zusatz::neu("grund", "krank", zahl(krank, "krank")).wie(false));
    }
    if wund > 0 {
        v.push(Zusatz::neu("grund", "krank", zahl(wund, "verwundet")).wie(false));
    }
    let hunger = welt.haushalte.iter().filter(|h| h.hunger > 0.).count();
    if hunger > 0 {
        v.push(Zusatz::neu("grund", "hunger", familien(hunger, "hungert", "hungern")).wie(false));
    }
    let kalt = welt.haushalte.iter().filter(|h| h.kalt > 0.3).count();
    if kalt > 0 {
        v.push(Zusatz::neu("grund", "kalt", familien(kalt, "friert", "frieren")).wie(false));
    }
    if v.is_empty() {
        v.push(Zusatz::neu("grund", "satt", "Alle sind satt, warm und gesund.").wie(true));
    }
    if krank + wund > 0 {
        v.push(Zusatz::neu("knopf", "leute", "Wer krank oder verwundet ist, fehlt bei der Arbeit."));
    }
    if welt.einwohner() >= 40 && !welt.hat(Art::Brunnenhaus) {
        v.push(Zusatz::neu("bau", "brunnenhaus", "Mit einem Brunnenhaus werden die Leute seltener krank."));
    }
    v
}
impl Werk {
    /// Picture, number and arrow of one value.
    fn wert(&self, zeichen: &str, punkte: f32, richtung: i8, eng: bool) -> Gd<HBoxContainer> {
        let px = if eng { 22. } else { 28. };
        let mut z = self.zeile(4);
        let b = self.bild(bild("grund", zeichen), px, "");
        z.add_child(&b);
        let mut l = self.text(&format!("{punkte:.0}"), if eng { 17 } else { 20 }, true);
        if punkte < MITTE {
            l.add_theme_color_override("font_color", KNAPP);
        }
        z.add_child(&l);
        if let Some(p) = pfeilname(richtung) {
            z.add_child(&self.bild(bild("grund", p), px * 0.62, ""));
        }
        z
    }
    /// Both, and a click opens the sheet where every family has its own.
    pub(super) fn gunst(&self, welt: &Welt, eng: bool) -> Gd<HBoxContainer> {
        let mut z = self.zeile(if eng { 12 } else { 18 });
        let (mag, wohl) = (welt.beliebtheit(), welt.gesundheit());
        let mut k = self.wert(if mag < MITTE { "groll" } else { "dank" }, mag, zieht(welt), eng);
        k.add_child(&self.balken(mag / 100., if eng { 44. } else { 84. }, if eng { 9. } else { 13. }, farbe(mag)));
        stumm(&k.clone().upcast());
        self.klickt(&mut k, Wunsch::Blatt(Some(Blatt::Leute)));
        let gruende: Vec<_> = welt.beliebt_weil().into_iter().filter(|g| g.1.abs() >= 0.5).take(5).collect();
        let (gern, da) = (welt.freiwillige(), welt.aufgebot().len());
        let (ich, folgen) = (self.clone(), wirkung(welt, gern, da));
        k.zettel(
            &format!("Beliebtheit {mag:.0} · {gern} von {da} freiwillig"),
            Rc::new(move || {
                let mut s = ich.stapel(6);
                s.add_child(&ich.titel("So beliebt bist du", 21, false));
                for &(g, n) in &gruende {
                    let mut z = ich.zeile(7);
                    z.add_child(&ich.bild(bild("grund", &grund(g)), 26., ""));
                    let mut l = ich.text(&if n < 0. { format!("−{:.0}", -n) } else { format!("+{n:.0}") }, 17, false);
                    l.set_custom_minimum_size(Vector2::new(32. * SCHRIFT.get(), 0.));
                    l.set_horizontal_alignment(godot::global::HorizontalAlignment::RIGHT);
                    l.add_theme_color_override("font_color", if n > 0. { GUT } else { SCHLECHT });
                    z.add_child(&l);
                    z.add_child(&ich.text(texte::grund(g), 17, false));
                    s.add_child(&z);
                }
                s.add_child(&ich.titel("So wirkt sich das aus", 19, false));
                folgen.iter().for_each(|x| s.add_child(&ich.zusatz(x)));
                s.upcast()
            }),
        );
        z.add_child(&k);
        let mut k = self.wert("gesund", wohl, 0, eng);
        stumm(&k.clone().upcast());
        self.klickt(&mut k, Wunsch::Blatt(Some(Blatt::Leute)));
        let (ich, lage) = (self.clone(), befinden(welt));
        k.zettel(
            &format!("Gesundheit {wohl:.0}"),
            Rc::new(move || {
                let mut s = ich.stapel(6);
                s.add_child(&ich.titel("So gesund ist das Dorf", 21, false));
                lage.iter().for_each(|x| s.add_child(&ich.zusatz(x)));
                s.upcast()
            }),
        );
        z.add_child(&k);
        z
    }
    /// Beside the tax: who keeps something from us, as far as it matters.
    pub(super) fn verschwiegen(&self, welt: &Welt) -> Option<Gd<HBoxContainer>> {
        let mut wer = welt.verschweigen();
        let erste = wer.next()?;
        let wort = match 1 + wer.count() {
            1 => format!("Familie {} versteckt Geld vor dem Eintreiber.", erste.name),
            n => format!("{n} Familien verstecken Geld vor dem Eintreiber."),
        };
        let mut z = self.zeile(8);
        z.add_child(&self.bild(bild("grund", "groll"), 30., ""));
        z.add_child(&self.text(&wort, 17, false));
        stumm(&z.clone().upcast());
        self.klickt(&mut z, Wunsch::Blatt(Some(Blatt::Leute)));
        z.hinweis(&umbrich("Wer dich mag, zahlt ehrlich. Klick hier und schau nach, was die Familien stört."));
        Some(z)
    }
}
