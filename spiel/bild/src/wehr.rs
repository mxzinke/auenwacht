//! Palisades and walls: which shape a piece has among its neighbours, what of it stands,
//! how its leaves hang, and the ladders, trunks and rubble around it.
use crate::formen::{Stoffe, lage, netz, sicht};
use crate::haeuser::Haeuser;
use godot::classes::*;
use godot::prelude::*;
use regeln::bauen::Bau;
use regeln::ring::GANG_Z;
use regeln::{Art, Haltung, Ort, Welt, abstand};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use zimmerei::Wehrbau;

fn bogen(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
/// Where the piece stands: level, on the middle of its ends.
pub fn fuss(welt: &Welt, b: &Bau) -> f32 {
    match &b.wehr {
        Some(w) if b.art != Art::Eckturm => (welt.land.y(w.a) + welt.land.y(w.b)) * 0.5,
        _ => welt.land.y(b.ort),
    }
}
/// The shape of one stage of this piece, cut to fit its neighbours.
pub fn gestalt(welt: &Welt, b: &Bau, stufe: u8) -> Wehrbau {
    let w = b.wehr.as_ref().unwrap();
    let y = fuss(welt, b);
    let nahe = |p: Ort| welt.bauten.iter().filter(move |x| x.id != b.id && x.art != Art::Eckturm && x.wehr.as_ref().is_some_and(|v| abstand(v.a, p) < 0.25 || abstand(v.b, p) < 0.25));
    let zart = match b.art {
        Art::Tor => zimmerei::Art::Tor,
        Art::Eckturm => zimmerei::Art::Eckturm,
        _ => zimmerei::Art::Mauer,
    };
    let mut aus = Wehrbau { laenge: abstand(w.a, w.b).max(0.5), pforte: w.pforte, ..Wehrbau::neu(zart, stufe, b.saat) };
    if b.art == Art::Eckturm {
        aus.laenge = 3.4;
        let (mut arme, mut normale) = (vec![], [0f32; 2]);
        for x in nahe(b.ort) {
            let v = x.wehr.as_ref().unwrap();
            let halb = abstand(v.a, v.b) * 0.5;
            let hier = if abstand(v.a, b.ort) < 0.25 { -1. } else { 1. };
            let p = x.welt([hier * (halb - 1.3), GANG_Z]);
            arme.push(bogen((p[0] - b.ort[0]).atan2(p[1] - b.ort[1]) - b.dreh));
            let (s, c) = x.dreh.sin_cos();
            normale = [normale[0] + s, normale[1] + c];
        }
        if normale[0].hypot(normale[1]) > 0.1 {
            aus.aussen = bogen(normale[0].atan2(normale[1]) - b.dreh);
        }
        aus.arme = match arme[..] {
            [p, q, ..] => [p, q],
            [p] => [p, p],
            _ => [aus.aussen + 2., aus.aussen - 2.],
        };
        aus.tief = 1.6;
        return aus;
    }
    for (k, p) in [w.a, w.b].into_iter().enumerate() {
        aus.grund[k] = welt.land.y(p) - y;
        aus.frei[k] = true;
        if let Some(x) = nahe(p).next() {
            let v = x.wehr.as_ref().unwrap();
            // Drawn the other way round, its outside is ours all the same.
            let verkehrt = if k == 0 { abstand(v.a, p) < 0.25 } else { abstand(v.b, p) < 0.25 };
            let knick = bogen(x.dreh + if verkehrt { PI } else { 0. } - b.dreh);
            // Gates are not mitred, so the wall takes the whole bend.
            let anteil = if x.art == Art::Tor { 1. } else { 0.5 };
            aus.gehrung[k] = (knick * anteil).clamp(-0.95, 0.95).tan();
            aus.frei[k] = x.art != Art::Tor && x.steht_als() != stufe && x.stufe != stufe;
        }
    }
    // Foundations down into every hollow between the ends.
    let l = aus.laenge;
    for i in 0..=8 {
        let t = i as f32 / 8.;
        for z in [-1.4, 0., 1.2] {
            let soll = aus.grund[0] * (1. - t) + aus.grund[1] * t;
            let ist = welt.land.y(b.welt([(t - 0.5) * l, z])) - y;
            aus.tief = aus.tief.max(soll - ist + 0.45);
        }
    }
    aus.tief = (aus.tief * 4.).ceil() / 4.;
    aus.luecke = welt.ring.aufgaenge.iter().find(|a| a.mauer == b.id).map(|a| {
        let (s, c) = b.dreh.sin_cos();
        (a.oben[0] - b.ort[0]) * c - (a.oben[1] - b.ort[1]) * s
    });
    aus
}
/// Changes whenever a shape has to be cut anew.
pub fn stempel(welt: &Welt) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    welt.land.gestalt.hash(&mut h);
    for b in &welt.bauten {
        if let Some(w) = &b.wehr {
            (b.id, b.stufe, w.steht, w.pforte).hash(&mut h);
            [w.a[0], w.a[1], w.b[0], w.b[1]].map(f32::to_bits).hash(&mut h);
        }
    }
    for a in &welt.ring.aufgaenge {
        (a.mauer, a.oben.map(f32::to_bits)).hash(&mut h);
    }
    h.finish()
}
/// The same for one piece.
pub fn schluessel(b: &Wehrbau, steht: Option<u8>) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    let r = |x: f32| (x * 100.).round() as i32;
    (b.stufe, steht, b.saat, b.pforte, b.frei, b.gehrung.map(r), b.grund.map(r), b.arme.map(r), r(b.laenge), r(b.tief), r(b.aussen), b.luecke.map(r)).hash(&mut h);
    h.finish() | 1
}
/// How much of a finished piece is left after what it has been through.
pub fn rest(b: &Bau) -> f32 {
    let Some(w) = &b.wehr else { return 1. };
    // A ram breaks the leaves of a gate and nothing else.
    if b.art == Art::Tor {
        return 1.;
    }
    if w.bruch { 0.34 } else { 1. - 0.5 * (w.schaden * 8.).floor() / 8. }
}
/// How the moving parts hang: the leaves left and right, then the portcullis.
pub fn fluegel(b: &Bau, k: usize, ort: Vector3, auf: f32) -> Transform3D {
    let weich = |t: f32| {
        let t = t.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let Some(w) = &b.wehr else { return Transform3D::new(Basis::IDENTITY, ort) };
    if w.bruch && b.art == Art::Tor {
        // Torn from the hinges, one leaf flat on the ground, the other hanging.
        return match k {
            0 => Transform3D::new(Basis::from_axis_angle(Vector3::UP, 0.35) * Basis::from_axis_angle(Vector3::RIGHT, -1.5), Vector3::new(ort.x + 0.25, 0.07, 0.35)),
            1 => Transform3D::new(Basis::from_axis_angle(Vector3::UP, -1.15) * Basis::from_axis_angle(Vector3::BACK, 0.12), ort),
            // The grating is jammed crooked in the arch; its lower half lies below.
            _ => Transform3D::new(Basis::from_axis_angle(Vector3::BACK, 0.07) * Basis::from_axis_angle(Vector3::RIGHT, 0.05), ort + Vector3::UP * 2.12),
        };
    }
    if b.art == Art::Tor && w.offen < 0.02 && (auf > 0. || w.schaden > 0.) {
        // It gives way a little more with every blow and shakes in the hinges.
        let gibt = 0.1 * w.schaden + 0.07 * auf * (auf * 14.).cos();
        return match k {
            0 => Transform3D::new(Basis::from_axis_angle(Vector3::UP, gibt), ort),
            1 => Transform3D::new(Basis::from_axis_angle(Vector3::UP, -gibt * 0.8), ort),
            _ => Transform3D::new(Basis::from_axis_angle(Vector3::RIGHT, gibt * 0.35), ort),
        };
    }
    let w = w.offen;
    match (b.art, k) {
        (Art::Tor, 0) => Transform3D::new(Basis::from_axis_angle(Vector3::UP, 1.6 * weich(w / 0.5)), ort),
        (Art::Tor, 1) => Transform3D::new(Basis::from_axis_angle(Vector3::UP, -1.6 * weich((w - 0.5) / 0.5)), ort),
        (Art::Tor, _) => Transform3D::new(Basis::IDENTITY, ort + Vector3::UP * 2.35 * weich(w / 0.42)),
        // The little door opens for whoever stands before it.
        _ => Transform3D::new(Basis::from_axis_angle(Vector3::UP, 1.5 * weich(auf)), ort),
    }
}

/// Ladders, the ram, rubble: single things that come and go with the wall.
pub struct Belagerung {
    wurzel: Gd<Node3D>,
    leitern: HashMap<u64, Gd<MeshInstance3D>>,
    formen: HashMap<u32, Gd<ArrayMesh>>,
    ramme: Option<Gd<MeshInstance3D>>,
    /// How the ram is held now, how much of the last hold is left, and where that was.
    wechsel: (u8, f32, Transform3D),
    /// The gate before which the trunk was last swung.
    rammtor: Option<u32>,
    schwung: f32,
}
impl Belagerung {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut wurzel = Node3D::new_alloc();
        wurzel.set_name("Wehr");
        eltern.add_child(&wurzel);
        Self { wurzel, leitern: HashMap::new(), formen: HashMap::new(), ramme: None, wechsel: (0, 0., Transform3D::IDENTITY), rammtor: None, schwung: 0. }
    }
    fn stelle(&mut self, form: u32, stoffe: &Stoffe, t: Transform3D, weit: f32) -> Gd<MeshInstance3D> {
        let mesh = self.formen.entry(form).or_insert_with(|| {
            let bau = match form {
                0..100 => zimmerei::leiter(form as f32 * 0.1),
                200 => zimmerei::ramme(),
                n @ 400.. => zimmerei::torbruch(n % 2 == 1, (n / 2) as u64),
                n => zimmerei::truemmer(n % 2 == 1, (n / 2) as u64),
            };
            netz(&bau.nah, stoffe)
        });
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&*mesh);
        m.set_transform(t);
        m.set_instance_shader_parameter("fortschritt", &1f32.to_variant());
        sicht(&m, 0., weit);
        self.wurzel.add_child(&m);
        m
    }
    /// How far the trunk has swung, -1 drawn back, 1 at the gate.
    pub fn schwung(&self) -> f32 {
        self.schwung
    }
    pub fn zeige(&mut self, welt: &Welt, haeuser: &Haeuser, traeger: [Option<Transform3D>; 2], rammtakt: f32, dt: f32) {
        let mut soll: HashMap<u64, (u32, Transform3D, f32)> = HashMap::new();
        let mut lehne = |id: u64, u: Vector3, o: Vector3| {
            let hoch = (o - u).normalized();
            let quer = Vector3::UP.cross(hoch).normalized();
            let lang = (o - u).length() + 0.5;
            soll.insert(id, (((lang * 10.).round() as u32).min(99), Transform3D::new(Basis::from_cols(quer, hoch, quer.cross(hoch)), u), 130.));
        };
        for (k, a) in welt.ring.aufgaenge.iter().enumerate() {
            let boden = welt.land.y(a.fuss);
            let o = Vector3::new(a.oben[0], welt.gang_y(a.oben), a.oben[1]);
            let u = Vector3::new(a.fuss[0], boden, a.fuss[1]);
            lehne(1 << 32 | (a.mauer as u64) << 4 | k as u64 % 2, u + (o - u) * 0.02, o - (o - u) * 0.1);
        }
        for b in &welt.banden {
            let Some(w) = b.leiter.and_then(|l| welt.bau(l)).filter(|w| w.wehr.is_some()) else { continue };
            let s = if welt.drinnen(w.welt([0., 3.])) { -1. } else { 1. };
            let (f, o) = (w.welt([0., s * 2.05]), w.welt([0., s * 0.5]));
            lehne(2 << 32 | w.id as u64, Vector3::new(f[0], welt.land.y(f), f[1]), Vector3::new(o[0], welt.gang_y(o) + 0.9, o[1]));
        }
        if let Some(t) = traeger[1] {
            // Carried like a beam: its foot behind.
            let b = t.basis * Basis::from_axis_angle(Vector3::RIGHT, FRAC_PI_2);
            soll.insert(2 << 32, (36, Transform3D::new(b, t.origin - t.basis * Vector3::BACK * 1.7), 130.));
        }
        // What was knocked out of a wall lies there until it is mended.
        for b in &welt.bauten {
            if !b.wehr.as_ref().is_some_and(|w| w.bruch || w.schaden > 0.45) {
                continue;
            }
            let stein = (b.steht_als() > 0) as u32;
            let w = b.wehr.as_ref().unwrap();
            if b.art == Art::Tor {
                // Splinters before it, and once it is through, the wreck behind the arch.
                let s = if welt.drinnen(b.welt([0., 3.])) { -1. } else { 1. };
                for (k, z, viel) in [(0, 1.5, 0), (1, -2.3, 1)] {
                    if viel == 1 && !w.bruch {
                        continue;
                    }
                    let o = b.welt([0.5 - 0.8 * k as f32, s * z]);
                    let t = lage(o, welt.land.y(o), b.dreh + if s < 0. { PI } else { 0. });
                    soll.insert(3 << 32 | (b.id as u64) << 4 | k, (400 + viel + 2 * (b.saat % 3) as u32, t, 150.));
                }
                continue;
            }
            for (k, z) in [1.6, -1.8].into_iter().enumerate() {
                let o = b.welt([0.4 - 0.8 * k as f32, z]);
                let t = lage(o, welt.land.y(o) - 0.03, b.dreh + k as f32 * 2. + b.saat as f32);
                soll.insert(3 << 32 | (b.id as u64) << 4 | k as u64, (300 + stein + 2 * (b.saat % 3) as u32, t, 150.));
            }
        }
        self.leitern.retain(|id, m| {
            let da = soll.contains_key(id);
            if !da {
                m.queue_free();
            }
            da
        });
        for (id, (form, t, weit)) in soll {
            match self.leitern.get_mut(&id) {
                Some(m) if m.get_transform() == t => {}
                Some(m) => m.set_transform(t),
                None => {
                    let m = self.stelle(form, &haeuser.stoffe, t, weit);
                    self.leitern.insert(id, m);
                }
            }
        }
        // The trunk: on a shoulder, in eight hands, or left lying.
        self.schwung = 0.;
        let tor = welt.banden.iter().filter(|b| b.lager.is_none() && !b.dieb).find_map(|b| b.tor);
        // The band is gone, the trunk stays: somebody clears it away when nobody looks.
        let gesehen = self.ramme.as_ref().is_some_and(|m| m.get_viewport().and_then(|v| v.get_camera_3d()).is_some_and(|k| k.is_position_in_frustum(m.get_position())));
        self.rammtor = tor.or(self.rammtor.filter(|_| gesehen));
        let Some(tor) = self.rammtor.and_then(|t| welt.bau(t)) else {
            if let Some(mut m) = self.ramme.take() {
                m.queue_free();
            }
            return;
        };
        let s = if welt.drinnen(tor.welt([0., 3.])) { -1. } else { 1. };
        let mut art = 0;
        let t = if welt.leute.iter().filter(|m| m.haltung == Haltung::Ramme).count() > 1 {
            art = 1;
            self.schwung = schwung(rammtakt);
            let o = tor.welt([0., s * (2.75 - 0.42 * self.schwung)]);
            lage(o, welt.land.y(o) + 0.72 + 0.05 * self.schwung.abs(), tor.dreh + if s > 0. { PI } else { 0. })
        } else if let Some(t) = traeger[0] {
            art = 2;
            t
        } else {
            // It drops where it was let go, else it waits before the gate. Beside the fallen, never on them: it rolls to where there is room.
            let vorn = tor.welt([0.1, s * 2.9]);
            let ist = self.ramme.as_ref().map_or(lage(vorn, welt.land.y(vorn) + 0.2, tor.dreh + PI * (s > 0.) as u8 as f32 + 0.12), |m| m.get_transform());
            let (o, z) = (ist.origin, ist.basis.col_c());
            let (si, c) = z.x.atan2(z.z).sin_cos();
            let nah = |p: [f32; 2]| regeln::abstand(p, [o.x, o.z]) < 9.;
            let mut dinge: Vec<([f32; 2], f32)> = welt.land.baeume.iter().filter(|b| nah(b.ort) && b.gefaellt.is_none()).map(|b| (b.ort, 0.6)).collect();
            for m in welt.leute.iter().filter(|m| m.tot.is_some() && nah(m.ort)) {
                dinge.extend((0..8).map(|k| k as f32 * 0.25).map(|r| ([m.ort[0] - r * m.blick.sin(), m.ort[1] - r * m.blick.cos()], 0.62)));
            }
            let frei = |x: f32| {
                dinge.iter().all(|&(p, r)| {
                    let d = [p[0] - o.x, p[1] - o.z];
                    (d[0] * si + d[1] * c).abs() > 2.3 + r || (d[0] * c - d[1] * si - x).abs() > r
                })
            };
            let x = (0..19).map(|k| (k as f32 / 2.).ceil() * if k % 2 == 0 { -0.35 } else { 0.35 }).find(|&x| frei(x)).unwrap_or(0.);
            let boden = |t: f32| {
                let p = [o.x + x * c + t * si, o.z - x * si + t * c];
                Vector3::new(p[0], welt.land.y(p) + 0.2, p[1])
            };
            let (h, v) = (boden(-1.8), boden(1.8));
            let vor = (v - h).normalized();
            let quer = Vector3::UP.cross(vor).normalized();
            let ziel = Transform3D::new(Basis::from_cols(quer, vor.cross(quer), vor), (h + v) * 0.5);
            let weit = ziel.origin.distance_to(o);
            let tempo = if o.y - ziel.origin.y > 0.1 { 3.5 } else { 0.8 };
            let t = ist.interpolate_with(&ziel, if weit > 0.01 { (dt * tempo / weit).min(1.) } else { 1. });
            Transform3D::new(t.basis.orthonormalized(), t.origin)
        };
        match &mut self.ramme {
            Some(m) => {
                // Lifted and laid down within half a second, never with a jump.
                if self.wechsel.0 != art {
                    // Let go, it falls by itself.
                    self.wechsel = (art, (art > 0) as u8 as f32, m.get_transform());
                }
                self.wechsel.1 = (self.wechsel.1 - dt / 0.5).max(0.);
                let u = self.wechsel.1;
                m.set_transform(if u > 0. { t.interpolate_with(&self.wechsel.2, u * u * (3. - 2. * u)) } else { t });
            }
            None => self.ramme = Some(self.stelle(200, &haeuser.stoffe, t, 170.)),
        }
    }
}
/// One swing of the ram takes this long.
pub const TAKT: f32 = 2.;
/// Slowly back, fast forward: -1 to 1, the blow falls at 0.62 of the time.
pub fn schwung(seit: f32) -> f32 {
    let t = (seit / TAKT).rem_euclid(1.);
    if t < 0.42 {
        -(t / 0.42 * FRAC_PI_2).sin()
    } else if t < 0.62 {
        let u = (t - 0.42) / 0.2;
        -1. + 2. * u * u
    } else {
        let u = (t - 0.62) / 0.38;
        1. - u * u * (3. - 2. * u)
    }
}
