//! The troops at the lower edge: a card for each, the two pictures and the number that raise a new one, and what one can tell the chosen ones.
use super::*;
use crate::spiel::rotten::{standzeichen, truppenzeichen};
use regeln::gefecht::Kampfart;
use regeln::herrschaft::rotte::{Formation, Rotte, Truppenart};
use zimmerei::heraldik::Rottenzeichen as Z;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub enum Rottenhand {
    #[default]
    Wahl,
    Ziel,
    Linie,
    Patrouille,
}

#[derive(Clone, Copy, Debug)]
pub enum Rottenwunsch {
    /// Chosen, or not any more.
    Waehle(u32),
    /// One more or one fewer for the next.
    Zahl(i8),
    Werbe(Truppenart),
    Stell(Truppenart, u8, Option<i32>),
    Alle,
    Hand(Rottenhand),
    Haltung(Kampfart),
    Formation(Formation),
    Rueckzug,
    Loese,
}
/// What a click would tell them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Vorhaben {
    Wehr(usize, usize),
    Halten,
    Angreifen,
    Belagern,
    Pluendern,
}
/// What the bar has to know beside the world.
#[derive(Clone, Copy)]
pub struct Heerstand<'a> {
    pub wahl: &'a [u32],
    pub hand: Rottenhand,
    pub zahl: u8,
    pub werbung: Option<Truppenart>,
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
pub(crate) fn rottenwort(r: &Rotte) -> String {
    let art = match r.art {
        Truppenart::Wache => "Die Turmwache",
        Truppenart::Spiess => "Die Rotte mit Spießen",
        Truppenart::Bogen => "Die Rotte mit Bogen",
        Truppenart::Landsturm => "Der Landsturm",
    };
    format!("{art} {}.", standwort(r))
}
fn standwort(r: &Rotte) -> &'static str {
    use regeln::herrschaft::rotte::Stand as S;
    if r.auftrag == regeln::herrschaft::rotte::Auftrag::Zurueck {
        return "zieht sich zurück";
    }
    if r.wehr.is_some() && r.stand == S::Haelt {
        return "hält die Mauer";
    }
    if !r.runde.is_empty() && r.stand == S::Marschiert {
        return "geht auf Streife";
    }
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
        let wort = format!("{}: {} Leute. Die Rotte {}. Der Balken zeigt ihren Mut. Doppelklick wählt alle dieser Art im Bild.", artwort(r.art), r.leute.len(), standwort(r));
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
    fn rottenbefehle(&self, gewaehlt: &[&Rotte], hand: Rottenhand) -> Gd<GridContainer> {
        use Rottenwunsch as W;
        let mut raster = self.raster(6, 4);
        let an = |h| !gewaehlt.is_empty() && gewaehlt.iter().all(|r| r.haltung == h);
        let steht = |f| !gewaehlt.is_empty() && gewaehlt.iter().all(|r| r.formation == f);
        let knopf = |zeichen, aktiv, wort: &str, tu| {
            let mut k = self.knopf(wappen::zeichen(zeichen, 46.), 46., aktiv, wort, Wunsch::Rotte(tu));
            k.set_disabled(gewaehlt.is_empty() && !matches!(tu, W::Alle));
            k
        };
        for (zeichen, aktiv, wort, tu) in [
            (Z::Alle, false, "Alle deine Rotten auswählen", W::Alle),
            (Z::Ziel, hand == Rottenhand::Ziel, "Hingehen / Angreifen. Klick links auf den Boden, einen Gegner oder ein Haus.", W::Hand(Rottenhand::Ziel)),
            (Z::Linie, hand == Rottenhand::Linie, "Linie. Zieh mit links. Der Pfeil zeigt, wohin sie schauen.", W::Hand(Rottenhand::Linie)),
            (Z::Stellung, an(Kampfart::Halten), "Stehen bleiben. Sie wehren sich am Platz. Bogenschützen schießen weiter.", W::Haltung(Kampfart::Halten)),
            (Z::Haelt, an(Kampfart::Frei), "Verteidigen. Sie gehen Feinden bis zu zwölf Meter entgegen und kommen zurück.", W::Haltung(Kampfart::Frei)),
            (Z::Kaempft, an(Kampfart::Drauf), "Angreifen. Sie verfolgen Feinde bis zu sechzig Meter und kommen zurück.", W::Haltung(Kampfart::Drauf)),
            (Z::Rueckzug, false, "Rückzug. Sie lösen sich aus dem Kampf und gehen heim.", W::Rueckzug),
        ] {
            raster.add_child(&knopf(zeichen, aktiv, wort, tu));
        }
        let mut aufloesen = self.knopf(bild("knopf", "leute"), 46., false, "Rotte auflösen. Alle gehen wieder an die Arbeit.", Wunsch::Rotte(W::Loese));
        aufloesen.set_disabled(gewaehlt.iter().all(|r| r.art == Truppenart::Wache));
        raster.add_child(&aufloesen);
        raster.add_child(&knopf(
            Z::Patrouille,
            hand == Rottenhand::Patrouille,
            "Patrouille. Klick die Punkte an, zuletzt den ersten oder wieder hier.",
            W::Hand(Rottenhand::Patrouille),
        ));
        for (zeichen, aktiv, wort, tu) in [
            (Z::Reihe, steht(Formation::Reihe), "Reihe. Sie stehen in zwei Reihen.", W::Formation(Formation::Reihe)),
            (Z::Block, steht(Formation::Block), "Dichter Block. Hält einem Sturm besser stand. Pfeile treffen öfter.", W::Formation(Formation::Block)),
            (Z::Locker, steht(Formation::Locker), "Locker. Pfeile treffen seltener. Im Nahkampf sind sie schwächer.", W::Formation(Formation::Locker)),
        ] {
            raster.add_child(&knopf(zeichen, aktiv, wort, tu));
        }
        raster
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
        let st = stempel(|h| {
            let Some(s) = s else { return };
            (s.wahl, s.hand, s.zahl, s.waffen, s.leute, s.freiwillig, s.gefahr, s.werbung.map(|a| a as u8)).hash(h);
            if !s.gefahr && s.freiwillig < s.zahl as usize {
                (welt.handgeld(), welt.taler).hash(h);
            }
            welt.unsere_rotten().for_each(|r| {
                (r.id, r.leute.len(), r.start, standzeichen(r) as u8, (r.herz * 14.) as i32, r.haltung as u8, r.formation as u8, r.runde.is_empty(), r.wehr.is_some()).hash(h)
            });
        });
        if self.trupp.stempel == st | 1 {
            return;
        }
        let w = self.werk.clone();
        let links = self.trupp.knoten.find_child_ex("Rottenkarten").owned(false).done().and_then(|k| k.try_cast::<ScrollContainer>().ok()).map_or(0, |k| k.get_h_scroll());
        self.trupp.setze(st | 1, || {
            let s = s?;
            let mut rahmen = w.rahmen("schild", 12.);
            let mut z = w.zeile(8);
            let mut karten = w.zeile(5);
            let mut gewaehlt = vec![];
            let mut zahl = 0;
            for r in welt.unsere_rotten() {
                let an = s.wahl.contains(&r.id);
                if an {
                    gewaehlt.push(r);
                }
                karten.add_child(&w.rottenkarte(r, an));
                zahl += 1;
            }
            if zahl > 5 {
                let mut rolle = ScrollContainer::new_alloc();
                rolle.set_name("Rottenkarten");
                if links > 0 {
                    rolle.set_deferred("scroll_horizontal", &links.to_variant());
                }
                rolle.set_vertical_scroll_mode(scroll_container::ScrollMode::DISABLED);
                rolle.set_custom_minimum_size(Vector2::new(340., 110.));
                rolle.add_child(&karten);
                z.add_child(&rolle);
            } else {
                z.add_child(&karten);
            }
            if zahl > 0 {
                z.add_child(&w.rottenbefehle(&gewaehlt, s.hand));
                z.add_child(&w.spalt(5.));
            }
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
            let fehlen = if s.gefahr { 0 } else { zahl.saturating_sub(s.freiwillig) };
            for (art, wort) in [
                (Truppenart::Spiess, "Eine Rotte mit Spießen aufstellen. Jeder holt sich eine Waffe aus dem Lager."),
                (Truppenart::Bogen, "Eine Rotte mit Bogen aufstellen. Jeder holt sich eine Waffe aus dem Lager."),
                (Truppenart::Landsturm, "Den Landsturm mit Gabeln und Flegeln rufen. Du brauchst keine Waffen aus dem Lager."),
            ] {
                let fehlt = s.leute < zahl || art != Truppenart::Landsturm && (s.waffen as usize) < zahl;
                let aktiv = fehlen > 0 && s.werbung == Some(art);
                let mut hinweis = wort.to_string();
                let wunsch = if fehlen > 0 {
                    hinweis.push_str(" Wähl danach Handgeld oder Zwang.");
                    Rottenwunsch::Werbe(art)
                } else {
                    if s.gefahr && zahl > s.freiwillig {
                        hinweis.push_str(" Wer nur bei Gefahr hilft, geht danach heim.");
                    }
                    Rottenwunsch::Stell(art, 0, None)
                };
                let mut b = w.knopf(wappen::zeichen(truppenzeichen(art), 58.), 58., aktiv, &hinweis, Wunsch::Rotte(wunsch));
                if fehlt {
                    w.matt(&mut b);
                }
                z.add_child(&b);
            }
            if fehlen > 0 && s.leute >= zahl {
                let je = welt.handgeld();
                let summe = je * fehlen as i32;
                let mut wahl = w.stapel(4);
                let art = s.werbung.unwrap_or_default();
                let passt = s.werbung.is_some() && (art == Truppenart::Landsturm || s.waffen as usize >= zahl);
                for (bild, wert, geld, tipp) in [
                    (bild("ware", "taler"), summe, Some(summe), format!("Handgeld zahlen. Je {je} Taler für alle, die noch fehlen.")),
                    (bild("grund", "groll"), fehlen as i32, None, "Zum Dienst zwingen. Die Familien sind sauer. Die Rotte flieht früher.".into()),
                ] {
                    let mut zeile = w.zeile(4);
                    let tipp = if !passt {
                        "Wähl zuerst Spieße, Bogen oder Landsturm."
                    } else if geld.is_some() && welt.taler < summe {
                        "Dafür fehlen dir Taler."
                    } else {
                        &tipp
                    };
                    let mut knopf = w.knopf(bild, 43., false, tipp, Wunsch::Rotte(Rottenwunsch::Stell(art, fehlen as u8, geld)));
                    if !passt || geld.is_some() && welt.taler < summe {
                        knopf.set_disabled(true);
                    }
                    zeile.add_child(&knopf);
                    zeile.add_child(&w.zahl(&wert.to_string(), 17, true, tipp));
                    wahl.add_child(&zeile);
                }
                z.add_child(&wahl);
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
