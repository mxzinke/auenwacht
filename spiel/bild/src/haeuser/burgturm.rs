//! The first tower of the castle: of wood, up before the walls are, for the wall waits for stone. From up there one sees smoke that is not ours.
//! It is taken down again under the last tiles, when the towers of stone stand.
use super::*;

/// So much of the castle is still missing when they begin to take the wooden tower down.
const ABBAU: f32 = 0.08;

#[derive(Default)]
pub(super) struct Burgturm {
    steht: Option<(Gd<Node3D>, Vec<Gd<MeshInstance3D>>, f32)>,
    rauch: Option<Gd<GpuParticles3D>>,
}
/// As long as the tower goes up nothing else does: only then come the walls.
pub(super) fn mauern(welt: &Welt, b: &regeln::Bau) -> f32 {
    let bau = welt.burgbaustelle().is_some_and(|x| x.id == b.id) && welt.burgturm().is_some();
    if bau { ((b.fortschritt - regeln::stunde::TURM) / (1. - regeln::stunde::TURM)).max(0.) } else { b.fortschritt }
}
impl Haeuser {
    pub fn burgturm(&mut self, welt: &Welt) {
        let stand = welt.burgbaustelle().zip(welt.burgturm()).map(|(b, (ort, wie))| (b.dreh, ort, wie.min(((1. - b.fortschritt) / ABBAU).clamp(0., 1.))));
        let Some((dreh, ort, wie)) = stand.filter(|s| s.2 > 0.01) else {
            if let Some((mut k, ..)) = self.turm.steht.take() {
                k.queue_free();
            }
            if let Some(mut r) = self.turm.rauch.take() {
                r.queue_free();
            }
            return;
        };
        if self.turm.steht.is_none() {
            let Some(f) = self.form(Art::Wachturm, vorbild(Art::Wachturm), false) else { return };
            let mut k = Node3D::new_alloc();
            k.set_transform(lage(ort, welt.land.y(ort), dreh));
            let mut teile = vec![];
            for (mesh, von, bis, wurf) in [(&f.nah, 0., FERN, Wurf::OFF), (&f.fern, FERN, 0., Wurf::OFF), (&f.schatten, 0., 0., Wurf::SHADOWS_ONLY)] {
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(mesh);
                m.set_cast_shadows_setting(wurf);
                sicht(&m, von, bis);
                m.set_instance_shader_parameter("brand_eigen", &BURGBRAND.to_variant());
                k.add_child(&m);
                teile.push(m);
            }
            crate::formen::eine_mitte(&mut teile[..2]);
            self.wurzel.add_child(&k);
            self.turm.steht = Some((k, teile, -1.));
        }
        let (_, teile, vorher) = self.turm.steht.as_mut().unwrap();
        if *vorher != wie {
            *vorher = wie;
            for t in teile {
                t.set_instance_shader_parameter("fortschritt", &wie.to_variant());
                t.set_lod_bias(if wie < 1. { 1e4 } else { 1. });
            }
        }
        if let Some(o) = welt.fremder_rauch().filter(|_| self.turm.rauch.is_none()) {
            let mut wurzel = self.wurzel.clone();
            let mut r = self.qualm(&mut wurzel, Qualm::Fern, [o[0], landschaft::draussen(&welt.land, o[0], o[1]), o[1]]);
            rauch::qualme(&mut r, true, false);
            self.turm.rauch = Some(r);
        }
    }
}
