//! What frightens them, what each kind does about it, and where it is safe. Noise passes, fighting and fire keep them away as long as they last.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Schreck {
    Kampf,
    Feuer,
    /// The bell, the horn, a tree that falls.
    Laerm,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Gefahr {
    pub(super) was: Schreck,
    pub(super) ort: Ort,
    /// How far it reaches for a hen.
    pub(super) weit: f32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Antwort {
    /// In, and nothing to be seen of it until it is over.
    Heim,
    /// All in the corner that lies furthest off.
    Ecke,
    /// Between the house and whatever it is, and loud.
    Bellt,
    /// A few steps to the side.
    Weg,
    /// On its feet, head up, towards it.
    Horcht,
    /// Off and out of sight.
    Flieht,
}
pub(super) fn antwort(sorte: Sorte, was: Schreck) -> Antwort {
    use Antwort::*;
    let laut = was == Schreck::Laerm;
    match sorte {
        Sorte::Huhn | Sorte::Katze => {
            if laut {
                Weg
            } else {
                Heim
            }
        }
        Sorte::Schwein if !laut => Heim,
        Sorte::Schaf if !laut => Ecke,
        Sorte::Schwein | Sorte::Schaf | Sorte::Ochse => Horcht,
        Sorte::Hund => Bellt,
        Sorte::Reh | Sorte::Kraehe | Sorte::Fuchs => Flieht,
    }
}
/// How much further than a hen it hears and smells.
fn sinne(sorte: Sorte) -> f32 {
    match sorte {
        Sorte::Reh | Sorte::Fuchs => 2.8,
        Sorte::Kraehe | Sorte::Hund => 1.8,
        Sorte::Schaf => 1.3,
        _ => 1.,
    }
}
/// Everything out there just now that a beast would mind.
pub(super) fn gefahren(welt: &Welt) -> Vec<Gefahr> {
    let mut v: Vec<Gefahr> = vec![];
    let sturm = |b: u32| welt.banden.iter().any(|x| x.id == b && x.stuermt());
    for m in welt.leute.iter().filter(|m| m.tot().is_none() && m.drin.is_none() && (m.gegner.is_some() || matches!(m.rolle, Rolle::Raeuber(b) if sturm(b)))) {
        // A brawl is one thing to run from, not twenty.
        if v.iter().all(|g| abstand(g.ort, m.ort) > 4.) {
            v.push(Gefahr { was: Schreck::Kampf, ort: m.ort, weit: 13. });
        }
    }
    for b in welt.bauten.iter().filter(|b| b.brand() > 0.1) {
        v.push(Gefahr { was: Schreck::Feuer, ort: b.ort, weit: 10. + b.mass()[0].max(b.mass()[1]) / 2. });
    }
    if let Some(b) = welt.glockenlaeuter().and_then(|_| welt.bauten.iter().find(|b| welt.zieht_am_seil(b).is_some())) {
        v.push(Gefahr { was: Schreck::Laerm, ort: b.ort, weit: 13. });
    }
    for b in welt.land.baeume.iter().filter(|b| b.gefaellt.is_some_and(|t| t < 2.)) {
        v.push(Gefahr { was: Schreck::Laerm, ort: b.ort, weit: 12. });
    }
    v
}
/// Something burns or fights here: no place to sit still.
pub fn unruhe(welt: &Welt, ort: Ort) -> bool {
    gefahren(welt).iter().any(|g| g.was != Schreck::Laerm && abstand(g.ort, ort) < g.weit + 4.)
}
/// What this one minds most. The noise it knows already it lets be.
pub(super) fn was_schreckt(v: &[Gefahr], sorte: Sorte, ort: Ort, taub: bool) -> Option<Gefahr> {
    let nah = |g: &&Gefahr| abstand(g.ort, ort) < g.weit * sinne(sorte) && !(taub && g.was == Schreck::Laerm);
    v.iter().filter(nah).min_by(|a, b| ((a.was == Schreck::Laerm), abstand(a.ort, ort)).partial_cmp(&((b.was == Schreck::Laerm), abstand(b.ort, ort))).unwrap()).copied()
}
/// Night, rain and the short days of the winter: whether this kind is where it sleeps.
pub(super) fn zieht_sich_zurueck(sorte: Sorte, w: Wetter) -> bool {
    let kurz = |von: f32, bis: f32| w.winter && !(von..bis).contains(&w.stunde);
    match sorte {
        Sorte::Huhn => w.nacht || w.nass || kurz(10., 15.),
        // A sow likes the mud.
        Sorte::Schwein => w.nacht || kurz(9., 15.5),
        // In the dark it is after the mice.
        Sorte::Katze => w.nass || kurz(10., 21.),
        Sorte::Hund | Sorte::Reh | Sorte::Kraehe => w.nacht || w.nass,
        Sorte::Schaf | Sorte::Ochse => w.nacht,
        Sorte::Fuchs => false,
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Wetter {
    pub(super) nacht: bool,
    pub(super) nass: bool,
    /// Snow lies, or the grass under it is not worth the digging.
    pub(super) winter: bool,
    pub(super) stunde: f32,
}
impl Wetter {
    pub(super) fn von(welt: &Welt) -> Self {
        Self { nacht: welt.nacht(), nass: welt.himmel().faellt(welt.uhr()), winter: !Natur::Weidegras.zeit_im_jahr(welt.uhr()), stunde: welt.stunde() }
    }
}
/// These are gone from sight once they are in.
pub(super) fn schluepft(sorte: Sorte) -> bool {
    matches!(sorte, Sorte::Huhn | Sorte::Schwein | Sorte::Katze)
}
/// A place in the flock, wool on wool: at night in the back corner, else in the one furthest from what they fear.
pub(super) fn pferch(b: &regeln::Bau, nr: u32, vor: Option<Ort>) -> Ort {
    let ecken = [[-1., -1.], [1., -1.], [-1., 1.]];
    let m = b.art.plan().mass;
    let platz = |[x, z]: Ort| {
        let (k, l) = ((nr % 3) as f32 * 1.4, (nr / 3) as f32 * 1.45);
        b.welt([x * (m[0] / 2. - 1.5 - k), z * (m[1] / 2. - 1.5 - l)])
    };
    let e = vor.and_then(|g| ecken.into_iter().max_by(|a, c| abstand(platz(*a), g).total_cmp(&abstand(platz(*c), g)))).unwrap_or(ecken[0]);
    platz(e)
}
/// Out of a burning yard: an open spot on the side away from it.
fn hinaus(von: Ort, vor: Ort, frei: impl Fn(Ort) -> bool) -> Option<Ort> {
    let w = (von[0] - vor[0]).atan2(von[1] - vor[1]);
    [16., 11., 7.].into_iter().flat_map(|r| [0., 0.5, -0.5, 1., -1.].map(|d| [von[0] + r * (w + d).sin(), von[1] + r * (w + d).cos()])).find(|p| frei(*p))
}
/// Where the wood is thickest near by.
fn dickicht(welt: &Welt, ort: Ort) -> Option<Ort> {
    let nah: Vec<Ort> = welt.land.baeume.iter().filter(|b| b.gefaellt.is_none() && b.wuchs > 0.6 && abstand(b.ort, ort) < 45.).map(|b| b.ort).collect();
    let dicht = |p: Ort| nah.iter().filter(|o| abstand(**o, p) < 7.).count();
    let ruhig = |p: &Ort| welt.karte_frei(*p) && welt.bauten.iter().all(|b| abstand(b.ort, *p) > 24.);
    let plaetze = nah.iter().step_by(1 + nah.len() / 60).map(|o| [o[0] + 1.3, o[1] + 0.9]).filter(ruhig);
    // Not across the whole wood for one tree more.
    plaetze.map(|p| (dicht(p) as f32 - 0.12 * abstand(p, ort), p)).filter(|x| x.0 > 0.).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
}
/// The top of a fir for the night, another for each.
fn wipfel(welt: &Welt, ort: Ort, nr: u32) -> Option<(Ort, f32)> {
    let hoch = |b: &&regeln::Baum| b.gefaellt.is_none() && matches!(b.form, 3 | 4) && b.wuchs > 0.7;
    let mut v: Vec<(f32, &regeln::Baum)> = welt.land.baeume.iter().filter(hoch).map(|b| (abstand(b.ort, ort), b)).filter(|x| x.0 < 90.).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.get((nr as usize * 5 + 2) % v.len().clamp(1, 24)).map(|x| (x.1.ort, 0.93 * landschaft::baumhoehe(x.1)))
}
impl Tiere {
    /// What it does about it. True: that is all it does for now. Where it runs to stands in `ziel`.
    pub(super) fn antworte(&mut self, t: &mut Tier, welt: &Welt, g: Gefahr, dt: f32, schlaege: &mut Vec<Schlag>) -> bool {
        let (a, laut) = (antwort(t.sorte, g.was), g.was == Schreck::Laerm);
        if t.hunger.platz.take().is_some() {
            t.hunger.weg.clear();
            (t.ziel, t.eilig) = (None, false);
        }
        match a {
            Antwort::Heim => {
                t.bang = 12. + (t.nr % 5) as f32 * 2.;
                t.anreise.clear();
                return false;
            }
            Antwort::Flieht => return false,
            Antwort::Weg => {
                t.taub = 25.;
                let mauern = &*self.mauern.clone();
                let w = (t.ort[0] - g.ort[0]).atan2(t.ort[1] - g.ort[1]) + (self.z() - 0.5) * 1.6;
                let p = [0., 1., -1.].map(|d| [t.ort[0] + 2.4 * (w + d).sin(), t.ort[1] + 2.4 * (w + d).cos()]);
                if t.noch < 100.
                    && let Some(p) = p.into_iter().find(|p| tritt(welt, mauern, t, *p))
                {
                    (t.ziel, t.eilig, t.flattert) = (Some(p), true, self.z() < 0.4);
                }
                return false;
            }
            Antwort::Ecke => {
                let Some(b) = haus(welt, t.heim) else { return false };
                let p = pferch(b, t.nr, Some(g.ort));
                if abstand(p, t.ort) > 1. {
                    (t.ziel, t.eilig) = (Some(p), true);
                    return false;
                }
            }
            Antwort::Bellt if !laut => {
                // Near enough to be heard, and out of reach. It does not run across the village for it.
                let (d, heim) = (abstand(g.ort, t.ort), haus(welt, t.heim).map_or(t.ort, |b| b.ort));
                let halt = if g.was == Schreck::Feuer { g.weit * 0.9 } else { 7. };
                if t.ziel.is_none() && (t.noch <= 0. || t.clip != "bellen") && (d < halt - 1.5 || d > halt + 2. && abstand(heim, t.ort) < 14.) {
                    let mauern = &*self.mauern.clone();
                    let k = halt / d.max(0.1);
                    let p = [g.ort[0] + (t.ort[0] - g.ort[0]) * k, g.ort[1] + (t.ort[1] - g.ort[1]) * k];
                    t.ziel = futterweg(t.ort, p, |p| tritt(welt, mauern, t, p)).pop();
                    t.eilig = true;
                }
                if t.ziel.is_some() {
                    return false;
                }
            }
            Antwort::Bellt | Antwort::Horcht => (t.ziel, t.eilig) = (None, false),
        }
        if t.ziel.is_some() && t.eilig {
            return false;
        }
        t.ziel = None;
        t.v = 0.;
        if t.noch > 0. && t.clip == "bellen" || self.wendet(t, g.ort, dt) {
            return true;
        }
        if a == Antwort::Bellt {
            // The bell it answers once.
            if laut {
                t.taub = 40.;
            }
            self.stelle(t, "bellen");
            t.noch = 3.7;
            schlaege.push(Schlag { was: "hund", ort: Vector3::new(t.ort[0], 0.5, t.ort[1]), blick: 0. });
        } else {
            // Heads up for a while, then the grass again.
            if laut {
                t.horcht += dt;
                if t.horcht > 4. {
                    (t.horcht, t.taub) = (0., 40.);
                }
            }
            self.stelle(t, "stehen");
            t.noch = 1.;
        }
        true
    }
    /// The way home for the night, out of the rain or out of danger. Whoever is in is not to be seen until it is over.
    pub(super) fn geht_heim(&mut self, t: &mut Tier, welt: &Welt) {
        let Some(b) = haus(welt, t.heim) else {
            self.stelle(t, if t.sorte == Sorte::Katze { "sitzen" } else { "stehen" });
            t.noch = 5.;
            return;
        };
        let lager = nachtlager(welt, b, t.sorte, t.nr);
        let brennt = self.gefahren.iter().find(|g| g.was == Schreck::Feuer && abstand(g.ort, lager) < 9.).copied();
        if let Some(g) = brennt {
            if abstand(t.ort, g.ort) < g.weit {
                let p = hinaus(t.ort, g.ort, |p| welt.karte_frei(p));
                t.ziel = p.and_then(|p| t.naechster(p, |p| welt.karte_frei(p)));
            }
            t.eilig = t.ziel.is_some();
            t.noch = 2.;
            if t.ziel.is_none() {
                self.stelle(t, if t.sorte == Sorte::Katze { "sitzen" } else { "stehen" });
            }
            return;
        }
        t.ziel = (abstand(lager, t.ort) > 0.9).then(|| t.naechster(lager, |p| welt.karte_frei(p))).flatten();
        t.eilig = t.ziel.is_some() && (t.bang > 0. || self.wetter.nass);
        if t.ziel.is_none() {
            // Shut out it waits before the wall and tries again.
            let da = abstand(lager, t.ort) <= 0.9;
            t.noch = if da { 200. } else { 5. };
            if !da {
                self.stelle(t, if t.sorte == Sorte::Katze { "sitzen" } else { "stehen" });
            }
        }
    }
    /// Into the thicket, and there it stands until morning or until the rain is over.
    pub(super) fn unter_baeume(&mut self, t: &mut Tier, welt: &Welt) {
        t.noch = 14. + 10. * self.z();
        if t.lager.is_none_or(|o| abstand(o, t.ort) > 60.) {
            t.lager = dickicht(welt, t.ort).map(|o| [o[0] + 1.5 * (t.nr % 3) as f32, o[1] + 1.1 * (t.nr % 2) as f32]).or(Some(t.ort));
        }
        if let Some(o) = t.lager.filter(|o| abstand(*o, t.ort) > 2.5) {
            t.ziel = t.naechster(o, |p| welt.karte_frei(p));
            t.noch = 1.;
        }
        if t.ziel.is_none() {
            self.stelle(t, "stehen");
        }
    }
    pub(super) fn auf_den_baum(&mut self, t: &mut Tier, welt: &Welt) {
        if t.ast <= 0.
            && let Some((o, hoch)) = wipfel(welt, t.ort, t.nr)
        {
            (t.ziel, t.wipfel, t.eilig) = (Some(o), Some((o, hoch)), true);
            return;
        }
        self.stelle(t, "sitzen");
        t.noch = 8. + 6. * self.z();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use regeln::leute::Rolle;

    fn dorf() -> Welt {
        let mut w = Welt::neu(1);
        for _ in 0..50 {
            w.schritt();
        }
        w
    }
    const ALLES: [Schreck; 3] = [Schreck::Kampf, Schreck::Feuer, Schreck::Laerm];

    #[test]
    fn jede_art_weiss_wohin() {
        use Antwort::*;
        for s in Sorte::ALLE {
            let a = ALLES.map(|x| antwort(s, x));
            assert!(a[0] != Horcht || s == Sorte::Ochse, "{s:?} bleibt mitten im Kampf stehen");
            // Only who has a place to slip into hides.
            assert_eq!(a[..2].contains(&Heim), schluepft(s), "{s:?}");
        }
        let nacht = Wetter { nacht: true, stunde: 1., ..Default::default() };
        let regen = Wetter { nass: true, stunde: 12., ..Default::default() };
        let mittag = Wetter { stunde: 12., ..Default::default() };
        for s in Sorte::ALLE.into_iter().filter(|s| *s != Sorte::Fuchs) {
            assert!(zieht_sich_zurueck(s, nacht) || s == Sorte::Katze, "{s:?} schläft nie");
            assert!(!zieht_sich_zurueck(s, mittag), "{s:?} verschläft den Tag");
        }
        assert!([Sorte::Huhn, Sorte::Katze, Sorte::Hund, Sorte::Reh, Sorte::Kraehe].into_iter().all(|s| zieht_sich_zurueck(s, regen)));
        // In winter they are out at noon and in early.
        for s in [Sorte::Huhn, Sorte::Schwein] {
            let w = |stunde| Wetter { winter: true, stunde, ..Default::default() };
            assert!(!zieht_sich_zurueck(s, w(12.)) && zieht_sich_zurueck(s, w(16.)), "{s:?}");
        }
    }
    #[test]
    fn feuer_und_raeuber_schrecken_in_der_naehe_und_nur_dort() {
        let mut w = dorf();
        assert!(gefahren(&w).iter().all(|g| g.was == Schreck::Laerm), "{:?}", gefahren(&w));
        let ort = w.bauten[1].ort;
        let b = &mut w.bauten[1];
        b.stelle_brand(0.6, b.schaden());
        let v = gefahren(&w);
        let schreckt = |s, weit: f32| was_schreckt(&v, s, [ort[0] + weit, ort[1]], true).map(|g| g.was);
        assert_eq!(schreckt(Sorte::Huhn, 6.), Some(Schreck::Feuer));
        assert_eq!(schreckt(Sorte::Huhn, 40.), None);
        assert_eq!(schreckt(Sorte::Reh, 34.), Some(Schreck::Feuer), "Das Reh riecht den Rauch von weitem");
        // Two who fight are one danger.
        let b = &mut w.bauten[1];
        b.stelle_brand(0., b.schaden());
        let zwei: Vec<usize> = (0..w.leute.len()).filter(|&i| w.leute[i].id != 0 && w.leute[i].rolle == Rolle::Dorf).take(2).collect();
        let [a, b] = zwei[..] else { panic!() };
        let ids = [w.leute[a].id, w.leute[b].id];
        for (i, x, gegen) in [(a, 0., ids[1]), (b, 1., ids[0])] {
            let m = &mut w.leute[i];
            (m.ort, m.drin, m.gegner) = ([x, 60.], None, Some(gegen));
        }
        assert_eq!(gefahren(&w).iter().filter(|g| g.was == Schreck::Kampf).count(), 1);
    }
    /// The bell is news once, the fire stays one.
    #[test]
    fn an_laerm_gewoehnt_man_sich() {
        let g = |was| [Gefahr { was, ort: [0.; 2], weit: 12. }];
        assert!(was_schreckt(&g(Schreck::Laerm), Sorte::Schaf, [3., 0.], false).is_some());
        assert!(was_schreckt(&g(Schreck::Laerm), Sorte::Schaf, [3., 0.], true).is_none());
        assert!(was_schreckt(&g(Schreck::Kampf), Sorte::Schaf, [3., 0.], true).is_some());
        let beides = [g(Schreck::Laerm)[0], Gefahr { was: Schreck::Feuer, ort: [9., 0.], weit: 12. }];
        assert_eq!(was_schreckt(&beides, Sorte::Huhn, [1., 0.], false).unwrap().was, Schreck::Feuer);
    }
    #[test]
    fn die_herde_draengt_sich_in_der_fernen_ecke() {
        let mut w = dorf();
        let id = w.stelle_hin(Art::Weide, [40., 40.], 0.6);
        let b = w.bau(id).unwrap();
        for vor in [None, Some([20., 40.]), Some([60., 40.]), Some([40., 20.]), Some([40., 60.])] {
            let v: Vec<Ort> = (0..8).map(|n| pferch(b, n, vor)).collect();
            assert!(v.iter().all(|p| b.drin(*p, -0.45) && !am_trog(b, *p, *p)), "{v:?}");
            for (i, p) in v.iter().enumerate() {
                assert!(v[..i].iter().all(|q| abstand(*p, *q) > 1.3), "{v:?}");
            }
            if let Some(g) = vor {
                assert!(v.iter().all(|p| abstand(*p, g) > 15.), "{g:?} {v:?}");
            }
        }
    }
    #[test]
    fn die_kraehen_schlafen_hoch_und_jede_woanders() {
        let w = dorf();
        let v: Vec<_> = (0..7).filter_map(|n| wipfel(&w, [0., 0.], n)).collect();
        assert!(!v.is_empty());
        assert!(v.iter().all(|x| (4. ..15.).contains(&x.1)), "{v:?}");
    }
}
