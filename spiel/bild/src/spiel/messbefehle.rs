//! The orders of a trace that count, measure and take a part of the picture away.
use crate::*;

/// The camera does not look at layer 20: there lies what a measurement has put away.
fn t_kamera_ohne(teile: &mut Option<Teile>) {
    if let Some(t) = teile {
        let m = t.kamera.knoten.get_cull_mask();
        t.kamera.knoten.set_cull_mask(m & !(1 << 19));
    }
}
impl Spiel {
    /// With a word: each piece whose shader is called so. What throws a shadow is counted once more, wherever it stands around the picture.
    pub(crate) fn ecken(&self, wort: &str) {
        let Some(k) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        let (auge, rand) = (k.get_global_position(), k.get_frustum());
        let mut summe: std::collections::BTreeMap<String, [i64; 3]> = Default::default();
        for n in self.base().find_children_ex("*").type_("GeometryInstance3D").owned(false).done().iter_shared() {
            let g = n.cast::<GeometryInstance3D>();
            let kasten = g.get_global_transform() * g.get_aabb();
            let weit = kasten.center().distance_to(auge);
            let (von, bis) = (g.get_visibility_range_begin(), g.get_visibility_range_end());
            if !g.is_visible_in_tree() || weit < von || bis > 0. && weit > bis {
                continue;
            }
            use geometry_instance_3d::ShadowCastingSetting as Wurf;
            let wurf = g.get_cast_shadows_setting();
            let zu_sehen = wurf != Wurf::SHADOWS_ONLY && !rand.iter_shared().any(|e| (0..8).all(|i| e.distance_to(kasten.get_corner(i)) > 0.));
            let wirft = wurf != Wurf::OFF && weit < 110.;
            let (netz, zahl) = if let Ok(m) = g.clone().try_cast::<MeshInstance3D>() {
                (m.get_mesh(), 1)
            } else if let Some(m) = g.clone().try_cast::<MultiMeshInstance3D>().ok().and_then(|m| m.get_multimesh()) {
                (m.get_mesh(), if m.get_visible_instance_count() < 0 { m.get_instance_count() } else { m.get_visible_instance_count() })
            } else {
                continue;
            };
            let Some(netz) = netz.and_then(|n| n.try_cast::<ArrayMesh>().ok()) else { continue };
            for i in 0..netz.get_surface_count() {
                let stoff = g
                    .get_material_override()
                    .or_else(|| netz.surface_get_material(i))
                    .and_then(|m| m.try_cast::<ShaderMaterial>().ok())
                    .and_then(|m| m.get_shader())
                    .map(|s| s.get_path().get_file().to_string())
                    .unwrap_or_default();
                let laenge = match netz.surface_get_array_index_len(i) {
                    0 => netz.surface_get_array_len(i),
                    n => n,
                };
                if !stoff.contains(wort) {
                    continue;
                }
                let name = if wort.is_empty() {
                    String::new()
                } else {
                    format!(
                        "{} {}x{zahl} {:.1} m, {weit:.0} m weg",
                        g.get_path().to_string().chars().rev().take(40).collect::<Vec<_>>().into_iter().rev().collect::<String>(),
                        laenge / 3,
                        kasten.size.length()
                    )
                };
                for was in [Some("").filter(|_| zu_sehen), Some("Schatten ").filter(|_| wirft)].into_iter().flatten() {
                    let e = summe.entry(format!("{was}{stoff:20} {}{name}", if von > 0. { "fern" } else { "" })).or_default();
                    *e = [e[0] + laenge as i64 / 3 * zahl as i64, e[1] + netz.surface_get_array_len(i) as i64 * zahl as i64, e[2] + 1];
                }
            }
        }
        let mut v: Vec<_> = summe.into_iter().collect();
        v.sort_by_key(|e| -e.1[0]);
        v.iter().for_each(|(n, [d, e, z])| godot_print!("SPUR ecken {n:26} {d:9} Dreiecke {e:9} Ecken {z:5} Aufrufe"));
        // The lines above count every mesh in full. This is what was really drawn, with the coarser shapes further off.
        use rendering_server::{ViewportRenderInfo as Was, ViewportRenderInfoType as Wo};
        let sicht = self.base().get_viewport().map(|v| v.get_viewport_rid()).unwrap_or(Rid::Invalid);
        let [bild, schatten] = [Wo::VISIBLE, Wo::SHADOW]
            .map(|wo| [Was::PRIMITIVES_IN_FRAME, Was::DRAW_CALLS_IN_FRAME].map(|was| RenderingServer::singleton().viewport_get_render_info(sicht, wo, was)));
        godot_print!("SPUR ecken gezeichnet: {} Dreiecke in {} Aufrufen im Bild, {} in {} in den Schatten", bild[0], bild[1], schatten[0], schatten[1]);
    }
    pub(crate) fn messung_aus(&mut self) {
        self.messung = None;
        if let Some(t) = &mut self.teile {
            t.tafel.messzeit(None);
        }
        for b in messung::zurueck() {
            self.befehl(&b.split(' ').map(String::from).collect::<Vec<_>>());
        }
        self.malweise();
    }
    pub(crate) fn knipsen(&mut self, cpu_ms: f64) {
        let Some(sicht) = self.base().get_viewport() else { return };
        let Some(b) = &mut self.bilder else { return };
        b.noch -= 1;
        let mut rs = RenderingServer::singleton();
        let v = sicht.clone();
        rs.viewport_set_measure_render_time(v.get_viewport_rid(), true);
        b.cpu.push(cpu_ms);
        b.zeiten.push(rs.viewport_get_measured_render_time_gpu(v.get_viewport_rid()));
        if b.noch > 0 {
            return;
        }
        let bild = v.get_texture().and_then(|t| t.get_image());
        if let Some(bild) = bild {
            bild.save_png(&b.aus);
        }
        let mut z = b.zeiten.split_off(b.zeiten.len() / 2);
        z.sort_by(f64::total_cmp);
        let mut cpu = b.cpu.split_off(b.cpu.len() / 2);
        cpu.sort_by(f64::total_cmp);
        let n = cpu.len();
        godot_print!("Regeln und Bildvorbereitung über {n} Bilder, CPU Median {:.2} ms, P95 {:.2} ms", cpu[n / 2], cpu[n * 95 / 100]);
        let zeichnungen = rs.get_rendering_info(rendering_server::RenderingInfo::TOTAL_DRAW_CALLS_IN_FRAME);
        let ecken = rs.get_rendering_info(rendering_server::RenderingInfo::TOTAL_PRIMITIVES_IN_FRAME);
        godot_print!("Start {} ms, {} Bilder je Sekunde", self.los_ms, Engine::singleton().get_frames_per_second());
        godot_print!("{} GPU {:.1} ms, {zeichnungen} Aufrufe, {ecken} Dreiecke", b.aus, z[z.len() / 2]);
        self.base().get_tree().quit();
    }
    /// Whether this line was one of them.
    pub(crate) fn messbefehl(&mut self, l: &[String]) -> bool {
        let z = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let rest = l[1..].join(" ");
        if l[0] == "bedarf" {
            messung::bedarf(&rest, &self.welt);
            // Count each mesh only once, including those outside the camera.
            let mut netze = std::collections::HashSet::new();
            for k in self.base().find_children_ex("*").type_("GeometryInstance3D").owned(false).done().iter_shared() {
                let mesh = match k.try_cast::<MeshInstance3D>() {
                    Ok(m) => m.get_mesh(),
                    Err(k) => k.try_cast::<MultiMeshInstance3D>().ok().and_then(|m| m.get_multimesh()?.get_mesh()),
                };
                if let Some(m) = mesh {
                    netze.insert(m.instance_id());
                }
            }
            let w = &self.welt;
            godot_print!(
                "SPUR BESTAND {rest} Netze {} Banden {} Dinge {}/{} Gräber {} Taten {} Meldungen {}",
                netze.len(),
                w.banden.len(),
                w.dinge.len(),
                w.dinge.capacity(),
                w.graeber.len(),
                w.taten.len(),
                w.meldungen.len()
            );
            return true;
        }
        // fenster WIDTH HEIGHT: as if somebody pulled at its corner.
        if let ("fenster", Some(mut f)) = (l[0].as_str(), self.base().get_window()) {
            f.set_size(Vector2i::new(z(1) as i32, z(2) as i32));
            return true;
        }
        // messen [lang]: what tells how fast this machine draws, as from the menu.
        if l[0] == "messen" {
            self.post.borrow_mut().push(Wunsch::Messen(rest == "lang"));
            return true;
        }
        // flug [lang]: the flight of "Leistung messen" over the village that is there, ends the game with its numbers.
        if l[0] == "flug" {
            self.messung = Some(if rest == "lang" { messung::Messung::neu(true) } else { messung::Messung::flug() });
            self.teile.iter_mut().for_each(|t| t.kamera.flug = 0.);
            return true;
        }
        // stolpern PART PICTURES: this part of the picture breaks off that often, "Bild" the picture as a whole. The game has to go on.
        if l[0] == "stolpern" {
            heil::stolpern(&l[1..l.len() - 1].join(" "), z(l.len() - 1) as u32);
            return true;
        }
        // einfarbig 1|0: every surface in one grey and without light, or as it was. Corners, steps and smoothing stay.
        if l[0] == "einfarbig" {
            let n = einfarbig::male(self.base().get_tree().get_root().unwrap().upcast(), z(1) > 0.);
            godot_print!("SPUR einfarbig {}: {n}", z(1));
            return true;
        }
        // leer WORD, voll WORD: like fort and zurueck, but only the surfaces with that shader and not the whole mesh they belong to.
        if let ("leer" | "voll", Some(wort)) = (l[0].as_str(), l.get(1)) {
            let n = einfarbig::leere(self.base().get_tree().get_root().unwrap().upcast(), wort, l[0] == "leer");
            godot_print!("SPUR {} {wort}: {n}", l[0]);
            return true;
        }
        // fort [WORD]: hides the branch of that name, whatever is drawn with a shader of that name or everything, zurueck shows it again. For measuring what it costs.
        if l[0] == "fort" || l[0] == "zurueck" {
            if let Some(s) = &mut self.stufen {
                s.sag();
            }
            let wort = l.get(1).cloned().unwrap_or_default();
            let (mut n, mut reihe) = (0, vec![self.base().get_tree().get_root().unwrap().upcast::<Node>()]);
            while let Some(k) = reihe.pop() {
                reihe.extend(k.get_children().iter_shared());
                if !wort.is_empty()
                    && k.get_name().to_string() == wort
                    && let Ok(mut ast) = k.clone().try_cast::<Node3D>()
                {
                    ast.set_visible(l[0] == "zurueck");
                    n += 1;
                    continue;
                }
                let Ok(mut g) = k.try_cast::<GeometryInstance3D>() else { continue };
                let hat = einfarbig::stoffe(&g).iter().any(|m| einfarbig::farbe(m).map(|s| s.get_path().to_string()).unwrap_or_default().contains(&wort));
                if hat {
                    n += 1;
                    let alt = (g.get_layer_mask(), g.get_cast_shadows_setting());
                    if l[0] == "fort" {
                        g.set_meta("fort", &varray![alt.0 as i64, alt.1.ord() as i64].to_variant());
                        g.set_layer_mask(1 << 19);
                        g.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
                    } else if g.has_meta("fort") {
                        let alt: VarArray = g.get_meta("fort").to();
                        g.set_layer_mask(alt.at(0).to::<i64>() as u32);
                        g.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::from_ord(alt.at(1).to::<i64>() as i32));
                        g.remove_meta("fort");
                    }
                }
            }
            if l[0] == "fort" {
                t_kamera_ohne(&mut self.teile);
            }
            godot_print!("SPUR {} {wort}: {n}", l[0]);
            return true;
        }
        // guete schatten QUALITY | blende QUALITY SHAPE | gluehen BICUBIC [LEVEL STRENGTH …] | ssao QUALITY HALF BLUR | linse 0|1: what a finer or coarser finish costs.
        if l[0] == "guete" {
            use rendering_server::*;
            let mut r = RenderingServer::singleton();
            let luft = self.base().get_viewport().and_then(|v| v.find_world_3d()).and_then(|w| w.get_environment());
            match l.get(1).map_or("", |s| s) {
                "blende" => {
                    r.camera_attributes_set_dof_blur_quality(DofBlurQuality::from_ord(z(2) as i32), false);
                    r.camera_attributes_set_dof_blur_bokeh_shape(DofBokehShape::from_ord(z(3) as i32));
                }
                "gluehen" => {
                    r.environment_glow_set_use_bicubic_upscale(z(2) > 0.);
                    if let Some(mut u) = luft {
                        (3..l.len()).step_by(2).for_each(|i| u.set_glow_level(z(i) as i32, z(i + 1)));
                        godot_print!("SPUR gluehen {:?} {}", (0..7).map(|i| u.get_glow_level(i)).collect::<Vec<_>>(), u.is_glow_normalized());
                    }
                }
                "ssao" => r.environment_set_ssao_quality(EnvironmentSsaoQuality::from_ord(z(2) as i32), z(3) > 0., 0.5, z(4) as i32, 50., 300.),
                // linse 1: Godot's own, as far as the view needs one. linse 2 TIMES: ours, so much stronger.
                "linse" if z(2) > 1. => *landschaft::linse::staerke() = z(3),
                "linse" => {
                    if let Some(mut k) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) {
                        k.set_attributes(landschaft::linse::godots().filter(|_| z(2) > 0.).as_ref());
                    }
                }
                "schatten" => r.directional_soft_shadow_filter_set_quality(ShadowQuality::from_ord(z(2) as i32)),
                // ruhe PERCENT: how much of a point comes from its neighbours before a smaller picture is enlarged.
                "ruhe" => landschaft::ruhe::ANTEIL.store(z(2) as u32, std::sync::atomic::Ordering::Relaxed),
                // How many points a coarser shape may be off. 0: always the finest.
                "stufen" => drop(self.base().get_viewport().map(|mut v| v.set_mesh_lod_threshold(z(2)))),
                _ => {}
            }
            return true;
        }
        // lampen SPECULAR: how much the lamps gleam, below 0 they are out.
        if l[0] == "lampen" {
            for o in self.base().find_children_ex("*").type_("OmniLight3D").owned(false).done().iter_shared() {
                let mut o = o.cast::<godot::classes::OmniLight3D>();
                o.set_param(light_3d::Param::SPECULAR, z(1).max(0.));
                if z(1) < 0. {
                    o.set_cull_mask(0);
                    o.set_layer_mask(0);
                    o.set_param(light_3d::Param::RANGE, 0.001);
                }
            }
            return true;
        }
        // tiefe 0|1: how far away everything is instead of the picture, three bytes a point. Says where the camera stands and where it smokes, see werkzeug/auftritt.
        if l[0] == "tiefe" {
            let mut ich = self.base_mut();
            if let Some(mut k) = ich.get_node_or_null("Tiefenblatt") {
                k.queue_free();
                k.set_name("weg");
            }
            if z(1) > 0. {
                let mut s = Shader::new_gd();
                s.set_code("shader_type canvas_item; global uniform sampler2D vorabtiefe : filter_nearest; void fragment() { float d = clamp(textureLod(vorabtiefe, SCREEN_UV, 0.0).r, 0.0, 0.9999999); vec3 b = fract(d * vec3(1.0, 256.0, 65536.0)); COLOR = vec4(floor(b * 256.0) / 255.0, 1.0); }");
                let mut m = ShaderMaterial::new_gd();
                m.set_shader(&s);
                let mut f = ColorRect::new_alloc();
                f.set_material(&m);
                let mut c = CanvasLayer::new_alloc();
                c.set_name("Tiefenblatt");
                c.set_layer(120);
                c.add_child(&f);
                ich.add_child(&c);
                f.set_anchors_and_offsets_preset(control::LayoutPreset::FULL_RECT);
            }
            drop(ich);
            if let Some(t) = &self.teile {
                let k = &t.kamera.knoten;
                let g = k.get_global_transform();
                godot_print!("SPUR Auge {:?} {:?} {:?} {:?} {} {}", g.origin, g.basis.col_a(), g.basis.col_b(), g.basis.col_c(), k.get_fov(), k.get_near());
                for r in self.base().find_children_ex("*").type_("GPUParticles3D").owned(false).done().iter_shared() {
                    let r = r.cast::<GpuParticles3D>();
                    let p = r.get_global_position();
                    if r.is_visible_in_tree() && !k.is_position_behind(p) {
                        godot_print!("SPUR Kamin {:?} {:?} {}", p, k.unproject_position(p), r.is_emitting());
                    }
                }
            }
            return true;
        }
        // shader natur/boden FILE: paints with the text of this file from now on. Two versions in one run, from the same spot.
        if l[0] == "shader" {
            let gut = std::fs::read_to_string(l.get(2).map_or("", |s| s)).map(|t| load::<Shader>(&format!("res://{}.gdshader", l[1])).set_code(&t));
            godot_print!("SPUR {rest} {}", gut.is_ok());
            return true;
        }
        // grenze 88 60: whatever changes its form 88 metres away does so at 60.
        if l[0] == "grenze" {
            for g in self.base().find_children_ex("*").type_("GeometryInstance3D").owned(false).done().iter_shared() {
                let mut g = g.cast::<GeometryInstance3D>();
                if g.get_visibility_range_begin() == z(1) && z(1) > 0. {
                    g.set_visibility_range_begin(z(2));
                }
                if g.get_visibility_range_end() == z(1) {
                    g.set_visibility_range_end(z(2));
                }
            }
            return true;
        }
        // baeume 25 62 250 390: up to 25 metres a group of trees shows its nearest form, up to 62 the middle one, from 250 the one for afar,
        // from 390 the one from across the land.
        if l[0] == "baeume" {
            *landschaft::GRENZEN.lock().unwrap_or_else(|e| e.into_inner()) = [z(1), z(2), if l.len() > 3 { z(3) } else { 250. }, if l.len() > 4 { z(4) } else { 390. }];
            return true;
        }
        // ecken: how many triangles the camera sees, by shader and mesh. What costs most stands first.
        if l[0] == "ecken" {
            self.ecken(&rest);
            return true;
        }
        // wert NAME X …: other values of the light, see landschaft::licht.
        if let ("wert", Some(t)) = (l[0].as_str(), &mut self.teile) {
            for p in l[1..].chunks(2) {
                t.natur.stelle(&p[0], p[1].parse().unwrap_or(0.));
            }
            return true;
        }
        // mess NAME: in which picture the next order shows, see klickprobe.rs.
        if l[0] == "mess" {
            self.probe = Some(klickprobe::Klickprobe::neu(rest));
            return true;
        }
        // masse [WORDS BUTTONS]: what is smaller than that, in points of the window.
        if let ("masse", Some(t)) = (l[0].as_str(), &self.teile) {
            let k = self.spur.as_ref().map_or(1., |s| s.mass);
            let bis = |i: usize, sonst: f32| if z(i) > 0. { z(i) } else { sonst };
            godot_print!("SPUR Maße {:?}: {}", self.blatt, klickprobe::masse(&t.tafel.wurzel, k, bis(1, 16.), bis(2, 28.)));
            return true;
        }
        // zaehle LABEL: the graphics time of the next thirty pictures. msaa N, teil NODE 0|1 to try what costs what.
        if l[0] == "zaehle" {
            self.zaehlt = Some((rest, vec![]));
            return true;
        }
        // rast 0|1|2: a trace lets the machine rest as in the game, with 2 as if another window were in front.
        if l[0] == "rast" {
            self.spur.iter_mut().for_each(|s| s.rast = z(1) as u8);
            return true;
        }
        // profil NAME [PICTURES]: what they cost on the processor.
        if l[0] == "profil" {
            profil::beginne(&l[1], z(2).max(30.) as usize);
            return true;
        }
        // teil NODE 0|1: a part of the picture away or back, to see what it costs. halt NODE 0|1: only its movement.
        if let ("teil" | "halt", Some(n)) = (l[0].as_str(), l.get(1).and_then(|n| self.base().find_child_ex(n).owned(false).done())) {
            let mut n = n.cast::<Node3D>();
            if l[0] == "teil" {
                n.set_visible(z(2) > 0.);
            } else {
                n.set_process_mode(if z(2) > 0. { node::ProcessMode::INHERIT } else { node::ProcessMode::DISABLED });
            }
            return true;
        }
        // knoten: which kinds of nodes there are, how many are seen, and who among them works in every picture.
        if l[0] == "knoten" {
            let mut arten: std::collections::BTreeMap<String, [usize; 4]> = Default::default();
            let mut reihe = vec![self.base().get_tree().get_root().unwrap().upcast::<Node>()];
            while let Some(k) = reihe.pop() {
                reihe.extend(k.get_children_ex().include_internal(true).done().iter_shared());
                let n = arten.entry(k.get_class().to_string()).or_default();
                n[0] += 1;
                if n[0] == 1 {
                    godot_print!("KNOTEN {:<28} etwa {}", k.get_class(), k.get_path());
                }
                let sieht = k.clone().try_cast::<Node3D>().map(|n| n.is_visible_in_tree()).or_else(|k| k.try_cast::<CanvasItem>().map(|n| n.is_visible_in_tree())).unwrap_or(false);
                n[1] += sieht as usize;
                n[2] += (k.is_processing() || k.is_processing_internal()) as usize;
                n[3] += (k.is_physics_processing() || k.is_physics_processing_internal()) as usize;
            }
            for (a, [n, da, tut, takt]) in arten {
                godot_print!("KNOTEN {a:<28}{n:>6} da, {da:>5} zu sehen, {tut:>5} je Bild, {takt:>5} je Takt");
            }
            return true;
        }
        // starr 1: nothing moves any more, not even water and smoke. Two pictures of it can be compared point by point.
        if l[0] == "starr" {
            Engine::singleton().set_time_scale(1. - z(1).min(1.) as f64);
            return true;
        }
        // ausschnitt X Y WIDTH HEIGHT FILE: that part of the picture as it was drawn last. Quick enough for sixty in a row.
        if l[0] == "ausschnitt" {
            let teil = Rect2i::from_components(z(1) as i32, z(2) as i32, z(3) as i32, z(4) as i32);
            if let Some(b) = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image()).and_then(|b| b.get_region(teil)) {
                b.save_png(&l[5..].join(" "));
            }
            return true;
        }
        // durchgang [0|1 0|1]: with our own Godot, settle the edges within the pass, and draw everything in one. Without numbers it only tells.
        if l[0] == "durchgang" {
            if l.len() > 2 {
                landschaft::vorab::durchgaenge(z(1) > 0., z(2) > 0.);
            }
            let (nass, stuecke) = landschaft::vorab::nass();
            godot_print!(
                "SPUR eigenes Godot: {}, Wasser im Blick: {} ({stuecke} Kästen im Tal)",
                if landschaft::vorab::eigenes() { "ja" } else { "nein" },
                if nass { "ja" } else { "nein" }
            );
            return true;
        }
        if let ("zeitlich", Some(mut v)) = (l[0].as_str(), self.base().get_viewport()) {
            landschaft::vorab::glaette(&mut v, Msaa::DISABLED, false);
            landschaft::vorab::zeitlich(&mut v, z(1) > 0.);
            return true;
        }
        // raeumlich SCALE 0|1|2: every picture painted smaller and enlarged on its own, with these edges.
        if let ("raeumlich", Some(mut v)) = (l[0].as_str(), self.base().get_viewport()) {
            landschaft::vorab::raeumlich(&mut v, z(1).clamp(0.3, 1.));
            landschaft::vorab::glaette(&mut v, [Msaa::DISABLED, Msaa::MSAA_2X, Msaa::MSAA_4X][z(2) as usize % 3], false);
            return true;
        }
        if let ("msaa", Some(mut v)) = (l[0].as_str(), self.base().get_viewport()) {
            landschaft::vorab::zeitlich(&mut v, false);
            landschaft::vorab::glaette(&mut v, [Msaa::DISABLED, Msaa::MSAA_2X, Msaa::MSAA_4X][z(1) as usize % 3], z(2) > 0.);
            return true;
        }
        false
    }
    /// Counts what this picture cost. True: the measurement is over and the game with it.
    pub(crate) fn zaehle(&mut self, start: Option<std::time::Instant>) -> bool {
        let sicht = self.base().get_viewport().filter(|_| self.zaehlt.is_some());
        if let (Some((name, v)), Some(sicht)) = (&mut self.zaehlt, sicht) {
            let (mut rs, rid) = (RenderingServer::singleton(), sicht.get_viewport_rid());
            rs.viewport_set_measure_render_time(rid, true);
            v.push(rs.viewport_get_measured_render_time_gpu(rid) as f32);
            if v.len() >= 30 {
                let mut w = v.split_off(8);
                w.sort_by(f32::total_cmp);
                godot_print!("ZEIT {name}: {:.1} ms", w[w.len() / 2]);
                self.zaehlt = None;
            }
        }
        if let Some(s) = &mut self.stufen {
            s.bild();
        }
        if let Some(start) = start {
            let cpu = start.elapsed().as_secs_f64() * 1000.;
            self.knipsen(cpu);
            let sicht = self.base().get_viewport();
            if let Some(b) = self.messung.as_mut().and_then(|m| m.naechster()) {
                if b == "leer" {
                    self.wahl = Wahl::Nichts;
                } else {
                    self.befehl(&b.split(' ').map(String::from).collect::<Vec<_>>());
                }
            }
            if let (Some(m), Some(v)) = (&mut self.messung, sicht) {
                if let Some(t) = m.bild(&v, self.welt.probenhand()) {
                    DisplayServer::singleton().clipboard_set(&t);
                    godot_print!("{t}");
                    self.messung_aus();
                    // A trace goes on with what stands after `warte`, or it is over.
                    if let Some(s) = &mut self.spur {
                        if s.zeilen.is_empty() {
                            self.base().get_tree().quit();
                            return true;
                        }
                        s.warte = 0;
                    }
                    self.gemessen = t;
                    (self.blatt, self.tempo) = (Some(Blatt::Messung), -1.);
                } else if let Some(t) = &mut self.teile {
                    t.kamera.soll = m.blick(&self.welt);
                    t.tafel.messzeit(Some(m.rest()));
                }
            }
        }
        if let Some(k) = self.klick_um.take() {
            let faden = profil::faden() - k.1;
            godot_print!("SPUR Klick {:.1} ms, Prozessor {faden:.1}, davon Tafel {:.1}", k.0.elapsed().as_secs_f32() * 1000., self.tafel_ms);
            // On whichever thread draws.
            let fertig = Callable::from_sync_fn("klick_zu_sehen", move |_| godot_print!("SPUR Klick gezeichnet nach {:.1} ms", k.0.elapsed().as_secs_f32() * 1000.));
            RenderingServer::singleton().request_frame_drawn_callback(&fertig);
        }
        false
    }
}
