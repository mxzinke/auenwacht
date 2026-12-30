//! The castle: who lives there, who asks for something, what can be built on.
use super::*;

pub(super) const ABBLASEN: &str = "Sag den Ausbau vor Baubeginn ab, um alles zurückzubekommen.";
/// One thing that changes with the next stage.
pub(super) struct Folge {
    pub(super) bild: (&'static str, &'static str),
    pub(super) zahl: String,
    pub(super) gut: bool,
    pub(super) sagt: String,
}
pub(super) fn folge(ordner: &'static str, name: &'static str, zahl: String, gut: bool, sagt: String) -> Folge {
    Folge { bild: (ordner, name), zahl, gut, sagt }
}
fn mehrkosten(welt: &Welt, n: i32) -> Folge {
    let wann = if welt.zahlt_sold() { "an jedem Zahltag" } else { "am Zahltag, sobald es einen gibt" };
    folge("ware", "taler", format!("−{n}"), false, format!("Der Unterhalt kostet dich {wann} zusätzlich {n} Taler."))
}
/// What a rank asks for: its picture and its name.
pub(super) fn bedingung(was: &str) -> (&'static str, &'static str, &'static str) {
    match was {
        "leute" => ("knopf", "leute", "Einwohner"),
        "satt" => ("grund", "satt", "Alle satt"),
        "warm" => ("grund", "warm", "Alle warm"),
        "dach" => ("grund", "dach", "Alle unter eigenem Dach"),
        "winter" => ("zeit", "winter", "Ein Winter ohne Not"),
        "strasse" => ("bau", "hauptstrasse", "Feste Hauptstraße vom Burgtor über den Markt"),
        "herrensitz" => ("bau", "burg", "Eine Burg"),
        "burg" => ("bau", "burg", "Ausbau der Burg"),
        "land" => ("knopf", "karte", "Gebiete im Tal"),
        "ansehen" => ("grund", "wort", "Ansehen bei den Nachbarn"),
        "gewerke" => ("knopf", "bauen", "Verschiedene Gewerke, die arbeiten"),
        "vorhaben" => ("bau", "glockenturm", "Schließe ein großes Vorhaben ab. Die Auswahl findest du in der Burg."),
        "ring" => ("knopf", "ring", "Schließe den Mauerring und bau ein Tor ein."),
        "kirche" => ("bau", "stadtkirche", "Teile der Stadtkirche, die stehen"),
        _ => ("grund", "dank", "Zufriedene Haushalte"),
    }
}
pub(super) fn burgwirkung(welt: &Welt) -> Vec<Folge> {
    use regeln::truppe::truhengriff;
    let stufe = welt.bauten[0].stufe;
    let [alt, neu] = [stufe, stufe + 1].map(|s| (truhengriff(s) * 100.).round() as i32);
    let (n, alle) = (stufe + 1, Art::BURG.len());
    vec![
        folge("bau", "lager", format!("+{}", regeln::bauen::BURGKELLER), true, format!("In die neuen Keller der Burg passen {} zusätzliche Ladungen.", regeln::bauen::BURGKELLER)),
        folge("knopf", "dieb", format!("{neu} %"), true, format!("Kommt ein Räuber an die Truhe, erwischt er {neu} von 100 Talern. Jetzt wären es {alt}.")),
        folge("rang", "reichsstadt", format!("{n}/{alle}"), true, format!("Teil {n} von {alle}. Für die Reichsstadt müssen alle stehen.")),
        mehrkosten(welt, welt.unterhalt_mehr(1, 0)),
    ]
}
/// What the first castle is good for.
pub(super) fn burgfolgen() -> Vec<Folge> {
    vec![
        folge("grund", "dach", String::new(), true, "Eine Halle, in der schläft, wer kein Haus hat".into()),
        folge("rang", "dorf", String::new(), true, "Ohne Burg werden wir kein Dorf".into()),
    ]
}
pub(super) fn mauerwirkung(welt: &Welt, stufe: u8) -> Vec<Folge> {
    use regeln::streife::SCHRECKT;
    let von = (stufe - 1).min(2) as usize;
    let bis = stufe.min(2) as usize;
    let prozent = |x: f32| (x * 100.).round() as i32;
    let wenn = if welt.ring.zu { "" } else { " Aber erst, wenn der Ring zu ist." };
    let rest = |dieb: usize| [von, bis].map(|s| prozent(SCHRECKT[dieb][s]));
    let ([ra, rn], [da, dn]) = (rest(0), rest(1));
    let mut v = vec![
        folge("gesicht", "raeuber", format!("{rn} %"), true, format!("Von 100 Banden trauen sich noch {rn} her, vorher {ra}.{wenn}")),
        folge("knopf", "dieb", format!("{dn} %"), true, format!("Von 100 Dieben versuchen es noch {dn}, vorher {da}.{wenn}")),
    ];
    if stufe == 1 {
        let [alt, neu] = regeln::leute::TORHAELT;
        let mehr = prozent(neu / alt - 1.);
        v.push(folge("bau", "tor", format!("+{mehr} %"), true, format!("Das Tor hält der Ramme länger stand. Die Steinmauer schützt vor Äxten.")));
    }
    let stuecke = welt.bauten.iter().filter(|b| b.wehr.is_some() && b.stufe < stufe.min(regeln::ring::hoechste(b.art))).count() as i32;
    v.push(mehrkosten(welt, welt.unterhalt_mehr(0, stuecke)));
    v
}
impl Werk {
    /// What it will be good for, and what it costs from then on: a sign and a number each, the words under the mouse.
    pub(super) fn wirkt(&self, was: &[Folge]) -> Gd<PanelContainer> {
        let mut z = self.zeile(5);
        z.add_child(&self.text("→", 22, false));
        for (i, f) in was.iter().enumerate() {
            if i > 0 {
                z.add_child(&self.spalt(3.));
            }
            z.add_child(&self.bild(bild(f.bild.0, f.bild.1), 28., &f.sagt));
            if !f.zahl.is_empty() {
                let mut l = self.zahl(&f.zahl, 17, false, &f.sagt);
                l.add_theme_color_override("font_color", if f.gut { GUT } else { SCHLECHT });
                z.add_child(&l);
            }
        }
        self.streifen(&z, false)
    }
    /// The way from the ring of poles to the castle of stone: a part for every rank, and what the next rank still asks for.
    pub(super) fn burgweg(&self, welt: &Welt, stufe: usize) -> Gd<VBoxContainer> {
        use regeln::wunsch::Rang;
        let mut s = self.stapel(6);
        s.add_child(&self.titel("Der Weg zur Steinburg", 20, false));
        let mut z = self.zeile(6);
        let koepfe = welt.baustufe().is_some();
        for (i, art) in Art::BURG.into_iter().enumerate() {
            let rang = Rang::ALLE[i + 1];
            if i > 0 {
                z.add_child(&self.text("→", 18, false));
            }
            let wort = match i {
                i if i < stufe => format!("{}: steht", art.name()),
                _ if koepfe && !welt.bau_frei(art) => format!("{}: ab {} Einwohnern", art.name(), art.ab_einwohnern()),
                _ if welt.rang_reicht(rang) => format!("{}: Die Steinmetze sind bereit", art.name()),
                _ => format!("{}: Sobald {} {} ist, kommen die Steinmetze", art.name(), welt.ortsname(), texte::rangwort(rang)),
            };
            let mut b = self.bild(if koepfe { baubild(art) } else { bild("rang", &schluessel(rang.name())) }, if i == stufe { 58. } else { 44. }, &wort);
            b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            if i < stufe {
                let mut ja = self.bild(bild("knopf", "ja"), 22., "");
                ja.set_position(Vector2::new(24., 24.));
                b.add_child(&ja);
            } else if i > stufe {
                b.set_modulate(Color::from_rgba(1., 1., 1., 0.5));
            }
            z.add_child(&b);
        }
        s.add_child(&z);
        if koepfe {
            if !welt.bau_frei(Art::BURG[stufe]) {
                s.add_child(&self.leuteweg(welt, Art::BURG[stufe]));
            }
        } else if (welt.rang as usize) <= stufe {
            s.add_child(&self.rangweg(welt, Art::BURG[stufe].name(), Rang::ALLE[stufe + 1]));
        }
        s
    }
    /// How many people it takes until this can be built, and how many there are.
    pub(super) fn leuteweg(&self, welt: &Welt, art: Art) -> Gd<VBoxContainer> {
        let (da, soll) = (welt.einwohner(), art.ab_einwohnern());
        let mut s = self.stapel(4);
        let mut z = self.zeile(8);
        let wort = format!("{} geht ab {soll} Einwohnern. Neue Familien kommen, wenn ein Haus frei ist und das Essen reicht.", art.name());
        z.add_child(&self.bild(bild("knopf", "leute"), 32., &wort));
        z.add_child(&self.balken(da as f32 / soll as f32, 150., 12., WEISS));
        z.add_child(&self.zahl(&format!("{da}/{soll}"), 17, false, &wort));
        s.add_child(&z);
        s
    }
    /// What is built from this rank on, and what the rank still asks for.
    pub(super) fn rangweg(&self, welt: &Welt, was: &str, rang: regeln::wunsch::Rang) -> Gd<VBoxContainer> {
        let mut s = self.stapel(6);
        {
            let mut k = self.zeile(8);
            k.add_child(&self.text(&format!("{was} ab {}", rang.name()), 18, false));
            k.add_child(&self.luft());
            s.add_child(&k);
            let mut k = self.zeile(12);
            for b in welt.bedingungen_fuer(rang, false).iter() {
                let (ordner, name, wort) = bedingung(b.was);
                let gut = b.ist >= b.soll;
                let zahl = if b.soll > 1. { format!("{:.0}/{:.0}", b.ist, b.soll) } else { format!("{:.0}/{:.0} %", b.ist * 100., b.soll * 100.) };
                let mut p = self.zeile(3);
                p.add_child(&self.bild(bild(ordner, name), 32., ""));
                if gut {
                    p.add_child(&self.bild(bild("knopf", "ja"), 22., ""));
                } else {
                    p.add_child(&self.text(&zahl, 17, false));
                }
                stumm(&p.clone().upcast());
                self.sag(&p.clone().upcast(), &if gut { format!("{wort}: geschafft") } else { format!("{wort}: {zahl}") });
                k.add_child(&p);
            }
            s.add_child(&k);
        }
        s
    }
    /// Somebody at the gate: who, what, how long, and yes or no.
    pub(super) fn bittsteller(&self, welt: &Welt, x: &regeln::wunsch::Bitte) -> Gd<PanelContainer> {
        let mut v = self.stapel(6);
        let mut z = self.zeile(9);
        if let Some(m) = welt.wer(x.mensch) {
            z.add_child(&self.kopfknopf(m, 50., false, &x.name));
        }
        // The name beside the face: whoever moves in later is the one who asked.
        let mut wer = self.stapel(0);
        wer.set_h_size_flags(SizeFlags::EXPAND_FILL);
        wer.add_child(&self.titel(&x.name, 20, false));
        let mut satz = self.satz(&texte::bittet(welt, x), 17, 215.);
        satz.set_h_size_flags(SizeFlags::EXPAND_FILL);
        wer.add_child(&satz);
        z.add_child(&wer);
        v.add_child(&z);
        let offen = x.stand == Stand::Offen;
        let mut z = self.zeile(8);
        let (ordner, name) = anliegen(x.was);
        z.add_child(&self.bild(bild(ordner, &name), 42., texte::bitte(x.was)));
        // How much it is, and how far it has got.
        let (da, soll) = welt.bitte_menge(x);
        if soll > 1 {
            z.add_child(&self.zahl(&if offen { format!("{soll}×") } else { format!("{da}/{soll}") }, 18, false, texte::bitte(x.was)));
        }
        if !x.still {
            z.add_child(&self.frist(welt, x));
        }
        if x.lohn > 0 {
            let wort = if x.still { "So viel bringt dir die Familie vorbei, wenn sich der Wunsch erfüllt." } else { "So viel legt die Familie zusammen, wenn du Wort hältst" };
            z.add_child(&self.bild(bild("ware", "taler"), 24., wort));
            z.add_child(&self.zahl(&format!("+{}", x.lohn), 17, false, wort));
        }
        z.add_child(&self.luft());
        // Nobody can build a house yet: said before the promise, not after it.
        if let Some(a) = welt.fehlt_zum_haus().filter(|_| x.was == regeln::wunsch::Anliegen::Dach) {
            z.add_child(&self.bild(baubild(a), 34., &format!("Bau zuerst „{}“, um Wohnhäuser freizuschalten.", a.name())));
            z.add_child(&self.text("→", 20, false));
            z.add_child(&self.bild(
                baubild(Art::Wohnhaus),
                34.,
                if x.still { "Danach kannst du der Familie ein Haus bauen." } else { "Du kannst das Haus schon jetzt versprechen. Achte auf die Frist." },
            ));
        }
        if offen {
            z.add_child(&self.knopf(
                bild("knopf", "ja"),
                46.,
                false,
                "Du gibst ein Versprechen. Wenn du es brichst, beschwert sich die Familie vor allen Leuten.",
                Wunsch::Tu(Befehl::Versprich(x.id)),
            ));
            z.add_child(&self.knopf(bild("knopf", "nein"), 46., false, "Du lehnst die Bitte ab. Das enttäuscht die Familie.", Wunsch::Tu(Befehl::Ablehnen(x.id))));
        } else {
            if x.besorgt {
                let wort =
                    if x.still { "Es liegt bereit. Jemand aus der Familie holt es ab." } else { "Die Ware ist vorrätig. Das Versprechen ist erst mit der Lieferung erfüllt." };
                z.add_child(&self.bild(bild("knopf", "ja"), 30., wort));
            }
            if let Some(r) = rat::fuer_anliegen(welt, x.was, x.haushalt) {
                z.add_child(&self.hilfe(&r, 46.));
            }
        }
        v.add_child(&z);
        let mut r = self.rahmen("sprechblase", 7.);
        r.add_child(&v);
        r
    }
    pub(super) fn haushalt(&self, welt: &Welt, h: &regeln::welt::Haushalt) -> Gd<VBoxContainer> {
        let leute: Vec<_> = welt.dorf().filter(|m| m.haushalt == h.id && m.tot().is_none()).collect();
        let mut s = self.familienansicht(h, &leute);
        if let Some(z) = self.von_neulich(welt, h.id) {
            s.add_child(&z);
        }
        s
    }
    pub(super) fn familienansicht(&self, h: &regeln::Haushalt, leute: &[&regeln::Mensch]) -> Gd<VBoxContainer> {
        let mut s = self.stapel(6);
        s.add_child(&self.familienkopf(h));
        let mut z = self.zeile(3);
        let n = (leute.len() + usize::from(h.kind.is_some())).max(1);
        let px = (255. / n as f32 - 3.).min(43.);
        for &m in leute {
            z.add_child(&self.kopfknopf(m, px, false, &m.name));
        }
        if let Some(k) = &h.kind {
            z.add_child(&self.bild(bild("grund", "wiege"), px.min(40.), &format!("{} ist noch ein Baby.", k.name)));
        }
        s.add_child(&z);
        s.add_child(&self.gruende(h));
        s
    }
    /// Name and mood, and what weighs on the whole house.
    pub(super) fn familienkopf(&self, h: &regeln::welt::Haushalt) -> Gd<HBoxContainer> {
        let mut z = self.zeile(7);
        z.add_child(&self.titel(&h.name, 21, false));
        if h.trauer() > 0.1 {
            z.add_child(&self.bild(bild("grund", "trauer"), 32., "Hier wird getrauert"));
        }
        if h.koffer() {
            let hinweis = if h.hat_genug() {
                "Die Familie ist schon lange unzufrieden und will wegziehen. Schau nach, was sie ärgert."
            } else {
                "Die Familie will wegziehen. Prüfe, ob ihr Essen oder Brennholz fehlt."
            };
            z.add_child(&self.bild(bild("grund", "koffer"), 30., hinweis));
        }
        z.add_child(&self.luft());
        let mut b = self.balken((h.laune() + 1.) / 2., 74., 12., launenfarbe(h.laune()));
        self.sag(&b.clone().upcast(), "Hier siehst du die Stimmung der Familie und darunter die Gründe.");
        b.set_v_size_flags(SizeFlags::SHRINK_CENTER);
        z.add_child(&b);
        z
    }
    /// What lifts the mood and what presses it down, the strongest first.
    pub(super) fn gruende(&self, h: &regeln::welt::Haushalt) -> Gd<HBoxContainer> {
        let mut z = self.zeile(8);
        let mut g = h.gruende().to_vec();
        g.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        for (was, wie) in g.into_iter().take(5) {
            let mut p = self.stapel(0);
            p.add_child(&self.bild(bild("grund", &grund(was)), 36., ""));
            let n = (wie * 50.).round() as i32;
            let mut l = self.text(&if n < 0 { format!("−{}", -n) } else { format!("+{n}") }, 16, false);
            l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            l.add_theme_color_override("font_color", if wie > 0. { GUT } else { SCHLECHT });
            p.add_child(&l);
            self.sag(&p.clone().upcast(), texte::grund(was));
            z.add_child(&p);
        }
        z
    }
    /// Four chambers and who sleeps there, what the nights have brought, and what is in the pot.
    pub(super) fn kammern(&self, welt: &Welt, t: &mut Gd<VBoxContainer>) {
        let mut z = self.zeile(9);
        for k in 0..4 {
            let gast = welt.herberge.zimmer.iter().find(|x| x.kammer == k).and_then(|x| welt.wer(x.mensch));
            match gast {
                Some(m) => {
                    let mut v = self.stapel(2);
                    v.add_child(&self.medaillon(gesicht(m), 52., false, &m.name, Wunsch::Wahl(Wahl::Mensch(m.id))));
                    let mut l = self.zeile(2);
                    // A master has his bed for nothing, that was the bargain.
                    if welt.ist_meister(m.id) {
                        z.add_child(&v);
                        l.free();
                        continue;
                    }
                    l.add_child(&self.bild(bild("ware", "taler"), 18., "So viel zahlt der Gast in der Früh"));
                    l.add_child(&self.zahl(&welt.zeche(m).to_string(), 16, false, "So viel zahlt der Gast in der Früh"));
                    v.add_child(&l);
                    z.add_child(&v);
                }
                None => {
                    let mut p = self.bild(bild("bau", "gaestekammer"), 46., "Eine Kammer ist frei");
                    p.set_modulate(Color::from_rgba(0.4, 0.38, 0.36, 0.4));
                    z.add_child(&p);
                }
            }
        }
        t.add_child(&z);
        let h = &welt.herberge;
        let mut z = self.zeile(9);
        z.add_child(&self.bild(bild("ware", "taler"), 28., "Das hat das Haus bisher eingebracht"));
        z.add_child(&self.zahl(&format!("+{}", h.verdient), 21, false, "Das hat das Haus bisher eingebracht"));
        z.add_child(&self.zahl(&format!("{} {}", h.naechte, if h.naechte == 1 { "Nacht" } else { "Nächte" }), 17, false, "So oft hat hier jemand geschlafen"));
        t.add_child(&z);
        if let Some(b) = welt.bauten.iter().find(|b| b.art == Art::Gaestehaus) {
            t.add_child(&self.wirtstisch(welt, b));
        }
    }
    /// Where the thalers can go: what is being built, and at most two offers with price and effect as signs.
    pub(super) fn vorhaben(&self, welt: &Welt, t: &mut Gd<VBoxContainer>) {
        use regeln::vorhaben::Vorhaben as V;
        for b in welt.bauten.iter().filter(|b| b.art.vorhaben() && !b.fertig()) {
            if b.kirche.is_some() && b.stufe > 0 {
                // One line for all of it; the rest is asked at the church.
                let mut z = self.zeile(9);
                z.add_child(&self.knopf(baubild(b.art), 46., false, b.art.name(), Wunsch::Wahl(Wahl::Bau(b.id))));
                z.add_child(&self.kirchenteile(b, 26.));
                t.add_child(&z);
                continue;
            }
            let mut z = self.zeile(9);
            z.add_child(&self.knopf(baubild(b.art), 46., false, b.art.name(), Wunsch::Wahl(Wahl::Bau(b.id))));
            let fehlt = b.posten().iter().map(|p| p.0).find(|&w| b.fehlt(w) > 0).filter(|_| welt.baustoff_fehlt(b));
            z.add_child(&self.balken(b.fortschritt(), if fehlt.is_some() { 150. } else { 190. }, 14., WEISS));
            z.add_child(&self.zahl(&format!("{} %", bauprozent(b.fortschritt())), 16, false, "So viel steht schon"));
            if let Some(w) = fehlt {
                let p = self.posten_still(w, b.fehlt(w), 28., false);
                knapp(&p);
                z.add_child(&p);
            }
            t.add_child(&z);
        }
        if let Some(z) = self.meisterzeile(welt, None, true) {
            t.add_child(&z);
        }
        for v in welt.vorhaben() {
            let preis = welt.vorhaben_preis(v);
            let reich = welt.taler >= preis;
            let mut z = self.zeile(9);
            let (mut b, wirkt): (_, &[(&str, &str, &str)]) = match v {
                V::Bau(a) => (
                    self.bauknopf(
                        welt,
                        a,
                        58.,
                        false,
                        if reich { Wunsch::Modus(Modus::Bau(a)) } else { Wunsch::Sag(format!("{}: {} von {preis} Talern sind da.", a.name(), welt.taler)) },
                    ),
                    match a {
                        Art::Brunnenhaus => &[("ware", "brot", "Brot schneller fertig"), ("ware", "bier", "Bier schneller fertig"), ("grund", "gesund", "Seltener krank")],
                        Art::Stadtkirche => &[
                            ("grund", "dank", "Hebt die Laune im Dorf"),
                            ("gesicht", "fremd_pilger", "Pilger besuchen die Kirche und spenden Taler."),
                            ("grund", "sicher", "Zuflucht für die Kinder"),
                            ("rang", "reichsstadt", "Für den Rang „Reichsstadt“ brauchst du die Stadtkirche."),
                        ],
                        Art::Glockenturm => &[
                            ("knopf", "markt", "Das Läuten lockt mehr Käufer zum Markt. Der Preis fällt erst zwei Fuhren später."),
                            ("ware", "taler", "Du verdienst am Markt mehr."),
                        ],
                        Art::Gaestehaus => &[
                            ("ware", "taler", "Gäste zahlen für die Übernachtung und geben mehr, wenn sie Abendessen bekommen."),
                            ("knopf", "markt", "Händler bleiben einen zweiten Tag zum Handeln."),
                            ("knopf", "klatsch", "Gäste bringen Neuigkeiten"),
                        ],
                        _ => &[("knopf", "markt", "Ein zweiter Jahrmarkt im Frühling"), ("grund", "fest", "Mit Fest am Abend")],
                    },
                ),
                V::Kirchweih => {
                    let kurz = "Bei der Kirchweih verbessert sich die Beziehung zum Nachbarn mit der geringsten Zustimmung.";
                    let tu = if reich { Wunsch::Tu(Befehl::Kirchweih) } else { Wunsch::Sag(format!("Die Kirchweih kostet {preis} Taler. Du hast {}.", welt.taler)) };
                    let mut alle: &[(&str, &str, &str)] = &[("grund", "fest", "Drei Tage gute Laune"), ("grund", "wort", "Ein Nachbar ist dir danach besser gesinnt.")];
                    if welt.rang < regeln::wunsch::Rang::Marktflecken {
                        // Only a market town has neighbours who come over for it.
                        alle = &alle[..1];
                    }
                    (self.knopf(bild("knopf", "fest"), 58., false, kurz, tu), alle)
                }
                V::Zuchtbulle => {
                    let kurz = "Der Zuchtbulle kommt auf die Weide. Mit einem Hirten läuft er seltener weg.";
                    let tu = if reich { Wunsch::Tu(Befehl::Zuchtbulle) } else { Wunsch::Sag(format!("Der Zuchtbulle kostet {preis} Taler. Du hast {}.", welt.taler)) };
                    (
                        self.medaillon(bild("gesicht", "bulle"), 58., false, kurz, tu),
                        &[
                            ("gesicht", "kalb", "Die Kühe der Bauernhöfe kalben. Fremde Händler kaufen die großen Kälber."),
                            ("ware", "taler", "20 Taler für jedes Kalb"),
                            ("ware", "wolle", "Der Mist düngt die Weide. Sie liefert im Jahr zwei Bündel Wolle mehr."),
                        ],
                    )
                }
            };
            if !reich {
                self.matt(&mut b);
            }
            z.add_child(&b);
            z.add_child(&self.bild(bild("ware", "taler"), 28., "Kostet Taler"));
            let mut l = self.zahl(&if reich { preis.to_string() } else { format!("{}/{preis}", welt.taler.max(0)) }, 21, false, "So viele Taler will der Meister dafür");
            if !reich {
                l.add_theme_color_override("font_color", SCHLECHT);
            }
            z.add_child(&l);
            z.add_child(&self.text("→", 24, false));
            for (o, n, sagt) in wirkt {
                z.add_child(&self.bild(bild(o, n), 34., sagt));
            }
            t.add_child(&self.streifen(&z, false));
        }
    }
}
