//! What an answer does: whose heart it warms, who sulks and for how long; and how long somebody still waits for it.
//! Faces, signs and numbers; the words stand under the mouse.
use super::*;
use regeln::vorfall::{Sache, Vorfall};
use regeln::wirkt::{Nachhall, Wen, tage};
use regeln::wunsch::{Bitte, Stand};

/// Which bubble a story gets: the red one only if something is lost while nobody looks, else a quiet question.
pub fn blase(s: Sache) -> &'static str {
    if matches!(s, Sache::Verlaufen | Sache::Raschelt) { "anliegen" } else { "frage" }
}
/// Hours, and from a day on half days: nobody counts to fifty-nine.
pub fn dauerwort(h: f32) -> String {
    if h < 24. {
        return format!("{} h", h as i32);
    }
    let halbe = (h / 12.) as i32;
    match (halbe / 2, halbe % 2 == 1) {
        (1, false) => "1 Tag".into(),
        (n, false) => format!("{n} Tage"),
        (n, _) => format!("{n}½ Tage"),
    }
}
fn mit_zeichen(n: i32) -> String {
    if n < 0 { format!("−{}", -n) } else { format!("+{n}") }
}
fn herz(gut: Option<bool>) -> Option<Gd<Texture2D>> {
    bild("grund", if gut == Some(false) { "groll" } else { "dank" })
}
/// Everything a slip about one of them shows, taken down before somebody looks.
struct Nachklang {
    koepfe: Vec<Option<Gd<Texture2D>>>,
    name: String,
    /// The best and the worst end: glad or not, how much, one to three, and whether it lasts for days.
    danach: Vec<(bool, u8, bool)>,
}
impl Nachklang {
    fn neu(welt: &Welt, n: &Nachhall) -> Self {
        let familie = |h: u32| welt.leute.iter().filter(move |m| m.haushalt == h && m.tot().is_none());
        let eine = |h: u32| welt.haushalt(h).map_or((String::new(), 0.), |h| (h.name.clone(), h.dank()));
        let (koepfe, name, dank) = match &n.wer {
            Wen::Mensch(id) => {
                let h = welt.wer(*id).map_or(0, |m| m.haushalt);
                // The one it is about in front, the family behind.
                let mut v: Vec<_> = familie(h).collect();
                v.sort_by_key(|m| (m.id != *id, m.id));
                let (name, dank) = eine(h);
                (v.into_iter().take(5).map(gesicht).collect(), name, dank)
            }
            Wen::Familien(f) => {
                let v = f.iter().filter_map(|&h| familie(h).next()).map(gesicht).collect();
                (v, if let [h] = f[..] { eine(h).0 } else { f.iter().map(|&h| eine(h).0).collect::<Vec<_>>().join(", ") }, 0.)
            }
            Wen::Helfer => (vec![bild("lage", "keinehand")], "Wer mit anpackt".into(), 0.),
            Wen::Dorf => (vec![bild("knopf", "leute")], "Das ganze Dorf".into(), 0.),
        };
        let mut danach: Vec<_> = n.wie.iter().rev().map(|w| (*w > 0., staerke(*w), tage((dank + w).clamp(-1., 1.)) > 1)).collect();
        danach.dedup();
        Self { koepfe, name, danach }
    }
}
/// A little, plainly, very much: nobody reckons with feelings.
fn staerke(w: f32) -> u8 {
    1 + (w.abs() >= 0.18) as u8 + (w.abs() >= 0.33) as u8
}
impl Werk {
    fn nachklang(&self, n: &Nachklang, kurz: bool) -> Gd<Control> {
        let mut s = self.stapel(6);
        let mut z = self.zeile(6);
        for k in &n.koepfe {
            z.add_child(&self.bild(k.clone(), if kurz { 32. } else { 40. }, ""));
        }
        s.add_child(&z);
        let name = self.titel(&n.name, 19, false);
        if kurz {
            z.add_child(&name);
        } else {
            s.add_child(&name);
        }
        for (i, &(froh, wie, bleibt)) in n.danach.iter().enumerate() {
            let mut z = self.zeile(5);
            if i > 0 {
                z.add_child(&self.text("oder", 17, false));
            }
            for _ in 0..wie {
                z.add_child(&self.bild(herz(Some(froh)), 28., ""));
            }
            let wort = match (froh, bleibt) {
                (true, true) => "Freut sich ein paar Tage",
                (true, false) => "Freut sich kurz",
                (false, true) => "Vergisst das nicht so schnell",
                (false, false) => "Ärgert sich kurz",
            };
            z.add_child(&self.text(wort, 17, false));
            s.add_child(&z);
        }
        s.upcast()
    }
    /// What in the village is behind it, and under the mouse what would help.
    pub(super) fn woran(&self, w: regeln::faelle::Woran) -> Gd<HBoxContainer> {
        let ((ordner, name), wort, hilft) = texte::woran(w);
        let mut z = self.zeile(7);
        z.add_child(&self.bild(bild(ordner, &name), 30., ""));
        z.add_child(&self.text(&wort, 16, false));
        self.sag(&z.clone().upcast(), if hilft.is_empty() { &wort } else { &hilft });
        z
    }
    /// The verdict this house has not forgotten yet, and whether they are glad of it.
    pub(super) fn von_neulich(&self, welt: &Welt, haus: u32) -> Option<Gd<HBoxContainer>> {
        let n = welt.nachspiel(haus)?;
        let mut z = self.zeile(7);
        z.add_child(&self.bild(herz(Some(n.froh)), 28., ""));
        z.add_child(&self.satz(&format!("„{}“", texte::frage(n.was, &n.namen)), 15, 240.));
        let hilft = if n.froh { "Das rechnen sie dir noch ein paar Tage hoch an." } else { "Das nehmen sie dir noch übel. Hilf ihnen beim nächsten Mal oder feiere ein Fest." };
        self.sag(&z.clone().upcast(), hilft);
        Some(z)
    }
    /// A face with a heart or a cloud on it, for everybody an answer is about: always the same ones in the same order.
    pub(super) fn nachhall(&self, welt: &Welt, v: &Vorfall, k: u8, z: &mut Gd<HBoxContainer>) {
        self.nachhallzeichen(welt, &welt.nachhall(v, k), k, z);
    }
    /// One sign of what an answer costs or brings.
    pub(super) fn zugzeichen(&self, z: &mut Gd<HBoxContainer>, zug: regeln::dank::Zug, sicher: bool) {
        let (bild, n, satz) = match zug {
            regeln::dank::Zug::Taler(n) => (bild("ware", "taler"), n, "Taler"),
            regeln::dank::Zug::Ware(w, n) => (ware(w), n, w.name()),
            regeln::dank::Zug::Kopf(n) => (bild("knopf", "leute"), n, "Isst mit und packt mit an"),
        };
        z.add_child(&self.bild(bild, 28., satz));
        let zahl = format!("{}{}{}", if n > 0 { "+" } else { "−" }, n.abs(), if sicher { "" } else { "?" });
        let mut l = self.text(&zahl, 18, false);
        l.add_theme_color_override("font_color", if n > 0 { GUT } else { SCHLECHT });
        z.add_child(&l);
    }
    /// One slip for each of the six verdicts. The price stays on the button.
    pub(super) fn urteilszettel(&self, welt: &Welt, g: &regeln::gelegenheit::Gelegenheit, k: usize) -> Zettel {
        use regeln::gelegenheit::Folge;
        let w = self.clone();
        let folgen: Vec<_> = welt.weg_nachhall(g, k).iter().map(|n| Nachklang::neu(welt, n)).collect();
        let ruf = g.wege[k].folgen.iter().find_map(|f| if let Folge::Ruf(r) = f { Some(*r) } else { None });
        let wort = texte::wegwort(g, k);
        Rc::new(move || {
            let mut s = w.stapel(10);
            s.add_child(&w.titel(&wort, 20, false));
            for n in &folgen {
                s.add_child(&w.nachklang(n, true));
            }
            if let Some(r) = ruf {
                let mut z = w.zeile(6);
                z.add_child(&w.bild(bild("knopf", "klatsch"), 30., ""));
                z.add_child(&w.text(&format!("Du giltst als {}.", texte::ruf(r)), 17, false));
                s.add_child(&z);
            }
            s.upcast()
        })
    }
    /// How the two houses stand to each other afterwards, and what people will say of the lord.
    pub(super) fn bandzeichen(&self, w: &regeln::gelegenheit::Weg, z: &mut Gd<HBoxContainer>) {
        use regeln::gelegenheit::Folge;
        for f in &w.folgen {
            match f {
                Folge::Bund(x) if x.abs() > 0.08 => {
                    let (n, wort) =
                        if *x > 0. { ("wort", "Die beiden Familien verstehen sich danach besser.") } else { ("zank", "Die beiden Familien verstehen sich danach schlechter.") };
                    z.add_child(&self.bild(bild("grund", n), 30., wort));
                }
                _ => {}
            }
        }
        let ruf = w.folgen.iter().find_map(|f| if let Folge::Ruf(r) = f { Some(*r) } else { None });
        if let Some(r) = ruf {
            z.add_child(&self.bild(bild("knopf", "klatsch"), 30., &format!("Die Leute sagen dann: Unser Burgherr ist {}.", texte::ruf(r))));
        }
    }
    /// What the market and the neighbours make of it.
    pub(super) fn handelszeichen(&self, welt: &Welt, g: &regeln::gelegenheit::Gelegenheit, k: usize, z: &mut Gd<HBoxContainer>) {
        use regeln::anlass::Folge;
        let Some(a) = g.quelle.and_then(|q| welt.anlaesse().into_iter().find(|a| a.id == q)) else { return };
        for f in welt.anlass_wege(&a).get(k).map_or(&[][..], |w| &w.folgen) {
            match *f {
                Folge::Gunst(wer, n) => {
                    let Some(p) = welt.partner(wer) else { continue };
                    let wappen = p.herr.map_or(bild("knopf", "leute"), |h| bild("grund", super::WAPPEN[h as usize]));
                    let wort = if n > 0 { "mag uns danach lieber" } else { "ist danach schlechter auf uns zu sprechen" };
                    let mut x = self.bild(wappen, 32., &format!("{} {wort}.", p.name));
                    let mut h = self.bild(herz(Some(n > 0)), 20., "");
                    h.set_size(Vector2::new(20., 20.));
                    h.set_position(Vector2::new(17., 15.));
                    x.add_child(&h);
                    z.add_child(&x);
                }
                Folge::Preis(w, n, tage) => {
                    z.add_child(&self.bild(ware(w), 28., &format!("{}: {tage} Tage lang bekommen wir mehr dafür.", w.name())));
                    let mut l = self.text(&format!("+{n}"), 18, false);
                    l.add_theme_color_override("font_color", GUT);
                    z.add_child(&l);
                    z.add_child(&self.bild(bild("ware", "taler"), 24., "Taler mehr für jede Ladung"));
                }
                Folge::Vorrat(_) => z.add_child(&self.bild(bild("bau", "lager"), 28., "Auch die Hälfte von unserem Vorrat wird verkauft.")),
                Folge::Bleibt(w, tage) => z.add_child(&self.bild(bild("bau", "lager"), 28., &format!("{}: {tage} Tage lang bleibt alles bei uns im Lager.", w.name()))),
                Folge::Laune(_) | Folge::Aufschub(_) => {}
            }
        }
    }
    pub(super) fn nachhallzeichen(&self, welt: &Welt, v: &[Nachhall], k: u8, z: &mut Gd<HBoxContainer>) {
        for n in v {
            let klang = Nachklang::neu(welt, n);
            let mut p = self.bild(klang.koepfe.first().cloned().flatten(), 36., "");
            let mut h = self.bild(herz(n.gut()), 20., "");
            h.set_size(Vector2::new(20., 20.));
            h.set_position(Vector2::new(19., 18.));
            p.add_child(&h);
            if n.gut().is_none() || n.wie[0] != n.wie[1] {
                let mut l = self.titel("?", 17, true);
                l.set_position(Vector2::new(25., -6.));
                p.add_child(&l);
            }
            let w = self.clone();
            // The same family beside another answer is another slip.
            let name = format!("{} {k}", klang.name);
            p.zettel(&name, Rc::new(move || w.nachklang(&klang, false)));
            p.set_mouse_filter(MouseFilter::PASS);
            z.add_child(&p);
        }
    }
    /// How long the answer has time, or the word: two different clocks with two different signs.
    pub(super) fn frist(&self, welt: &Welt, x: &Bitte) -> Gd<HBoxContainer> {
        let offen = x.stand == Stand::Offen;
        let (rest, ganz) = fristen(welt, x);
        let mut z = self.zeile(5);
        let knapp = rest < ganz * 0.2;
        // Two times beside each other are a riddle: how long they wait for an answer matters only once it runs out.
        if !offen || knapp {
            z.add_child(&self.bild(if offen { bild("knopf", "frage") } else { bild("grund", "wort") }, 30., ""));
            z.add_child(&self.balken(rest / ganz, 46., 11., if knapp { KNAPP } else { WEISS }));
            let mut l = self.text(&dauerwort(rest), 17, false);
            if knapp {
                l.add_theme_color_override("font_color", SCHLECHT);
            }
            z.add_child(&l);
        }
        // How long one has for it after the yes, said before the yes.
        if offen {
            z.add_child(&self.bild(bild("grund", "wort"), 26., ""));
            z.add_child(&self.text(&dauerwort(x.was.frist(welt.fehlt_zum_haus().is_none()) as f32 * 24.), 17, false));
        }
        stumm(&z.clone().upcast());
        let w = self.clone();
        let lohn = x.lohn;
        let name = if offen { "So lange warten sie auf dich" } else { "Bis dahin Wort halten" };
        z.zettel(name, Rc::new(move || w.fristzettel(offen, lohn).upcast()));
        z.set_mouse_filter(MouseFilter::PASS);
        z
    }
    /// What comes of keeping it, of breaking it and of saying nothing.
    fn fristzettel(&self, offen: bool, lohn: i32) -> Gd<VBoxContainer> {
        use regeln::welt::Grund;
        let punkte = |g: Grund, n: f32| (g.wiegt(n) * 50.).round() as i32;
        let mut s = self.stapel(6);
        s.add_child(&self.titel(if offen { "Ja oder Nein?" } else { "Dein Wort gilt" }, 19, false));
        let mut zeile = |links: (&str, &str), wort: &str, sinn: (&str, i32), tage: u32, taler: i32| {
            let mut z = self.zeile(7);
            z.add_child(&self.bild(bild(links.0, links.1), 28., ""));
            let mut l = self.text(wort, 17, false);
            l.set_custom_minimum_size(Vector2::new(104. * SCHRIFT.get(), 0.));
            z.add_child(&l);
            z.add_child(&self.bild(bild("grund", sinn.0), 28., ""));
            let mut l = self.text(&mit_zeichen(sinn.1), 18, false);
            l.add_theme_color_override("font_color", if sinn.1 > 0 { GUT } else { SCHLECHT });
            z.add_child(&l);
            z.add_child(&self.bild(bild("zeit", "sonnenuhr"), 26., ""));
            z.add_child(&self.text(&format!("{tage} Tage"), 17, false));
            if taler > 0 {
                z.add_child(&self.bild(bild("ware", "taler"), 26., ""));
                z.add_child(&self.text(&format!("+{taler}"), 17, false));
            }
            s.add_child(&z);
        };
        if offen {
            zeile(("knopf", "nein"), "Nein", ("wortbruch", punkte(Grund::Abgewiesen, 1.)), regeln::wunsch::nachtragend(Grund::Abgewiesen), 0);
            zeile(("lage", "wartet"), "Keine Antwort", ("wortbruch", punkte(Grund::Abgewiesen, 1.)), regeln::wunsch::nachtragend(Grund::Abgewiesen), 0);
        }
        zeile(("knopf", "ja"), if offen { "Ja, gehalten" } else { "Gehalten" }, ("wort", punkte(Grund::Wort, 1.)), regeln::wunsch::nachtragend(Grund::Wort), lohn);
        zeile(("grund", "wortbruch"), "Gebrochen", ("wortbruch", punkte(Grund::Wortbruch, -1.)), regeln::wunsch::nachtragend(Grund::Wortbruch), 0);
        s
    }
}
/// Hours that are left, and hours there were.
pub(super) fn fristen(welt: &Welt, x: &Bitte) -> (f32, f32) {
    let tag = regeln::TAG as f64;
    let (bis, ganz) = if x.stand == Stand::Offen { (x.bis + 0.95 * tag, 0.95) } else { (x.bis, x.was.frist(welt.fehlt_zum_haus().is_none())) };
    (((bis - welt.zeit) / tag * 24.).max(0.) as f32, (ganz * 24.) as f32)
}
#[test]
fn neunundfuenfzig_stunden_sind_zwei_tage() {
    assert_eq!([9.6, 23.9, 24., 36., 59., 60., 108.].map(dauerwort), ["9 h", "23 h", "1 Tag", "1½ Tage", "2 Tage", "2½ Tage", "4½ Tage"]);
}
#[test]
fn rot_ruft_nur_was_eilt() {
    assert_eq!(blase(Sache::Verlaufen), "anliegen");
    assert!([Sache::Hahn, Sache::Fund, Sache::Wette, Sache::Nickerchen, Sache::Morgenplan, Sache::Klein(0)].iter().all(|&s| blase(s) == "frage"));
}
