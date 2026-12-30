//! What the lord sees and says while it is dangerous: the bar over a fight, the fire with our loot, the thief behind the tub.
use super::*;
use regeln::gefecht::Kampfart;
use regeln::leute::Mensch;
use std::rc::Rc;

/// The hour at which they shoulder it and go (`rast_plan`).
const ABMARSCH: f32 = 18.3;

/// A tick in the corner: this is ordered.
pub(super) fn hakt(w: &Werk, b: &Gd<Button>) {
    let mut h = w.bild(bild("knopf", "ja"), 24., "");
    b.clone().add_child(&h);
    let g = b.get_custom_minimum_size();
    h.set_size(Vector2::splat(24.));
    h.set_position(g - Vector2::splat(21.));
}
fn aussichtswort(p: f32) -> &'static str {
    if p < 0.45 {
        "Schlechte Aussicht"
    } else if p < 0.75 {
        "Es wird Beulen geben"
    } else {
        "Gute Aussicht"
    }
}
impl Werk {
    /// Ordered: it glows, has its tick and does not go down a second time.
    pub(super) fn bestellt(&self, b: &mut Gd<Button>) {
        b.set_disabled(true);
        b.add_theme_stylebox_override("disabled", &rahmenkasten("knopf_an", 6.));
        b.add_theme_color_override("icon_disabled_color", WEISS);
        hakt(self, b);
    }
    /// What an order means: who goes against how many, how it would probably end, and what it costs.
    fn wagniszettel(&self, name: &str, wir: usize, sie: usize, aussicht: Option<f32>, dazu: Vec<Zusatz>) -> Zettel {
        let (w, name) = (self.clone(), name.to_string());
        Rc::new(move || {
            let mut s = w.stapel(6);
            s.add_child(&w.titel(&name, 21, false));
            if let Some(p) = aussicht {
                let mut z = w.zeile(7);
                z.add_child(&w.bild(bild("gesicht", "wache"), 34., ""));
                z.add_child(&w.text(&format!("{wir} : {sie}"), 21, false));
                z.add_child(&w.bild(bild("gesicht", "raeuber"), 34., ""));
                s.add_child(&z);
                let mut z = w.zeile(8);
                let mut k = w.balken(p, 90., 12., if p < 0.45 { KNAPP } else { WEISS });
                k.set_v_size_flags(SizeFlags::SHRINK_CENTER);
                z.add_child(&k);
                z.add_child(&w.text(aussichtswort(p), 17, false));
                s.add_child(&z);
            }
            dazu.iter().for_each(|x| s.add_child(&w.zusatz(x)));
            s.upcast()
        })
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
            self.sag(&k.clone().upcast(), &format!("{}. Je voller der Balken ist, desto größer sind die Erfolgschancen.", aussichtswort(p)));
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
        let koepfe = welt.leute.iter().filter(|m| m.rolle == Rolle::Raeuber(id) && m.tot().is_none()).count();
        // So many of them, and how much of the day is left before they are over the hills.
        let mut z = self.zeile(7);
        z.add_child(&self.bild(bild("gesicht", "raeuber"), 34., "So viele sitzen am Feuer"));
        z.add_child(&self.zahl(&koepfe.to_string(), 20, false, "So viele sitzen am Feuer"));
        z.add_child(&self.luft());
        let rest = ((ABMARSCH - welt.stunde()) / (ABMARSCH - 5.5)).clamp(0., 1.);
        let wort = "So lange rasten die Räuber noch. Am Abend ziehen sie weiter.";
        z.add_child(&self.bild(bild("lage", "wartet"), 30., wort));
        z.add_child(&self.messer(rest, 96., 12., if rest < 0.25 { KNAPP } else { WEISS }, wort));
        t.add_child(&z);
        let warte = || Zusatz { gut: Some(false), ..Zusatz::neu("lage", "wartet", if welt.stunde() < 12. { "Erst in der Früh" } else { "Zu spät für heute" }) };
        let gabeln = welt.dorf().any(|m| m.miliz > 0);
        let mut z = self.zeile(12);
        let (mut a, mut c) = (vec![], vec![Zusatz::neu("lage", "feierabend", "Morgen schlafen sie aus")]);
        if wachen == 0 {
            a.push(Zusatz { gut: Some(false), ..Zusatz::neu("bau", "wachturm", "Dir fehlen Wachen. Besetze einen Wachturm.") });
        } else {
            a.push(Zusatz::neu("bau", "lager", "Die Beute zurückholen"));
            c.insert(0, Zusatz::neu("gesicht", "wache", "Die Wachen gehen auch mit"));
        }
        if mutige == 0 {
            c = vec![Zusatz { gut: Some(false), ..Zusatz::neu("grund", "angst", "Heute traut sich keiner") }];
        }
        if !hell {
            a.insert(0, warte());
            c.insert(0, warte());
        }
        let (gut, besser) = ((wachen > 0).then(|| welt.aussicht(id, false)), (mutige > 0).then(|| welt.aussicht(id, true)));
        let mut wache = self.knopf_mit(
            bild("knopf", "wache"),
            62.,
            false,
            "Wachen schicken",
            self.wagniszettel("Wachen schicken", wachen, koepfe, gut, a),
            Wunsch::Tu(Befehl::Nachsetzen(id, false)),
        );
        let mut volk = self.knopf_mit(
            bild("knopf", "leute"),
            62.,
            false,
            "Das Dorf geht mit",
            self.wagniszettel("Mit Mistgabeln hinterher", wachen + mutige, koepfe, besser, c),
            Wunsch::Tu(Befehl::Nachsetzen(id, true)),
        );
        if b.verfolgt {
            self.bestellt(if gabeln { &mut volk } else { &mut wache });
            if gabeln { &mut wache } else { &mut volk }.set_disabled(true);
            z.add_child(if gabeln { &volk } else { &wache });
            let alle = welt.dorf().filter(|m| m.posten.is_some() && welt.ist_wache(m)).count();
            let da = welt.dorf().filter(|m| m.posten.is_some_and(|p| regeln::abstand(p, m.ort) < 6.)).count();
            z.add_child(&self.bild(bild("knopf", "schuh"), 34., "Die Wachen sind unterwegs. Sie warten aufeinander, bevor sie angreifen."));
            z.add_child(&self.zahl(&format!("{da}/{alle}"), 21, false, "So viele sind schon da"));
            if gabeln { wache } else { volk }.free();
        } else {
            z.add_child(&self.wagnis(wache, gut, hell && wachen > 0));
            z.add_child(&self.wagnis(volk, besser, hell && mutige > 0));
            z.add_child(&self.luft());
            let weg = vec![
                Zusatz { gut: Some(false), ..Zusatz::neu("knopf", "dieb", "Die Beute ist fort") },
                Zusatz { gut: Some(true), ..Zusatz::neu("grund", "sicher", "Dabei wird niemand aus deinem Dorf verletzt.") },
            ];
            z.add_child(&self.wagnis(
                self.knopf_mit(bild("knopf", "nein"), 62., false, "Ziehen lassen", self.wagniszettel("Ziehen lassen", 0, koepfe, None, weg), Wunsch::Tu(Befehl::Ziehen(id))),
                None,
                true,
            ));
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
        z.add_child(&self.knopf(bild("knopf", "ton"), 62., false, "Ruf nach dem Dieb, damit er die Beute fallen lässt und flieht.", Wunsch::Tu(Befehl::Haltet(m.id))));
        let hinter = welt.dorf().filter(|x| x.ziel == Some(m.id)).count();
        let wachen = welt.dorf().any(|x| welt.ist_wache(x));
        // Nobody is told of guards before a tower can be built for them.
        if !wachen && !welt.erlaubt(Art::Wachturm) {
            return Some(z);
        }
        let mut k = self.knopf(
            bild("knopf", "wache"),
            62.,
            false,
            if hinter > 0 {
                "Sie schleichen sich an"
            } else if wachen {
                "Schick zwei Wachen, um den Dieb zu fangen."
            } else {
                "Du brauchst Wachen für die Verfolgung. Besetze einen Wachturm."
            },
            Wunsch::Tu(Befehl::Stellen(m.id)),
        );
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
/// Our guards who can still stand.
pub(super) fn wachen(welt: &Welt) -> usize {
    welt.dorf().filter(|m| welt.ist_wache(m) && m.wund() == 0 && m.tauglich()).count()
}
/// What a fight has cost, counted from the news since it began: wounded, fallen, goods and thalers gone. Nothing for any other news.
pub(super) fn kampfkosten(welt: &Welt, m: &regeln::welt::Meldung) -> Option<[i32; 4]> {
    use regeln::fehde::Kunde as K;
    let raub = matches!(m.was, Was::Sieg(_));
    if !raub && !matches!(m.was, Was::Bilanz { .. } | Was::Fehde(_, K::Sieg | K::Besiegt)) {
        return None;
    }
    let vorher = || welt.meldungen.iter().rev().filter(|x| x.zeit <= m.zeit).take_while(|x| m.zeit - x.zeit < regeln::TAG as f64);
    let ab = vorher().find(|x| matches!(x.was, Was::Raeuber(_) | Was::Fehde(_, K::Sturm)))?.zeit;
    Some(vorher().take_while(|x| x.zeit >= ab).fold([0; 4], |mut n, x| {
        match &x.was {
            Was::Verwundet(_) => n[0] += 1,
            Was::Tot(_, regeln::welt::Tod::Kampf) => n[1] += 1,
            // The morning says by itself what lies in the wood.
            Was::Diebstahl(_, k) if raub => n[2] += *k as i32,
            Was::Truhe(k) if raub => n[3] += k,
            _ => {}
        }
        n
    }))
}
/// The same in words, for the list: a sentence of its own.
pub(super) fn nachsatz(n: [i32; 4]) -> String {
    let teile: Vec<String> =
        [(n[0], "verwundet"), (n[1], "gefallen"), (n[2], "Stück fort"), (n[3], "Taler fort")].into_iter().filter(|x| x.0 > 0).map(|(n, w)| format!("{n} {w}")).collect();
    if teile.is_empty() { "Alle sind unverletzt.".into() } else { teile.join(", ") + "." }
}
impl Werk {
    /// Who stands against whom: our guards, what a neighbour has sent, and them. `weg` says when the help is still on the road.
    pub(super) fn kraefte(
        &self,
        z: &mut Gd<HBoxContainer>,
        g: f32,
        (wir, freund): (usize, Option<(regeln::herren::Herr, usize)>),
        weg: Option<&str>,
        (sie, gesicht, wort): (usize, &str, &str),
    ) {
        let schrift = if g > 40. { 26 } else { 20 };
        z.add_child(&self.bild(bild("gesicht", "wache"), g, "So viele Wachen können noch kämpfen."));
        z.add_child(&self.zahl(&wir.to_string(), schrift, true, "So viele Wachen können noch kämpfen."));
        if let Some((h, n)) = freund.filter(|x| x.1 > 0) {
            let wort = format!("Helfer von {}{}", h.name(), weg.unwrap_or(""));
            z.add_child(&self.zahl(&format!("+{n}"), schrift, true, &wort));
            z.add_child(&self.bild(bild("grund", WAPPEN[h as usize]), g * 0.8, &wort));
            if weg.is_some() {
                z.add_child(&self.bild(bild("knopf", "schuh"), g * 0.7, &wort));
            }
        }
        z.add_child(&self.text(":", schrift, true));
        z.add_child(&self.zahl(&sie.to_string(), schrift, true, wort));
        z.add_child(&self.bild(bild("gesicht", gesicht), g, wort));
    }
    /// The same in signs, behind the words of a slip.
    pub(super) fn kostenzeichen(&self, z: &mut Gd<HBoxContainer>, n: [i32; 4]) {
        for (n, (ordner, name), immer) in [(n[0], ("grund", "krank"), true), (n[1], ("grund", "trauer"), false), (n[2], ("knopf", "dieb"), false), (n[3], ("ware", "taler"), false)]
        {
            if n > 0 || immer {
                z.add_child(&self.bild(bild(ordner, name), 30., ""));
                z.add_child(&self.text(&n.to_string(), 19, false));
            }
        }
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
        let koepfe = welt.leute.iter().filter(|x| x.rolle == m.rolle && x.tot().is_none()).count();
        (w, v.min(6), koepfe, welt.nachsetzen_moeglich(), (welt.stunde() * 2.) as i32).hash(h);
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
            m.tot().is_none() && welt.banden.iter().any(|x| x.id == b && !x.dieb && (x.stuermt() || x.verfolgt || x.lager.is_some() && m.gegner.is_some()))
        };
        let wir = wachen(welt);
        let freund = welt.fehde().and_then(|f| f.freund);
        let dazu = welt.leute.iter().filter(|m| welt.ist_freund(m) && m.wund() == 0 && m.tauglich()).count();
        let sie = welt.leute.iter().filter(feind).count();
        let atmen = welt.banden.iter().any(|b| b.atem > 0.);
        let w = self.werk.clone();
        let st = if an { stempel(|h| (wir, dazu, sie, atmen, welt.kampfart as u8, welt.schonen, s.modus == Modus::Wache).hash(h)) | 1 } else { 2 };
        self.kampf.setze(st, || {
            if !an || sie == 0 {
                return None;
            }
            let mut r = w.rahmen("leiste", 9.);
            let mut z = w.zeile(7);
            w.kraefte(&mut z, 44., (wir, freund.map(|h| (h, dazu))), None, (sie, "raeuber", "So viele von denen auch"));
            if atmen {
                z.add_child(&w.bild(bild("lage", "wartet"), 34., "Die Angreifer sammeln sich für den nächsten Angriff."));
            }
            if wir > 0 {
                let mut luft = Control::new_alloc();
                luft.set_custom_minimum_size(Vector2::new(8., 0.));
                z.add_child(&luft);
                let sammelt = s.modus == Modus::Wache;
                for (b, an, text, tu) in [
                    (bild("knopf", "wache"), sammelt, "Klick auf eine Stelle, um dort alle Wachen zu sammeln.", Wunsch::Modus(if sammelt { Modus::Schau } else { Modus::Wache })),
                    (
                        wappen::zeichen(zimmerei::heraldik::Rottenzeichen::Stellung, 54.),
                        welt.kampfart == Kampfart::Halten,
                        "Stehen bleiben. Gilt für Wachen ohne eigenen Befehl. Noch ein Klick lässt sie wieder verteidigen.",
                        Wunsch::Tu(Befehl::Kampfart(Kampfart::Halten)),
                    ),
                    (
                        wappen::zeichen(zimmerei::heraldik::Rottenzeichen::Kaempft, 54.),
                        welt.kampfart == Kampfart::Drauf,
                        "Angreifen. Wachen ohne eigenen Befehl schlagen kräftiger zu und stecken mehr ein.",
                        Wunsch::Tu(Befehl::Kampfart(Kampfart::Drauf)),
                    ),
                    (bild("grund", "krank"), welt.schonen, "Verwundete ziehen sich zurück, solange jemand ihren Platz einnehmen kann.", Wunsch::Tu(Befehl::Schonen)),
                ] {
                    let k = w.knopf(b, 54., an, text, tu);
                    if an {
                        hakt(&w, &k);
                    }
                    z.add_child(&k);
                }
            }
            if wir == 0 {
                // Nobody left to call out to. The next best thing: the tower, or a place for one.
                let turm = welt.bauten.iter().find(|b| b.art == Art::Wachturm).map(|b| b.id);
                let (wort, tu) = match turm {
                    Some(id) => ("Keine Wache kann mehr kämpfen. Klick zum Wachturm und teile neue Wachen ein.", Wunsch::Wahl(Wahl::Bau(id))),
                    None if welt.erlaubt(Art::Wachturm) => ("Du hast keine Wache. Klick hier und wähle einen Platz für den Wachturm.", Wunsch::Modus(Modus::Bau(Art::Wachturm))),
                    None => ("Dir fehlen Wachen. Du kannst sie am Wachturm einteilen.", Wunsch::Rat),
                };
                z.add_child(&w.knopf(bild("bau", "wachturm"), 54., false, wort, tu));
            }
            r.add_child(&z);
            Some(r.upcast())
        });
    }
}
