use godot::{
    classes::{Camera3D, DisplayServer, Os, RenderingServer, display_server::VSyncMode, rendering_server::RenderingInfo},
    prelude::*,
};
use landschaft::{Belag, Flaeche, Landschaft};
use regeln::{Land, Welt};

const STUNDEN: [f64; 13] = [5., 6., 7., 9., 12., 15., 17., 18., 18.5, 19., 20., 22., 25.];
const TAGE: [u32; 4] = [1, 6, 9, 14];

struct Natur;
#[gdextension]
unsafe impl ExtensionLibrary for Natur {}

#[derive(GodotClass)]
#[class(base=Node3D)]
struct Schau {
    base: Base<Node3D>,
    szene: Option<(Welt, Landschaft, Gd<Camera3D>)>,
    ziel: String,
    bild: usize,
    ende: usize,
    zeiten: Vec<f64>,
    reihe: bool,
    talbilder: bool,
    ebnen: bool,
}

#[godot_api]
impl INode3D for Schau {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            talbilder: std::env::var_os("TALBILDER").is_some(),
            ebnen: std::env::var_os("EBNEN").is_some(),
            szene: None,
            ziel: String::new(),
            bild: 0,
            ende: 0,
            zeiten: vec![],
            reihe: std::env::var_os("REIHE").is_some(),
        }
    }
    fn ready(&mut self) {
        let args = Os::singleton().get_cmdline_user_args();
        let zahl = |i: usize, d: f32| args.as_slice().get(i).map_or(d, |a| a.to_string().parse().expect("Zahl erwartet"));
        let name = args.as_slice().first().map(|s| s.to_string()).unwrap_or("wiese".into());
        self.ziel = format!("res://bilder/{name}.png");
        self.ende = (zahl(9, 90.) as usize).max(1) + 35;
        if let Ok(zahl) = std::env::var("MSAA") {
            use godot::classes::viewport::Msaa;
            self.base().get_viewport().unwrap().set_msaa_3d(match zahl.as_str() {
                "0" => Msaa::DISABLED,
                "2" => Msaa::MSAA_2X,
                _ => Msaa::MSAA_4X,
            });
        }
        let mut welt = Welt::neu(zahl(8, 42.) as u64);
        welt.zeit = (zahl(7, 4.) + zahl(6, 13.) / 24.) as f64 * regeln::TAG as f64;
        let (x, z, weit, dreh, neig) = (zahl(1, 17.), zahl(2, 20.), zahl(3, 39.), zahl(4, -2.5), zahl(5, 0.64));
        let land = &mut welt.land;
        for i in 0..land.pfad.len() {
            let [u, v] = Land::ort(i);
            let d = (u - 13. - 4. * (v * 0.17).cos()).abs();
            let b = (v - 20. + 2. * (u * 0.31).sin()).abs();
            if u.abs() < 38. && v.abs() < 46. {
                land.pfad[i] = (1.95 - d.min(b)).clamp(0., 1.);
                land.belag[i] = v < 8. && d < 1.6;
            }
        }
        let t = zahl(10, -1.);
        if t >= 0. {
            let b = land.baeume.iter_mut().min_by(|a, b| regeln::abstand(a.ort, [x, z]).total_cmp(&regeln::abstand(b.ort, [x, z]))).unwrap();
            b.gefaellt = Some(t);
            b.sturz = 1.5;
            godot_print!("Fall bei {:?}", b.ort);
        }
        let hoehe = std::env::var("ZIELHOEHE").ok().and_then(|v| v.parse().ok()).unwrap_or(0.6);
        let ziel = Vector3::new(x, land.y([x, z]).max(0.) + hoehe, z);
        let mut ort = ziel + Vector3::new(dreh.sin() * neig.cos(), neig.sin(), dreh.cos() * neig.cos()) * weit;
        ort.y = ort.y.max(land.y([ort.x, ort.z]) + 0.5);
        let mut kamera = Camera3D::new_alloc();
        kamera.set_fov(36.);
        kamera.set_near(0.13);
        kamera.set_far(340.);
        self.base_mut().add_child(&kamera);
        kamera.look_at_from_position(ort, ziel);
        kamera.make_current();
        RenderingServer::singleton().global_shader_parameter_set("blickweite", &ort.distance_to(ziel).to_variant());
        let mut natur = Landschaft::neu(&mut self.to_gd().upcast(), &welt);
        if std::env::var_os("OHNE_SCHATTEN").is_some() {
            for k in self.base().get_children().iter_shared() {
                if let Ok(mut l) = k.try_cast::<godot::classes::DirectionalLight3D>() {
                    l.set_shadow(false);
                }
            }
        }
        if let Ok(name) = std::env::var("OHNE") {
            self.base().get_node_as::<Node3D>(&name).set_visible(false);
        }
        natur.flaechen(&[
            Flaeche { ort: [20., 13.], dreh: 0.16, mass: [10., 8.], art: Belag::Acker { wuchs: 1., reif: true } },
            Flaeche { ort: [17., 27.], dreh: 0.16, mass: [6., 5.], art: Belag::Beet { wuchs: 0.94 } },
            Flaeche { ort: [6., 13.], dreh: 0.16, mass: [6., 7.], art: Belag::Hof },
        ]);
        godot_print!("Tag {} {:.2} Uhr, {:?}", welt.tag(), welt.stunde(), natur.wetter());
        self.szene = Some((welt, natur, kamera));
        DisplayServer::singleton().window_set_vsync_mode(VSyncMode::DISABLED);
        let sicht = self.base().get_viewport().unwrap().get_viewport_rid();
        RenderingServer::singleton().viewport_set_measure_render_time(sicht, true);
    }
    fn process(&mut self, dt: f64) {
        let Some((welt, natur, k)) = self.szene.as_mut() else {
            self.base().get_tree().quit_ex().exit_code(1).done();
            return;
        };
        if self.talbilder {
            let i = self.bild / 7;
            let tal = welt.land.tal as usize;
            let [x, z] = regeln::land::TAELER[tal].klippen[0];
            let orte = [
                [x + 1., z + 4.8, 11., 0.22, 0.64],
                [[29., -38., 29.][tal], [27., 26., 29.][tal], 43., [1.4, -1.3, 1.3][tal], 0.61],
                [0., -7., 92., 0.34, 0.85],
                [-53., 23., 9., 1.4, 0.39],
                [0., -105., 56., 0.2, 0.45],
                [x, z, 39., 0.42, 0.64],
            ];
            let [x, z, weit, winkel, neig]: [f32; 5] = orte[i / 4];
            welt.zeit = (TAGE[i % 4] as f64 + 13. / 24.) * regeln::TAG as f64;
            let ziel = Vector3::new(x, welt.land.y([x, z]).max(0.) + 0.6, z);
            let auge = ziel + Vector3::new(winkel.sin() * neig.cos(), neig.sin(), winkel.cos() * neig.cos()) * weit;
            k.look_at_from_position(auge, ziel);
            RenderingServer::singleton().global_shader_parameter_set("blickweite", &weit.to_variant());
            natur.zeige(welt, k, dt as f32);
            self.bild += 1;
            if self.bild.is_multiple_of(7) {
                let bild = self.base().get_viewport().unwrap().get_texture().unwrap().get_image().unwrap();
                let name = format!("{}-{}-{}.png", self.ziel.trim_end_matches(".png"), i / 4, i % 4);
                assert_eq!(bild.save_png(&name), godot::global::Error::OK);
                if i + 1 == 4 * orte.len() {
                    self.base().get_tree().quit();
                }
            }
            return;
        }
        let nummer = self.bild / 5;
        let tag = TAGE[nummer / STUNDEN.len() % TAGE.len()];
        let stunde = STUNDEN[nummer % STUNDEN.len()];
        if self.reihe {
            welt.zeit = (tag as f64 + stunde / 24.) * regeln::TAG as f64;
        }
        let anheben = self.ebnen && matches!(self.bild, 12 | 19 | 26 | 33 | 40);
        if anheben {
            for z in 115..=141 {
                for x in 115..=141 {
                    let rand = ((14. - (x as f32 - 128.).abs().max((z as f32 - 128.).abs())) / 5.).min(1.);
                    let y = &mut welt.land.hoehe[z * (regeln::N + 1) + x];
                    *y += (3.6 - *y) * rand / (1. + (40 - self.bild) as f32 / 7.);
                }
            }
            welt.land.gestalt += 1;
        }
        let start = std::time::Instant::now();
        natur.zeige(welt, k, dt as f32);
        if anheben {
            godot_print!("EBNEN,{},{} us", self.bild, start.elapsed().as_micros());
        }
        self.bild += 1;
        let sicht = self.base().get_viewport().unwrap();
        let rs = RenderingServer::singleton();
        if self.reihe {
            if self.bild.is_multiple_of(5) {
                let mut bild = sicht.get_texture().unwrap().get_image().unwrap();
                bild.convert(godot::classes::image::Format::RGB8);
                let daten = bild.get_data();
                let summe: u64 = daten.as_slice().as_chunks::<3>().0.iter().map(|p| 2126 * p[0] as u64 + 7152 * p[1] as u64 + 722 * p[2] as u64).sum();
                let mittel = summe as f64 / (daten.len() / 3) as f64 / 10000.;
                let name = format!("{}-{tag:02}-{:04}.png", self.ziel.trim_end_matches(".png"), (stunde * 100.) as u32);
                assert_eq!(bild.save_png(&name), godot::global::Error::OK);
                godot_print!("LICHT,{tag},{:.1},{mittel:.2},{name}", stunde % 24.);
                if nummer + 1 == TAGE.len() * STUNDEN.len() {
                    self.base().get_tree().quit();
                }
            }
            return;
        }
        if self.bild > 35 {
            self.zeiten.push(rs.viewport_get_measured_render_time_gpu(sicht.get_viewport_rid()));
        }
        if self.bild >= self.ende {
            self.zeiten.sort_by(f64::total_cmp);
            let n = self.zeiten.len();
            godot_print!(
                "{} | {} | {} Bilder | GPU p50 {:.2} ms p95 {:.2} ms | {} Aufrufe, {} Dreiecke",
                self.ziel,
                rs.get_video_adapter_name(),
                n,
                self.zeiten[n / 2],
                self.zeiten[n * 95 / 100],
                rs.get_rendering_info(RenderingInfo::TOTAL_DRAW_CALLS_IN_FRAME),
                rs.get_rendering_info(RenderingInfo::TOTAL_PRIMITIVES_IN_FRAME)
            );
            let bild = sicht.get_texture().unwrap().get_image().unwrap();
            assert_eq!(bild.save_png(&self.ziel), godot::global::Error::OK);
            self.base().get_tree().quit();
        }
    }
}
