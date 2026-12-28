//! The sheet of another lord: his arms and family, what he is after, what he has and lacks, and how he stands with us and why.
use super::*;
use regeln::herrschaft::eroberung::Siegwahl;
use regeln::herrschaft::gedaechtnis::Tat;
use regeln::herrschaft::wesen::{Person, Trachten};
use regeln::herrschaft::{Herrschaft, Seite};
use regeln::leute::{Mensch, Wer};

/// The sign and the sentence for the deed that weighs most.
fn grund(t: Tat) -> (&'static str, &'static str, &'static str) {
    match t {
        Tat::Handel => ("knopf", "markt", "Sie handeln gern mit dir."),
        Tat::Geschenk => ("grund", "dank", "Über dein Geschenk freuen sie sich noch immer."),
        Tat::Hilfe => ("knopf", "leute", "Du hast ihnen geholfen, als sie dich brauchten."),
        Tat::Heirat => ("grund", "fest", "Eure Häuser sind durch eine Hochzeit verbunden."),
        Tat::Wort => ("grund", "wort", "Du hast dein Wort gehalten."),
        Tat::Wortbruch => ("grund", "wortbruch", "Du hast dein Wort gebrochen."),
        Tat::Drohung => ("grund", "angst", "Du hast ihnen gedroht."),
        Tat::Ueberfall => ("knopf", "dieb", "Du hast sie überfallen."),
        Tat::Brand => ("grund", "warm", "Deine Leute haben bei ihnen ein Haus angezündet."),
        Tat::Tote => ("grund", "trauer", "Einer von ihnen ist durch deine Leute gestorben."),
        Tat::Eroberung => ("knopf", "karte", "Du hast ihnen Land abgenommen."),
        Tat::Unrecht => ("knopf", "karte", "Du hast ihnen Land genommen, auf das du kein Recht hattest."),
        Tat::Neid => ("grund", "groll", "Du wirst ihnen langsam zu mächtig."),
        Tat::Erbfeind => ("grund", "zank", "Eure Häuser sind schon seit Generationen verfeindet."),
    }
}
fn trachten(z: Trachten) -> (&'static str, &'static str, &'static str) {
    match z {
        Trachten::Land => ("knopf", "karte", "Dieses Haus möchte vor allem mehr Land."),
        Trachten::Taler => ("ware", "taler", "Dieses Haus möchte vor allem reich werden."),
        Trachten::Ansehen => ("grund", "stolz", "Diesem Haus ist sein Ansehen am wichtigsten."),
        Trachten::Ruhe => ("grund", "sicher", "Dieses Haus möchte am liebsten in Ruhe leben."),
    }
}
/// How things are between us, in two words.
fn stimmung(g: f32, feind: bool) -> &'static str {
    if feind {
        "Im Streit mit dir"
    } else if g < -4. {
        "Verfeindet"
    } else if g < -1. {
        "Misstrauisch"
    } else if g < 1. {
        "Noch fremd"
    } else if g < 4. {
        "Freundlich"
    } else {
        "Eng befreundet"
    }
}
/// Nobody counts them exactly from over here.
fn etwa(n: u16) -> u16 {
    if n < 3 { n } else { (n + 2) / 5 * 5 }.max(n.min(3))
}
pub(super) fn nachbarstempel(welt: &Welt, id: u32, h: &mut impl Hasher) {
    let Some((nr, _)) = welt.fremder_bau(id) else { return };
    let Some(x) = welt.herrschaft(nr) else { return };
    (5, id, nr, (welt.gunst_von(nr, Seite::Wir) * 4.) as i32, welt.gunst_grund(nr, Seite::Wir).map(|t| t as u8), welt.feindlich(nr)).hash(h);
    botentafel::stempel(welt, h);
    welt.siegwahlen(nr).iter().for_each(|w| format!("{w:?}").hash(h));
    (x.besiegt, x.vogtei.as_ref().map(|v| (v.gaerung * 20.) as u8), welt.besatzung(nr)).hash(h);
    (etwa(x.buch.heer()), x.buch.mauer, x.buch.einwohner as i32, x.haus.kinder.len(), x.haus.herr.name.as_str(), welt.tag()).hash(h);
}
impl Werk {
    fn verwandter(&self, p: &Person, px: f32, was: &str) -> Gd<TextureRect> {
        let m = Mensch { wer: p.wer, gesicht: p.gesicht, name: p.name.clone(), ..Default::default() };
        self.bild(gesicht(&m), px, &format!("{}, {was}, {} Jahre alt", p.name, p.alter))
    }
    /// A bar with its zero in the middle: red to the left, gold to the right.
    fn waage(&self, g: f32, breit: f32, wort: &str) -> Gd<HBoxContainer> {
        let teil = (g.abs() / 10.).clamp(0., 1.);
        let mut z = self.zeile(2);
        let mut links = self.balken(if g < 0. { teil } else { 0. }, breit / 2., 14., KNAPP);
        links.set_fill_mode(progress_bar::FillMode::END_TO_BEGIN);
        z.add_child(&links);
        z.add_child(&self.balken(if g > 0. { teil } else { 0. }, breit / 2., 14., WEISS));
        self.sag(&z.clone().upcast(), wort);
        z
    }
    /// They have given up: what we may ask for, the least first.
    fn siegzeile(&self, welt: &Welt, nr: u8) -> Option<Gd<HBoxContainer>> {
        let wahlen = welt.siegwahlen(nr);
        let mut z = self.zeile(10);
        for w in &wahlen {
            let (b, wort) = match w {
                Siegwahl::Abziehen => (bild("knopf", "schuh"), "Ohne Forderung heimgehen".to_string()),
                Siegwahl::Loesegeld(t) => (bild("ware", "taler"), format!("{t} Taler verlangen und Frieden schließen")),
                Siegwahl::Gebiet(g) => (bild("knopf", "karte"), format!("Das Gebiet „{}“ verlangen", welt.land.gebiete[*g].name)),
                Siegwahl::Lehen(t) => (bild("grund", "wort"), format!("Treue verlangen: {t} Taler jede Jahreszeit und Hilfe im Kampf")),
                Siegwahl::Einnehmen => (wappen::zeichen(zimmerei::heraldik::Rottenzeichen::Wache, 56.), "Das Dorf übernehmen".to_string()),
            };
            z.add_child(&self.knopf(b, 56., false, &wort, Wunsch::Tu(Befehl::Siegwort(nr, *w))));
        }
        (!wahlen.is_empty()).then_some(z)
    }
    pub(super) fn nachbartafel(&self, welt: &Welt, id: u32) -> Option<Gd<VBoxContainer>> {
        let (nr, _) = welt.fremder_bau(id)?;
        let h: &Herrschaft = welt.herrschaft(nr)?;
        let mut t = self.stapel(12);
        // The arms, and the people behind them.
        let mut z = self.zeile(12);
        z.add_child(&self.bild(wappen::schild(wappen::von(&h.wappen), 88.), 88., &format!("Das Wappen von {}", h.name)));
        let mut s = self.stapel(4);
        let mut f = self.zeile(6);
        let frau = h.haus.herr.wer == Wer::Frau;
        f.add_child(&self.verwandter(&h.haus.herr, 58., if frau { "die Herrin" } else { "der Herr" }));
        if let Some(g) = &h.haus.gatte {
            f.add_child(&self.verwandter(g, 46., if frau { "ihr Mann" } else { "seine Frau" }));
        }
        for k in h.haus.kinder.iter().filter(|k| k.vergeben.is_none()) {
            f.add_child(&self.verwandter(k, 36., if h.haus.erbe() == Some(k) { "erbt einmal das Haus" } else { "ein Kind des Hauses" }));
        }
        s.add_child(&f);
        s.add_child(&self.text(&format!("{} von {}", h.haus.herr.name, h.name), 18, false));
        z.add_child(&s);
        t.add_child(&z);
        if let Some(f) = self.forderungszeile(welt, nr) {
            let mut r = self.rahmen("sprechblase", 11.);
            r.add_child(&f);
            t.add_child(&r);
        }
        if let Some(z) = self.siegzeile(welt, nr) {
            t.add_child(&self.text(&format!("{} gibt auf. Was verlangst du?", h.name), 18, false));
            t.add_child(&self.streifen(&z, false));
        }
        // What they want, have and lack.
        let mut z = self.zeile(12);
        let (ordner, name, wort) = trachten(h.wesen.ziel);
        z.add_child(&self.bild(bild(ordner, name), 44., wort));
        z.add_child(&self.luft());
        let (viel, fehlt) = (h.wesen.ueberfluss, h.wesen.mangel);
        let b = self.bild(ware(viel), 40., &format!("Davon haben sie reichlich: {}", viel.name()));
        pfeil(&b.clone().upcast(), 40., 1);
        z.add_child(&b);
        let b = self.bild(ware(fehlt), 40., &format!("Das fehlt ihnen: {}", fehlt.name()));
        fehlzeichen(&b.clone().upcast(), 40.);
        z.add_child(&b);
        t.add_child(&self.streifen(&z, false));
        // How they stand with us, and why.
        let (g, feind) = (welt.gunst_von(nr, Seite::Wir), welt.feindlich(nr));
        let mut z = self.zeile(10);
        let warum = welt.gunst_grund(nr, Seite::Wir).map(grund);
        if let Some((ordner, name, wort)) = warum {
            z.add_child(&self.bild(bild(ordner, name), 40., wort));
        }
        let mut s = self.stapel(3);
        s.add_child(&self.text(if h.vogtei.is_some() { "Gehört jetzt dir" } else { stimmung(g, feind) }, 18, false));
        s.add_child(&self.waage(g, 200., warum.map_or("Bisher hattet ihr noch kaum miteinander zu tun.", |w| w.2)));
        z.add_child(&s);
        t.add_child(&self.streifen(&z, feind));
        // How strong, as far as one can see it from outside.
        let mut z = self.zeile(8);
        let heer = etwa(h.buch.heer());
        let wort = format!("Ungefähr {heer} von ihnen tragen Waffen.");
        z.add_child(&self.bild(ware(Ware::Waffen), 34., &wort));
        z.add_child(&self.zahl(&format!("~{heer}"), 19, false, &wort));
        z.add_child(&self.spalt(10.));
        let stufe = h.buch.mauer.min(3);
        let wort = ["Um die Burg steht nur ein Zaun.", "Um die Burg stehen Pfähle.", "Um die Burg steht eine Mauer aus Stein.", "Um die Burg steht eine Steinmauer mit Wehrgang."]
            [stufe as usize];
        z.add_child(&self.bild(baubild(Art::Mauer), 34., wort));
        z.add_child(&self.messer(stufe as f32 / 3., 60., 11., WEISS, wort));
        z.add_child(&self.luft());
        // Whom they hate already: an ally for us, or a warning.
        if let Some(Seite::Herr(n)) = h.wesen.erbfeind
            && let Some(x) = welt.herrschaft(n)
        {
            let wort = format!("Mit {} sind sie seit Generationen verfeindet.", x.name);
            z.add_child(&self.bild(bild("grund", "zank"), 30., &wort));
            z.add_child(&self.bild(wappen::schild(wappen::von(&x.wappen), 34.), 34., &wort));
        }
        t.add_child(&z);
        // What is ours needs no messengers but somebody who stays there.
        if let Some(v) = &h.vogtei {
            let (da, soll) = welt.besatzung(nr);
            let mut z = self.zeile(8);
            let wort = "So unruhig sind die Leute dort. Ist der Balken voll, jagen sie deinen Vogt davon.";
            z.add_child(&self.bild(bild("grund", "groll"), 36., wort));
            z.add_child(&self.messer(v.gaerung, 110., 12., if v.gaerung > 0.6 { KNAPP } else { WEISS }, wort));
            z.add_child(&self.luft());
            let wort = format!("{da} von deinen Leuten stehen dort, {soll} braucht es, damit Ruhe bleibt.");
            z.add_child(&self.bild(bild("knopf", "wache"), 34., &wort));
            z.add_child(&self.zahl(&format!("{da}/{soll}"), 18, false, &wort));
            t.add_child(&self.streifen(&z, da < soll));
        } else if let Some(z) = self.botenzeile(welt, nr).filter(|_| !h.besiegt) {
            t.add_child(&self.streifen(&z, false));
        }
        let mut z = self.zeile(12);
        z.add_child(&self.knopf(bild("knopf", "suche"), 56., false, "Zu ihrer Burg", Wunsch::Schwenk(h.platz.ort)));
        if h.vogtei.is_none()
            && let Some(k) = self.raubknopf(welt, id)
        {
            z.add_child(&k);
        }
        t.add_child(&z);
        Some(t)
    }
}
#[test]
fn ihre_staerke_bleibt_ungefaehr() {
    assert_eq!([0, 1, 2, 3, 6, 8, 12, 13].map(etwa), [0, 1, 2, 5, 5, 10, 10, 15]);
}
#[test]
fn die_stimmung_folgt_der_gunst() {
    let v: Vec<_> = [-8., -2., 0., 2., 8.].map(|g| stimmung(g, false)).into();
    assert!(v.windows(2).all(|w| w[0] != w[1]), "{v:?}");
    assert_eq!(stimmung(8., true), "Im Streit mit dir");
}
