//! Looks at the village after every step: what must never be, whatever the player orders.
use super::griffe::Griffe;
use regeln::{
    Art::*,
    bauen::{Betrieb, Nein, Weise},
    leute::{Fuhre, Rolle, Tun, Wirkung},
    welt::Stelle,
    *,
};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct Gang {
    ort: Ort,
    draussen: bool,
    halb: Option<Ort>,
    /// When they last stood on open ground.
    offen: f64,
    /// Where somebody has kept to, since when, and how far the feet have gone meanwhile.
    anker: Ort,
    seit: f64,
    lauf: f32,
    ziel: Ort,
    ziel_seit: f64,
    im_haus: u8,
    nass: u8,
    da: f64,
}
#[derive(Default)]
struct Ruhe {
    da: f64,
    fertig: f64,
    /// Working seconds without a hand's turn although there is something to do.
    still: f32,
    leer: f32,
    zeichen: (u32, u16),
}
type Fund = (String, String);
pub struct Waechter {
    griffe: Griffe,
    leute: HashMap<u32, Gang>,
    bauten: HashMap<u32, Ruhe>,
    /// Walls that have stood for a while: ends.
    mauern: Vec<(u32, Ort, Ort)>,
    verweise: HashMap<String, u8>,
    /// Since when there has been no trunk and no stone anywhere.
    ohne: [f64; 2],
    /// Working seconds in which a site wants for trunks, there are none, and nobody goes to fell one.
    keine_axt: f32,
    n: u64,
}
const HALBER_TAG: f64 = TAG as f64 / 2.;

fn kreuzt(p: Ort, q: Ort, a: Ort, b: Ort) -> bool {
    let k = |a: Ort, b: Ort, c: Ort| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    k(a, b, p) * k(a, b, q) < 0. && k(p, q, a) * k(p, q, b) < 0.
}
fn wer(m: &Mensch) -> String {
    format!(
        "{} {} {:?} {:?} {:.1?} hoch {:.1} drin {:?} arbeit {:?} trägt {:?} fuhre {:?} pfad {:.1?} stau {} plan {:.1?}",
        m.id,
        m.name,
        m.rolle,
        m.haltung,
        m.ort,
        m.hoch,
        m.drin,
        m.arbeit,
        m.traegt(),
        m.fuhre,
        m.pfad().last(),
        m.stau(),
        m.plan().iter().take(4).collect::<Vec<_>>()
    )
}
fn was(b: &Bau) -> String {
    format!("{} {} {:.1?} fertig {:.2} abriss {} lager {:?} ruhe {:.0}", b.id, b.art.name(), b.ort, b.fortschritt(), b.abriss(), b.lager().paare().collect::<Vec<_>>(), b.ruhe)
}
/// Seconds of steps: at night the clock goes faster than legs do.
fn echt(w: &Welt) -> f64 {
    w.takt as f64 * SCHRITT as f64
}
impl Waechter {
    pub fn neu(w: &Welt) -> Self {
        // What stands in a loaded village has stood for long: nobody gets through it from the first second on.
        let lange = |b: &Bau| (b.id, Ruhe { da: echt(w), fertig: if b.fertig() { echt(w) - 1000. } else { f64::MAX }, ..Default::default() });
        Self {
            griffe: Griffe::neu(w),
            leute: HashMap::new(),
            bauten: w.bauten.iter().map(lange).collect(),
            mauern: vec![],
            verweise: HashMap::new(),
            ohne: [w.zeit; 2],
            keine_axt: 0.,
            n: 0,
        }
    }
    /// An order may lay goods down at once: the count begins anew.
    pub fn befohlen(&mut self, w: &Welt) {
        self.griffe = Griffe::neu(w);
    }
    pub fn schritt(&mut self, w: &Welt) -> Vec<Fund> {
        self.n += 1;
        let mut aus: Vec<Fund> = vec![];
        if let Err(e) = w.bilanz() {
            aus.push(("Bilanz".into(), e));
        }
        aus.extend(self.griffe.schritt(w).into_iter().map(|z| ("Ware springt".into(), z)));
        self.gaenge(w, &mut aus);
        if self.n % 10 == 0 {
            self.sekunde(w, &mut aus);
        }
        if self.n % 10 == 5 {
            self.verweise(w, &mut aus);
        }
        if self.n % 1000 == 7 {
            self.sackgasse(w, &mut aus);
        }
        aus
    }
    /// What everything else is built of must be there or to be had: from a trunk of their own, or from rock with room for a quarry.
    fn sackgasse(&mut self, w: &Welt, aus: &mut Vec<Fund>) {
        for (k, g) in [Ware::Stamm, Ware::Stein].into_iter().enumerate() {
            let da = w.bauten.iter().any(|b| b.lager()[g] > 0) || w.dinge.iter().any(|d| d.ware == g) || w.leute.iter().any(|m| m.traegt().is_some_and(|t| t.0 == g));
            if da || w.alarm() || w.dorf().filter(|m| m.tauglich()).count() < 3 {
                self.ohne[k] = w.zeit;
            }
        }
        let tage = |k: usize| (w.zeit - self.ohne[k]) / TAG as f64;
        if tage(0) > 2. {
            let huetten = w.bauten.iter().filter(|b| b.art == Holzfaeller).map(was).collect::<Vec<_>>();
            aus.push(("Sackgasse: seit zwei Tagen kein Stamm".into(), format!("{huetten:?}")));
        }
        let bruch = w.bauten.iter().any(|b| b.art == Steinbruch && !b.abriss());
        // The first quarry may lie beyond the first border; an outpost takes no stone.
        if tage(1) > 0. && w.tag() > 6 && !bruch && self.n % 10000 == 7 {
            let geht = |o: Ort| (0..8).any(|k| matches!(w.pruefe(Steinbruch, o, k as f32 * 0.785), Ok(_) | Err(Nein::OhneHaus | Nein::Voll)));
            if !(-60..60).any(|x| (-60..60).any(|z| geht([x as f32 * 2., z as f32 * 2.]))) {
                aus.push(("Sackgasse: kein Stein und kein Platz für einen Bruch".into(), format!("{} Häuser", w.bauten.len())));
            }
        }
    }
    fn gaenge(&mut self, w: &Welt, aus: &mut Vec<Fund>) {
        let halb = self.n % 5 == 0;
        for m in &w.leute {
            let g = self.leute.entry(m.id).or_insert(Gang { ort: m.ort, anker: m.ort, seit: echt(w), da: echt(w), ..Default::default() });
            let frei = m.drin.is_none() && m.tot().is_none() && m.gegner.is_none() && m.bahre.is_none();
            let d = abstand(g.ort, m.ort);
            if !(m.ort[0].is_finite() && m.ort[1].is_finite()) {
                aus.push(("Ort ist keine Zahl".into(), wer(m)));
            }
            if frei && g.draussen && d > 0.8 {
                aus.push(("Mensch springt".into(), format!("{d:.2} m von {:.1?}: {}", g.ort, wer(m))));
            }
            g.lauf += d;
            (g.ort, g.draussen) = (m.ort, frei);
            if !halb {
                continue;
            }
            // The poles of a stretcher swing round corners as they are.
            let baut = m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(_) | Wirkung::Abtragen(_))));
            let traegt = baut || m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bahre(_))));
            let hier = (frei && m.hoch <= 0. && !traegt).then_some(m.ort);
            if let (Some(p), Some(q)) = (g.halb, hier)
                && abstand(p, q) < 2.
                // Round the very end of a piece half a foot is none.
                && let Some(x) = self.mauern.iter().find(|x| kreuzt(p, q, x.1, x.2) && [x.1, x.2].iter().all(|&e| abstand(e, p).min(abstand(e, q)) > 0.5))
                // Through the gap where the next piece has just gone.
                && [p, [(p[0] + q[0]) / 2., (p[1] + q[1]) / 2.], q].iter().any(|&o| !w.karte_frei(o))
            {
                // Whoever stood on closed ground before, say behind a door that was walled up, has to come out somewhere.
                aus.push((if echt(w) - g.offen < 3. { "läuft durch die Mauer" } else { "kommt aus der Mauer" }.into(), format!("{:?} {}", w.bau(x.0).map(was), wer(m))));
            }
            g.halb = hier;
            if w.karte_frei(m.ort) {
                g.offen = echt(w);
            }
        }
    }
    fn sekunde(&mut self, w: &Welt, aus: &mut Vec<Fund>) {
        let lebt: HashSet<u32> = w.leute.iter().map(|m| m.id).collect();
        self.leute.retain(|id, _| lebt.contains(id));
        self.bauten.retain(|id, _| w.bau(*id).is_some());
        for b in &w.bauten {
            let r = self.bauten.entry(b.id).or_insert(Ruhe { da: echt(w), fertig: f64::MAX, ..Default::default() });
            r.fertig = if b.fertig() { r.fertig.min(echt(w)) } else { f64::MAX };
        }
        let alt = |id: u32, s: f64| self.bauten.get(&id).is_some_and(|r| echt(w) - r.fertig > s || r.fertig == f64::MAX && echt(w) - r.da > 60. + s);
        self.mauern = w
            .bauten
            .iter()
            .filter(|b| b.art == Mauer && b.haelt() && alt(b.id, 90.))
            .filter_map(|b| b.wehr.as_ref().filter(|x| !x.pforte && !x.bruch).map(|x| (b.id, x.a, x.b)))
            .collect();
        for d in &w.dinge {
            if w.land.nass(d.ort) && w.eisdicke(d.ort) <= 0. && !w.bauten.iter().any(|b| b.art == Fischer && b.fertig() && b.drin(d.ort, 0.)) {
                aus.push(("Ware im Wasser".into(), format!("{:?} {:.1?}", d.ware, d.ort)));
            }
            let platz = w.bauten.iter().any(|b| b.fertig() && b.art.lager() && b.frei() > 30);
            if d.seit > 0. && w.zeit - d.seit > 8. * TAG as f64 && platz && !w.alarm() {
                aus.push((
                    "Ware bleibt liegen".into(),
                    format!("{} {:?} {:.1?} seit {:.1} Tagen, verplant {}", d.menge, d.ware, d.ort, (w.zeit - d.seit) / TAG as f64, d.verplant),
                ));
            }
        }
        for m in w.leute.iter().filter(|m| m.tot().is_none()) {
            let g = self.leute.get_mut(&m.id).unwrap();
            // Both master builders stay as long as their commission takes. Once the site is
            // finished the travelling master still has to leave like any other guest.
            if w.baumeister.da.as_ref().is_some_and(|x| x.mensch == m.id && x.phase == meister::Phase::Baut && w.bau(x.bau).is_some_and(|b| !b.fertig())) {
                g.da = echt(w);
            }
            if m.rolle != Rolle::Dorf && !matches!(m.rolle, Rolle::Raeuber(_)) && m.name != kirche::BAUMEISTER && echt(w) - g.da > 3. * TAG as f64 {
                aus.push(("Gast bleibt für immer".into(), wer(m)));
            }
            let frei = m.drin.is_none() && m.gegner.is_none() && !Welt::oben(m);
            // Through a wall or over a door step is short; through a house takes its time.
            let baut = m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(_) | Wirkung::Abtragen(_) | Wirkung::Decken(_) | Wirkung::Flicken(_) | Wirkung::Bahre(_))));
            // These are open on one side: who fetches, rests or eats with the brewer is no ghost.
            let offen = |b: &Bau| b.art.offen() || matches!(b.art, Schmiede | Backstube | Salzerei | Braukeller | Steinbruch | Stollen | Muehle);
            let haus = w.bauten.iter().find(|b| {
                !baut
                    && !offen(b)
                    && b.fertig()
                    && m.arbeit != Some(b.id)
                    && !b.art.wehr()
                    && b.drin(m.ort, if b.art == Burg { -1.5 } else { -0.7 })
                    && echt(w) - self.bauten[&b.id].fertig > 40.
            });
            g.im_haus = if frei && haus.is_some() { g.im_haus + 1 } else { 0 };
            if g.im_haus == 4 {
                aus.push(("läuft durch ein Haus".into(), format!("{} | {}", haus.map(was).unwrap(), wer(m))));
            }
            let nass = w.land.y(m.ort) < -0.35
                && w.eisdicke(m.ort) <= 0.
                && !w.bauten.iter().any(|b| b.art == Fischer && b.drin(m.ort, 0.8))
                && !w.bruecken().iter().any(|b| b.hoehe(m.ort).is_some());
            g.nass = if frei && nass { g.nass + 1 } else { 0 };
            if g.nass == 4 {
                aus.push(("läuft durchs Wasser".into(), format!("{:.1} m tief: {}", -w.land.y(m.ort), wer(m))));
            }
            // Standing and circling.
            let ziel = match m.plan().front() {
                Some(Tun::Geh(z) | Tun::Renn(z)) => *z,
                _ => [f32::NAN; 2],
            };
            if !(abstand(g.ziel, ziel) < 0.01) {
                (g.ziel, g.ziel_seit) = (ziel, echt(w));
            }
            let tut = !matches!(m.haltung, Haltung::Stehen | Haltung::Gehen | Haltung::Rennen | Haltung::Klopfen | Haltung::Frieren);
            let darf = !frei || m.krank() || m.wund() > 0 || w.ist_wache(m) || m.hand.is_some() || m.rolle != Rolle::Dorf;
            if abstand(g.anker, m.ort) > 4. || tut || darf {
                (g.anker, g.seit, g.lauf) = (m.ort, echt(w), 0.);
                continue;
            }
            let da = echt(w) - g.seit;
            if da > HALBER_TAG {
                aus.push(("steht einen halben Tag".into(), wer(m)));
            }
            if da > 150. && g.lauf > 100. && m.wer != Wer::Kind {
                aus.push(("kreist auf der Stelle".into(), format!("{:.0} m in {da:.0} s: {}", g.lauf, wer(m))));
            }
            if da > 100. && echt(w) - g.ziel_seit > 180. && m.haltung != Haltung::Klopfen {
                aus.push(("kommt nicht an".into(), format!("seit {:.0} s: {}", echt(w) - g.ziel_seit, wer(m))));
            }
        }
        self.arbeit(w, aus);
    }
    /// Shops with goods and hands work, sites with everything there are finished.
    fn arbeit(&mut self, w: &Welt, aus: &mut Vec<Fund>) {
        if !w.arbeitszeit() || w.alarm() || w.fest > 0. || w.feier.is_some() || self.n % 50 != 0 {
            return;
        }
        let frei = w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).count();
        let wartet = w.bauten.iter().find(|b| !b.fertig() && !b.abriss() && !b.art.wehr() && w.lage(b.id) == Lage::WartetBau(Ware::Stamm) && w.baustoff_fehlt(b));
        let axt = w.leute.iter().any(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Baum(_) | Wirkung::Entasten(..)))));
        self.keine_axt = if wartet.is_some() && !axt && frei >= 3 { self.keine_axt + 5. } else { 0. };
        if self.keine_axt > 400. {
            let huetten = w.bauten.iter().filter(|b| b.art == Holzfaeller).map(|b| format!("{} {:?}", was(b), w.lage(b.id))).collect::<Vec<_>>();
            aus.push(("keiner geht Holz fällen".into(), format!("{:?} bei {frei} Freien, {huetten:?}", wartet.map(was))));
        }
        let zuerst = w.zuerst.and_then(|id| w.bau(id)).filter(|b| !b.fertig()).map(|b| b.id);
        let erstes = zuerst.or_else(|| w.bauten.iter().find(|b| !b.fertig() && !b.art.wehr()).map(|b| b.id));
        for b in &w.bauten {
            let r = self.bauten.get_mut(&b.id).unwrap();
            let zeichen = (b.fortschritt().to_bits(), b.lager().summe());
            if b.fertig() {
                let hand = w.leute.iter().any(|m| m.arbeit == Some(b.id) && m.tauglich() && !w.liegt_im_sterben(m) && m.fuhre == Fuhre::Hand);
                let werkt = matches!(b.art.weise(), Weise::Werk(..) | Weise::Wald | Weise::Angeln | Weise::Bruch | Weise::Stollen);
                let lage = if werkt && b.ruhe > 300. { w.lage(b.id) } else { Lage::Ruht };
                // Trunks lie scattered all over the valley: whoever brings one from far away is at work too.
                let holt = w.leute.iter().any(|m| m.arbeit == Some(b.id) && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(..) | Wirkung::Gib(..)))));
                r.still = if hand && !holt && lage == Lage::Arbeitet { r.still + 5. } else { 0. };
                if r.still > 900. {
                    let l: Vec<_> = w.leute.iter().filter(|m| m.arbeit == Some(b.id)).map(wer).collect();
                    aus.push(("Betrieb hat alles und ruht".into(), format!("{} | {}", was(b), l.join(" | "))));
                }
                let offen = b.stellen() > 0
                    && b.betrieb != Betrieb::Steht
                    && w.tag() >= b.kalt_bis
                    && w.haende(b.id) == 0
                    && !(b.art == Wachturm && w.sold_offen())
                    && frei > 3 + w.haushalte.len() / 6;
                r.leer = if offen { r.leer + 5. } else { 0. };
                if r.leer > 120. {
                    aus.push(("Stelle bleibt leer".into(), format!("{} bei {frei} Freien", was(b))));
                }
                continue;
            }
            r.leer = 0.;
            if r.zeichen != zeichen || frei < 3 || erstes != Some(b.id) || w.vorfall.is_some() {
                (r.zeichen, r.still) = (zeichen, 0.);
                continue;
            }
            let lage = w.lage(b.id);
            let geht = b.abriss() || !matches!(lage, Lage::WartetBau(_)) || !w.baustoff_fehlt(b);
            r.still = if geht { r.still + 5. } else { 0. };
            if r.still > 1000. {
                let art = if b.abriss() {
                    "Abriss ruht"
                } else if matches!(lage, Lage::WartetBau(_)) {
                    "Baustoff ist da und keiner bringt ihn"
                } else {
                    "Baustelle hat alles und ruht"
                };
                aus.push((
                    art.into(),
                    format!(
                        "{} {lage:?} verbaut {:?} weg {:?}, {frei} Freie: {}",
                        was(b),
                        b.verbaut().paare().collect::<Vec<_>>(),
                        w.karte_frei(b.tuer()),
                        w.dorf().filter(|m| m.tauglich() && m.arbeit.is_none()).take(3).map(wer).collect::<Vec<_>>().join(" | ")
                    ),
                ));
            }
        }
    }
    /// Whatever names somebody or something by its number must mean something that is there.
    fn verweise(&mut self, w: &Welt, aus: &mut Vec<Fund>) {
        let mut tot: Vec<(String, String)> = vec![];
        let bau = |id: u32| w.bau(id).is_some();
        let mensch = |id: u32| w.wer(id).is_some();
        let mut sag = |gut: bool, art: &str, was: &dyn Fn() -> String| {
            if !gut {
                tot.push((format!("Verweis {art}"), was()));
            }
        };
        let mut nr = HashSet::new();
        for id in w.leute.iter().map(|m| m.id).chain(w.bauten.iter().map(|b| b.id)).chain(w.dinge.iter().map(|d| d.id)).chain(w.haushalte.iter().map(|h| h.id)) {
            sag(nr.insert(id), "Nummer doppelt", &|| id.to_string());
        }
        sag(w.bauten.windows(2).all(|b| b[0].id < b[1].id), "Bauten ungeordnet", &String::new);
        let mut kommt: HashMap<(u32, Ware), u32> = HashMap::new();
        for m in &w.leute {
            let hier = || wer(m);
            if m.rolle == Rolle::Dorf && m.tot().is_none() {
                sag(w.haushalt(m.haushalt).is_some(), "Mensch ohne Haushalt", &hier);
                sag(m.wer != Wer::Kind || m.arbeit.is_none(), "Kind mit Arbeit", &hier);
                sag(m.arbeit.is_none_or(|a| w.bau(a).is_some_and(|b| b.stellen() > 0)), "Arbeit", &hier);
            }
            sag(m.drin.is_none_or(bau), "drin", &hier);
            sag(m.gegner.is_none_or(mensch), "Gegner", &hier);
            sag(m.hand.is_none_or(|h| w.wer(h).is_some_and(|k| k.hand == Some(m.id))), "Hand", &hier);
            sag(m.ziel.is_none_or(mensch), "Ziel der Wache", &hier);
            sag(m.traegt().is_none_or(|t| t.1 > 0), "trägt null", &hier);
            match m.rolle {
                Rolle::Raeuber(b) if m.tot().is_none() => sag(w.banden.iter().any(|x| x.id == b), "Räuber ohne Bande", &hier),
                _ => {}
            }
            for t in m.plan() {
                let Tun::Tu(_, _, x) = t else { continue };
                use Wirkung::*;
                let gut = match *x {
                    Gib(Stelle::Bau(b), g, n) => {
                        *kommt.entry((b, g)).or_default() += n as u32;
                        bau(b)
                    }
                    Nimm(Stelle::Bau(b), ..)
                    | Rezept(b)
                    | Werkt(b)
                    | Spalten(b)
                    | Fang(b)
                    | Brocken(b)
                    | Feld(b)
                    | Bauen(b)
                    | Decken(b)
                    | Abtragen(b)
                    | Rein(b)
                    | Zapfen(b)
                    | Flicken(b)
                    | Eisloch(b, _)
                    | Gespann(b, _)
                    | Hofwerk(b, _) => bau(b),
                    Nimm(Stelle::Ding(d), ..) => w.dinge.iter().any(|x| x.id == d),
                    Baum(i) => w.land.baeume.get(i as usize).is_some_and(|b| b.gefaellt.is_none()),
                    AnHand(k) | Bahre(k) if matches!(x, AnHand(_)) => mensch(k),
                    _ => true,
                };
                sag(gut, "Plan", &|| format!("{x:?} {}", hier()));
            }
        }
        for b in &w.bauten {
            let hier = || was(b);
            sag(b.abriss() || b.an.is_none_or(|a| bau(a) || b.art == Weg), "lehnt an", &hier);
            sag(w.haende(b.id) <= b.stellen(), "mehr Hände als Plätze", &|| format!("{} von {} {}", w.haende(b.id), b.stellen(), hier()));
            sag(b.lager().summe() <= b.raum().max(b.preis().summe()) + if b.art == Burg { 24 } else { 12 }, "Haus überfüllt", &|| {
                format!("{} von {} {}", b.lager().summe(), b.raum(), hier())
            });
            sag(b.fortschritt().is_finite() && b.geschirr().is_finite(), "keine Zahl", &hier);
            sag(b.lehre.is_none_or(|l| mensch(l.0)), "Lehrling", &hier);
            for g in Ware::ALLE {
                let (ist, soll) = (w.kommt(b.id, g) as u32, kommt.get(&(b.id, g)).copied().unwrap_or(0));
                sag(ist == soll, "Unterwegs falsch gezählt", &|| format!("{} {ist} statt {soll}: {}", g.name(), hier()));
            }
        }
        let mut haeuser = HashSet::new();
        for h in &w.haushalte {
            let n = w.dorf().filter(|m| m.haushalt == h.id && m.tot().is_none()).count();
            let hier = || format!("{} {} haus {:?} mit {n}", h.id, h.name, h.haus);
            sag(n > 0, "Haushalt ohne Leute", &hier);
            sag(h.haus.is_none_or(|b| w.bau(b).is_some_and(|b| b.art == Wohnhaus)), "Haus", &hier);
            sag(h.haus.is_none_or(|b| haeuser.insert(b)), "zwei Haushalte in einem Haus", &hier);
            sag([h.hunger(), h.kalt(), h.laune(), h.glut(), h.trauer(), h.dank()].iter().all(|x| x.is_finite()), "Haushalt keine Zahl", &hier);
        }
        sag(w.zuerst.is_none_or(bau), "Zuerst", &|| format!("{:?}", w.zuerst));
        for t in &w.tragen {
            let hier = || format!("{} Haus {} wen {:?} helfer {:?} {:?} {:.1?}", t.id, t.haus, t.wen, t.helfer, t.stufe, t.ort);
            sag(t.wen.is_none_or(mensch) && t.helfer.is_none_or(|h| h.into_iter().all(mensch)), "Träger", &hier);
            sag(bau(t.haus), "Haus der Trage", &hier);
        }
        for h in &w.haendler {
            sag(w.leute.iter().any(|m| m.rolle == Rolle::Haendler(h.id)), "Händler ohne Mensch", &|| format!("{} {:?}", h.id, h.gast));
        }
        for s in &w.staende {
            sag(s.wer.is_none_or(mensch), "Stand", &|| format!("{:?} {:?}", s.ware, s.wer));
        }
        for b in w.bitten.iter().filter(|b| matches!(b.stand, regeln::wunsch::Stand::Offen | regeln::wunsch::Stand::Versprochen)) {
            sag(mensch(b.mensch) && w.haushalt(b.haushalt).is_some(), "Bitte", &|| format!("{:?} {:?} von {}", b.was, b.stand, b.name));
        }
        for x in &w.meister {
            sag(mensch(x.mensch), "Meister", &|| format!("{:?}", x.mensch));
        }
        if let Some(v) = &w.vorfall {
            sag(mensch(v.mensch) && v.zweiter.is_none_or(mensch), "Vorfall", &|| format!("{:?} {:?} {:?}", v.was, w.wer(v.mensch).map(|m| &m.name), v.zweiter));
        }
        for g in w.graeber.iter().filter(|g| g.offen) {
            // The body is already in the ground while the gravediggers are still filling the grave.
            let graebt = w.leute.iter().any(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Zuschuetten(id)) if *id == g.wer)));
            sag(mensch(g.wer) || graebt, "offenes Grab", &|| g.name.clone());
        }
        if let Some(f) = w.fehde() {
            let hier = || {
                format!(
                    "{:?} {:?} seit {} bis {} ab {} heute {}, bote {:?} bande {}",
                    f.herr,
                    f.stand,
                    f.seit,
                    f.bis,
                    f.ab,
                    w.tag(),
                    f.bote.and_then(|b| w.wer(b)).map(wer),
                    f.bande
                )
            };
            // A letter runs four days, every stage after it a few more.
            sag(w.tag() <= f.bis.max(f.ab) + 8, "Fehde kommt nicht voran", &hier);
            sag(f.freunde.iter().all(|&m| mensch(m)), "Freund in der Fehde", &hier);
            sag(!matches!(f.stand, regeln::fehde::Stand::Lager | regeln::fehde::Stand::Sturm) || w.banden.iter().any(|b| b.id == f.bande), "Fehde ohne Haufen", &hier);
        }
        for &m in &w.fehden.gehen {
            sag(mensch(m), "Heimkehrer der Fehde", &|| m.to_string());
        }
        for b in w.bauten.iter().filter(|b| b.gespann.is_some()) {
            sag(b.art == Ochsenstall && b.gespann.iter().flatten().flatten().all(|x| x.is_finite()), "Gespann", &|| was(b));
        }
        sag(w.taler >= 0, "Schulden", &|| w.taler.to_string());
        // One step of grace: some notes are put right on the second.
        let mut jetzt = HashMap::new();
        for (art, was) in tot {
            let n = self.verweise.get(&(art.clone() + &was.chars().take(6).collect::<String>())).copied().unwrap_or(0) + 1;
            jetzt.insert(art.clone() + &was.chars().take(6).collect::<String>(), n);
            if n >= 3 {
                aus.push((art, was));
            }
        }
        self.verweise = jetzt;
    }
}
