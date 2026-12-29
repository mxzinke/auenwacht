//! Hunger: where each kind eats and where it sleeps.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Futter {
    pub(super) stand: Ort,
    pub(super) blick: f32,
    pub(super) ding: Option<(&'static str, Ort)>,
}

pub(super) struct Hunger {
    pub(super) wert: f32,
    pub(super) platz: Option<Futter>,
    pub(super) weg: Vec<Ort>,
    pub(super) pause: f32,
}
impl Hunger {
    pub(super) fn neu(sorte: Sorte, heim: u32, nr: u32) -> Self {
        // Stagger the first meal without disturbing the flock's random stream.
        let teil = (heim.wrapping_mul(337).wrapping_add(nr * 593 + sorte as u32 * 157)) % 997;
        Self { wert: teil as f32 * 0.00081, platz: None, weg: vec![], pause: 0. }
    }
    pub(super) fn zeit(&mut self, sorte: Sorte, dt: f32) {
        let mahlzeiten = match sorte {
            Sorte::Hund | Sorte::Katze => 3.,
            Sorte::Schaf | Sorte::Reh | Sorte::Huhn => 9.,
            _ => 5.,
        };
        self.wert = (self.wert + dt * 0.65 * mahlzeiten / regeln::TAG).min(1.);
        self.pause = (self.pause - dt).max(0.);
    }
    pub(super) fn friss(&mut self, sorte: Sorte, dt: f32) {
        let dauer = match sorte {
            Sorte::Schaf | Sorte::Reh | Sorte::Ochse => 19.,
            Sorte::Huhn | Sorte::Kraehe => 9.,
            _ => 12.,
        };
        self.wert = (self.wert - dt * 0.65 / dauer).max(0.);
        if self.wert <= 0.10 {
            self.platz = None;
            self.weg.clear();
        }
    }
}

/// Where the water stands on a pasture.
pub(super) const TROG: Ort = [3.756, 3.583];
/// The door is the way of the people: animals keep to its other side.
pub(super) fn neben_der_tuer(b: &regeln::Bau) -> f32 {
    let (t, m) = (b.tuer(), b.ort);
    let (s, c) = b.dreh.sin_cos();
    if (t[0] - m[0]) * c - (t[1] - m[1]) * s > 0. { -1. } else { 1. }
}
/// Where hens and dog spend the night: at coop or kennel, else against the wall beside the door.
pub(super) fn nachtlager(welt: &Welt, b: &regeln::Bau, sorte: Sorte, nr: u32) -> Ort {
    let q = (nr % 4) as f32 * 0.42 - 0.63;
    let heim = if sorte == Sorte::Hund { regeln::hof::Zeug::Hundehuette } else { regeln::hof::Zeug::Huehnerstall };
    let vor = |s: &regeln::hof::Stueck, x: f32| (4..18).map(|k| s.welt([x, s.was.mass()[1] / 2. + k as f32 * 0.1])).find(|&p| welt.karte_frei(p) && !im_mauerwerk(welt, p));
    let eigen = |b: &regeln::Bau| welt.hof(b).into_iter().find(|s| s.was == heim);
    // Hens without a coop of their own go to the neighbours'.
    let nachbar = || {
        let mut v: Vec<_> = mit_vieh(welt).filter(|n| sorte == Sorte::Huhn && matches!(n.art, Art::Wohnhaus | Art::Bauernhof) && abstand(n.ort, b.ort) < 32.).collect();
        v.sort_by(|p, q| abstand(p.ort, b.ort).total_cmp(&abstand(q.ort, b.ort)));
        v.into_iter().find_map(eigen)
    };
    match (if sorte == Sorte::Katze { None } else { eigen(b).or_else(nachbar) }).and_then(|s| vor(&s, if sorte == Sorte::Hund { 0.35 } else { q })) {
        Some(p) => p,
        // In at the door, where else. Only the dog lies down beside it.
        None if schluepft(sorte) => b.tuer(),
        None => b.welt([neben_der_tuer(b) * 1.3 + q, b.art.plan().mass[1] * 0.5 + 0.75]),
    }
}
// Stand behind the muzzle. Both pigs share a trough.
pub(super) fn am_haus(sorte: Sorte, b: &regeln::Bau, nr: u32, groesse: f32) -> Option<Futter> {
    let vorn = b.art.plan().mass[1] * 0.5;
    let (ding, x, z, weite) = match sorte {
        Sorte::Schwein if nr >= FERKEL => return None,
        Sorte::Schwein => {
            let [x, z] = b.sautrog();
            ("futtertrog", x, z, 0.655)
        }
        Sorte::Hund => ("napf", if b.art == Art::Bauernhof { 0.75 } else { neben_der_tuer(b) * 0.36 }, vorn + 1.53, 0.50),
        Sorte::Katze => ("fischrest", neben_der_tuer(b) * 1.45, vorn + 1.38, 0.235),
        // The muzzle at the side of the heap (zimmerei/src/land.rs), not in the middle of it.
        Sorte::Ochse => return Some(Futter { stand: b.welt([-0.54, -0.38]), blick: b.dreh + std::f32::consts::PI + 0.355, ding: None }),
        _ => return None,
    };
    let seite = if sorte == Sorte::Schwein { nr as f32 * 0.92 - 0.46 } else { 0. };
    Some(Futter { stand: b.welt([x + seite, z + weite * groesse]), blick: b.dreh + std::f32::consts::PI, ding: (nr == 0).then(|| (ding, b.welt([x, z]))) })
}

pub(super) fn futterplatz(welt: &Welt, t: &Tier) -> Option<Futter> {
    let ort = t.ort;
    let platz = |stand| Some(Futter { stand, blick: t.blick, ding: None });
    match t.sorte {
        Sorte::Schaf => {
            let b = haus(welt, t.heim)?;
            // Nobody grazes on snow: round the hay, or wait until some is brought.
            if !Natur::Weidegras.zeit_im_jahr(welt.uhr()) {
                let (s, c) = ((t.nr % 8) as f32 * 0.785 + 0.2).sin_cos();
                let [x, z] = regeln::tenne::HEUPLATZ;
                let (heu, stand) = (b.welt([x, z]), b.welt([x + 1.45 * s, z + 1.45 * c]));
                return welt.heu_liegt(b).then(|| Futter { stand, blick: (heu[0] - stand[0]).atan2(heu[1] - stand[1]), ding: None });
            }
            platz(if b.drin(ort, -0.45) { ort } else { b.welt([2., -2.]) })
        }
        Sorte::Huhn => {
            let b = haus(welt, t.heim)?;
            let z = b.art.plan().mass[1] * 0.5;
            (0..10).map(|i| b.welt([((t.nr + i) % 5) as f32 * 0.91 - 1.82, z + 2.35 + (i / 5) as f32])).find(|&p| welt.karte_frei(p) && !im_mauerwerk(welt, p)).and_then(platz)
        }
        // Under the snow there is nothing: buds and bark from the nearest tree.
        Sorte::Reh if !Natur::Weidegras.zeit_im_jahr(welt.uhr()) => {
            let nah = welt.land.baeume.iter().filter(|b| b.gefaellt.is_none() && b.wuchs > 0.3).map(|b| (abstand(b.ort, ort), b.ort));
            let (l, o) = nah.filter(|x| x.0 < 30.).min_by(|a, b| a.0.total_cmp(&b.0))?;
            let k = 1.25 / l.max(0.1);
            let stand = [o[0] + (ort[0] - o[0]) * k, o[1] + (ort[1] - o[1]) * k];
            welt.karte_frei(stand).then(|| Futter { stand, blick: (o[0] - stand[0]).atan2(o[1] - stand[1]), ding: None })
        }
        Sorte::Reh => (welt.karte_frei(ort) && welt.bauten.iter().all(|b| abstand(b.ort, ort) > 20.)).then(|| platz(ort)).flatten(),
        Sorte::Kraehe => {
            let feld = welt.bauten.iter().filter(|b| b.art == Art::Acker && b.fertig()).min_by(|a, b| abstand(ort, a.ort).total_cmp(&abstand(ort, b.ort)));
            platz(feld.map_or(ort, |b| b.welt([((t.nr * 3) % 7) as f32 - 3., (t.nr % 5) as f32 - 2.])))
        }
        _ => am_haus(t.sorte, haus(welt, t.heim)?, t.nr, t.groesse),
    }
}

impl Tiere {
    pub(super) fn mahlzeit(&mut self, t: &mut Tier, welt: &Welt, dt: f32) -> bool {
        if t.hunger.platz.is_none() {
            if t.hunger.wert < 0.75 || t.hunger.pause > 0. {
                return false;
            }
            let Some(platz) = futterplatz(welt, t) else {
                t.hunger.pause = 3.;
                return false;
            };
            t.hunger.platz = Some(platz);
            t.ziel = None;
            t.eilig = false;
            t.noch = 0.;
        }
        let futter = t.hunger.platz.unwrap();
        if t.clip == "liegen" && t.sorte == Sorte::Ochse {
            self.stelle(t, "stehen");
            return true;
        }
        if abstand(t.ort, futter.stand) > 0.105 || t.hoch > 0. {
            if t.ziel.is_none() {
                if t.hunger.weg.is_empty() {
                    t.hunger.weg = match t.sorte {
                        Sorte::Kraehe | Sorte::Schaf | Sorte::Ochse => vec![futter.stand],
                        _ => futterweg(t.ort, futter.stand, |p| welt.karte_frei(p) && self.mauern.hof.frei(p, t.sorte.leib().1 * t.groesse)),
                    };
                }
                t.ziel = t.hunger.weg.pop();
                if t.ziel.is_none() {
                    t.hunger.platz = None;
                    t.hunger.pause = 6.;
                    return false;
                }
                t.eilig = t.sorte == Sorte::Hund && abstand(t.ort, futter.stand) > 5.;
            }
            return false;
        }
        t.ziel = None;
        t.eilig = false;
        if t.sorte.frei() {
            t.v = 0.;
        }
        let dreh = (futter.blick - t.blick + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        t.blick += dreh.clamp(-3.2 * dt, 3.2 * dt);
        if dreh.abs() > 0.12 {
            self.stelle(
                t,
                match t.sorte {
                    Sorte::Katze | Sorte::Kraehe => "sitzen",
                    _ => "stehen",
                },
            );
            return true;
        }
        let clip = match t.sorte {
            Sorte::Hund | Sorte::Katze | Sorte::Schwein | Sorte::Fuchs | Sorte::Ochse => "fressen",
            Sorte::Huhn | Sorte::Kraehe => "picken",
            Sorte::Reh => "aesen",
            Sorte::Schaf => "grasen",
        };
        self.stelle(t, clip);
        t.hunger.friss(t.sorte, dt);
        true
    }
}
