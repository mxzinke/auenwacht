//! How popular the lord is and how healthy the village, always in sight. A touch says why, and what comes of it.
use super::*;
use regeln::beliebt::Dorfstand;

/// Less than this is no arrow: the mood always breathes a little.
const REGT_SICH: f32 = 1.5;
/// Below this he is no longer liked.
const MITTE: f32 = 40.;

/// 1 it rises, -1 it falls.
fn zieht(d: &Dorfstand) -> i8 {
    let x = d.zieht;
    if x.abs() < REGT_SICH { 0 } else { x.signum() as i8 }
}
/// All that the two numbers and their slips show.
pub(super) fn gunststempel(d: &Dorfstand) -> u64 {
    stempel(|h| {
        (d.familien, d.beliebtheit.round() as i32, d.beliebtheit < MITTE, zieht(d), d.gesundheit.round() as i32, d.gesundheit < MITTE).hash(h);
        (d.gefahr, d.verstecken, d.ehrlich, d.koffer, d.freiwillig, d.verfuegbar, d.hunger, d.kalt, d.krank, d.wund, d.brunnen_fehlt).hash(h);
        for &(g, n) in &d.gruende {
            (g as u8, n.to_bits()).hash(h);
        }
    })
}
pub(super) fn familie(f: &regeln::Haushalt, h: &mut impl std::hash::Hasher) {
    (f.id, &f.name, f.haus, f.laune().to_bits(), f.koffer(), f.hat_genug(), f.trauer() > 0.1, f.kind.as_ref().map(|k| &k.name)).hash(h);
    for &(g, n) in f.gruende() {
        (g as u8, n.to_bits()).hash(h);
    }
}
/// The colour of a value between 0 and 100.
fn farbe(punkte: f32) -> Color {
    launenfarbe(punkte / 50. - 1.)
}
/// What being liked does right now: taxes, volunteers, and who is leaving.
fn wirkung(d: &Dorfstand) -> Vec<Zusatz> {
    let (alle, gern, da) = (d.familien, d.freiwillig, d.verfuegbar);
    if alle == 0 {
        return vec![Zusatz::neu("knopf", "leute", "Hier wohnt noch keine Familie.")];
    }
    let mut v = vec![match d.verstecken {
        0 if d.ehrlich && alle == 1 => Zusatz::neu("ware", "taler", "Die Familie gibt ihren ganzen Verdienst an.").wie(true),
        0 if d.ehrlich => Zusatz::neu("ware", "taler", "Die Familien geben ihren ganzen Verdienst an.").wie(true),
        0 => Zusatz::neu("ware", "taler", "Wer dich mag, gibt mehr von seinem Verdienst an."),
        1 => Zusatz::neu("ware", "taler", "Eine Familie versteckt Geld vor dem Eintreiber.").wie(false),
        n if n == alle => Zusatz::neu("ware", "taler", "Alle Familien verstecken Geld vor dem Eintreiber.").wie(false),
        n => Zusatz::neu("ware", "taler", format!("{n} von {alle} Familien verstecken Geld vor dem Eintreiber.")).wie(false),
    }];
    if da > 0 {
        let wort = if d.gefahr && gern < da {
            "Bei Gefahr helfen alle. Wer nur deshalb kommt, geht danach wieder heim.".into()
        } else if da == 1 {
            if gern == 1 { "Eine Person meldet sich freiwillig.".into() } else { "Eine Person ist frei, kommt aber nur unter Zwang.".into() }
        } else if gern == 1 {
            format!("Von {da} Leuten meldet sich eine Person freiwillig.")
        } else if gern == da {
            "Wenn du Truppen aufstellst, kommen alle freiwillig.".into()
        } else {
            format!("Wenn du Truppen aufstellst, kommen {gern} von {da} Leuten freiwillig.")
        };
        v.push(Zusatz { gut: (gern == da || 2 * gern < da).then_some(gern == da), ..Zusatz::neu("knopf", "helm", wort) });
    }
    match d.koffer {
        0 => {}
        1 => v.push(Zusatz::neu("grund", "koffer", "Eine Familie will wegziehen.").wie(false)),
        n => v.push(Zusatz::neu("grund", "koffer", format!("{n} Familien wollen wegziehen.")).wie(false)),
    }
    v
}
/// What makes people ill, or that nothing does.
fn befinden(d: &Dorfstand) -> Vec<Zusatz> {
    if d.familien == 0 {
        return vec![Zusatz::neu("knopf", "leute", "Hier wohnt noch keine Familie.")];
    }
    let familien = |n: usize, einzahl: &str, mehrzahl: &str| if n == 1 { format!("Eine Familie {einzahl}.") } else { format!("{n} Familien {mehrzahl}.") };
    let mut v = vec![];
    let krank = d.krank;
    let wund = d.wund;
    let zahl = |n: usize, wort: &str| if n == 1 { format!("Eine Person ist {wort}.") } else { format!("{n} Leute sind {wort}.") };
    if krank > 0 {
        v.push(Zusatz::neu("grund", "krank", zahl(krank, "krank")).wie(false));
    }
    if wund > 0 {
        v.push(Zusatz::neu("grund", "krank", zahl(wund, "verwundet")).wie(false));
    }
    let hunger = d.hunger;
    if hunger > 0 {
        v.push(Zusatz::neu("grund", "hunger", familien(hunger, "hungert", "hungern")).wie(false));
    }
    let kalt = d.kalt;
    if kalt > 0 {
        v.push(Zusatz::neu("grund", "kalt", familien(kalt, "friert", "frieren")).wie(false));
    }
    if v.is_empty() {
        v.push(Zusatz::neu("grund", "satt", "Alle sind satt, warm und gesund.").wie(true));
    }
    if krank + wund > 0 {
        v.push(Zusatz::neu("knopf", "leute", "Wer krank oder verwundet ist, fehlt bei der Arbeit."));
    }
    if d.brunnen_fehlt {
        v.push(Zusatz::neu("bau", "brunnenhaus", "Mit einem Brunnenhaus werden die Leute seltener krank."));
    }
    v
}
impl Werk {
    /// Picture, number and arrow of one value.
    fn wert(&self, zeichen: &str, punkte: Option<f32>, richtung: i8, eng: bool) -> Gd<HBoxContainer> {
        let px = if eng { 22. } else { 28. };
        let mut z = self.zeile(4);
        let b = self.bild(bild("grund", zeichen), px, "");
        z.add_child(&b);
        let mut l = self.text(&punkte.map_or_else(|| "–".to_owned(), |p| format!("{p:.0}")), if eng { 17 } else { 20 }, true);
        if punkte.is_some_and(|p| p < MITTE) {
            l.add_theme_color_override("font_color", KNAPP);
        }
        z.add_child(&l);
        if let Some(p) = pfeilname(richtung) {
            z.add_child(&self.bild(bild("grund", p), px * 0.62, ""));
        }
        z
    }
    /// Both, and a click opens the sheet where every family has its own.
    pub(super) fn gunst(&self, d: Dorfstand, eng: bool) -> Gd<HBoxContainer> {
        let mut z = self.zeile(if eng { 12 } else { 18 });
        let (mag, wohl) = (d.beliebtheit, d.gesundheit);

        let da = d.familien != 0;
        let d = Rc::new(d);
        let mut k = self.wert(if mag < MITTE { "groll" } else { "dank" }, da.then_some(mag), zieht(&d), eng);
        if da {
            k.add_child(&self.balken(mag / 100., if eng { 44. } else { 84. }, if eng { 9. } else { 13. }, farbe(mag)));
        }
        stumm(&k.clone().upcast());
        self.klickt(&mut k, Wunsch::Familien(false));
        let (ich, lage) = (self.clone(), d.clone());
        k.zettel(
            &if da { format!("Beliebtheit {mag:.0}") } else { "Beliebtheit".into() },
            Rc::new(move || {
                let mut gruende = lage.gruende.clone();
                gruende.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
                let mut s = ich.stapel(6);
                s.add_child(&ich.titel("So beliebt bist du", 21, false));
                for &(g, n) in gruende.iter().filter(|g| g.1.abs() >= 0.5).take(5) {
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
                if lage.familien > 0 {
                    s.add_child(&ich.titel("So wirkt sich das aus", 19, false));
                }
                wirkung(&lage).iter().for_each(|x| s.add_child(&ich.zusatz(x)));
                s.upcast()
            }),
        );
        z.add_child(&k);
        let mut k = self.wert("gesund", da.then_some(wohl), d.gesundheit_zieht(), eng);
        stumm(&k.clone().upcast());
        self.klickt(&mut k, Wunsch::Familien(true));
        let ich = self.clone();
        k.zettel(
            &if da { format!("Gesundheit {wohl:.0}") } else { "Gesundheit".into() },
            Rc::new(move || {
                let mut s = ich.stapel(6);
                s.add_child(&ich.titel("So gesund ist das Dorf", 21, false));
                befinden(&d).iter().for_each(|x| s.add_child(&ich.zusatz(x)));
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
        self.klickt(&mut z, Wunsch::Familien(false));
        z.hinweis(&umbrich("Wer dich mag, zahlt ehrlich. Klick hier und schau nach, was die Familien stört."));
        Some(z)
    }
}
