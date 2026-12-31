//! A ladder against the wall: raised over the head from the meadow, climbed, and over the crest onto the walk.
use crate::bauen::Bau;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::ring::{GANG, GANG_Z};
use crate::trage::weich;
use crate::{Ort, Welt, abstand};

/// By stage (palisade, wall, covered wall), seen from the middle of the wall outwards.
struct Krone {
    /// Where the ladder stands, and how far out it touches.
    fuss: f32,
    lehnt: f32,
    /// Above the boards of the walk: where it touches, and what one has to get over and where that is.
    an: f32,
    hoch: f32,
    mitte: f32,
    /// So much of it looks out above.
    ragt: f32,
}
const KRONEN: [Krone; 3] = [
    Krone { fuss: 1.75, lehnt: 0.25, an: 0.72, hoch: 0.93, mitte: 0., ragt: 0.5 },
    Krone { fuss: 2.05, lehnt: 0.84, an: 0.95, hoch: 0.5, mitte: 0.52, ragt: 0.4 },
    Krone { fuss: 2.05, lehnt: 0.86, an: 1.1, hoch: 0.95, mitte: 0.55, ragt: 0.15 },
];
/// How long it takes to raise it, and which part of that he walks under it.
pub const STELLT: f32 = 3.;
const GEHT: f32 = 0.68;
/// So far from its foot he takes it off the shoulder, and so near he ends.
const WEIT: f32 = 2.6;
const NAH: f32 = 0.45;
/// How high his hands are, on the shoulder and above the head.
const SCHULTER: f32 = 1.42;
const HAENDE: f32 = 1.86;
/// Seconds over the crest.
const DAUER: f32 = 1.6;

/// Where it leans.
pub struct Sturmleiter {
    pub fuss: Ort,
    pub oben: Ort,
    /// Heights of its two ends on the ground and at the crest, and its length.
    pub hoehen: [f32; 2],
    pub lang: f32,
    /// The rung from which one steps over, and where one lands.
    pub absatz: Ort,
    pub innen: Ort,
    hoch: f32,
    mitte: f32,
}
impl Welt {
    pub fn sturmleiter(&self, w: &Bau) -> Sturmleiter {
        let s = self.aussen(w);
        let stufe = w.steht_als().min(2) as usize;
        let k = &KRONEN[stufe];
        // Between two merlons, or at an opening under the roof; the bays are those in zimmerei/src/mauer.rs.
        let l = w.wehr.as_ref().map_or(5., |x| abstand(x.a, x.b));
        let n = l.round().max(1.) as u64;
        let feld = l / n as f32;
        let x = match stufe {
            0 => 0.,
            1 => (n % 2) as f32 * feld * 0.5,
            _ => {
                let mut offen: Vec<f32> = (0..n).filter(|j| (w.saat / 7 + j) % 3 == 2).map(|j| -l * 0.5 + feld * (j as f32 + 0.5)).collect();
                offen.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
                offen.first().copied().unwrap_or(0.)
            }
        };
        let (fuss, oben) = (w.welt([x, s * k.fuss]), w.welt([x, s * k.lehnt]));
        let innen = w.welt([x, GANG_Z]);
        let boden = self.land.y(fuss);
        let gang = self.gang_y(innen);
        let gang = if gang > boden + 0.5 { gang } else { boden + GANG[stufe] };
        let auf = gang + k.an - boden;
        let halt = ((gang - boden) / auf).clamp(0., 1.);
        Sturmleiter {
            fuss,
            oben,
            hoehen: [boden, gang + k.an],
            lang: auf.hypot(k.fuss - k.lehnt) + k.ragt,
            absatz: w.welt([x, s * (k.fuss + (k.lehnt - k.fuss) * halt)]),
            innen,
            hoch: k.hoch,
            mitte: k.mitte * s,
        }
    }
    /// Where he takes the ladder from his shoulder: as far out as there is room for it.
    pub(crate) fn vor_der_leiter(&self, w: &Bau) -> Ort {
        let l = self.sturmleiter(w);
        let z = |d: f32| [0, 1].map(|i| l.fuss[i] + (l.fuss[i] - l.oben[i]) / abstand(l.fuss, l.oben).max(0.1) * d);
        [WEIT, 2.1, 1.6, 1.1].map(z).into_iter().find(|&o| self.karte.frei(o)).unwrap_or(z(NAH))
    }
    /// Hand over hand towards its foot, until it stands nearly upright.
    pub(crate) fn leiter_stellen(&self, m: &mut Mensch, w: u32, dt: f32) {
        let Some(l) = self.bau(w).map(|w| self.sturmleiter(w)) else { return };
        let (d, rest) = (abstand(m.ort, l.fuss), STELLT * GEHT - m.seit);
        if d <= NAH || rest <= 0. {
            m.tempo = 0.;
            return;
        }
        let v = ((d - NAH) / rest.max(dt)).min(1.6);
        let k = v * dt / d;
        m.ort = [0, 1].map(|i| m.ort[i] + (l.fuss[i] - m.ort[i]) * k);
        m.tempo = v;
    }
    /// Somebody raising a ladder: against which wall, how far it is tilted (0 flat on the meadow, 1 leaning), and how much of it is still on the shoulder.
    pub fn leiter_steigt(&self, m: &Mensch, ort: Ort, seit: f32) -> Option<(Sturmleiter, f32, f32)> {
        let Some(Tun::Tu(Haltung::Heben, _, Wirkung::Leiter(w))) = m.plan().front() else { return None };
        let l = self.sturmleiter(self.bau(*w)?);
        let u = seit / STELLT;
        let auf = weich(u / 0.12);
        let unter = (SCHULTER + (HAENDE - SCHULTER) * auf).atan2(abstand(ort, l.fuss).max(NAH) - 0.1);
        let lehnt = std::f32::consts::PI - (l.hoehen[1] - l.hoehen[0]).atan2(abstand(l.fuss, l.oben));
        // It falls against the wall, faster and faster.
        let kippt = ((u - GEHT) / (0.94 - GEHT)).clamp(0., 1.);
        Some((l, unter + (lehnt - unter) * kippt * kippt, 1. - auf))
    }
    /// Somebody between his ladder and the walk: how far he is, and how high above the boards.
    pub fn ueber_die_krone(&self, m: &Mensch) -> Option<(f32, f32)> {
        let (Rolle::Raeuber(b), Some(Tun::Gang(_))) = (m.rolle, m.plan().front()) else { return None };
        let w = self.banden.iter().find(|x| x.id == b && m.hoch >= 1.)?.leiter?;
        let l = self.sturmleiter(self.bau(w)?);
        let weg = abstand(l.absatz, l.innen).max(0.1);
        let [dx, dz] = [0, 1].map(|i| (l.innen[i] - l.absatz[i]) / weg);
        let d = [m.ort[0] - l.absatz[0], m.ort[1] - l.absatz[1]];
        let q = (d[0] * dx + d[1] * dz) / weg;
        if (d[0] * dz - d[1] * dx).abs() > 0.2 || !(-0.02..0.98).contains(&q) {
            return None;
        }
        let krone = (weg + GANG_Z - l.mitte.abs()) / weg;
        let steigt = weich(q / (krone * 0.8));
        let faellt = weich((q - krone - 0.12) / (0.82 - krone));
        Some((q.clamp(0., 1.), l.hoch * steigt * (1. - faellt)))
    }
    pub(crate) fn kronentempo(&self, m: &Mensch) -> Option<f32> {
        self.ueber_die_krone(m)?;
        Some(2. / DAUER)
    }
}

impl crate::Land {
    /// The ladder lies lengthwise on one shoulder. Let the leading rail
    /// pass the stake before turning back, and mind the trailing end too.
    pub(crate) fn leiter_vorbei(&self, karte: &crate::weg::Karte, m: &Mensch, dt: f32) -> Ort {
        let (s, c) = m.blick.sin_cos();
        let mut p = m.ort;
        for marke in self.gebiete.iter().flat_map(|g| &g.marken).filter(|a| a.steht) {
            let (x, z) = (p[0] - marke.ort[0], p[1] - marke.ort[1]);
            let (quer, lang) = (x * c - z * s - 0.35, x * s + z * c);
            // 30 cm each side, six for the pole and a little for the sway.
            if lang.abs() < 3.35 && quer.abs() < 0.5 && karte.frei(marke.ort) {
                let r = (0.5 - quer.abs()).min(dt * 0.85).copysign(quer);
                let q = [p[0] + c * r, p[1] - s * r];
                if karte.tritt(p, q) {
                    p = q;
                }
            }
        }
        p
    }
}
