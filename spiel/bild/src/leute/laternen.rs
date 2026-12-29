//! Lanterns, torches and the lamp at the belt.
use super::*;

/// The glass that glows, and the light it gives.
pub(super) struct Laterne {
    pub(super) glas: Gd<MeshInstance3D>,
    pub(super) licht: Gd<OmniLight3D>,
}
pub(crate) fn nachtlaterne() -> Gd<OmniLight3D> {
    let mut o = OmniLight3D::new_alloc();
    o.set_color(Color::from_rgb(1., 0.75, 0.43));
    o.set_param(light_3d::Param::RANGE, 7.);
    // Below the glass and with a soft fall, or the hand and the face burn out white.
    o.set_position(Vector3::DOWN * 0.45);
    o.set_param(light_3d::Param::ATTENUATION, 0.85);
    o.set_param(light_3d::Param::ENERGY, 0.);
    o.set_visible(false);
    crate::lampen::melde(&mut o);
    crate::lampen::kerze(&o, None);
    o
}
/// The glass glows from within, only as long as the light is on, and a little beyond itself.
pub(crate) fn nachtglas() -> Gd<MeshInstance3D> {
    let mut glas = CylinderMesh::new_gd();
    glas.set_top_radius(0.0905);
    glas.set_bottom_radius(0.0905);
    glas.set_height(0.2);
    glas.set_radial_segments(6);
    glas.set_rings(1);
    let mut glut = StandardMaterial3D::new_gd();
    glut.set_shading_mode(base_material_3d::ShadingMode::UNSHADED);
    glut.set_albedo(Color::from_rgb(1.9, 1.02, 0.34));
    glas.set_material(&glut);
    let mut netz = MeshInstance3D::new_alloc();
    netz.set_mesh(&glas);
    netz.set_position(Vector3::DOWN * 0.289);
    netz.set_rotation(Vector3::UP * std::f32::consts::FRAC_PI_6);
    netz.set_cast_shadows_setting(Wurf::OFF);
    netz
}

/// Where the left hand closes round a shaft, in the frame of its bone.
pub(super) const FAUST: Vector3 = Vector3::new(0.0047, -0.0728, 0.084);
impl Figur {
    /// The watchman's lantern, the torch of a band, the lamp at the belt while the horn blows. True if that one shows.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn leuchte(
        &mut self,
        m: &Mensch,
        u: &Umstand,
        c: &Clip,
        (p, blick): (Vector3, f32),
        nacht: f32,
        alarm: f32,
        traegt_licht: Option<u32>,
        fackeln: &mut crate::raubzeug::Fackeln,
        feuer: &mut Vec<(u32, Vector3, Vector3, f32)>,
        dt: f32,
    ) -> bool {
        let (&Umstand { welt, art, wacht, .. }, neigt, horn) = (u, self.neigt, u.welt.alarm());
        // The watchman's lantern lights his way, by day it stays at home.
        let laterne = traegt_licht.is_none() && c.zusatz.as_ref().is_some_and(|z| z.geraet == "laterne");
        let verloren = match m.rolle {
            // Until they lift him it lies beside him.
            Rolle::Raeuber(b) if m.tot.is_some() && m.bahre.as_ref().is_none_or(|b| b.hub <= 0.) && self.fackel.is_some() => Some(b),
            _ => None,
        };
        if let Some(bande) = traegt_licht.or(verloren) {
            // In a fight it takes the place of the shield.
            self.ding2.hide();
            if self.fackel.is_none() {
                self.fackel = Some(fackeln.neu(&mut self.knoten));
            }
            let i = self.gestell.find_bone(&format!("{art}_hand_l"));
            if let (Some(x), true) = (&mut self.fackel, i >= 0) {
                let faust = self.gestell.get_bone_global_pose(i) * FAUST;
                // Whoever lies on a slope is tilted with it.
                let kippt = Basis::from_axis_angle(Vector3::RIGHT, neigt);
                let dreh = Basis::from_axis_angle(Vector3::UP, blick) * kippt;
                let boden = |o: Vector3| {
                    let q = p + dreh * o;
                    welt.boden_hoehe([q.x, q.z]) - q.y
                };
                if let Some((licht, hell)) = x.halte(m, faust, kippt, boden, dt) {
                    feuer.push((bande, p + dreh * licht, p, hell));
                }
            }
        } else if let Some(x) = self.fackel.take() {
            x.weg();
        }
        let an = laterne && (nacht > 0.02 || wacht != Wacht::Keine);
        // Both hands busy with something else, the lamp goes to the belt.
        let am_gurt = nacht > 0.02 && !laterne && m.tot.is_none() && welt.ist_wache(m) && (horn || u.licht && wacht != Wacht::Keine);
        if laterne && self.ding2.is_visible() != an {
            self.ding2.set_visible(an);
        }
        if (an || am_gurt && !horn) && self.laterne.is_none() {
            let o = Laterne { glas: nachtglas(), licht: nachtlaterne() };
            self.ding2.add_child(&o.glas);
            self.ding2.add_child(&o.licht);
            self.laterne = Some(o);
        }
        // While the horn blows a few lamps are shared out among all of them, see truppe.rs.
        let ruf = if wacht != Wacht::Keine { alarm } else { 0. };
        if let Some(o) = &mut self.laterne {
            if an != o.glas.is_visible() {
                o.glas.set_visible(an);
            }
            let hell = (an || am_gurt && !horn) && ruf < 1.;
            if hell != o.licht.is_visible() {
                o.licht.set_visible(hell);
            }
            if hell {
                o.licht.set_param(light_3d::Param::ENERGY, 2. * nacht * (1. - ruf));
            }
        }
        if let Some(g) = &mut self.gurtlampe {
            if g.is_visible() != am_gurt {
                g.set_visible(am_gurt);
            }
        } else if am_gurt && let Some(mesh) = geraet("laterne") {
            let mut g = MeshInstance3D::new_alloc();
            g.set_mesh(&mesh);
            sicht(&g, 0., 90.);
            g.add_child(&nachtglas());
            let mut lasche = BoxMesh::new_gd();
            lasche.set_size(Vector3::new(0.09, 0.022, 0.034));
            g.add_child(&leder(&mut lasche, Vector3::new(-0.034, -0.005, 0.)));
            self.knoten.add_child(&g);
            self.gurtlampe = Some(g);
        }
        // Its light goes where the glass is.
        if let Some(o) = &mut self.laterne
            && let Some(wo) = if am_gurt && !horn { self.gurtlampe.as_ref() } else { Some(&self.ding2) }
            && o.licht.get_parent().is_none_or(|p| p.instance_id() != wo.instance_id())
        {
            o.licht.reparent_ex(wo).keep_global_transform(false).done();
        }
        self.flamme = (horn && (am_gurt || an && wacht != Wacht::Keine)).then(|| p + Vector3::UP * 0.8);
        am_gurt
    }
    pub(super) fn gurtlampe_schwingt(&mut self, m: &Mensch, c: &Clip) {
        if let Some(g) = self.gurtlampe.as_mut() {
            // On the left hip, behind the shield. It hangs straight down and swings with every step.
            let becken = self.gestell.get_bone_global_pose(1);
            let takt = self.seit * std::f32::consts::TAU / if c.schleife && c.dauer > 0. { c.dauer } else { 1.5 };
            let schwung = if m.tempo > 0. { 0.2 } else { 0.06 };
            let vorn = becken.basis.col_c();
            let dreh = vorn.x.atan2(vorn.z);
            let hang = Basis::from_axis_angle(Vector3::RIGHT, schwung * takt.sin()) * Basis::from_axis_angle(Vector3::BACK, 0.37 + 0.25 * schwung * (takt * 0.5).cos());
            let haken = becken * self.stufen.sitz.lampe;
            let hang = Basis::from_axis_angle(Vector3::UP, dreh) * hang;
            g.set_transform(Transform3D::new(hang.scaled(Vector3::ONE * 0.8), haken + hang * Vector3::RIGHT * 0.057));
        }
    }
}
