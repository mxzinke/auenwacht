use crate::{
    form::radial,
    netz::Netz,
    stoff,
    wald::{ort, satz},
};
use godot::{classes::MultiMesh, prelude::*};
use regeln::{Welt, Zufall};

pub struct Luft {
    schauer: Gd<MultiMesh>,
    laub: Gd<MultiMesh>,
    staub: Gd<MultiMesh>,
    mitte: Vector3,
}

fn teilchen(eltern: &mut Gd<Node3D>, art: i32, anzahl: usize) -> Gd<MultiMesh> {
    let mut m = stoff("luft", &[]);
    m.set_shader_parameter("art", &art.to_variant());
    let mut n = Netz::default();
    for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
        n.punkt(Vector3::new(u - 0.5, v - 0.5, 0.), Vector3::BACK, Color::WHITE, Vector2::new(u, v));
    }
    n.viereck(0, 1, 2, 3);
    let mut mm = satz(eltern, &n.fertig(&m), Vector3::ZERO, anzahl, false, 0.);
    mm.set_custom_aabb(Aabb::new(Vector3::splat(-200.), Vector3::splat(400.)));
    mm.set_visible_instance_count(0);
    mm
}
impl Luft {
    pub fn neu(eltern: &mut Gd<Node3D>) -> Self {
        let mut schauer = teilchen(eltern, 0, 8300);
        let mut z = Zufall(0xb614e1d53);
        for i in 0..8300 {
            let breite = if i % 3 == 0 { 14. } else { 45. };
            let p = Vector3::new(z.zahl(), z.zahl(), z.zahl()) * breite;
            schauer.set_instance_transform(i, Transform3D::new(Basis::IDENTITY, p));
        }
        Self { schauer, laub: teilchen(eltern, 1, 512), staub: teilchen(eltern, 2, 256), mitte: Vector3::splat(1000.) }
    }
    pub fn zeige(&mut self, welt: &Welt, auge: Vector3, niederschlag: f32) {
        self.schauer.set_visible_instance_count((8300. * niederschlag) as i32);
        let herbst = (0.51..0.755).contains(&welt.jahresgang());
        if !herbst {
            self.laub.set_visible_instance_count(0);
        }
        let neu = herbst && (self.mitte.distance_squared_to(auge) > 9. || self.laub.get_visible_instance_count() == 0);
        let mut laub = 0;
        let mut staub = 0;
        for (i, b) in welt.land.baeume.iter().enumerate() {
            if let Some(t) = b.gefaellt {
                if !(1.65..3.3).contains(&t) || staub >= 256 {
                    continue;
                }
                let mut z = Zufall(i as u64 + 3712046);
                for _ in 0..32 {
                    let p = ort(&welt.land, b.ort) + radial(b.sturz) * z.zwischen(1.3, 6.2) * b.wuchs + radial(z.zahl() * std::f32::consts::TAU) * z.zahl();
                    let boden = ort(&welt.land, [p.x, p.z]);
                    self.staub.set_instance_transform(staub, Transform3D::new(Basis::from_scale(Vector3::splat(t - 1.64)), boden));
                    staub += 1;
                }
            } else if neu && b.form < 3 && laub < 512 {
                let p = ort(&welt.land, b.ort);
                if auge.distance_squared_to(p) > 48. * 48. {
                    continue;
                }
                for j in 0..4 {
                    let f = p + radial(j as f32 * 2.4 + b.dreh) * b.wuchs * 1.7;
                    self.laub.set_instance_transform(laub, Transform3D::new(Basis::from_scale(Vector3::splat(b.wuchs)), f));
                    laub += 1;
                }
            }
        }
        if neu {
            self.mitte = auge;
            self.laub.set_visible_instance_count(laub);
        }
        self.staub.set_visible_instance_count(staub);
    }
}
