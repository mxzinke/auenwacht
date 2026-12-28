//! A raid: the sheet on which it is planned, and the quiet cards at the edge while somebody is on the way. Nothing of it opens by itself.
use super::*;
use regeln::bauen::Nein;
use regeln::herrschaft::Seite;
use regeln::herrschaft::rotte::{Rotte, Stand, Truppenart};
use regeln::herrschaft::zug::{Beutewunsch, Rat, Raubplan, Tageszeit, Zug, Zugstand, Zugwort};
use zimmerei::heraldik::Rottenzeichen;

/// So many seconds what was said beforehand stays true: the way there is looked for on the whole map.
const GILT: f64 = 6.;

#[derive(Clone, Copy, Debug)]
pub enum Raubwunsch {
    /// Plans one on this house of another lord.
    Auf(u32),
    Zu,
    /// Comes along, or stays at home.
    Rotte(u32),
    Zeit(Tageszeit),
    Was(Beutewunsch),
    Brand,
    /// Raises troops first, and the sheet stays.
    Heer,
    Los,
}
/// What the lord has in mind so far.
#[derive(Clone, Debug)]
pub struct Raubentwurf {
    pub ziel: u32,
    /// Those who do the opposite of the usual: a tower guard comes along, another troop stays.
    pub anders: Vec<u32>,
    pub tageszeit: Tageszeit,
    pub wunsch: Beutewunsch,
    pub brand: bool,
    /// What can be said about it, for which plan and since when.
    rat: Option<(Result<Rat, Nein>, u64, f64)>,
}
/// Where one can get something: this house, or their castle if this one is only a wall or a site.
fn raubziel(welt: &Welt, id: u32) -> Option<u32> {
    let (nr, b) = welt.fremder_bau(id)?;
    if b.wehr.is_none() && b.fertig() { Some(id) } else { welt.herrschaft(nr)?.dorf.bauten.first().map(|b| b.id) }
}
/// Stands at home and has nothing else to do.
fn hat_zeit(welt: &Welt, r: &Rotte) -> bool {
    !matches!(r.stand, Stand::Sammelt | Stand::Flieht) && welt.im_raub(r.id).is_none()
}
impl Raubentwurf {
    pub fn neu(welt: &Welt, id: u32) -> Option<Self> {
        let ziel = raubziel(welt, id)?;
        let wunsch = match welt.fremder_bau(ziel)?.1.art {
            Art::Burg => Beutewunsch::Taler,
            Art::Bauernhof | Art::Weide => Beutewunsch::Vieh,
            _ => Beutewunsch::Vorraete,
        };
        Some(Self { ziel, anders: vec![], tageszeit: Tageszeit::Nacht, wunsch, brand: false, rat: None })
    }
    fn dabei(&self, r: &Rotte) -> bool {
        (r.art != Truppenart::Wache) != self.anders.contains(&r.id)
    }
    pub fn plan(&self, welt: &Welt) -> Raubplan {
        let rotten = welt.unsere_rotten().filter(|r| self.dabei(r) && hat_zeit(welt, r)).map(|r| r.id).collect();
        Raubplan { rotten, ziel: self.ziel, tageszeit: self.tageszeit, wunsch: self.wunsch, brand: self.brand }
    }
    /// A click on another of their houses means that one. What it would bring is asked again only when something is different, or now and then.
    fn pflege(&mut self, welt: &Welt, id: u32) {
        if let Some(z) = raubziel(welt, id).filter(|z| *z != self.ziel)
            && let Some(neu) = Self::neu(welt, z)
        {
            *self = Self { anders: std::mem::take(&mut self.anders), tageszeit: self.tageszeit, ..neu };
        }
        let p = self.plan(welt);
        let was = stempel(|h| (&p.rotten, p.ziel, p.tageszeit as u8, p.wunsch as u8).hash(h));
        if self.rat.as_ref().is_none_or(|r| r.1 != was || !(0. ..GILT).contains(&welt.her(r.2))) {
            self.rat = Some((welt.raubrat(&p), was, welt.zeit));
        }
    }
    fn stempel(&self, welt: &Welt, h: &mut impl Hasher) {
        (self.ziel, &self.anders, self.tageszeit as u8, self.wunsch as u8, self.brand).hash(h);
        welt.unsere_rotten().for_each(|r| (r.id, r.leute.len(), hat_zeit(welt, r)).hash(h));
        match self.rat.as_ref().map(|r| &r.0) {
            Some(Ok(r)) => (r.ab as i32, stunden(r.hin) as i32, (r.aussicht * 30.) as i32, (r.bemerkt * 30.) as i32, r.wert, r.tiere).hash(h),
            r => r.is_none().hash(h),
        }
    }
}
/// Whoever carries a spear, and those who could take one out of the store.
pub(super) fn unsere_spiesse(welt: &Welt) -> u16 {
    let traegt = welt.dorf().filter(|m| m.waffe && m.tauglich()).count();
    (traegt + welt.aufgebotszahlen().0.min(welt.freie_waffen() as usize)) as u16
}
fn kraeftewort(sie: u16, wir: u16) -> String {
    let s = match sie {
        0 => "Sie haben keinen Spieß".to_string(),
        1 => "Sie haben einen Spieß".into(),
        2 => "Sie haben zwei Spieße".into(),
        n => format!("Sie haben etwa {n} Spieße"),
    };
    let w = match wir {
        0 => if sie == 0 { "wir auch nicht" } else { "wir haben keinen" }.to_string(),
        1 => "wir haben einen".into(),
        n => format!("wir haben {n}"),
    };
    format!("{s}, {w}.")
}
#[test]
fn man_hoert_wer_mehr_spiesse_hat() {
    assert_eq!(kraeftewort(5, 10), "Sie haben etwa 5 Spieße, wir haben 10.");
    assert_eq!(kraeftewort(1, 0), "Sie haben einen Spieß, wir haben keinen.");
}
/// Seconds of walking as hours of the dial.
fn stunden(s: f32) -> f32 {
    s / regeln::TAG * 24.
}
fn dauer(s: f32) -> String {
    let h = stunden(s).round();
    if h < 1. { "<1 h".into() } else { format!("{h:.0} h") }
}
fn zeitzeichen(t: Tageszeit) -> (Rottenzeichen, &'static str) {
    match t {
        Tageszeit::Morgen => (Rottenzeichen::Morgen, "Deine Leute sollen am frühen Morgen dort sein."),
        Tageszeit::Mittag => (Rottenzeichen::Mittag, "Deine Leute sollen am hellen Tag dort sein. Dann sieht man sie von Weitem."),
        Tageszeit::Abend => (Rottenzeichen::Abend, "Deine Leute sollen gegen Abend dort sein."),
        Tageszeit::Nacht => (Rottenzeichen::Nacht, "Deine Leute sollen in der Nacht dort sein. Im Dunkeln sehen die Wachen wenig, aber die Hunde hören gut."),
    }
}
fn wunschbild(w: Beutewunsch) -> (&'static str, &'static str, &'static str) {
    match w {
        Beutewunsch::Vieh => ("gesicht", "kalb", "Sie sollen Vieh am Strick mitnehmen. Damit kommen sie nur langsam heim."),
        Beutewunsch::Vorraete => ("bau", "lager", "Sie sollen Vorräte mitnehmen."),
        Beutewunsch::Taler => ("ware", "taler", "Sie sollen die Truhe mitnehmen. Sie steht in der Burg."),
        Beutewunsch::Alles => ("knopf", "karre", "Sie sollen alles mitnehmen, was sie tragen können."),
    }
}
const ZEITEN: [Tageszeit; 4] = [Tageszeit::Morgen, Tageszeit::Mittag, Tageszeit::Abend, Tageszeit::Nacht];
const WUENSCHE: [Beutewunsch; 4] = [Beutewunsch::Vieh, Beutewunsch::Vorraete, Beutewunsch::Taler, Beutewunsch::Alles];

/// What a raid is at, as a sign and a sentence.
fn zugstand(z: &Zug) -> (Rottenzeichen, String) {
    use Rottenzeichen as R;
    let wort = |w: &str| w.to_string();
    if z.gegen == Seite::Wir {
        return match z.stand {
            Zugstand::Ruestet => (R::Sammelt, wort("Dort werden Waffen ausgeteilt. Sie wollen zu dir.")),
            Zugstand::Aufbruch | Zugstand::Marsch => (R::Marschiert, wort("Sie sind auf dem Weg zu dir.")),
            Zugstand::InSicht | Zugstand::Lagert => (R::Stellung, wort("Sie stehen vor deinem Dorf.")),
            Zugstand::Kampf | Zugstand::Beute => (R::Kaempft, wort("Sie greifen dein Dorf an.")),
            Zugstand::Rueckweg | Zugstand::Daheim => (R::Flieht, wort("Sie ziehen wieder ab.")),
        };
    }
    match z.stand {
        Zugstand::Ruestet => (R::Sammelt, format!("Deine Leute brechen gegen {:.0} Uhr auf.", regeln::welt::stunde_um(z.ab).round() % 24.)),
        _ if z.gesehen.is_some() => (R::Stellung, wort("Ein Hirte hat deine Leute gesehen. Wenn er losläuft, sind die drüben gewarnt.")),
        Zugstand::Aufbruch | Zugstand::Marsch => (R::Marschiert, wort("Deine Leute sind auf dem Weg dorthin.")),
        Zugstand::InSicht | Zugstand::Lagert => (R::Stellung, wort("Deine Leute liegen vor dem Dorf im Gras und warten auf dein Wort.")),
        Zugstand::Kampf => (R::Kaempft, wort("Deine Leute gehen hinein.")),
        Zugstand::Beute => (R::Fertig, wort("Deine Leute laden auf.")),
        Zugstand::Rueckweg if z.verfolgt > 0. => (R::Kaempft, wort("Auf dem Heimweg werden deine Leute verfolgt.")),
        Zugstand::Rueckweg => (R::Marschiert, wort("Deine Leute sind auf dem Heimweg.")),
        Zugstand::Daheim => (R::Bereit, wort("Deine Leute sind wieder daheim.")),
    }
}
/// What one can answer just now.
fn antworten(z: &Zug) -> &'static [Zugwort] {
    match z.stand {
        _ if z.von != Seite::Wir => &[],
        // The herdsman on the way has seen them.
        _ if z.gesehen.is_some() => &[Zugwort::Schweigegeld, Zugwort::Verstecken, Zugwort::Weiter],
        Zugstand::InSicht => &[Zugwort::Weiter, Zugwort::NurVieh, Zugwort::Umkehren],
        Zugstand::Rueckweg if z.verfolgt > 0. && !leer(z) => &[Zugwort::Festhalten, Zugwort::Fallenlassen],
        Zugstand::Rueckweg | Zugstand::Daheim => &[],
        _ => &[Zugwort::Umkehren],
    }
}
fn leer(z: &Zug) -> bool {
    z.taler == 0 && z.tiere.is_empty() && z.beute.summe() == 0
}
/// Those one wants to see at the edge: ours until they are home, others only when they come for us.
fn sichtbar(z: &Zug) -> bool {
    z.stand != Zugstand::Daheim && (z.von == Seite::Wir || z.gegen == Seite::Wir)
}
impl Werk {
    fn wortbild(&self, w: Zugwort) -> (Option<Gd<Texture2D>>, &'static str) {
        match w {
            Zugwort::Schweigegeld => (bild("ware", "taler"), "Gebt ihm sechs Taler, dann hat er heute niemanden gesehen."),
            Zugwort::Verstecken => (bild("gesicht", "dieb"), "Ab ins Gebüsch, bis er mit seinen Schafen vorbei ist. Das dauert ein bisschen."),
            Zugwort::Weiter => (wappen::zeichen(Rottenzeichen::Kaempft, 50.), "Weiter! Sie sollen sich nicht aufhalten lassen."),
            Zugwort::NurVieh => (bild("gesicht", "kalb"), "Sie sollen nur ein paar Tiere holen und gleich wieder umkehren."),
            Zugwort::Umkehren => (bild("knopf", "zurueck"), "Umkehren: Sie sollen heimkommen."),
            Zugwort::Festhalten => (bild("knopf", "karre"), "Festhalten: Sie sollen die Beute behalten und sich notfalls wehren."),
            Zugwort::Fallenlassen => (bild("knopf", "schuh"), "Fallen lassen: Sie sollen alles liegen lassen und rennen."),
        }
    }
    fn beutezeile(&self, z: &mut Gd<HBoxContainer>, px: f32, hell: bool, waren: &regeln::Vorrat, taler: i32, tiere: usize) {
        if taler > 0 {
            z.add_child(&self.bild(bild("ware", "taler"), px, "So viele Taler sind in der Truhe."));
            z.add_child(&self.zahl(&taler.to_string(), 18, hell, "So viele Taler sind in der Truhe."));
        }
        if tiere > 0 {
            z.add_child(&self.bild(bild("gesicht", "kalb"), px, "So viele Tiere am Strick"));
            z.add_child(&self.zahl(&tiere.to_string(), 18, hell, "So viele Tiere am Strick"));
        }
        for (w, n) in waren.paare().filter(|x| x.1 > 0).take(3) {
            z.add_child(&self.posten(w, n, px, hell));
        }
    }
    /// The way onto the sheet, on that of the lord.
    pub(super) fn raubknopf(&self, welt: &Welt, id: u32) -> Option<Gd<Button>> {
        let nr = welt.fremder_bau(raubziel(welt, id)?)?.0;
        let h = welt.herrschaft(nr)?;
        let (sie, wir) = (nachbartafel::etwa(h.buch.heer()), unsere_spiesse(welt));
        let mut v = vec![Zusatz::neu("ware", "waffen", kraeftewort(sie, wir)).wie(wir > sie)];
        if h.buch.mauer > 0 {
            v.push(Zusatz {
                bild: ("bau", if h.buch.mauer > 1 { "mauer" } else { "palisade" }),
                wort: format!("Hinter {} wehren sie sich leichter.", if h.buch.mauer > 1 { "ihrer Mauer" } else { "ihren Pfählen" }),
                gut: Some(false),
            });
        }
        if welt.herrschaften.bindung(Seite::Wir, Seite::Herr(nr)) > 0. {
            v.push(Zusatz::neu("grund", "wortbruch", "Wir haben ihnen unser Wort gegeben. Brechen wir es, trauen uns auch die anderen Nachbarn weniger.").wie(false));
        } else if !welt.feindlich(nr) {
            v.push(Zusatz::neu("grund", "groll", "Noch ist Frieden. Einen Überfall tragen sie uns lange nach.").wie(false));
        }
        let name = "Einen Überfall planen";
        Some(self.knopf_mit(wappen::zeichen(Rottenzeichen::Kaempft, 56.), 56., false, name, self.wahlzettel(name, v), Wunsch::Raub(Raubwunsch::Auf(id))))
    }
    pub(super) fn raubtafel(&self, welt: &Welt, e: &Raubentwurf) -> Option<Gd<VBoxContainer>> {
        let (nr, b) = welt.fremder_bau(e.ziel)?;
        let h = welt.herrschaft(nr)?;
        let rat = e.rat.as_ref().and_then(|r| r.0.as_ref().ok());
        let mut t = self.stapel(12);
        // Where to, and how long that takes.
        let mut z = self.zeile(10);
        z.add_child(&self.bild(baubild(b.art), 62., "Klick auf ein anderes Haus dieses Dorfes, wenn du lieber dorthin willst."));
        let mut s = self.stapel(4);
        s.add_child(&self.text(texte::bauname(b), 19, false));
        if let Some(r) = rat {
            let mut k = self.zeile(6);
            let wort = "Um diese Zeit brechen sie auf.";
            k.add_child(&self.bild(bild("zeit", "sonnenuhr"), 28., wort));
            k.add_child(&self.zahl(&format!("{:.0} Uhr", r.ab.round() % 24.), 17, false, wort));
            k.add_child(&self.spalt(6.));
            let wort = format!("Hin brauchen sie ungefähr {}, beladen zurück {}.", dauer(r.hin), dauer(r.heim));
            k.add_child(&self.bild(bild("knopf", "schuh"), 28., &wort));
            k.add_child(&self.zahl(&dauer(r.hin), 17, false, &wort));
            s.add_child(&k);
        }
        z.add_child(&s);
        t.add_child(&z);
        // Who comes along.
        let mut z = self.zeile(7);
        for r in welt.unsere_rotten() {
            let (zeit, an) = (hat_zeit(welt, r), e.dabei(r));
            let wort = match (zeit, an) {
                (false, _) => "Diese Rotte hat gerade etwas anderes zu tun.",
                (_, true) => "Diese Rotte geht mit.",
                (_, false) => "Diese Rotte bleibt daheim. Mit einem Klick geht sie mit.",
            };
            let mut s = self.stapel(2);
            let mut k = self.knopf(wappen::zeichen(crate::spiel::rotten::truppenzeichen(r.art), 50.), 50., an && zeit, wort, Wunsch::Raub(Raubwunsch::Rotte(r.id)));
            if !zeit {
                self.matt(&mut k);
            }
            s.add_child(&k);
            let mut l = self.text(&r.leute.len().to_string(), 16, false);
            l.set_horizontal_alignment(godot::global::HorizontalAlignment::CENTER);
            s.add_child(&l);
            z.add_child(&s);
        }
        let mut k = self.knopf(bild("knopf", "leute"), 50., false, "Rotten aufstellen", Wunsch::Raub(Raubwunsch::Heer));
        k.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        z.add_child(&k);
        t.add_child(&self.streifen(&z, false));
        // When, and what for.
        let mut z = self.zeile(7);
        for x in ZEITEN {
            let (zeichen, wort) = zeitzeichen(x);
            z.add_child(&self.knopf(wappen::zeichen(zeichen, 50.), 50., e.tageszeit == x, wort, Wunsch::Raub(Raubwunsch::Zeit(x))));
        }
        t.add_child(&z);
        let mut z = self.zeile(7);
        for x in WUENSCHE {
            let (ordner, name, wort) = wunschbild(x);
            z.add_child(&self.knopf(bild(ordner, name), 50., e.wunsch == x, wort, Wunsch::Raub(Raubwunsch::Was(x))));
        }
        z.add_child(&self.spalt(12.));
        let wort = "Beim Weggehen das Dach anzünden. Das vergessen sie dir viel länger als die Beute, und auch in deinem Dorf hört das niemand gern.";
        z.add_child(&self.knopf(bild("grund", "warm"), 50., e.brand, wort, Wunsch::Raub(Raubwunsch::Brand)));
        t.add_child(&z);
        // How it would end, and what it would bring.
        match e.rat.as_ref().map(|r| &r.0) {
            Some(Ok(r)) => {
                let mut z = self.zeile(8);
                let farbe = |gut: bool| if gut { WEISS } else { KNAPP };
                let wort = "So gut stehen die Aussichten, wenn es zum Kampf kommt.";
                z.add_child(&self.bild(bild("ware", "waffen"), 32., wort));
                z.add_child(&self.messer(r.aussicht, 92., 13., farbe(r.aussicht >= 0.45), wort));
                z.add_child(&self.spalt(8.));
                let wort = "So leicht werden sie auf dem Weg bemerkt.";
                z.add_child(&self.bild(bild("knopf", "suche"), 32., wort));
                z.add_child(&self.messer(r.bemerkt, 92., 13., farbe(r.bemerkt < 0.6), wort));
                t.add_child(&z);
                let mut z = self.zeile(7);
                if r.wert == 0 {
                    z.add_child(&self.text("Davon gibt es dort nichts zu holen.", 17, false));
                } else {
                    self.beutezeile(&mut z, 30., false, &r.beute, r.taler, r.tiere as usize);
                    z.add_child(&self.luft());
                    let wort = format!("Die Beute wäre ungefähr {} Taler wert. Daheim schaffen dieselben Leute an einem Tag {} Taler.", r.wert, r.tagwerk);
                    z.add_child(&self.bild(bild("ware", "taler"), 26., &wort));
                    z.add_child(&self.zahl(&format!("{} : {}", r.wert, r.tagwerk), 18, false, &wort));
                }
                t.add_child(&self.streifen(&z, r.aussicht < 0.45));
            }
            _ if e.plan(welt).rotten.is_empty() => t.add_child(&self.satz("Dafür brauchst du mindestens eine Rotte, die gerade Zeit hat.", 17, 290.)),
            _ => t.add_child(&self.satz("Dorthin finden deine Leute keinen Weg.", 17, 290.)),
        }
        let mut z = self.zeile(9);
        z.add_child(&self.knopf(bild("knopf", "zurueck"), 48., false, "Doch nicht", Wunsch::Raub(Raubwunsch::Zu)));
        let mut los = self.wortknopf("Losschicken", 196., Wunsch::Raub(Raubwunsch::Los));
        los.set_disabled(rat.is_none());
        z.add_child(&los);
        if !welt.feindlich(nr) {
            z.add_child(&self.bild(bild("grund", "wortbruch"), 38., &format!("Noch ist Frieden mit {}. Einen Überfall tragen sie dir lange nach.", h.name)));
        }
        t.add_child(&z);
        Some(t)
    }
    /// One raid at the edge: whose arms, what they do, and what can be said to them. The bar runs out with the time to answer.
    fn zugkarte(&self, welt: &Welt, z: &Zug, uhren: &mut Vec<(u32, Gd<ProgressBar>)>) -> Option<Gd<PanelContainer>> {
        let ((Seite::Herr(nr), _) | (_, Seite::Herr(nr))) = (z.gegen, z.von) else { return None };
        let h = welt.herrschaft(nr)?;
        let fragt = welt.zugfrage(z).is_some();
        let schlimm = z.gegen == Seite::Wir || z.verfolgt > 0. || fragt && z.bemerkt;
        let mut r = self.rahmen(if schlimm { "schild_rot" } else { "schild" }, 11.);
        let mut t = self.stapel(8);
        let mut k = self.zeile(9);
        let wo = z.rotten.iter().find_map(|&r| welt.rotte(r)).map_or(h.platz.ort, |r| welt.rottenmitte(r));
        k.add_child(&self.knopf(wappen::schild(wappen::von(&h.wappen), 48.), 48., false, &format!("Überfall bei {}. Klick, um hinzusehen.", h.name), Wunsch::Nah(wo)));
        let (zeichen, wort) = zugstand(z);
        k.add_child(&self.bild(wappen::zeichen(zeichen, 38.), 38., &wort));
        if z.bemerkt && !matches!(z.stand, Zugstand::Kampf | Zugstand::Beute) {
            k.add_child(&self.bild(bild("knopf", "suche"), 28., "Sie wurden bemerkt."));
        }
        if fragt || z.stand == Zugstand::Kampf {
            let wort = "So gut stehen die Aussichten, wenn es zum Kampf kommt.";
            k.add_child(&self.messer(z.aussicht, 84., 13., if z.aussicht < 0.45 { KNAPP } else { WEISS }, wort));
        }
        if matches!(z.stand, Zugstand::Beute | Zugstand::Rueckweg) {
            self.beutezeile(&mut k, 28., true, &z.beute, z.taler, z.tiere.len());
        }
        let alle = antworten(z);
        let knopf = |w: Zugwort, px: f32| {
            let (b, wort) = self.wortbild(w);
            let mut k = self.knopf(b, px, false, wort, Wunsch::Tu(Befehl::Zugwort(z.id, w)));
            if z.wort == Some(w) {
                self.bestellt(&mut k);
            }
            k
        };
        if !fragt && alle.len() == 1 {
            k.add_child(&knopf(alle[0], 38.));
        }
        t.add_child(&k);
        if fragt || alle.len() > 1 && z.wort.is_some() {
            let mut k = self.zeile(9);
            alle.iter().for_each(|&w| k.add_child(&knopf(w, 52.)));
            t.add_child(&k);
        }
        if fragt {
            let mut b = self.balken(1., 150., 8., WEISS);
            b.set_h_size_flags(SizeFlags::EXPAND_FILL);
            t.add_child(&b);
            uhren.push((z.id, b));
        }
        r.add_child(&t);
        Some(r)
    }
}
impl Tafel {
    /// Follows what is chosen: the plan belongs to a house of another lord and goes with it.
    pub(super) fn raub_pflegen(&mut self, welt: &Welt, wahl: Wahl) {
        match (&mut self.raub, wahl) {
            (Some(e), Wahl::Nachbar(id)) => e.pflege(welt, id),
            _ => self.raub = None,
        }
    }
    pub(super) fn raubstempel(&self, welt: &Welt, h: &mut impl Hasher) {
        if let Some(e) = &self.raub {
            e.stempel(welt, h);
        }
    }
    pub(super) fn zuege(&mut self, welt: &Welt) {
        let w = self.werk.clone();
        let da = || welt.herrschaften.zuege.iter().filter(|z| sichtbar(z));
        let st = stempel(|h| {
            for z in da() {
                (z.id, z.stand as u8, z.bemerkt, z.verfolgt > 0., z.wort.map(|w| w as u8), welt.zugfrage(z).is_some()).hash(h);
                ((z.aussicht * 30.) as i32, z.beute.summe(), z.taler, z.tiere.len()).hash(h);
            }
        });
        let uhren = &mut self.zuguhren;
        self.zuege.setze(st | 1, || {
            uhren.clear();
            da().next()?;
            let mut s = w.stapel(6);
            da().filter_map(|z| w.zugkarte(welt, z, uhren)).for_each(|k| s.add_child(&k));
            Some(s.upcast())
        });
        for (id, b) in &mut self.zuguhren {
            if let Some(x) = welt.herrschaften.zuege.iter().find(|z| z.id == *id).and_then(|z| welt.zugfrage(z)) {
                b.set_value(x as f64);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn land() -> Welt {
        let mut w = Welt::gross(5003);
        if w.herrschaften.liste.is_empty() {
            w.sitze_beziehen(false);
        }
        w
    }
    /// Each of their houses leads to a plan, and without a troop it says so instead of asking for a way.
    #[test]
    fn jedes_haus_der_nachbarn_hat_einen_plan() {
        let w = land();
        let mut n = 0;
        for b in w.herrschaften.liste.iter().flat_map(|h| &h.dorf.bauten) {
            let mut e = Raubentwurf::neu(&w, b.id).unwrap();
            e.pflege(&w, b.id);
            assert!(e.plan(&w).rotten.is_empty() && matches!(e.rat, Some((Err(_), ..))));
            assert!(w.fremder_bau(e.ziel).unwrap().1.wehr.is_none());
            n += 1;
        }
        assert!(n > 20, "{n}");
        assert!(Raubentwurf::neu(&w, w.bauten[0].id).is_none(), "nicht gegen uns selbst");
    }
    /// The words that can be given are the ones the rules take, at every stage.
    #[test]
    fn antworten_passen_zum_stand() {
        let z = |stand, verfolgt| Zug {
            id: 1,
            von: Seite::Wir,
            gegen: Seite::Herr(0),
            art: regeln::herrschaft::zug::Zugart::Raub,
            stand,
            seit: 0.,
            rotten: vec![],
            tageszeit: Tageszeit::Nacht,
            wunsch: Beutewunsch::Alles,
            ziel: None,
            ort: [0.; 2],
            aussicht: 0.5,
            bemerkt: false,
            beute: Default::default(),
            taler: 9,
            ausgang: regeln::herrschaft::zug::Ausgang::Offen,
            ab: 0.,
            weg: 0.,
            sicht: [0.; 2],
            wort: None,
            koepfe: 0,
            tiere: vec![],
            brand: None,
            truhe: None,
            verfolgt,
            hirte: Default::default(),
            gesehen: Default::default(),
            gewarnt: Default::default(),
            strecke: Default::default(),
            gelaufen: Default::default(),
            wo: Default::default(),
            bande: Default::default(),
            heim: Default::default(),
            weiler: Default::default(),
        };
        let mut w = land();
        for (stand, verfolgt) in [
            (Zugstand::Ruestet, 0.),
            (Zugstand::Marsch, 0.),
            (Zugstand::InSicht, 0.),
            (Zugstand::Kampf, 0.),
            (Zugstand::Beute, 0.),
            (Zugstand::Rueckweg, 0.),
            (Zugstand::Rueckweg, 3.),
        ] {
            let x = z(stand, verfolgt);
            for &a in antworten(&x) {
                w.herrschaften.zuege = vec![x.clone()];
                assert!(w.befehl(Befehl::Zugwort(1, a)).is_ok(), "{stand:?} {a:?}");
            }
            let fragt = w.zugfrage(&Zug { seit: w.zeit, ..x.clone() }).is_some();
            assert_eq!(fragt, stand == Zugstand::InSicht || verfolgt > 0., "{stand:?}");
            assert!(!fragt || antworten(&x).len() > 1);
        }
        assert!(antworten(&Zug { von: Seite::Herr(0), gegen: Seite::Wir, ..z(Zugstand::InSicht, 0.) }).is_empty());
    }
}
