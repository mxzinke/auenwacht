//! Homes: one family, eight faces. Stone below, timber and plaster above, boards
//! in the gable and a great swept roof over everything.
use super::*;
use dach::Dach;
use ecke::{Decke, Durchlass};
use fachwerk::{TRAUFE, UNTEN, Wand};

/// Top of a stone ground floor.
const DECKE: f32 = 2.74;

#[derive(Clone, Copy, PartialEq)]
enum Eck {
    Ohne,
    /// A stair turret from the ground.
    Turm,
    /// A little room on a stone cup.
    Erker,
}
struct Plan {
    /// The ridge runs along the street.
    quer: bool,
    zwei: bool,
    sockel: f32,
    k: f32,
    dach: (Stoff, V),
    wand: (Stoff, V),
    laden: V,
    /// Plaster and timber in the gable instead of boards.
    putzgiebel: bool,
    balkon: bool,
    eck: Eck,
    gaube: bool,
    /// A gable across the ridge, nearly as high as the roof itself.
    zwerch: bool,
    vordach: bool,
    zierde: u8,
}
pub const TANNE: V = V(0.16, 0.36, 0.2);
pub const ROST: V = V(0.72, 0.17, 0.075);
pub const WACHS: V = V(0.95, 0.46, 0.17);
/// Boards in the sun: paler and less red than the beams.
pub const BRETT: V = V(0.88, 0.48, 0.22);
pub const HONIG: V = V(2.75, 1.93, 0.96);
pub const CREME: V = V(2.7, 2.05, 1.2);
pub const ROSE: V = V(2.62, 1.68, 1.18);
pub const HIMMEL: V = V(1.62, 1.92, 1.95);

fn plan(art: Art, typ: u8) -> Plan {
    let rot = |a: f32, b: f32| (Ziegel, V(ROT.0 * a, ROT.1 * b, ROT.2 * b.min(1.1)));
    let p = Plan {
        quer: false,
        zwei: false,
        sockel: 0.,
        k: 1.2,
        dach: rot(1., 1.),
        wand: (Putz, HONIG),
        laden: TANNE,
        putzgiebel: false,
        balkon: false,
        eck: Eck::Ohne,
        gaube: false,
        zwerch: false,
        vordach: false,
        zierde: typ % 3,
    };
    match (art, typ) {
        (Wohnhaus, 0) => Plan { balkon: true, eck: Eck::Turm, zwerch: true, ..p },
        (Wohnhaus, 1) => Plan { quer: true, sockel: 0.648, k: 0.93, dach: (Schindel, GRAUHOLZ), wand: (Putz, HONIG * 1.03), laden: BLAU, gaube: true, ..p },
        (Wohnhaus, 2) => Plan { zwei: true, k: 1.06, dach: rot(0.9, 0.85), wand: (Putz, CREME), laden: ROST, balkon: true, gaube: true, ..p },
        (Wohnhaus, 3) => Plan { k: 1.36, dach: rot(1.1, 1.3), wand: (Bruchstein, V(0.62, 0.19, 0.08)), laden: WACHS, gaube: true, ..p },
        (Wohnhaus, 4) => {
            Plan { quer: true, zwei: true, k: 0.86, dach: (Schindel, V(0.1, 0.25, 0.5)), wand: (Putz, ROSE), laden: WACHS, putzgiebel: true, eck: Eck::Turm, gaube: true, ..p }
        }
        (Wohnhaus, 5) => Plan { k: 1.22, dach: rot(1., 1.), wand: (Putz, ROSE * 1.05), laden: TANNE * 1.3, vordach: true, zwerch: true, ..p },
        (Wohnhaus, 6) => Plan { zwei: true, sockel: 0.3, k: 1.14, dach: rot(1.05, 1.05), wand: (Putz, HONIG), laden: BLAU, eck: Eck::Erker, balkon: true, ..p },
        (Wohnhaus, _) => Plan { quer: true, k: 0.88, dach: rot(0.95, 1.2), wand: (Putz, HIMMEL), laden: ROST, putzgiebel: true, gaube: true, ..p },
        (Uferhaus, _) => Plan { k: 1.08, dach: (Stroh, reet::REET), wand: (Brett, BRETT), laden: BLAU, balkon: true, ..p },
        (Gaestekammer, _) => Plan { k: 1.2, dach: rot(1., 1.1), wand: (Putz, CREME), laden: ROST, gaube: true, vordach: true, ..p },
        _ => Plan { k: 1.12, dach: (Schindel, GRAUHOLZ * 0.92), wand: (Brett, BRETT * 0.95), laden: TANNE, vordach: true, zierde: 1, ..p },
    }
}

impl Plan {
    /// The same house with what they have elsewhere.
    fn dort(self, m: Option<&mundart::Mundart>, art: Art, typ: u8) -> Self {
        let Some(m) = m else { return self };
        let (dach, wand, laden) = m.wahl(typ as u64 + art as u64);
        // Thatch goes over no dormers and round no turrets.
        let glatt = m.schlicht || dach.0 == Stroh;
        let zwei = if art == Wohnhaus { m.zwei.unwrap_or(self.zwei) } else { self.zwei };
        Self {
            dach,
            wand,
            laden,
            zwei,
            k: m.steil(self.k),
            balkon: m.balkon.unwrap_or(self.balkon),
            // The room on the corner hangs from an upper floor.
            eck: if glatt || self.eck == Eck::Erker && !zwei { Eck::Ohne } else { self.eck },
            gaube: self.gaube && !glatt,
            zwerch: self.zwerch && !glatt,
            ..self
        }
    }
}

/// How high its floor lies.
pub fn boden(art: Art, typ: u8) -> f32 {
    0.46 + plan(art, typ).sockel
}
pub fn haus(w: &mut Werk, bau: &mut Bau, art: Art, typ: u8) {
    let [b, t] = bau.mass;
    let Plan { quer, zwei, sockel, k, dach: (s, c), wand: (stoff, putz), laden, putzgiebel, balkon, eck, gaube: mit_gaube, zwerch, vordach: mit_vordach, zierde } =
        plan(art, typ).dort(w.mundart, art, typ);
    let k = k * w.los.zw(0.96, 1.04);
    let c = c * w.los.zw(0.95, 1.06);
    let putz = putz * w.los.zw(0.95, 1.04);
    // Turrets stand at the right corner, the door keeps to the left.
    let variante = eck == Eck::Ohne && typ.is_multiple_of(2);
    let links = eck != Eck::Ohne || w.los.zw(0., 1.) < 0.5 || zwerch;
    let traufe = TRAUFE + sockel + if zwei { 1.25 } else { 0. };
    // The upper floor stands out over the street, the boards of the gable a little more.
    let kragt = if zwei { 0.2 } else { 0. };
    let vor = if putzgiebel {
        0.
    } else if quer {
        0.09
    } else {
        0.16
    };
    let tiefe = t + 2. * kragt;
    let (spannweite, first, achse) = if quer { (tiefe, b + 2. * vor, -Z) } else { (b, tiefe + 2. * vor, X) };
    if art == Uferhaus {
        for x in [-1., 0., 1.] {
            for z in [-1., 0., 1.] {
                let m = V(x * (b / 2. - 0.2), 0., z * (t / 2. - 0.2));
                w.rund(0.09, Balken, EICHE, m - Y * 0.8, m + Y * 0.36, 0.184);
            }
        }
        w.block(0.153, Bruchstein, STEIN, Y * 0.369, V(b, 0.182, t));
    } else {
        w.block(0.09, Bruchstein, STEIN * 0.92, Y * (sockel * 0.5 - 0.205), V(b - 0.045, 1.19 + sockel, t - 0.045));
        w.block(0.152, Bruchstein, STEIN * 1.2, Y * (0.416 + sockel), V(b, 0.088, t));
        if !zwei {
            ecksteine(w, b, t, 0.36 + sockel);
        }
    }
    // A turret stands so far out on its corner that eaves and verge end at its flanks.
    let durchlass = match eck {
        Eck::Turm => Some(Durchlass { m: V(b / 2. - 0.22, 0., t / 2. - if quer { 0. } else { 0.22 }), r: 1.05, n: 8 }),
        Eck::Erker => Some(Durchlass { m: V(b / 2. - 0.08, 0., tiefe / 2. - 0.08), r: 0.94, n: 8 }),
        Eck::Ohne => None,
    };
    let front = Wand::neu(b, 0, variante);
    let x = front.tuer().unwrap();
    bau.tuer = [x, t / 2. + if sockel > 0.5 { 1.997 } else { 0.98 }];
    // Where wreaths hang and boards are nailed.
    bau.platz("schwelle", V(x, UNTEN + sockel, t / 2. - 0.04), 0.);
    bau.platz("kranz", V(x, UNTEN + sockel + 2.2, t / 2. + kragt + 0.015), 0.);
    let fx = front.fenster().unwrap_or(-x);
    bau.platz("scheibe", V(fx, 2.12 + sockel, t / 2. - if zwei { -0.03 } else { 0.06 }), 0.);
    if zwei {
        erdgeschoss(w, b, t, sockel, x, fx);
        w.block(0.182, Balken, EICHE, Y * (DECKE + sockel - 0.02), V(b, 0.17, tiefe));
        for z in [-1., 1.] {
            let n = if w.nah { 5 } else { 2 };
            for i in 0..n {
                let q = V((b / 2. - 0.2) * (2. * i as f32 / (n - 1) as f32 - 1.), DECKE + sockel - 0.1, t / 2. - 0.06);
                if z > 0. && (q.0 - x).abs() < 0.62 {
                    continue;
                }
                w.lokal(X * 0., X * z, |w| fachwerk::knagge(w, 0.184, HOLZ * 0.72, q, kragt + 0.1, 0.5, 0.18));
            }
        }
    }
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, tiefe) } else { (tiefe, b) };
        let mut wand = Wand::neu(l, i, if i % 2 == 0 { variante } else { links }).laden(laden);
        let mut hoch = sockel;
        if zwei {
            hoch = 0.;
            wand = wand.stock(DECKE + sockel, traufe);
        }
        if !putzgiebel {
            wand = wand.bretter(vor, balkon && i == 0);
        }
        if durchlass.is_some() && i < 2 {
            wand = wand.turm(if i == 0 { 1. } else { -1. });
        }
        let ziegel = stoff == Bruchstein && i != 0;
        let (stoff, farbe) = if ziegel {
            (Putz, CREME)
        } else if art == Forsthuette && i == 0 {
            (Putz, KALK)
        } else {
            (stoff, putz)
        };
        w.lokal(u.kreuz(Y) * (d / 2. - 0.14) + Y * hoch, u, |w| wand.stelle(w, (i % 2 == 0) != quer, k, stoff, farbe, art != Uferhaus && i < 2 && !(typ == 5 && i == 1)));
    }
    let form = Dach::neu(spannweite, first, traufe, k).weit(0.62, 0.36).mit(zierde);
    ecke::mit_durchlass(w, durchlass, |w| w.lokal(X * 0., achse, |w| form.decke(w, s, c)));
    dachdecker::plane(w, bau, if quer { -Z } else { -X }, first, &form);
    if balkon {
        w.lokal(V(0., traufe + 0.02, tiefe / 2. + vor - 0.05), X, |w| fachwerk::balkon(w, X * 0., 1.9, 0.82, vor + 0.02));
    }
    let decke = Decke { form: &form, achse, um: X * 0. };
    if let Some(d) = durchlass {
        if eck == Eck::Turm {
            let rand = 0.22;
            let oben = d.traufe(decke, d.r + rand);
            let hut = match s {
                _ if w.mundart.is_some() => (s, dach::dachton(s, c)),
                _ if zwerch => (Schindel, V(0.1, 0.25, 0.5)),
                Ziegel => (s, dach::dachton(s, c)),
                _ => (Ziegel, dach::dachton(Ziegel, ROT)),
            };
            ecke::treppenturm(w, d, traufe - 0.05, oben, rand, 2.9, hut, if typ == 4 { CREME } else { HIMMEL * 1.1 });
            d.verwahre(w, decke);
        } else {
            ecke::erker(w, d, decke, DECKE + sockel, traufe - 0.1, 2.6, dach::dachton(s, c));
        }
    }
    bau.treppe = Some(treppe(w, x, t, sockel));
    let schlot = achse * (if links { -1.15 } else { 1.15 }) + Y * (traufe + spannweite * k * 0.5 + 0.75) - achse.kreuz(Y) * (first * 0.24);
    dorf::kamin(w, bau, schlot, 0.74);
    w.lokal(X * 0., achse, |w| form.kragen(w, V(schlot.punkt(achse), 0., schlot.punkt(achse.kreuz(Y))), 0.74, s));
    let licht = V(x - x.signum() * 0.74, 2.5 + sockel, t / 2. + 0.16);
    dorf::lampe(w, bau, licht);
    if mit_vordach {
        w.lokal(Y * sockel, X, |w| vordach(w, x, t / 2., (art == Forsthuette).then_some(geweih_an)));
    }
    if mit_gaube {
        // A narrow house carries a small dormer far down, or that one's ridge would stand above its own.
        if art == Gaestekammer {
            let klein = Giebel { halb: 0.6, hoch: 0.95, aussen: 0.38, laengs: 1.03, fenster: 0.27 };
            w.lokal(Y * (traufe - TRAUFE), achse, |w| giebel(w, spannweite, k, 1., s, c, klein));
        } else {
            w.lokal(Y * (traufe - TRAUFE), achse, |w| gaube(w, spannweite, k, if quer { -1. } else { 1. }, s, c, if eck == Eck::Ohne { 1.03 } else { 0.2 }));
        }
    }
    if zwerch {
        // Behind the turret, on the side without a chimney.
        w.lokal(Y * (traufe - TRAUFE), achse, |w| giebel(w, spannweite, k, 1., s, c, Giebel { halb: 1.12, hoch: 1.05, aussen: 0.4, laengs: -1.15, fenster: 0.4 }));
    }
    match art {
        Wohnhaus => {
            if typ == 5 {
                anbau(w, b, t);
            }
            if matches!(typ, 0 | 1 | 3 | 6 | 7) {
                efeu(w, V(if eck == Eck::Ohne { -x.signum() } else { -1. } * (b * 0.5 - 0.37), 0., t * 0.5));
            }
            bau.platz("holz", V(b / 2. + 0.4, 0.15, if typ == 5 { -2.41 } else { -0.4 }), std::f32::consts::FRAC_PI_2);
        }
        Uferhaus => fischerei::am_haus(w, bau.mass, x),
        Gaestekammer => bau.platz("gast", V(x, 0., t / 2. + 1.195), 0.),
        _ => {}
    }
}
/// Big dressed stones hold the corners, long and short in turn.
pub fn ecksteine(w: &mut Werk, b: f32, t: f32, h: f32) {
    let n = (h / 0.4).ceil() as i32;
    let d = h / n as f32;
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            if !w.nah {
                w.block(0.16, Bruchstein, STEIN * 1.35, V(x * (b / 2. - 0.2), h * 0.5 - 0.3, z * (t / 2. - 0.2)), V(0.5, h + 0.6, 0.5));
                continue;
            }
            for i in -2..n {
                let c = if (i + n) % 3 == 1 { V(1.05, 0.5, 0.3) } else { STEIN * w.los.zw(1.2, 1.55) };
                let (l, k) = if i.rem_euclid(2) == 0 { (0.66, 0.4) } else { (0.4, 0.66) };
                let m = V(x * (b / 2. + 0.05 - l * 0.5), d * (i as f32 + 0.5), z * (t / 2. + 0.05 - k * 0.5));
                w.block(0.154 + 0.026 * (i + 2) as f32 / (n + 2) as f32, Bruchstein, c, m, V(l, d - 0.02, k));
            }
        }
    }
}
/// The ground floor of a two-storey house: rubble with arched openings.
fn erdgeschoss(w: &mut Werk, b: f32, t: f32, sockel: f32, tuer: f32, fenster: f32) {
    let h = DECKE + sockel - 0.08;
    let von = 0.4 + sockel;
    for j in 0..3 {
        let d = (h - von) / 3.;
        w.block(0.156 + j as f32 * 0.008, Bruchstein, STEIN, Y * (von + d * (j as f32 + 0.5)), V(b - 0.1, d, t - 0.1));
    }
    ecksteine(w, b - 0.06, t - 0.06, h);
    let stein = STEIN * 1.42;
    w.lokal(Z * (t / 2. - 0.05), X, |w| {
        let p = V(tuer, UNTEN + sockel, 0.);
        fachwerk::bogenrahmen(w, 0.33, Bruchstein, stein, p - Y * 0.1, 0.6, 1.4, 0.2, 0.09);
        fachwerk::rundtuer(w, p, 1.16, 1.9);
    });
    let licht = |w: &mut Werk, u: V, d: f32, x: f32| {
        w.lokal(u.kreuz(Y) * (d / 2. - 0.05), u, |w| {
            fachwerk::rundfenster(w, V(x, 1.42 + sockel, 0.), 0.32, 0.5, stein, true);
        });
    };
    licht(w, X, t, fenster);
    licht(w, -X, t, 0.9);
    for (u, orte) in [(-Z, [-0.24 * t, 0.12 * t]), (Z, [-0.12 * t, 0.2 * t])] {
        for x in orte {
            licht(w, u, b, x);
        }
    }
}
fn stufen(sockel: f32) -> i32 {
    if sockel > 0.5 {
        7
    } else if sockel > 0. {
        4
    } else {
        3
    }
}
/// The steps before a door. Gives back where they are: middle, wall, how many and how high.
pub fn treppe(w: &mut Werk, x: f32, t: f32, sockel: f32) -> [f32; 4] {
    let n = stufen(sockel);
    // Three more lie in the ground and lead down to it where it falls away before the door.
    for j in -2..=n {
        let y = j as f32 * (0.636 + sockel) / n as f32 - if j < 1 { 0.05 } else { 0. };
        let z = t / 2. + (n - j) as f32 * 0.277 + 0.138;
        w.block(0.152 + j.max(0) as f32 * 0.003, Bruchstein, STEIN * 1.25, V(x, (y - 0.85) * 0.5, z), V(1.56, y + 0.85, 0.278));
        let p = V(x, y * 0.5, z);
        if n == 7 && (j == 1 || j == 4 || j == n) {
            for r in [-1., 1.] {
                w.pfahl(0.223, p + V(0.7 * r, y * 0.5, 0.), 0.842, 0.1);
            }
        }
    }
    if n == 7 {
        for r in [-1., 1.] {
            let p = V(x + 0.7 * r, 1.478 + sockel, t / 2. + 0.138);
            w.brett(0.343, HOLZ, p, p + V(0., -(0.636 + sockel) * 6. / 7., 6. * 0.277), 0.114);
        }
    }
    [x, t / 2., n as f32, 0.636 + sockel]
}
fn anbau(w: &mut Werk, b: f32, t: f32) {
    let m = V(b / 2., 0., t * 0.197);
    w.lokal(m, -Z, |w| {
        w.block(0.147, Bruchstein, STEIN, V(0., -0.269, 0.327), V(3.627, 1.062, 0.786));
        for r in [-1., 1.] {
            let p = X * (r * 1.729);
            w.pfahl(0.237, p + V(0., 0.262, 0.646), 2.047, 0.16);
            w.block(0.631, Brett, HOLZ, p + V(0., 1.271, 0.32), V(0.129, 2.01, 0.665));
            w.brett(0.443, EICHE, p + V(0., 2.674, -0.133), p + V(0., 2.183, 0.936), 0.143);
            w.block(0.636, Brett, HOLZ, V(r * 1.194, 1.26, 0.654), V(0.986, 1.997, 0.073));
        }
        for y in [0.343, 1.275, 2.21] {
            w.block(0.365, Balken, EICHE, V(0., y, 0.654), V(3.507, 0.142, 0.164));
        }
        w.block(0.639, Brett, HOLZ, V(0., 0.82, 0.648), V(1.41, 0.824, 0.127));
        w.lokal(Z * 0.648, X, |w| fachwerk::fenster(w, 0., 1.346, 2.139, 1.42, None, false, 0.));
        let a = V(0., 2.674, -0.133);
        let fall = V(0., -0.491, 1.069);
        let oben = fall.kreuz(X).eins();
        w.kasten(0.56, Brett, EICHE, a + fall * 0.5 + oben * 0.087, X * 1.985, oben * 0.053, fall * 0.5);
        let (s, c) = w.deckung(Ziegel, ROT);
        let c = dach::dachton(s, c);
        if w.nah {
            dach::deckung(w, a + oben * 0.163, fall, X * 1.985, s, c);
        } else {
            w.tafel(0.848, s, c, a + fall * 0.5 + oben * 0.17, fall * 0.5, X * 1.985);
        }
    });
}
pub fn vordach(w: &mut Werk, x: f32, z: f32, zier: Option<fn(&mut Werk, V)>) {
    let a = V(x, 3.21, z - 0.114);
    let b = V(x, 2.72, z + 1.41);
    for r in [-1., 1.] {
        let d = X * (r * 0.986);
        w.brett(0.295, EICHE, b + d - Y * (3.65 + w.ursprung.1), b + d, 0.173);
        w.brett(0.537, EICHE, a + d, b + d, 0.166);
    }
    let fall = (b - a) * 1.17;
    let oben = V(0., 0.086, 0.027);
    w.kasten(0.562, Brett, EICHE, a + fall * 0.5 + oben, X * 1.24, oben, fall * 0.5);
    if w.nah {
        dach::deckung(w, a + oben * 2.34, fall, X * 1.24, Schindel, GRAUHOLZ);
    } else {
        w.kasten(0.844, Schindel, GRAUHOLZ, a + fall * 0.5 + oben * 2.34, X * 1.24, oben * 0.47, fall * 0.5);
    }
    let p = V(x, 2.77, z + 1.768);
    w.block(0.855, Balken, EICHE, p - Z * 0.147, V(2.48, 0.243, 0.158));
    if let Some(zier) = zier {
        zier(w, p + Z * 0.02);
    }
}
/// Hammer and iron crossed on the beam, the sign of those who work in stone.
pub fn schlaegel_und_eisen(w: &mut Werk, p: V) {
    for r in [-1., 1.] {
        // The iron lies behind the hammer.
        let p = p + Z * (0.085 + 0.03 * r);
        let (stiel, kopf) = (V(0.62 * r, 0.785, 0.), V(0.785 * r, -0.62, 0.));
        w.brett(0.98, EICHE * 1.9, p - stiel * 0.42, p + stiel * 0.46, 0.05);
        let m = p + stiel * 0.36;
        if r > 0. {
            w.kasten(0.985, Eisen, METALL * 2.2, m, kopf * 0.17, stiel * 0.075, Z * 0.05);
        } else {
            let ring = |x: f32, d: f32| [stiel + Z, stiel - Z, -stiel - Z, -stiel + Z].map(|q| m + kopf * x + q * d);
            w.zug(0.985, Eisen, METALL * 2.2, &[ring(-0.13, 0.045), ring(0.04, 0.05), ring(0.24, 0.008)], false);
        }
    }
}
/// The antlers of a stag on their board, the pride of the forester's lodge.
fn geweih_an(w: &mut Werk, p: V) {
    const HORN: V = V(1.02, 0.66, 0.38);
    let schild: Vec<V> = [(-0.1, 0.13), (-0.13, 0.), (-0.09, -0.12), (0., -0.19), (0.09, -0.12), (0.13, 0.), (0.1, 0.13), (0., 0.17)]
        .iter()
        .map(|&(x, y)| p + V(x * 1.35, y * 1.3, 0.035))
        .collect();
    w.flaeche(0.979, Balken, EICHE * 1.5, &schild);
    for i in 0..schild.len() {
        let (a, b) = (schild[i], schild[(i + 1) % schild.len()]);
        w.flaeche(0.979, Balken, EICHE * 1.2, &[b, a, a - Z * 0.06, b - Z * 0.06]);
    }
    w.block(0.985, Balken, HORN * 1.3, p + V(0., 0., 0.06), V(0.1, 0.17, 0.05));
    // The beam sweeps out and up, the tines stand on its front.
    let stange: &[V] = &[V(0.03, 0.05, 0.07), V(0.13, 0.12, 0.09), V(0.26, 0.22, 0.13), V(0.36, 0.36, 0.17), V(0.39, 0.52, 0.17), V(0.34, 0.68, 0.14)];
    let sprossen: [&[V]; 4] = [
        &[V(0.08, 0.09, 0.09), V(0.1, 0.15, 0.2), V(0.09, 0.27, 0.27)],
        &[V(0.24, 0.2, 0.12), V(0.23, 0.29, 0.22), V(0.2, 0.41, 0.26)],
        &[V(0.36, 0.36, 0.17), V(0.42, 0.44, 0.22), V(0.47, 0.56, 0.22)],
        &[V(0.39, 0.52, 0.17), V(0.46, 0.6, 0.15), V(0.49, 0.71, 0.11)],
    ];
    let zuege = [(stange, 0.06)].into_iter().chain(sprossen.map(|s| (s, 0.042)));
    for (linie, dick) in if w.nah { zuege.collect::<Vec<_>>() } else { zuege.take(1).collect() } {
        for r in [-1., 1.] {
            let n = linie.len() - 1;
            let ringe: Vec<[V; 4]> = (0..=n)
                .map(|i| {
                    let u = (linie[(i + 1).min(n)] - linie[i.saturating_sub(1)]).eins();
                    let x = u.kreuz(Z).eins();
                    let y = u.kreuz(x);
                    let d = dick * 0.5 * (1. - 0.75 * i as f32 / n as f32);
                    [x * d, y * d, -x * d, -y * d].map(|q| linie[i] + q).map(|q| p + V(q.0 * r, q.1, q.2))
                })
                .collect();
            w.zug(0.988, Balken, HORN, &ringe, false);
        }
    }
}
/// Ivy on its way to the eaves: a stem, two side shoots that leave it, and leaves that lie like shingles.
fn efeu(w: &mut Werk, p: V) {
    let farbe = V(0.12, 0.26, 0.045);
    if !w.nah {
        // From afar one leaf for many: without them the wall would go bare on the way out.
        for i in 0..14 {
            let t = i as f32 / 14.;
            let m = p + V((i as f32 * 2.4).sin() * 0.2 * (1. - 0.5 * t), 0.2 + t * 2.9, 0.09);
            let ton = farbe * w.los.zw(0.7, 1.4);
            efeublatt(w, m, (i as f32 * 1.7).sin() * 0.6, 0.46, ton);
        }
        return;
    }
    for (von, bis, seite) in [(0., 3.25, 0.04), (0.35, 2.5, -0.26), (0.75, 2.05, 0.24)] {
        let stelle = |y: f32| {
            let t: f32 = (y - von) / (bis - von);
            p + V(seite * (t * 2.6).min(1.) + (y * 3.1 + seite * 9.).sin() * 0.07, y, 0.055)
        };
        let n = ((bis - von) / 0.098) as i32;
        for i in 0..n {
            let y = von + (bis - von) * i as f32 / n as f32;
            let hier = stelle(y);
            if i % 3 == 0 {
                // Seen from the front alone: the wall is behind it.
                let (oben, dick) = (stelle((y + 0.294).min(bis)), X * 0.013);
                w.flaeche(0.993, Balken, EICHE, &[hier - dick, hier + dick, oben + dick, oben - dick]);
            }
            let r = if i % 2 == 0 { 1. } else { -1. };
            // Young leaves at the top are small and light.
            let jung = ((y - bis + 0.7) / 0.7).max(0.);
            let m = hier + V(r * w.los.zw(0.01, 0.11), w.los.zw(-0.03, 0.05), w.los.zw(0.02, 0.055));
            let ton = farbe * (w.los.zw(0.6, 1.35) * (1. + 0.7 * jung));
            let (dreh, g) = (r * w.los.zw(0., 0.75), w.los.zw(0.17, 0.23) * (1. - 0.45 * jung));
            efeublatt(w, m, dreh, g, ton);
        }
    }
}
/// Five lobes round a rib, the tip down and a little off the wall, so long as `g`.
fn efeublatt(w: &mut Werk, m: V, dreh: f32, g: f32, c: V) {
    let (sn, cs) = dreh.sin_cos();
    let q = |x: f32, y: f32| m + V(x * cs - y * sn, x * sn + y * cs, 0.24 * -y - 0.3 * x.abs()) * g;
    let rand = [(0., 0.), (0.3, 0.16), (0.58, -0.16), (0.27, -0.4), (0., -1.)];
    w.wehend(|w| {
        w.flaeche(0.995, Pflanze, c * 1.12, &rand.map(|(x, y)| q(-x, y)));
        let mut rechts = rand.map(|(x, y)| q(x, y));
        rechts[1..].reverse();
        w.flaeche(0.995, Pflanze, c, &rechts);
    });
}

/// A dormer with a swept roof of its own and an arched window.
pub fn gaube(w: &mut Werk, b: f32, k: f32, r: f32, s: Stoff, c: V, laengs: f32) {
    giebel(w, b, k, r, s, c, Giebel { halb: 0.72, hoch: 1.12, aussen: 0.31, laengs, fenster: 0.33 });
}
/// Half as wide, so high at the sides, so far out of the width of the house and along its ridge.
pub struct Giebel {
    pub halb: f32,
    pub hoch: f32,
    pub aussen: f32,
    pub laengs: f32,
    pub fenster: f32,
}
pub fn giebel(w: &mut Werk, b: f32, k: f32, r: f32, s: Stoff, c: V, Giebel { halb: a, hoch: h, aussen, laengs, fenster }: Giebel) {
    let (u, m) = (w.achse, w.ursprung);
    w.achse = u.kreuz(Y) * (-r);
    w.ursprung = m + u * (r * b * aussen) + u.kreuz(Y) * laengs + Y * (TRAUFE + b * (0.5 - aussen) * k + 0.21);
    let kd = 1.05;
    for j in [-1., 1.] {
        let p = X * (a * j);
        w.brett(0.542, EICHE, p - Y * 0.115, p + Y * h, 0.124);
        w.brett(0.549, EICHE, p + Y * h, p + Y * h - Z * (h / k), 0.145);
        let mut q = [p, p + Y * h, p + Y * h - Z * (h / k)];
        if j < 0. {
            q.reverse();
        }
        w.flaeche(0.67, Brett, w.farben.giebel * 0.75, &q);
        w.brett(0.551, EICHE, p + Y * h, Y * (h + a * kd), 0.122);
    }
    let spitze = h + a * kd;
    debug_assert!(spitze + 0.05 < b * aussen * k, "a dormer above the ridge: {b} {k} {aussen} {spitze}");
    w.block(0.551, Balken, EICHE, Y * h, V(2. * a, 0.121, 0.165));
    let n = if w.nah { 4 } else { 1 };
    for i in 0..n {
        let x = |i: i32| a * (2. * i as f32 / n as f32 - 1.);
        let oben = |x: f32| spitze - x.abs() * kd;
        let (l, r) = (x(i), x(i + 1));
        let ton = w.farben.giebel * w.los.zw(0.78, 1.08);
        let mut ecken = vec![V(l, oben(l), 0.075), V(l, -0.1, 0.075), V(r, -0.1, 0.075), V(r, oben(r), 0.075)];
        if !w.nah {
            ecken.push(V(0., spitze, 0.075));
        }
        w.flaeche(0.671, Brett, ton, &ecken);
    }
    fachwerk::rundfenster(w, V(0., 0.26, 0.075), fenster, fenster + 0.19, HOLZ * 0.72, false);
    // The ridge runs back into the main roof.
    let tief = (spitze + 0.3) / k + 0.1;
    let mitte = w.ursprung;
    w.ursprung = mitte - w.achse.kreuz(Y) * (tief * 0.5 - 0.08);
    let klein = Dach::neu(a * 2. - 0.06, tief, h + 0.03, kd).weit(0.36, 0.26).gaube();
    klein.decke(w, s, c);
    w.achse = u;
    w.ursprung = m;
    Dach::neu(b, 9., TRAUFE, k).weit(0.62, 0.36).kehlen(w, &klein, V(r * b * aussen, TRAUFE + b * (0.5 - aussen) * k + 0.21, laengs), r);
}
