//! What the lord sees and says while it is dangerous: the bar over a fight, the fire with our loot, the thief behind the tub.
use super::*;
use regeln::gefecht::Kampfart;
use regeln::leute::Mensch;

/// A tick in the corner: this is ordered.
pub(super) fn hakt(w: &Werk, b: &Gd<Button>) {
    let mut h = w.bild(bild("knopf", "ja"), 24., "");
    b.clone().add_child(&h);
    let g = b.get_custom_minimum_size();
    h.set_size(Vector2::splat(24.));
    h.set_position(g - Vector2::splat(21.));
}
impl Werk {
    /// Ordered: it glows, has its tick and does not go down a second time.
    pub(super) fn bestellt(&self, b: &mut Gd<Button>) {
        b.set_disabled(true);
        b.add_theme_stylebox_override("disabled", &rahmenkasten("knopf_an", 6.));
        b.add_theme_color_override("icon_disabled_color", WEISS);
        hakt(self, b);
    }
    /// An order, and below it how it would probably end.
    pub(super) fn wagnis(&self, mut b: Gd<Button>, aussicht: Option<f32>, geht: bool) -> Gd<VBoxContainer> {
        let mut s = self.stapel(4);
        b.set_disabled(!geht);
        s.add_child(&b);
        if let Some(p) = aussicht {
            let farbe = if p < 0.45 { KNAPP } else { WEISS };
            let mut k = self.balken(p, b.get_custom_minimum_size().x, 11., farbe);
            k.set_modulate(Color::from_rgba(1., 1., 1., if geht { 1. } else { 0.4 }));
            self.sag(&k.clone().upcast(), if p < 0.45 { "So stehen die Aussichten. Schlecht." } else if p < 0.75 { "So stehen die Aussichten. Es wird Beulen geben." } else { "So stehen die Aussichten. Gut." });
            s.add_child(&k);
        }
        s
    }
    /// Robbers at their fire, with what they have carried off.
    pub(super) fn beutetafel(&self, welt: &Welt, id: u32) -> Option<Gd<VBoxContainer>> {
        let b = welt.banden.iter().find(|b| b.id == id && b.rast)?;
        let mut t = self.stapel(10);
        let mut z = self.zeile(10);
        let mut liegt: Vec<_> = b.hort.paare().collect();
        liegt.sort_by_key(|x| std::cmp::Reverse(x.0.wert() * x.1 as i32));
        for (w, n) in liegt.into_iter().take(4) {
            z.add_child(&self.posten(w, n, 32., false));
        }
        if b.truhe > 0 {
            z.add_child(&self.bild(bild("ware", "taler"), 30., "Aus deiner Truhe"));
            z.add_child(&self.zahl(&b.truhe.to_string(), 20, false, "Aus deiner Truhe"));
        }
        if z.get_child_count() > 0 {
            t.add_child(&self.streifen(&z, false));
        } else {
            z.free();
        }
        if b.verjagt || b.entlassen {
            // Nothing left to show and nothing to decide: only what he shouts as he runs.
            return Some(t);
        }
        let [wachen, mutige] = welt.verfolger();
        let hell = welt.nachsetzen_moeglich();
        let spaet = "Erst wenn es hell ist. Bis zum Abend sitzen sie da.";
        let gabeln = welt.dorf().any(|m| m.miliz > 0);
        let mut z = self.zeile(12);
        let mut wache = self.knopf(bild("knopf", "wache"), 62., false, &if !hell { spaet.to_string() } else if wachen == 0 { "Dafür braucht es Wachen. Die wohnen im Wachturm.".into() } else { format!("Alle {wachen} Wachen holen es zurück") }, Wunsch::Tu(Befehl::Nachsetzen(id, false)));
        let mut volk = self.knopf(bild("knopf", "leute"), 62., false, &if hell { format!("Mit Mistgabeln: {mutige} Leute gehen mit. Morgen schlafen sie aus.") } else { spaet.into() }, Wunsch::Tu(Befehl::Nachsetzen(id, true)));
        if b.verfolgt {
            self.bestellt(if gabeln { &mut volk } else { &mut wache });
            if gabeln { &mut wache } else { &mut volk }.set_disabled(true);
            z.add_child(if gabeln { &volk } else { &wache });
            let alle = welt.dorf().filter(|m| m.posten.is_some() && welt.ist_wache(m)).count();
            let da = welt.dorf().filter(|m| m.posten.is_some_and(|p| regeln::abstand(p, m.ort) < 6.)).count();
            z.add_child(&self.bild(bild("knopf", "schuh"), 34., "Unterwegs. Sie warten aufeinander, bevor es losgeht."));
            z.add_child(&self.zahl(&format!("{da}/{alle}"), 21, false, "So viele sind schon da"));
            if gabeln { wache } else { volk }.free();
        } else {
            z.add_child(&self.wagnis(wache, (wachen > 0).then(|| welt.aussicht(id, false)), hell && wachen > 0));
            z.add_child(&self.wagnis(volk, (mutige > 0).then(|| welt.aussicht(id, true)), hell && mutige > 0));
            z.add_child(&self.luft());
            z.add_child(&self.wagnis(self.knopf(bild("knopf", "nein"), 62., false, "Ziehen lassen. Es war nur Zeug.", Wunsch::Tu(Befehl::Ziehen(id))), None, true));
        }
        t.add_child(&z);
        Some(t)
    }
    /// The thief himself: shout, or send two without a sound.
    pub(super) fn diebestafel(&self, welt: &Welt, m: &Mensch) -> Option<Gd<HBoxContainer>> {
        let Rolle::Raeuber(b) = m.rolle else { return None };
        let b = welt.banden.iter().find(|x| x.id == b && x.dieb)?;
        if b.flieht || b.gefasst {
            return None;
        }
        let mut z = self.zeile(12);
        z.add_child(&self.knopf(bild("knopf", "ton"), 62., false, "Haltet ihn! Er lässt alles fallen und rennt. Dann ist er weg.", Wunsch::Tu(Befehl::Haltet(m.id))));
        let hinter = welt.dorf().filter(|x| x.ziel == Some(m.id)).count();
        let wachen = welt.dorf().any(|x| welt.ist_wache(x));
        let mut k = self.knopf(bild("knopf", "wache"), 62., false, if hinter > 0 { "Sie schleichen sich an" } else if wachen { "Zwei Wachen, ganz leise. Wen sie kriegen, der fegt." } else { "Dafür braucht es Wachen. Die wohnen im Wachturm." }, Wunsch::Tu(Befehl::Stellen(m.id)));
        if hinter > 0 {
            self.bestellt(&mut k);
        } else {
            k.set_disabled(!wachen);
        }
        z.add_child(&k);
        if hinter > 0 {
            z.add_child(&self.bild(bild("knopf", "schuh"), 32., "Unterwegs"));
            z.add_child(&self.zahl(&hinter.to_string(), 21, false, "Unterwegs"));
        }
        Some(z)
    }
}
/// What the panel of a robber depends on.
pub(super) fn raeuberstempel(welt: &Welt, m: &Mensch, h: &mut impl Hasher) {
    let Rolle::Raeuber(b) = m.rolle else { return };
    let Some(b) = welt.banden.iter().find(|x| x.id == b) else { return };
    (b.rast, b.verfolgt, b.verjagt, b.entlassen, b.flieht, b.gefasst, b.truhe).hash(h);
    b.hort.0.hash(h);
    if b.rast {
        let [w, v] = welt.verfolger();
        let koepfe = welt.leute.iter().filter(|x| x.rolle == m.rolle && x.tot.is_none()).count();
        (w, v.min(6), koepfe, welt.nachsetzen_moeglich()).hash(h);
        welt.dorf().filter(|m| m.posten.is_some_and(|p| regeln::abstand(p, m.ort) < 6.)).count().hash(h);
    }
    if b.dieb {
        (welt.dorf().filter(|x| x.ziel == Some(m.id)).count(), welt.dorf().any(|x| welt.ist_wache(x))).hash(h);
    }
}
impl Tafel {
    /// Over a fight: how many of us, how many of them, and the four things one can call out.
    pub(super) fn kampfleiste(&mut self, welt: &Welt, s: Stand2) {
        let an = welt.gefecht() && s.blatt.is_none();
        let feind = |m: &&Mensch| {
            let Rolle::Raeuber(b) = m.rolle else { return false };
            m.tot.is_none() && welt.banden.iter().any(|x| x.id == b && !x.dieb && (x.stuermt() || x.verfolgt || x.lager.is_some() && m.gegner.is_some()))
        };
        let wir = welt.dorf().filter(|m| welt.ist_wache(m) && m.wund == 0 && m.tauglich()).count();
        let sie = welt.leute.iter().filter(feind).count();
        let atmen = welt.banden.iter().any(|b| b.atem > 0.);
        let w = self.werk.clone();
        let st = if an { stempel(|h| (wir, sie, atmen, welt.kampfart as u8, welt.schonen, s.modus == Modus::Wache).hash(h)) | 1 } else { 2 };
        self.kampf.setze(st, || {
            if !an || sie == 0 {
                return None;
            }
            let mut r = w.rahmen("leiste", 9.);
            let mut z = w.zeile(7);
            z.add_child(&w.bild(bild("gesicht", "wache"), 44., "So viele von uns stehen noch"));
            z.add_child(&w.zahl(&wir.to_string(), 26, true, "So viele von uns stehen noch"));
            z.add_child(&w.text(":", 24, true));
            z.add_child(&w.zahl(&sie.to_string(), 26, true, "So viele von denen auch"));
            z.add_child(&w.bild(bild("gesicht", "raeuber"), 44., "So viele von denen auch"));
            if atmen {
                z.add_child(&w.bild(bild("lage", "wartet"), 34., "Sie sammeln sich und machen sich Mut. Gleich kommen sie wieder."));
            }
            if wir > 0 {
                let mut luft = Control::new_alloc();
                luft.set_custom_minimum_size(Vector2::new(8., 0.));
                z.add_child(&luft);
                let sammelt = s.modus == Modus::Wache;
                for (b, an, text, tu) in [
                    (bild("knopf", "wache"), sammelt, "Sammeln: alle Wachen dorthin, wo du hinklickst", Wunsch::Modus(if sammelt { Modus::Schau } else { Modus::Wache })),
                    (bild("knopf", "mauer"), welt.kampfart == Kampfart::Halten, "Halten! Schild an Schild, keiner läuft hinterher. Spart Blut. Wer weiter weg klaut, klaut in Ruhe.", Wunsch::Tu(Befehl::Kampfart(Kampfart::Halten))),
                    (bild("ware", "waffen"), welt.kampfart == Kampfart::Drauf, "Drauf! Geht schneller. Tut auch schneller weh.", Wunsch::Tu(Befehl::Kampfart(Kampfart::Drauf))),
                    (bild("grund", "krank"), welt.schonen, "Verwundete zurück! Wer blutet, tritt hinter die anderen und verschnauft, solange einer für ihn einspringt.", Wunsch::Tu(Befehl::Schonen)),
                ] {
                    let k = w.knopf(b, 54., an, text, tu);
                    if an {
                        hakt(&w, &k);
                    }
                    z.add_child(&k);
                }
            }
            if wir == 0 {
                let mut k = w.knopf(bild("bau", "wachturm"), 54., false, "Keiner da, der sich ihnen in den Weg stellt. Wachen wohnen im Wachturm.", Wunsch::Rat);
                k.set_disabled(true);
                z.add_child(&k);
            }
            r.add_child(&z);
            Some(r.upcast())
        });
    }
}
