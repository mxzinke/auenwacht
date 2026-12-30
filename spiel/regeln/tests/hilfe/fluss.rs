//! Watches over the shoulder of an attentive player: is there something worth deciding right now, how much of it presses, and what comes twice?
//! What stands open for ever counts only while it is new: who has seen it and left it alone waits again.
use super::{
    spieler::{self, Suche},
    wahl::Wahl,
    wert::{self, Klasse},
};
use regeln::{
    kirche, meister,
    nacht::Klatsch,
    nacht::Urteil,
    vorhaben::Vorhaben,
    wunsch::{Anliegen, Stand},
    *,
};
use std::collections::HashMap;

/// Seconds until somebody has noticed, found and read it, and made up their mind.
pub const BEDENKT: f64 = 20.;
/// So long a lasting offer is news.
pub const FRISCH: f64 = 60.;
/// And so long it must have been away to be news again.
const VERGESSEN: f64 = 600.;
/// One quarter of an hour, and an hour, in seconds of the plain speed.
pub const VIERTEL: f64 = 900.;
const STUNDE: f64 = 3600.;

#[derive(Clone, Debug)]
pub struct Ereignis {
    pub zeit: f64,
    pub klasse: Klasse,
    pub lohnt: bool,
    /// Comes back later, or changes something that lasts.
    pub folge: bool,
    pub geschichte: bool,
    pub frage: bool,
    pub gefahr: bool,
    /// What it is about, whoever has it: the same twice within the hour is a repetition.
    pub was: String,
    pub wieder: bool,
    pub gross: bool,
}
/// What one minute has to offer.
#[derive(Clone, Copy, Default, Debug)]
pub struct Minute {
    /// A question among the people, a big decision that is news, and something to plan.
    pub klein: bool,
    pub gross: bool,
    pub plan: bool,
    /// A lesson of the first hour.
    pub lehre: bool,
    /// Wants an answer right now.
    pub fragen: usize,
}
#[derive(Clone, Debug)]
pub struct Luecke {
    pub ab: f64,
    pub dauer: f64,
    pub warum: String,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Viertel {
    /// Minutes, and those with something worth deciding, or with anything at all to answer.
    pub minuten: u32,
    pub lohnend: u32,
    pub irgendwas: u32,
    pub laengste: f64,
    pub dringend: usize,
    /// Minutes without a decision in which at least a hand could have been lent: a site to put first, a cold hearth, idle hands.
    pub handgriff: u32,
    /// Seconds with more than three pressing things.
    pub gedraenge: f64,
    /// Things of the people with a term that runs, and seconds with three or more of them.
    pub tickend: usize,
    pub dreifach: f64,
    /// Minutes in which one could have planned something by oneself, whoever waves, and the longest time one could not.
    pub planbar: u32,
    pub eins_von_beiden: u32,
    pub planlos: f64,
}
struct Offen {
    folge: bool,
    name: String,
    was: String,
    klasse: Klasse,
    lohnt: bool,
    gross: bool,
    /// Stands there until somebody takes it.
    dauerhaft: bool,
}
/// Seconds in front of the screen: at night the clock goes faster than those.
pub fn echt(w: &Welt) -> f64 {
    w.takt as f64 * SCHRITT as f64
}
pub struct Fluss {
    start: f64,
    wahl: Wahl,
    bauten: Vec<(Art, usize)>,
    gesehen: HashMap<String, (f64, f64)>,
    zuletzt: HashMap<String, f64>,
    /// Since when nothing worth deciding has been open.
    leer: f64,
    warum: HashMap<String, f64>,
    minute: [bool; 4],
    jetzt: Minute,
    pub minuten: Vec<Minute>,
    /// Since when nothing can be planned, and what stands in the way.
    planlos: f64,
    sperren: HashMap<String, f64>,
    sperre: String,
    pub viertel: Vec<Viertel>,
    pub ereignisse: Vec<Ereignis>,
    pub luecken: Vec<Luecke>,
    pub planluecken: Vec<Luecke>,
}
impl Fluss {
    pub fn neu(w: &Welt) -> Self {
        Self {
            start: echt(w),
            wahl: Wahl::neu(w),
            bauten: vec![],
            gesehen: HashMap::new(),
            zuletzt: HashMap::new(),
            leer: echt(w),
            warum: HashMap::new(),
            minute: [false; 4],
            jetzt: Minute::default(),
            minuten: vec![],
            planlos: echt(w),
            sperren: HashMap::new(),
            sperre: String::new(),
            viertel: vec![],
            ereignisse: vec![],
            luecken: vec![],
            planluecken: vec![],
        }
    }
    fn offen(&mut self, w: &Welt) -> Vec<Offen> {
        let mut v = vec![];
        let mut da = |name: String, was: String, klasse, lohnt, dauerhaft| v.push(Offen { folge: lohnt, name, was, klasse, lohnt, dauerhaft, gross: klasse == Klasse::Kampf });
        if let Some(x) = w.vorfall_fragt() {
            let g = wert::geschichte(x.was);
            // The returning peddler takes actual goods and lays down one of two different bundles.
            // Do not count him if one exchange is barred or the choice has disappeared.
            let tausch = x.was == vorfall::Sache::Tausch
                && w.wahl_moeglich(0)
                && w.wahl_moeglich(1)
                && w.tauschware(x, 0).zip(w.tauschware(x, 1)).is_some_and(|((a, n), (b, m))| a != b && n > 0 && m > 0);
            da(format!("Geschichte {}", x.id), format!("{:?}", x.was), g.klasse, g.lohnt() || tausch, false);
        }
        for g in w.gelegenheiten() {
            let x = wert::frage(g);
            da(format!("Frage {}", g.id), format!("{:?}", g.was), x.klasse, x.lohnt(), false);
        }
        for b in w.bitten.iter().filter(|b| b.stand == Stand::Offen) {
            let g = wert::bitte(b.was);
            da(format!("Bitte {}", b.id), format!("Bitte {:?}", b.was), g.klasse, g.lohnt(), false);
        }
        if let Some(g) = w.getuschel().or(w.gehoertes()) {
            let streit = matches!(g.was, Klatsch::Zank(..));
            let nochmal = match g.was {
                Klatsch::Ader(..) => "Gerücht Ader",
                Klatsch::Markt(..) => "Gerücht Markt",
                Klatsch::Raeuber(..) => "Gerücht Räuber",
                Klatsch::Dieb => "Gerücht Dieb",
                Klatsch::Zank(..) => "Zank",
            };
            da(format!("Gerücht {}", g.tag), nochmal.into(), if streit { Klasse::Konflikt } else { Klasse::Anekdote }, streit, true);
        }
        if w.banden.iter().any(|b| b.lager.is_none() && !b.flieht) {
            da("Bande".into(), "Kampf".into(), Klasse::Kampf, true, false);
        }
        if w.verfolgung() && w.nachsetzen_moeglich() {
            da("Nachsetzen".into(), "Nachsetzen".into(), Klasse::Kampf, true, true);
        }
        if w.vorsorge_moeglich() {
            da(format!("Vor der Nacht {}", w.tag()), "Vorsorge".into(), Klasse::Kampf, true, true);
        }
        if w.fehde().is_some_and(|f| f.pfahl && f.antwort.is_none()) {
            da("Fehdebrief".into(), "Fehde".into(), Klasse::Konflikt, true, false);
        }
        let mut plan = |was: String| da(was.clone(), was, Klasse::Plan, true, true);
        for (k, g) in w.land.gebiete.iter().enumerate() {
            if !g.eigen && g.kauf.is_none() && g.lager.is_none() && g.preis > 0 && w.taler >= g.preis {
                plan(format!("Land {k}"));
            }
        }
        for x in w.vorhaben().into_iter().filter(|x| w.vorhaben_preis(*x) <= w.taler) {
            plan(if let Vorhaben::Bau(a) = x { format!("Vorhaben {a:?}") } else { format!("{x:?}") });
        }
        if w.kirchenangebot().iter().any(|a: &(kirche::Wahl, i32)| a.1 <= w.taler) {
            plan(format!("Kirche {}", w.kirche().map_or(0, |b| b.stufe)));
        }
        if w.meister_angebot().is_some() && w.taler >= meister::HANDGELD {
            plan("Baumeister".into());
        }
        if w.takt % 50 == 0 {
            self.bauten = self.wahl.baubar(w).into_iter().map(|a| (a, w.bauten.iter().filter(|b| b.art == a).count())).collect();
            self.sperre = self.wahl.sperre(w);
        }
        for (a, n) in &self.bauten {
            plan(format!("Bau {a:?} {n}"));
        }
        for h in w.haendler.iter().filter(|h| h.da) {
            let geht = w.leiht(h) || h.wagen.paare().any(|(x, _)| w.taler >= w.kaufpreis(h, x));
            if geht {
                da(format!("Händler {}", h.id), format!("Händler {:?}", h.gast), Klasse::Markt, false, true);
            }
        }
        // A whole lot below the ordinary price, available right here until the dealer packs up.
        // A wagon alone still does not count. The unit price does not go up for the later loads.
        for a in w.anlaesse() {
            if let anlass::Geschaeft::Posten { haendler, ware, menge, preis } = a.was
                && preis <= w.taler
                && w.zeit < a.bis
                && w.haendler.iter().any(|h| h.id == haendler && h.da && preis < menge as i32 * w.kaufpreis(h, ware))
            {
                da(format!("Posten {}", a.id), format!("Posten {ware:?}"), Klasse::Markt, true, true);
            }
        }
        if let Some(x) = w.vorfall_fragt() {
            v[0].folge = wert::geschichte(x.was).folge;
            v[0].gross = wert::grosse_geschichte(x.was);
        }
        for o in &mut v {
            let frage = |g: &&gelegenheit::Gelegenheit| wert::grosse_frage(g.was) && o.name == format!("Frage {}", g.id);
            let plan = |k: &str| o.klasse == Klasse::Plan && o.name.starts_with(k);
            o.gross |= w.gelegenheiten().iter().any(|g| frage(&g))
                || o.name == "Fehdebrief"
                || ["Land", "Vorhaben", "Kirche", "Kirchweih"].iter().any(|k| plan(k))
                || self.bauten.iter().any(|b| wert::grosser_bau(b.0) && o.name == format!("Bau {:?} {}", b.0, b.1));
        }
        v
    }
    /// What gets worse or is gone if nobody sees to it soon.
    fn dringend(w: &Welt) -> usize {
        let eilt = |a: Anliegen| matches!(a, Anliegen::Dach | Anliegen::Holz | Anliegen::Essen);
        w.vorfall_fragt().is_some() as usize
            + w.gelegenheiten().iter().filter(|g| g.frist.is_some()).count()
            + w.bitten.iter().filter(|b| b.stand == Stand::Offen && eilt(b.was)).count()
            + w.bitten.iter().filter(|b| b.stand == Stand::Versprochen && !b.besorgt && !b.still && b.bis - w.zeit < 0.2 * TAG as f64).count()
            + w.banden.iter().any(|b| b.lager.is_none() && !b.flieht) as usize
            + w.fehde().is_some_and(|f| f.pfahl && f.antwort.is_none()) as usize
            + w.haushalte.iter().filter(|h| h.koffer()).count()
            + w.haushalte.iter().any(|h| h.hunger() > 0.) as usize
            + w.haushalte.iter().any(|h| h.kalt() >= 0.3) as usize
    }
    /// Everything somebody waits for until a certain hour.
    fn tickend(w: &Welt) -> usize {
        w.vorfall_fragt().is_some() as usize
            + w.gelegenheiten().iter().filter(|g| g.frist.is_some()).count()
            + w.bitten.iter().filter(|b| b.stand == Stand::Offen || b.stand == Stand::Versprochen && !b.besorgt && !b.still).count()
            + w.fehde().is_some_and(|f| f.pfahl && f.antwort.is_none()) as usize
            + w.haushalte.iter().filter(|h| h.koffer()).count()
    }
    /// Once a second.
    pub fn schau(&mut self, w: &Welt) {
        let (jetzt, seit) = (echt(w), echt(w) - self.start);
        let i = (seit / VIERTEL) as usize;
        if self.viertel.len() <= i {
            self.viertel.resize(i + 1, Viertel::default());
        }
        let (mut lohnt, mut irgendwas, mut planbar) = (false, false, false);
        for o in self.offen(w) {
            planbar |= o.klasse == Klasse::Plan;
            let x = self.gesehen.get(&o.name).copied().filter(|x| jetzt - x.1 < VERGESSEN);
            if x.is_none() {
                let wieder = o.klasse != Klasse::Plan && o.klasse != Klasse::Kampf && self.zuletzt.get(&o.was).is_some_and(|t| jetzt - t < STUNDE);
                self.zuletzt.insert(o.was.clone(), jetzt);
                self.ereignisse.push(Ereignis {
                    zeit: seit,
                    klasse: o.klasse,
                    lohnt: o.lohnt,
                    folge: o.folge,
                    geschichte: o.name.starts_with("Geschichte"),
                    frage: o.name.starts_with("Geschichte ") || o.name.starts_with("Frage ") || o.name.starts_with("Bitte ") || o.name == "Fehdebrief",
                    gefahr: w.alarm() || w.bauten.iter().any(|b| b.brand() > 0.) || w.dorf().any(|m| m.gegner.is_some()),
                    gross: o.gross,
                    was: o.was,
                    wieder,
                });
            }
            let ab = x.map_or(jetzt, |x| x.0);
            self.gesehen.insert(o.name, (ab, jetzt));
            self.jetzt.plan |= o.klasse == Klasse::Plan;
            if !o.dauerhaft || jetzt - ab < FRISCH {
                irgendwas = true;
                lohnt |= o.lohnt;
                self.jetzt.gross |= o.lohnt && o.gross;
                self.jetzt.klein |= o.lohnt && !o.gross && o.klasse != Klasse::Plan;
            }
        }
        let n = Self::dringend(w);
        let v = &mut self.viertel[i];
        v.dringend = v.dringend.max(n);
        v.gedraenge += (n > 3) as u8 as f64;
        let n = Self::tickend(w);
        v.tickend = v.tickend.max(n);
        v.dreifach += (n >= 3) as u8 as f64;
        if planbar {
            schliesse(&mut self.planlos, &mut self.sperren, &mut self.planluecken, self.start, jetzt);
        } else {
            v.planlos = v.planlos.max(jetzt - self.planlos);
            *self.sperren.entry(self.sperre.clone()).or_default() += 1.;
        }
        // The two scripted visitors are outside the measurement. Count every second after the last one leaves.
        if w.gelegenheiten().iter().any(|g| matches!(g.was, gelegenheit::Fall::Einleitung(_))) {
            self.leer = jetzt;
            self.warum.clear();
        } else if lohnt {
            schliesse(&mut self.leer, &mut self.warum, &mut self.luecken, self.start, jetzt);
        } else {
            let v = &mut self.viertel[i];
            v.laengste = v.laengste.max(jetzt - self.leer);
            let grund = w.regie_wartet().to_string();
            *self.warum.entry(grund).or_default() += 1.;
        }
        self.minute = [self.minute[0] | lohnt, self.minute[1] | irgendwas, self.minute[2] | planbar, self.minute[3] | !w.handgriffe().is_empty()];
        self.jetzt.lehre |= w.lehre().is_some();
        self.jetzt.fragen = self.jetzt.fragen.max(w.offene_fragen());
        if seit.round() as u64 % 60 == 59 {
            self.minuten.push(std::mem::take(&mut self.jetzt));
            let v = &mut self.viertel[i];
            v.minuten += 1;
            v.lohnend += self.minute[0] as u32;
            v.irgendwas += self.minute[1] as u32;
            v.planbar += self.minute[2] as u32;
            v.eins_von_beiden += (self.minute[0] | self.minute[2]) as u32;
            v.handgriff += (!self.minute[0] && self.minute[3]) as u32;
            self.minute = [false; 4];
        }
    }
    pub fn fertig(mut self, w: &Welt) -> Self {
        schliesse(&mut self.leer, &mut self.warum, &mut self.luecken, self.start, echt(w));
        schliesse(&mut self.planlos, &mut self.sperren, &mut self.planluecken, self.start, echt(w));
        self
    }
}
/// Something is there again: a wait of more than a minute goes on the list, with what mostly stood in the way.
fn schliesse(seit: &mut f64, warum: &mut HashMap<String, f64>, liste: &mut Vec<Luecke>, start: f64, jetzt: f64) {
    let dauer = jetzt - *seit;
    if dauer > 60. {
        let warum = warum.iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).map_or(String::new(), |x| x.0.clone());
        liste.push(Luecke { ab: *seit - start, dauer, warum });
    }
    *seit = jetzt;
    warum.clear();
}
/// Plays for so many real seconds at the plain speed: answers everything, builds, buys, hears what is whispered and settles quarrels.
/// The other one does all that out of his own head and lets everybody wave.
pub fn spiele(w: Welt, sekunden: f64, uebergeht: bool) -> (Welt, Fluss) {
    spiele_und(w, sekunden, uebergeht, |_| {})
}
/// The same, and every ten seconds he does something of his own besides.
pub fn spiele_und(mut w: Welt, sekunden: f64, uebergeht: bool, dazu: impl Fn(&mut Welt)) -> (Welt, Fluss) {
    let mut s = Suche::default();
    (s.tuechtig, s.bedenkt, s.uebergeht) = (true, BEDENKT, uebergeht);
    let mut f = Fluss::neu(&w);
    let ende = echt(&w) + sekunden;
    let mut hoert = None;
    while echt(&w) < ende - 0.05 {
        w.schritt();
        let takt = w.takt;
        if takt % 10 == 0 {
            f.schau(&w);
        }
        if takt % 100 != 0 {
            continue;
        }
        spieler::regiere(&mut w, &mut s);
        dazu(&mut w);
        if uebergeht {
            continue;
        }
        let neu = w.getuschel().map(|g| g.tag);
        if neu.is_some() && *hoert.get_or_insert(echt(&w)) + BEDENKT <= echt(&w) {
            let _ = w.befehl(Befehl::Zuhoeren);
        } else if neu.is_none() {
            hoert = None;
        }
        if let Some(Klatsch::Zank(a, _, _)) = w.gehoertes().map(|g| g.was.clone()) {
            let _ = w.befehl(Befehl::Schlichten(if w.runde_moeglich() { Urteil::Runde } else { Urteil::Recht(a) }));
        }
    }
    let f = f.fertig(&w);
    (w, f)
}
