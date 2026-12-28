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
            ["Ich bin’s schon wieder.", "Ihr kennt mich ja.", "Nicht erschrecken, ich bin’s wieder.", "Ich frag noch einmal."][b.id as usize % if b.mal > 1 { 3 } else { 4 }]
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
        (Anliegen::Speise(Ware::Brot), Some(Art::Backstube | Art::Muehle)) => return "Ich arbeite den ganzen Tag fürs Brot und würd abends so gern einen Laib mit heimnehmen.",
        (Anliegen::Bier, Some(Art::Taverne | Art::Braukeller)) => return "Wenn ich den ganzen Tag Bier gebraut hab, möcht ich abends auch mal einen Krug davon trinken.",
        (Anliegen::Holz, Some(Art::Holzfaeller | Art::Saege | Art::Foerster)) => return "Herrschaft, darf ich heut ein Scheit mit heimnehmen? Wir frieren.",
        (Anliegen::Werkzeug, Some(Art::Schmiede)) => return "Könnt Ihr uns neues Werkzeug für die Schmiede besorgen? Mit meinem Hammer trau ich mich kaum zuzuschlagen.",
        (Anliegen::Tuch, Some(Art::Weide)) => return "Habt Ihr ein bisschen Tuch für uns übrig? Ich würd den Kindern gern neue Kleider nähen.",
        (Anliegen::Wache, Some(Art::Wachturm)) => return "Könnt Ihr mir noch jemanden zur Wache schicken? Ich kann doch nicht überall zugleich sein.",
        _ => {}
    }
    match a {
        Anliegen::Dach => w(&[
            "Könnten wir bald ein eigenes Haus bekommen? Bei dem Geschnarche hier mach ich nachts kein Auge zu.",
            "Hättet Ihr ein Wohnhaus für uns, bevor meine Schwiegermutter uns alle bei sich einquartiert?",
            "Wir liegen zu viert in einem Bett und zwei treten im Schlaf. Hättet Ihr ein Haus für uns?",
        ]),
        Anliegen::Holz => w(&["Unser Ofen ist aus. Könnt Ihr uns Holz bringen lassen?", "Wir haben schon den Schemel verheizt und brauchen dringend Brennholz."]),
        Anliegen::Essen => w(&[
            "Wir haben Hunger. Könnt Ihr uns helfen?",
            "Bei uns ist der Topf leer. Habt Ihr was zu essen für uns?",
            "Wir werden zu Hause nicht satt. Lasst uns bitte Essen bringen.",
        ]),
        Anliegen::Speise(Ware::Brot) => w(&["Könnten wir mal Brot zum Kohl haben?", "Könnten wir ein bisschen Brot haben? Ich mag die knusprige Kruste am liebsten."]),
        Anliegen::Speise(Ware::Fisch) => w(&[
            "Könnten wir heut mal Fisch essen? Ich kann den Kohl bald nicht mehr sehen.",
            "Wenn der Fischer mit seinem Korb vorbeikommt, krieg ich immer so Lust auf Fisch. Habt Ihr welchen für uns?",
        ]),
        Anliegen::Speise(_) => w(&[
            "Hättet Ihr mal was anderes für uns zu essen? Ich weiß schon beim Aufwachen, was mittags im Topf ist.",
            "Könnten wir mal was anderes essen? Was die Nachbarn kochen, riecht bis zu uns.",
        ]),
        Anliegen::Bier => w(&["Dürft ich mir nach der Arbeit auch mal ein Bier gönnen?", "Wenn ich ein Bier krieg, versprech ich Euch auch, dass ich heut nicht singe."]),
        Anliegen::Tuch => w(&[
            "Ich bräuchte Tuch für einen neuen Rock, am alten weiß ich schon gar nicht mehr, wo ich noch flicken soll.",
            "Könnt Ihr mir etwas Tuch geben? Ich hätt an den Festtagen gern wieder was Ordentliches zum Anziehen.",
        ]),
        Anliegen::Werkzeug => w(&[
            "Ich brauch neues Werkzeug, von meinem Hammer ist mir bloß der Stiel geblieben.",
            "Habt Ihr neues Werkzeug für mich? Den letzten Zahn an meiner Säge hab ich schon Otto getauft.",
        ]),
        Anliegen::Wache => w(&[
            "Ich würd nachts gern wieder ruhig schlafen. Könnt Ihr jemanden zur Wache einteilen?",
            "Könnt Ihr eine Wache auf den Turm stellen, damit wir die Räuber rechtzeitig sehen?",
        ]),
        Anliegen::Weg => w(&[
            "Legt uns doch einen Weg vor die Tür, damit ich nicht den ganzen Schlamm ins Haus trag.",
            "Gestern bin ich im Schlamm vor der Haustür stecken geblieben. Könnt Ihr uns da einen Weg anlegen?",
            "Könnt Ihr den Weg vor unserer Tür mit Kies befestigen? Ich hab schon wieder einen Schuh im Schlamm verloren.",
        ]),
        Anliegen::Fest => w(&[
            "Wann feiern wir denn endlich wieder ein Fest? Ich würd so gern mal wieder tanzen.",
            "Ich hab beim letzten Fest meinen Tanz versprochen und wart seither auf das nächste. Wann ist es denn so weit?",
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
            "Könnt Ihr uns das Haus geben? Unser Zelt hat schon zwei Löcher.",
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
                "Der Wind hat uns das Kapellendach abgedeckt und nun bittet {h} um {m} fürs neue Dach.",
                "{h} braucht {m} für den Turm und will unbedingt höher bauen als Ihr.",
            ][g],
            Ware::Brennholz => [
                "{h} bittet um {m} zum Heizen, bei uns friert inzwischen sogar der Bader beim Hausbesuch.",
                "Könnt Ihr {h} zum Heizen {m} schicken? Wir sitzen schon mit Mänteln im Schloss.",
                "{h} bittet Euch um {m}, damit wir den Ofen wieder anheizen können.",
            ][g],
            Ware::Werkzeug => jetzt(
                [
                    "{h} braucht {m}, damit die Leute endlich mit der Arbeit anfangen können.",
                    "Könnt Ihr {h} zum Graben {m} schicken? Bei uns streiten sie sich schon um die letzte Schaufel.",
                    "{h} möchte für die Werkstatt {m} bei Euch bestellen.",
                ],
                g,
            ),
            Ware::Bier => [
                "{h} bittet um {m} für die Taufe. Die Verwandtschaft will doch auf das Kind anstoßen.",
                "{h} bestellt {m} für die Verwandtschaft, die bleibt doch immer länger als angekündigt.",
                "{h} würde gern den Keller wieder auffüllen. Könnt Ihr uns {m} liefern?",
            ][g],
            _ => [
                "Für die Vorratskammer hätte {h} gern {m} von Euch.",
                "Wir haben für viel weniger Gäste gekocht, als jetzt vor der Tür stehen. {h} bittet deshalb um {m}.",
                "{h} braucht {m} für die Vorratskammer, weil sich die Mäuse über unser Essen hergemacht haben.",
            ][g],
        },
        Ziel::Fest => [
            "Könnt Ihr für {h} in den nächsten {t} Tagen ein Fest geben? Ich hab schon von Euren Festen geschwärmt.",
            "{h} würde gern bei Euch mitfeiern. Könnt Ihr in den nächsten {t} Tagen ein Fest ausrichten?",
            "{h} bittet um ein Fest in den nächsten {t} Tagen und ich üb schon das neue Lied dafür.",
        ][g],
        Ziel::Lager(_) => [
            "Räumt bitte für {h} das Räuberlager in {o}, damit wir wieder sicher durchkommen.",
            "{h} bittet Euch, die Räuber aus ihrem Lager in {o} zu vertreiben.",
            "{h} traut sich wegen der Räuber nicht durch {o}. Räumt bitte ihr Lager.",
        ][g],
        Ziel::Burg(_) => [
            "{h} würde Euch für den Ausbau der Burg bezahlen. Wärt Ihr damit einverstanden?",
            "{h} bittet Euch, die Burg auszubauen, und möchte unbedingt wissen, wie hoch sie dann ist.",
            "Wenn Ihr Eure Burg weiter ausbaut, zahlt Euch {h} dafür.",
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
