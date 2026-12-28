//! Why something does not go on, shown where it happens: who keeps newcomers away, what a blunt axe costs,
//! whom the smith works for, how full the dealer is. Faces, bars and numbers; every face leads to its trouble.
use super::*;
use regeln::bauen::Bau;
use regeln::leute::Mensch;
use regeln::zuzug::Haelt;

const TRAEGE: Color = Color::from_rgb(1.7, 0.45, 0.4);
const GELB: Color = Color::from_rgb(1.1, 0.95, 0.6);

/// All that the line about newcomers shows.
pub(super) fn zuzugstempel(welt: &Welt) -> u64 {
    stempel(|h| {
        let (da, soll) = welt.essen_je_familie();
        let laune = welt.haushalte.iter().map(|x| x.laune).sum::<f32>() / welt.haushalte.len().max(1) as f32;
        (welt.leere_haeuser(), welt.naechster_zuzug(), format!("{:?}", welt.zuzug_haelt())).hash(h);
        ((da * 10.) as i32, (soll * 10.) as i32, (laune * 20.) as i32).hash(h);
    })
}
/// What the panel of a house shows about its trouble.
pub(super) fn haltstempel(welt: &Welt, b: &Bau) -> u64 {
    match b.art {
        Art::Wohnhaus => zuzugstempel(welt),
        Art::Schmiede => stempel(|h| (b.eilig, welt.waffen_fehlen(), ohne_spiess(welt).iter().map(|m| m.id).collect::<Vec<_>>()).hash(h)),
        Art::Gaestehaus => stempel(|h| format!("{:?}", welt.kueche(b)).hash(h)),
        _ => (welt.bremst(b) > 1.) as u64,
    }
}
fn ohne_spiess(welt: &Welt) -> Vec<&Mensch> {
    welt.dorf().filter(|m| welt.ist_wache(m) && !welt.bewaffnet(m)).collect()
}
/// A face, what it has to say and where a click leads.
type Kopf = (Option<Gd<Texture2D>>, String, Wunsch);
/// How it stands with newcomers, taken down for a slip that is only drawn when somebody looks.
pub(super) struct Ankunft {
    leer: usize,
    wann: String,
    halt: Option<Haelt>,
    essen: (f32, f32),
    winter: bool,
    laune: f32,
    wer: Vec<Kopf>,
}
impl Ankunft {
    pub(super) fn neu(welt: &Welt) -> Self {
        let halt = welt.zuzug_haelt();
        // Who of a family stands for it, and the way to where they live.
        let kopf = |id: u32, wort: &str| -> Option<Kopf> {
            let h = welt.haushalt(id)?;
            let m = welt.dorf().filter(|m| m.haushalt == id && m.tot.is_none()).min_by_key(|m| (m.wer == regeln::leute::Wer::Kind, m.id))?;
            let tu = h.haus.map_or(Wunsch::Wahl(Wahl::Mensch(m.id)), |b| Wunsch::Wahl(Wahl::Bau(b)));
            Some((gesicht(m), format!("{}: {wort}", h.name), tu))
        };
        let wer = match &halt {
            Some(Haelt::Dach(v)) => v.iter().filter_map(|&id| kopf(id, if welt.lagerplatz() { "schläft im Zelt" } else { "schläft in der Halle" })).collect(),
            Some(Haelt::Hunger(v)) => v.iter().filter_map(|&id| kopf(id, "hat schon länger Hunger")).collect(),
            Some(Haelt::Groll(id)) => kopf(*id, "schaut am finstersten").into_iter().collect(),
            _ => vec![],
        };
        Self {
            leer: welt.leere_haeuser(),
            wann: texte::ankunft(welt),
            halt,
            essen: welt.essen_je_familie(),
            winter: welt.jahreszeit() >= 2,
            laune: welt.haushalte.iter().map(|x| x.laune).sum::<f32>() / welt.haushalte.len().max(1) as f32,
            wer,
        }
    }
}
impl Werk {
    /// A bar with a notch where it has to reach.
    pub(super) fn latte(&self, teil: f32, kerbe: f32, breit: f32, hoch: f32, farbe: Color, was: &str) -> Gd<ProgressBar> {
        let mut b = self.messer(teil, breit, hoch, farbe, was);
        let mut k = ColorRect::new_alloc();
        k.set_color(Color::from_rgb(0.24, 0.13, 0.06));
        k.set_mouse_filter(MouseFilter::IGNORE);
        b.add_child(&k);
        k.set_size(Vector2::new(3., hoch + 8.));
        k.set_position(Vector2::new((breit * kerbe.clamp(0., 1.)).round() - 1.5, -4.));
        b
    }
    /// Faces of a few, the rest as a number.
    fn koepfe(&self, z: &mut Gd<HBoxContainer>, wer: &[Kopf], px: f32) {
        for (t, wort, tu) in wer.iter().take(3) {
            z.add_child(&self.medaillon(t.clone(), px, false, wort, tu.clone()));
        }
        if wer.len() > 3 {
            z.add_child(&self.zahl(&format!("+{}", wer.len() - 3), 18, false, "So viele noch"));
        }
    }
    /// When the next family comes, or who and what keeps it away.
    pub(super) fn ankommen(&self, a: &Ankunft) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        let halt = |z: &mut Gd<HBoxContainer>, n: &str, was: &str| {
            let b = self.bild(bild("grund", n), 32., was);
            fehlzeichen(&b.clone().upcast(), 32.);
            z.add_child(&b);
        };
        let komma = |x: f32| format!("{x:.1}").replace(".0", "").replace('.', ",");
        match &a.halt {
            None => {
                let was = "Dann kann die nächste Familie einziehen.";
                z.add_child(&self.bild(bild("grund", "dach"), 32., was));
                z.add_child(&self.zahl(&a.wann, 18, false, was));
            }
            Some(Haelt::Dach(_)) => {
                halt(&mut z, "keindach", "Zuerst braucht jede Familie hier ein Haus. Danach können neue Familien zuziehen.");
                self.koepfe(&mut z, &a.wer, 46.);
            }
            Some(Haelt::Hunger(_)) => {
                halt(&mut z, "hunger", "Solange eine Familie hungert, zieht niemand zu. Schau nach, wem Essen fehlt.");
                self.koepfe(&mut z, &a.wer, 46.);
            }
            Some(Haelt::Vorrat) => {
                let (da, soll) = a.essen;
                let was = if a.winter {
                    "Für den Winter fehlt Essen. Der Strich zeigt den nötigen Vorrat je Familie."
                } else {
                    "Für neue Familien fehlt Essen. Der Strich zeigt den nötigen Vorrat je Familie."
                };
                halt(&mut z, "hunger", was);
                z.add_child(&self.latte(da / soll * 0.75, 0.75, 96., 13., TRAEGE, was));
                let mut l = self.zahl(&format!("{}/{}", komma((da * 10.).floor() / 10.), komma(soll)), 18, false, was);
                l.add_theme_color_override("font_color", SCHLECHT);
                z.add_child(&l);
            }
            Some(Haelt::Allein) => {
                let was = "Seit Tagen fehlt ein Auftrag von dir. Gib einen, damit wieder Familien zuziehen können.";
                halt(&mut z, "groll", was);
                z.add_child(&self.bild(bild("bau", "burg"), 40., was));
            }
            Some(Haelt::Groll(_)) => {
                let laune = a.laune;
                let was = "Die Stimmung ist zu schlecht für Zuzug. Prüfe, was die Familien brauchen.";
                halt(&mut z, "groll", was);
                z.add_child(&self.latte((laune + 1.) / 2., 0.5, 96., 13., launenfarbe(laune), was));
                self.koepfe(&mut z, &a.wer, 46.);
            }
        }
        z
    }
    /// The same with the houses that wait for somebody.
    pub(super) fn zuzug(&self, a: &Ankunft) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        let leer = a.leer;
        let was = if leer == 0 { "Für einen Zuzug brauchst du ein freies Wohnhaus." } else { "So viele Wohnhäuser stehen leer." };
        let b = self.bild(bild("bau", "wohnhaus"), 40., was);
        z.add_child(&b);
        z.add_child(&self.zahl(&leer.to_string(), 20, false, was));
        if leer == 0 {
            fehlzeichen(&b.upcast(), 40.);
        } else {
            z.add_child(&self.spalt(6.));
            z.add_child(&self.ankommen(a));
        }
        z
    }
    /// The heads in the bar above, with a red sign as long as a house stands empty and somebody keeps newcomers away. The slip tells who.
    pub(super) fn leutezahl(&self, welt: &Welt, zahl: &str, wort: &str) -> Gd<HBoxContainer> {
        let mut k = self.zeile(8);
        let b = self.bild(bild("knopf", "leute"), 28., "");
        if welt.leere_haeuser() > 0 && welt.zuzug_haelt().is_some() {
            fehlzeichen(&b.clone().upcast(), 28.);
        }
        k.add_child(&b);
        k.add_child(&self.text(zahl, 21, true));
        self.klickt(&mut k, Wunsch::Blatt(Some(Blatt::Leute)));
        // Made now, while the village is at hand; the slip only shows it.
        let (ich, satz, a) = (self.clone(), umbrich(wort), Ankunft::neu(welt));
        k.zettel(
            wort,
            Rc::new(move || {
                let mut s = ich.stapel(8);
                s.add_child(&ich.text(&satz, 17, false));
                s.add_child(&ich.zuzug(&a));
                s.upcast()
            }),
        );
        k
    }
    /// Who has no bench of their own, and that this is meant so: how many carry, build and rest, and how many the steward always keeps back.
    pub(super) fn haendefrei(&self, welt: &Welt) -> Gd<HBoxContainer> {
        let [traegt, baut, daheim, rest] = freie(welt);
        let mut z = self.zeile(6);
        for (o, n, zahl, was) in [
            ("knopf", "karre", traegt, "Tragen gerade etwas"),
            ("knopf", "bauen", baut, "Bauen gerade"),
            ("grund", "dach", daheim, "Haus und Hof: fegen, Wasser holen, weben, Hühner füttern"),
            ("lage", "feierabend", rest, "Schwatzen, bis jemand ruft"),
        ] {
            z.add_child(&self.bild(bild(o, n), 30., was));
            z.add_child(&self.zahl(&zahl.to_string(), 18, false, was));
            z.add_child(&self.spalt(6.));
        }
        let (frei, soll) = (traegt + baut + daheim + rest, regeln::leute::bleibt_frei(welt.haushalte.len()));
        let was = format!("Lass {soll} Leute zum Bauen und Tragen frei. Der Strich zeigt die Grenze an.");
        z.add_child(&self.latte(frei as f32 / (2 * soll).max(frei) as f32, soll as f32 / (2 * soll).max(frei) as f32, 110., 13., if frei < soll { TRAEGE } else { GELB }, &was));
        z
    }
    /// How long the tools here last, and what it costs that they are gone.
    pub(super) fn geschirr(&self, welt: &Welt, b: &Bau) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        let mal = welt.bremst(b);
        let was = if mal > 1. {
            "Das Werkzeug ist stumpf. Die Zahl zeigt, wie viel länger die Arbeit dauert."
        } else if welt.stumpf(b) {
            "Das Werkzeug ist stumpf, bremst die Arbeit aber noch nicht."
        } else {
            "Hier siehst du, wie lange das Werkzeug noch hält."
        };
        let w = self.bild(ware(Ware::Werkzeug), 32., was);
        z.add_child(&w);
        if mal > 1. {
            fehlzeichen(&w.upcast(), 32.);
            z.add_child(&self.bild(bild("lage", "wartet"), 30., was));
            let mut l = self.zahl(&format!("×{mal}").replace('.', ","), 20, false, was);
            l.add_theme_color_override("font_color", SCHLECHT);
            z.add_child(&l);
        } else {
            z.add_child(&self.messer(b.geschirr.max(0.03), 110., 12., TRAEGE, was));
        }
        z
    }
    /// The smith forges for the guards although nobody told him to: for whom, and how many are missing.
    pub(super) fn schmiedet_fuer(&self, welt: &Welt, b: &Bau) -> Option<Gd<PanelContainer>> {
        if !b.eilig || b.waffen {
            return None;
        }
        let was = "Die Schmiede versorgt zuerst die Wache. Danach stellt sie wieder Werkzeug her.";
        let mut z = self.zeile(9);
        let ohne = ohne_spiess(welt);
        if ohne.is_empty() {
            z.add_child(&self.bild(bild("knopf", "helm"), 44., "Helm und Kettenhemd für den Turm"));
        } else {
            let wer: Vec<Kopf> = ohne.iter().map(|m| (gesicht(m), format!("{} fehlt ein Spieß für den Wachdienst.", m.name), Wunsch::Wahl(Wahl::Mensch(m.id)))).collect();
            self.koepfe(&mut z, &wer, 46.);
        }
        z.add_child(&self.text("←", 26, false));
        let p = self.posten_still(Ware::Waffen, welt.waffen_fehlen(), 36., false);
        self.sag(&p.clone().upcast(), was);
        z.add_child(&p);
        Some(self.streifen(&z, false))
    }
    /// What the innkeeper serves tonight, or why his pots stay empty.
    pub(super) fn wirtstisch(&self, welt: &Welt, b: &Bau) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        match welt.kueche(b) {
            (_, Some((w, da, soll))) => {
                let was = "Der Wirt nimmt nur Essen, von dem mehr als eine Portion je Familie übrig ist.";
                let k = self.bild(bild("grund", "hunger"), 32., "Die Gäste bekommen kein Abendessen und zahlen deshalb weniger.");
                fehlzeichen(&k.clone().upcast(), 32.);
                z.add_child(&k);
                z.add_child(&self.bild(ware(w), 30., was));
                z.add_child(&self.latte(da as f32 / soll as f32 * 0.75, 0.75, 96., 13., TRAEGE, was));
                let mut l = self.zahl(&format!("{da}/{soll}"), 18, false, was);
                l.add_theme_color_override("font_color", SCHLECHT);
                z.add_child(&l);
            }
            (n, _) => {
                let was = "Gäste zahlen mehr, wenn sie ein Abendessen bekommen.";
                z.add_child(&self.bild(bild("grund", "satt"), 32., was));
                z.add_child(&self.zahl(&n.to_string(), 18, false, was));
            }
        }
        z.add_child(&self.bild(bild("ware", "taler"), 22., "Mehr je Gast und Nacht, wenn er satt ist"));
        z.add_child(&self.zahl(&format!("+{}", regeln::gasthaus::ZEHRUNG), 17, false, "Mehr je Gast und Nacht, wenn er satt ist"));
        z
    }
    /// What it costs in the eyes of the neighbours.
    pub(super) fn ansehen(&self, n: i32, hell: bool, was: &str) -> Gd<HBoxContainer> {
        let mut z = self.zeile(2);
        z.set_alignment(box_container::AlignmentMode::CENTER);
        z.add_child(&self.bild(bild("grund", "wort"), 24., ""));
        let mut l = self.text(&format!("−{n}"), 18, hell);
        l.add_theme_color_override("font_color", if hell { KNAPP } else { SCHLECHT });
        z.add_child(&l);
        self.sag(&z.clone().upcast(), was);
        z
    }
    /// Beside a price that is down because we have brought so much: how full they are, and at the notch how full on the next market day.
    pub(super) fn saettigung(&self, welt: &Welt, w: Ware) -> Option<(Gd<ProgressBar>, Zusatz)> {
        let [heute, dann] = welt.druck(w);
        let jetzt = heute as i32;
        (jetzt > 0).then(|| {
            let ganz = heute.max(3.);
            let b = self.latte(heute / ganz, dann / ganz, 36., 10., TRAEGE, "");
            stumm(&b.clone().upcast());
            (
                b,
                Zusatz {
                    gut: Some((dann as i32) < jetzt),
                    ..Zusatz::neu(
                        "knopf",
                        "markt",
                        if dann < 1. { format!("Heute −{jetzt}, nächstes Mal normal") } else { format!("Heute −{jetzt}, nächstes Mal −{}", dann as i32) },
                    )
                },
            )
        })
    }
}
/// Hands without a bench: how many carry, build, are busy about house and yard, and wait.
pub(super) fn freie(welt: &Welt) -> [usize; 4] {
    use regeln::leute::{Haltung as H, Tun, Wirkung as W};
    let mut n = [0; 4];
    for m in freie_leute(welt) {
        let baut = m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, W::Bauen(_) | W::Decken(_) | W::Abtragen(_))));
        let traegt = m.traegt.is_some() || m.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, W::Nimm(..) | W::Gib(..) | W::Verkauf(..))));
        let daheim = m.eimer
            || m.plan.iter().any(|t| {
                matches!(
                    t,
                    Tun::Tu(_, _, W::Eimer(_) | W::Hofwerk(..) | W::Stube(..) | W::Feld(_))
                        | Tun::Tu(H::Fegen | H::Schoepfen | H::Kurbeln | H::Weben | H::Naehen | H::Schustern, ..)
                )
            });
        n[if baut {
            1
        } else if traegt {
            0
        } else if daheim {
            2
        } else {
            3
        }] += 1;
    }
    n
}
pub(super) fn freie_leute(welt: &Welt) -> impl Iterator<Item = &Mensch> {
    welt.dorf().filter(|m| m.arbeit.is_none() && !m.krank && m.tot.is_none() && m.wer != regeln::leute::Wer::Kind)
}
/// Puts the bar before the price it speaks of.
pub(super) fn preisbalken(o: &mut Gd<HBoxContainer>, b: &Gd<ProgressBar>) {
    o.add_child(b);
    o.move_child(b, 3);
}
#[cfg(test)]
mod probe {
    use super::*;
    /// Whoever sweeps or fetches water does not count as waiting, and nobody is counted twice.
    #[test]
    fn wer_fegt_wartet_nicht() {
        let mut w = Welt::neu(3);
        let mut summe = [0; 4];
        while w.zeit < 1.8 * regeln::TAG as f64 {
            w.schritt();
            if w.arbeitszeit() && (w.zeit * 10.) as u64 % 50 == 0 {
                let n = freie(&w);
                assert_eq!(n.iter().sum::<usize>(), freie_leute(&w).count());
                (0..4).for_each(|i| summe[i] += n[i]);
            }
        }
        assert!(summe[2] > 0 && summe[3] > 0, "{summe:?}");
    }
}
