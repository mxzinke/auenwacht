//! The troops at the lower edge: a card for each, the two pictures and the number that raise a new one, and what one can tell the chosen ones.
use super::*;
use crate::spiel::rotten::{standzeichen, truppenzeichen};
use regeln::herrschaft::rotte::{Rotte, Truppenart};

#[derive(Clone, Copy, Debug)]
pub enum Rottenwunsch {
    /// Chosen, or not any more.
    Waehle(u32),
    /// One more or one fewer for the next.
    Zahl(i8),
    Stell(Truppenart, u8),
    Heim,
    Loese,
}
/// What a click would tell them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Vorhaben {
    Halten,
    Angreifen,
    Belagern,
    Pluendern,
}
/// What the bar has to know beside the world.
#[derive(Clone, Copy)]
pub struct Heerstand<'a> {
    pub wahl: &'a [u32],
    pub zahl: u8,
    /// Weapons in store, and people who would come.
    pub waffen: u16,
    pub leute: usize,
    pub freiwillig: usize,
    pub gefahr: bool,
}
fn artwort(a: Truppenart) -> &'static str {
    match a {
        Truppenart::Wache => "Turmwache",
        Truppenart::Spiess => "Spieße",
        Truppenart::Bogen => "Bogen",
        Truppenart::Landsturm => "Landsturm",
    }
}
fn standwort(r: &Rotte) -> &'static str {
    use regeln::herrschaft::rotte::Stand as S;
    match r.stand {
        S::Bereit => "steht bereit",
        S::Sammelt => "sammelt sich",
        S::Marschiert => "ist unterwegs",
        S::Stellung => "steht vor dem Angriff in Stellung",
        S::Haelt => "hält die Stellung",
        S::Kaempft => "kämpft",
        S::Flieht => "flieht",
        S::Fertig => "wartet auf den nächsten Befehl",
    }
}
impl Werk {
    fn rottenkarte(&self, r: &Rotte, an: bool) -> Gd<VBoxContainer> {
        const PX: f32 = 62.;
        let mut s = self.stapel(3);
        let wort = format!("{}: {} Leute. Die Rotte {}. Der Balken zeigt ihren Mut.", artwort(r.art), r.leute.len(), standwort(r));
        let b = self.knopf(wappen::zeichen(truppenzeichen(r.art), PX), PX, an, &wort, Wunsch::Rotte(Rottenwunsch::Waehle(r.id)));
        eckzeichen(&b.clone().upcast(), wappen::zeichen(standzeichen(r), 24.), 24., Vector2::new(PX - 23., -3.));
        s.add_child(&b);
        let mut z = self.zeile(5);
        let mut n = self.text(&r.leute.len().to_string(), 17, true);
        if r.leute.len() < r.start as usize {
            n.add_theme_color_override("font_color", KNAPP);
        }
        z.add_child(&n);
        let mut k = self.balken(r.herz, PX - 24., 9., if r.herz < 0.45 { KNAPP } else { WEISS });
        k.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&k);
        stumm(&z.clone().upcast());
        s.add_child(&z);
        s
    }
    /// So many of these are there, and red if that is not enough.
    fn vorrat_an(&self, t: Option<Gd<Texture2D>>, zahl: &str, fehlt: bool, wort: &str) -> Gd<HBoxContainer> {
        let mut z = self.zeile(4);
        z.add_child(&self.bild(t, 26., wort));
        z.add_child(&self.zahl(zahl, 16, true, wort));
        if fehlt {
            knapp(&z);
        }
        z
    }
}
impl Tafel {
    pub fn rottenleiste(&mut self, welt: &Welt, s: Option<Heerstand>) {
        let w = self.werk.clone();
        let st = stempel(|h| {
            let Some(s) = s else { return };
            (s.wahl, s.zahl, s.waffen, s.leute, s.freiwillig, s.gefahr).hash(h);
            welt.unsere_rotten().for_each(|r| (r.id, r.leute.len(), r.start, r.stand as u8, (r.herz * 14.) as i32, r.im_dienst()).hash(h));
        });
        self.trupp.setze(st | 1, || {
            let s = s?;
            let mut rahmen = w.rahmen("schild", 12.);
            let mut z = w.zeile(8);
            for r in welt.unsere_rotten() {
                z.add_child(&w.rottenkarte(r, s.wahl.contains(&r.id)));
            }
            let gewaehlt = || welt.unsere_rotten().filter(|r| s.wahl.contains(&r.id));
            if gewaehlt().any(|r| r.im_dienst()) {
                z.add_child(&w.knopf(bild("knopf", "zurueck"), 50., false, "Zurück zum Sammelplatz", Wunsch::Rotte(Rottenwunsch::Heim)));
            }
            if gewaehlt().any(|r| r.art != Truppenart::Wache) {
                z.add_child(&w.knopf(
                    bild("knopf", "leute"),
                    50.,
                    false,
                    "Rotte auflösen. Die Waffen kommen ins Lager, und alle gehen wieder an ihre Arbeit.",
                    Wunsch::Rotte(Rottenwunsch::Loese),
                ));
            }
            z.add_child(&w.spalt(14.));
            // Raising one: how many, and with what.
            let zahl = s.zahl as usize;
            let mut wie_viele = w.stapel(4);
            wie_viele.set_alignment(box_container::AlignmentMode::CENTER);
            let mut n = w.zeile(6);
            n.add_child(&w.klein("−", Wunsch::Rotte(Rottenwunsch::Zahl(-1))));
            n.add_child(&w.zahl(&zahl.to_string(), 24, true, "So viele Leute kommen in die neue Rotte."));
            n.add_child(&w.klein("+", Wunsch::Rotte(Rottenwunsch::Zahl(1))));
            wie_viele.add_child(&n);
            let mut n = w.zeile(12);
            n.add_child(&w.vorrat_an(
                bild("knopf", "leute"),
                &format!("{}/{}", s.freiwillig, s.leute),
                s.leute < zahl,
                if s.gefahr {
                    "Freiwillige von allen, die du rufen kannst. Wer nur bei Gefahr hilft, geht danach heim."
                } else {
                    "Freiwillige von allen, die du rufen kannst. Wer mitgeht, fehlt bei der Arbeit."
                },
            ));
            n.add_child(&w.vorrat_an(bild("ware", "waffen"), &s.waffen.to_string(), (s.waffen as usize) < zahl, "So viele Waffen liegen im Lager."));
            wie_viele.add_child(&n);
            z.add_child(&wie_viele);
            for (art, wort) in [
                (Truppenart::Spiess, "Eine Rotte mit Spießen aufstellen. Jeder holt sich eine Waffe aus dem Lager."),
                (Truppenart::Bogen, "Eine Rotte mit Bogen aufstellen. Jeder holt sich eine Waffe aus dem Lager."),
                (Truppenart::Landsturm, "Den Landsturm mit Gabeln und Flegeln rufen. Du brauchst keine Waffen aus dem Lager."),
            ] {
                let fehlt = s.leute < zahl || art != Truppenart::Landsturm && (s.waffen as usize) < zahl;
                let zwang = if s.gefahr { 0 } else { zahl.saturating_sub(s.freiwillig) };
                let mut hinweis = wort.to_string();
                if !fehlt && s.gefahr && zahl > s.freiwillig {
                    hinweis.push_str(" Wer nur bei Gefahr hilft, geht danach heim.");
                } else if !fehlt && zwang > 0 {
                    let wen = if zwang == 1 { "eine Person".into() } else { format!("{zwang} Leute") };
                    hinweis.push_str(&format!(" Du zwingst {wen} zum Dienst. Das nehmen dir die Familien übel. Die Rotte verliert schneller den Mut."));
                } else if art == Truppenart::Landsturm {
                    hinweis.push_str(" Der Landsturm verliert schnell den Mut.");
                }
                let mut b = w.knopf(wappen::zeichen(truppenzeichen(art), 58.), 58., false, &hinweis, Wunsch::Rotte(Rottenwunsch::Stell(art, zwang as u8)));
                if fehlt {
                    w.matt(&mut b);
                } else if zwang > 0 {
                    eckzeichen(&b.clone().upcast(), bild("grund", "groll"), 24., Vector2::new(35., -3.));
                }
                z.add_child(&b);
            }
            rahmen.add_child(&z);
            Some(rahmen.upcast())
        });
        if self.trupp.knoten.get_child_count() > 0 {
            self.widerruf.knoten.set_visible(false);
        }
    }
    /// The frame drawn with the left button held down.
    pub fn ziehrahmen(&mut self, r: Option<Rect2>) {
        let Some(r) = r else {
            if let Some(k) = self.zieht.take() {
                k.free();
            }
            return;
        };
        let k = self.zieht.get_or_insert_with(|| {
            let mut k = Panel::new_alloc();
            let mut s = StyleBoxFlat::new_gd();
            s.set_bg_color(Color::from_rgba(1., 0.75, 0.3, 0.1));
            s.set_border_color(Color::from_rgba(1., 0.8, 0.42, 0.9));
            s.set_border_width_all(2);
            s.set_corner_radius_all(3);
            k.add_theme_stylebox_override("panel", &s);
            k.set_mouse_filter(MouseFilter::IGNORE);
            self.schwebe.add_child(&k);
            k
        });
        k.set_position(r.position);
        k.set_size(r.size);
    }
}
