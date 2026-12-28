//! Words of the little stories somebody tells at his door.
use super::*;

pub fn bitte(a: Anliegen) -> &'static str {
    match a {
        Anliegen::Dach => "Die Familie braucht ein Wohnhaus.",
        Anliegen::Holz => "Die Familie braucht Brennholz.",
        Anliegen::Essen => "Die Familie hat Hunger.",
        Anliegen::Speise(_) => "Die Familie wünscht sich anderes Essen.",
        Anliegen::Bier => "Die Familie bittet um Bier.",
        Anliegen::Tuch => "Die Familie braucht Tuch.",
        Anliegen::Werkzeug => "Die Familie braucht Werkzeug.",
        Anliegen::Wache => "Die Familie wünscht sich eine Wache.",
        Anliegen::Weg => "Die Familie wünscht sich einen Weg vor dem Haus.",
        Anliegen::Fest => "Die Familie möchte ein Fest feiern.",
    }
}
/// What they say at the gate. Whoever comes with the same thing again knows it.
pub fn bittet(welt: &Welt, b: &regeln::wunsch::Bitte) -> String {
    let satz = bittet_um(welt, b.was, b.id, b.mensch);
    match b.mal {
        0 => satz.into(),
        _ => format!(
            "{} {satz}",
            ["Ich bin’s schon wieder.", "Ihr kennt mich ja.", "Erschreckt nicht, ich bin’s wieder.", "Ich wag’s und frag noch einmal."]
                [b.id as usize % if b.mal > 1 { 3 } else { 4 }]
        ),
    }
}
fn bittet_um(welt: &Welt, a: Anliegen, nr: u32, wer: u32) -> &'static str {
    let w = |x: &[&'static str]| x[nr as usize % x.len()];
    // Whoever makes the thing asks for it in another way.
    let kann = welt.wer(wer).and_then(|m| m.arbeit).and_then(|b| welt.bau(b)).map(|b| b.art);
    match (a, kann) {
        (Anliegen::Speise(Ware::Fisch | Ware::Salzfisch), Some(Art::Fischer | Art::Salzerei)) => {
            return "Darf ich heut auch mal Fisch mit heimnehmen? Ich hätt gern mal was anderes als Kohl auf dem Teller.";
        }
        (Anliegen::Speise(Ware::Brot), Some(Art::Backstube | Art::Muehle)) => return "Den ganzen Tag hab ich mit Mehl zu tun. Darf ich am Abend einen Laib Brot mit heimnehmen?",
        (Anliegen::Bier, Some(Art::Taverne | Art::Braukeller)) => {
            return "Mir steigt von früh bis spät der Duft von Bier in die Nase. Dürft ich abends auch einen Krug davon haben?";
        }
        (Anliegen::Holz, Some(Art::Holzfaeller | Art::Saege | Art::Foerster)) => return "Herrschaft, darf ich heut ein Scheit mit heimnehmen? Wir frieren.",
        (Anliegen::Werkzeug, Some(Art::Schmiede)) => return "Besorgt Ihr uns neues Werkzeug für die Schmiede? Mit meinem Hammer trau ich mich kaum noch zuzuschlagen.",
        (Anliegen::Tuch, Some(Art::Weide)) => return "Hättet Ihr ein wenig Tuch übrig? Ich würd den Kindern gern neue Kleider nähen.",
        (Anliegen::Wache, Some(Art::Wachturm)) => return "Schickt Ihr mir noch jemanden zur Wache? Ich kann doch nicht überall zugleich sein.",
        _ => {}
    }
    match a {
        Anliegen::Dach => w(&[
            "Bekommen wir bald ein eigenes Haus? Bei dem Geschnarche hier mach ich nachts kein Auge zu.",
            "Hättet Ihr ein Wohnhaus für uns? Sonst holt uns meine Schwiegermutter noch alle zu sich.",
            "Wir liegen zu viert in einem Bett und zwei treten im Schlaf. Hättet Ihr ein Haus für uns?",
        ]),
        Anliegen::Holz => w(&["Unser Ofen ist aus. Könnt Ihr uns Holz bringen lassen?", "Wir haben schon den Schemel verheizt und brauchen dringend Brennholz."]),
        Anliegen::Essen => w(&[
            "Wir haben Hunger. Könnt Ihr uns helfen?",
            "Bei uns ist der Topf leer. Habt Ihr was zu essen für uns?",
            "Wir werden daheim nicht satt. Lasst uns bitte Essen bringen.",
        ]),
        Anliegen::Speise(Ware::Brot) => w(&["Hättet Ihr zum Kohl ein Stück Brot für uns?", "Dürften wir ein Stück Brot haben? Am liebsten eins mit viel Kruste dran."]),
        Anliegen::Speise(Ware::Fisch) => w(&[
            "Gibt’s heut vielleicht Fisch? Ich kann den Kohl bald nicht mehr sehen.",
            "Wenn der Fischer mit seinem Korb vorbeigeht, läuft mir das Wasser im Mund zusammen. Habt Ihr Fisch für uns?",
        ]),
        Anliegen::Speise(_) => w(&[
            "Gibt’s nicht auch mal was anderes zu essen? Ich weiß schon beim Aufwachen, was mittags im Topf ist.",
            "Von nebenan duftet’s bis zu uns herüber. Dürften wir auch einmal was anderes essen?",
        ]),
        Anliegen::Bier => w(&["Darf ich mir nach getaner Arbeit einen Krug Bier gönnen?", "Gebt Ihr mir ein Bier, dann versprech ich Euch auch, dass ich heut nicht singe."]),
        Anliegen::Tuch => w(&[
            "Hättet Ihr Tuch für einen neuen Rock? Am alten näh ich schon Flicken auf Flicken.",
            "Gebt Ihr mir etwas Tuch? Ich hätt zum Fest gern wieder was Ordentliches anzuziehen.",
        ]),
        Anliegen::Werkzeug => w(&[
            "Ich brauch neues Werkzeug, von meinem Hammer ist mir bloß der Stiel geblieben.",
            "Habt Ihr neues Werkzeug für mich? Den letzten Zahn an meiner Säge hab ich schon Otto getauft.",
        ]),
        Anliegen::Wache => {
            w(&["Ich würd des Nachts gern wieder ruhig schlafen. Teilt Ihr jemanden zur Wache ein?", "Stellt Ihr eine Wache auf den Turm, damit wir die Räuber beizeiten sehen?"])
        }
        Anliegen::Weg => w(&[
            "Legt uns doch einen Weg vor die Tür, damit ich nicht den ganzen Schlamm ins Haus trag.",
            "Gestern bin ich im Schlamm vor der Haustür stecken geblieben. Legt Ihr uns dort einen Weg an?",
            "Lasst Ihr uns Kies auf den Weg vor der Tür streuen? Im Schlamm hab ich schon wieder einen Schuh verloren.",
        ]),
        Anliegen::Fest => w(&[
            "Wann feiern wir endlich wieder ein Fest? Ich würd gar zu gern tanzen.",
            "Beim letzten Fest hab ich den ersten Tanz fürs nächste versprochen. Wann ist es denn so weit?",
        ]),
    }
}
/// Why just this family should have the first house.
pub fn hauswunsch(wer: u32) -> &'static str {
    super::fassung(
        wer as u64,
        &[
            "Dürfen wir in das neue Haus ziehen? Nachts ist es im Zelt noch bitterkalt.",
            "Bekommen wir das erste Haus? Wir packen auch jeden Tag als Erste mit an.",
            "Überlasst Ihr uns das Haus? Unser Zelt hat schon zwei Löcher.",
            "Wir würden so gern hier einziehen. Unser Bündel steht schon vor der Tür.",
        ],
    )
}
/// The slip that says somebody has a story.
pub(super) fn anlass(s: Sache, nr: u8, n: &str) -> String {
    match s {
        Sache::Herold => format!("{n} schickt einen Boten. Hör dir den Auftrag an."),
        _ => geschichten::zettel(s, nr, n),
    }
}
pub(super) fn ausgang(s: Sache, nr: u8, n: &str, k: i32) -> Option<(&'static str, String, String, bool)> {
    let zeile = |o, b: &str, t: String, schlimm| Some((o, b.to_string(), t, schlimm));
    if s == Sache::Herold {
        return match k {
            0 => zeile("grund", "wortbruch", format!("Du hast den Auftrag von {n} abgelehnt."), true),
            2 => zeile("grund", "wort", format!("{n} zahlt für den Auftrag mehr. Du hast ihn angenommen."), false),
            3 => zeile("grund", "wortbruch", format!("{n} lehnt deine Forderung nach mehr Geld ab. Der Auftrag entfällt."), true),
            _ => zeile("grund", "wort", format!("Du hast den Auftrag von {n} angenommen."), false),
        };
    }
    if let (Sache::Einkauf, Some(w)) = (s, Ware::ALLE.get(k as usize)) {
        return zeile("ware", &crate::tafel::schluessel(w.name()), format!("Du hast für den nächsten Markt die Ware „{}“ bestellt.", w.name()), false);
    }
    let t = geschichten::ausgang(s, nr, n, k)?;
    match (s, k) {
        _ if t.contains(" Taler") => zeile("ware", "taler", t, false),
        (Sache::Klein(35), 0) => zeile("ware", "fisch", t, false),
        (Sache::Fremder(Fremd::Pilger), 2) => zeile("knopf", "schuerfer", t, false),
        (Sache::Morgenplan, 0..=2) => zeile("ware", ["stamm", "fisch", "bretter"][k as usize], t, false),
        (Sache::Nachtwache, 0..=2) => zeile("knopf", "wache", t, false),
        (Sache::Tausch, _) => zeile("knopf", "markt", t, false),
        (Sache::Verlaufen | Sache::Wette | Sache::Schlafwandler | Sache::Nachtsuche | Sache::Nachbar, 0) => zeile("grund", "wortbruch", t, true),
        (Sache::Raschelt, ..0) => zeile("grund", "wortbruch", t, true),
        // It is told, and that was that.
        _ => zeile("knopf", "plausch", t, false),
    }
}
/// Who has the story and who else is in it, as the words want it.
pub(super) fn namen(welt: &Welt, v: &Vorfall) -> String {
    let z = v.zweiter.and_then(|z| welt.wer(z)).map(|m| m.name.clone());
    // A pair is called by both names; a bet and a wedding need the single ones as well.
    z.map_or(v.name.clone(), |z| format!("{}|{z}", v.name))
}
/// What the one with the story says. The second one has words of their own.
pub fn erzaehlt(welt: &Welt, v: &Vorfall, zweiter: bool) -> String {
    if v.was == Sache::Herold {
        return welt.herren.angebot.as_ref().map_or(String::new(), |a| herrenwunsch(welt, a));
    }
    let (x, n) = v.ware.unwrap_or((Ware::Brennholz, 6));
    geschichten::sagt(v.was, v.worte(), &namen(welt, v), zweiter).replace("{w}", &stueck(n as u32, x))
}
/// What a lord wants and why. Every reason fits what is asked for.
pub fn herrenwunsch(welt: &Welt, a: &regeln::herren::Auftrag) -> String {
    use regeln::herren::Ziel;
    let g = a.grund as usize % 3;
    // As it was on the day he sent for it.
    let jetzt = |x: [&'static str; 3], g: usize| {
        let x = regeln::natur::passende(&x, welt.himmel(), a.seit as f64 * regeln::TAG as f64);
        x[g % x.len()]
    };
    let tage = a.bis.saturating_sub(a.seit);
    let t = match a.ziel {
        Ziel::Waren(w, _) => match w {
            Ware::Bretter | Ware::Stein | Ware::Stamm => [
                "Für die zweite Brücke braucht {h} noch {m}. Könnt Ihr uns damit aushelfen?",
                "Der Wind hat uns das Dach von der Kapelle gerissen. {h} bittet um {m} fürs neue Dach.",
                "{h} braucht {m} für den Turm. Der soll unbedingt höher werden als der Eure.",
            ][g],
            Ware::Brennholz => [
                "{h} bittet um {m} zum Heizen. Bei uns friert schon der Bader, wenn er ans Krankenbett kommt.",
                "{h} lässt fragen, ob Ihr uns {m} zum Heizen schickt. Wir sitzen schon im Mantel am Tisch.",
                "{h} bittet Euch um {m}, damit wir den Ofen wieder anheizen können.",
            ][g],
            Ware::Werkzeug => jetzt(
                [
                    "{h} braucht {m}, damit die Leute endlich mit der Arbeit anfangen können.",
                    "{h} bittet um {m} zum Graben. Bei uns streiten sie sich schon um die letzte Schaufel.",
                    "{h} möchte für die Werkstatt {m} bei Euch bestellen.",
                ],
                g,
            ),
            Ware::Bier => [
                "{h} bittet um {m} für die Taufe. Die Verwandtschaft will doch auf das Kind anstoßen.",
                "{h} bestellt {m} für die Verwandtschaft. Ihr wisst ja, die bleibt immer ein paar Tage länger.",
                "{h} würde gern den Keller wieder auffüllen. Könnt Ihr uns {m} liefern?",
            ][g],
            _ => [
                "Für die Vorratskammer hätte {h} gern {m} von Euch.",
                "Wir haben für weit weniger Gäste gekocht, als vor der Tür stehen. {h} bittet um {m}.",
                "{h} braucht {m} für die Vorratskammer, weil sich die Mäuse über unser Essen hergemacht haben.",
            ][g],
        },
        Ziel::Fest => [
            "{h} lässt fragen, ob Ihr in den nächsten {t} Tagen ein Fest gebt. Ich hab schon so von Euren Festen geschwärmt.",
            "{h} würde gern bei Euch mitfeiern. Könnt Ihr in den nächsten {t} Tagen ein Fest ausrichten?",
            "{h} bittet um ein Fest in den nächsten {t} Tagen. Ich üb schon ein neues Lied dafür.",
        ][g],
        Ziel::Lager(_) => [
            "Räumt bitte für {h} das Räuberlager in {o}, damit wir wieder sicher durchkommen.",
            "{h} bittet Euch, die Räuber aus ihrem Lager in {o} zu vertreiben.",
            "{h} wagt sich wegen der Räuber nicht durch {o}. Räumt Ihr bitte das Räuberlager?",
        ][g],
        Ziel::Burg(_) => [
            "{h} bietet Euch Taler für den Ausbau Eurer Burg. Schlagt Ihr ein?",
            "{h} bittet Euch, die Burg auszubauen. Wie hoch sie wohl wird, möcht man bei uns gar zu gern wissen.",
            "Baut Ihr Eure Burg weiter aus, so zahlt Euch {h} dafür.",
        ][g],
    };
    let m = if let Ziel::Waren(w, n) = a.ziel { stueck(n as u32, w) } else { String::new() };
    let ort = if let Ziel::Lager(g) = a.ziel { welt.land.gebiete.get(g).map_or("", |g| g.name.as_str()) } else { "" };
    t.replace("{h}", &welt.herr_name(a.herr)).replace("{m}", &m).replace("{t}", &tage.to_string()).replace("{o}", ort)
}
/// The answers: the words, and what they cost or bring as picture and number.
pub fn antworten(welt: &Welt, v: &Vorfall, zweiter: bool) -> Vec<(u8, String)> {
    let wer = namen(welt, v);
    let a = |k: u8| (k, geschichten::antwort(v.was, v.fassung, &wer, k));
    match v.was {
        Sache::Verlaufen if zweiter => vec![a(2)],
        Sache::Herold => vec![(0, "Auftrag annehmen".into()), (1, "Ablehnen".into()), (2, "Mehr Geld verlangen".into())],
        Sache::Einkauf => {
            let mut v: Vec<_> = welt.zettel().into_iter().enumerate().map(|(k, (w, _))| (k as u8, w.name().to_string())).collect();
            v.push(a(2));
            v
        }
        Sache::Tausch => {
            let gegen = |k: u8| welt.tauschware(v, k).map(|(w, n)| (k, format!("Gegen {} tauschen", stueck(n as u32, w))));
            [gegen(0), gegen(1), Some((2, "Nicht tauschen".into()))].into_iter().flatten().collect()
        }
        Sache::Klein(n) => (0..regeln::klein::KLEIN[n as usize].antworten.len() as u8).map(a).collect(),
        Sache::Fund | Sache::Wette | Sache::Hahn | Sache::Nickerchen | Sache::Morgenplan | Sache::Nachtwache | Sache::Zecher | Sache::Fruehauf => vec![a(0), a(1), a(2)],
        _ => vec![a(0), a(1)],
    }
}
