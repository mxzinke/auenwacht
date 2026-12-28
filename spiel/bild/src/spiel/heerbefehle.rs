//! The orders of a trace about other lords and troops: they put into the picture what would take long to play for.
use crate::*;
use zimmerei::heraldik::{Rottenzeichen, Wappen};
use zimmerei::{Burgplan, Fremdburg, Gemuet};

thread_local!(static PROBE: std::cell::RefCell<Vec<Gd<Node3D>>> = const { std::cell::RefCell::new(vec![]) });

impl Spiel {
    /// wappen FIGURE DIVISION CLOTH CLOTH [the next lord …]: these arms are on the cloths of lord 0, 1 …
    /// mast LORD X Z TURN [HEIGHT]: his flag on a mast, his long cloth on a board below. rottenfahne WHO X Z [LORD]: WHO is wache, spiess, bogen, landsturm or herr.
    /// roecke CLOTH|aus: everybody wears this colour, 0 red to 5 white. musterbogen [N]: all shields and signs. ablegen: all of it goes away.
    /// fremdburg PLAN STAGE X Z TURN [LANDSCAPE] [SEED] [LORD] [TEMPER]: PLAN is turmhuegel, rundling, wasserburg, hoehenburg or gutshof.
    /// dorfhaus KIND LANDSCAPE X Z TURN [SEED]. fremddorf PLAN STAGE LANDSCAPE X Z [SEED] [LORD]: such a castle with its village around.
    /// trachten LIST X Z TURN [WORD …]: lines people up in these clothes, facing TURN. LIST is mann3,frau:wirt,mann2:schmied: whose face, and
    /// after the colon the dress from bewegung/tracht.py. WORD: winter, regen, arm, barhaupt, rang, verband, buendel, kind, or a posture.
    pub(crate) fn heerbefehl(&mut self, l: &[String]) -> bool {
        let z = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let zahl = |i: usize| z(i).max(0.) as u8;
        if !matches!(l[0].as_str(), "wappen" | "mast" | "rottenfahne" | "roecke" | "trachten" | "musterbogen" | "ablegen" | "fremdburg" | "dorfhaus" | "fremddorf") {
            return false;
        }
        let ort = [z(2), z(3)];
        let (boden, licht) = (self.welt.boden_hoehe(ort), abend(&self.welt));
        let mut wurzel = self.base_mut().clone();
        let Some(t) = &mut self.teile else { return true };
        let stelle = |k: &Gd<Node3D>| PROBE.with_borrow_mut(|p| p.push(k.clone()));
        match l[0].as_str() {
            "wappen" => {
                let herren: Vec<_> = (1..l.len()).step_by(4).map(|i| Wappen { figur: zahl(i), teilung: zahl(i + 1), tuch: [zahl(i + 2), zahl(i + 3)] }).collect();
                wappen::aufziehen(&herren, &t.haeuser.stoffe);
                godot_print!("SPUR Wappen {herren:?}");
            }
            "mast" => {
                wappen::aufziehen_wenn_leer(&t.haeuser.stoffe);
                let bau = zimmerei::fahnenmast(if l.len() > 5 { z(5) } else { 6. }, wappen::fahne(zahl(1)), wappen::behang(zahl(1)));
                let mut k = Node3D::new_alloc();
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&formen::netz(&bau.nah, &t.haeuser.stoffe));
                k.add_child(&m);
                k.set_transform(formen::lage(ort, boden, z(4).to_radians()));
                wurzel.add_child(&k);
                stelle(&k);
            }
            "rottenfahne" => {
                let art = Rottenzeichen::ALLE.iter().find(|a| a.0 == l.get(1).map_or("", |w| w)).map(|a| a.1);
                let mut k = wappen::rottenfahne(art.map_or(wappen::fahne(zahl(4)), wappen::eigene));
                k.set_position(Vector3::new(ort[0], boden, ort[1]));
                wurzel.add_child(&k);
                stelle(&k);
            }
            was @ ("fremdburg" | "dorfhaus" | "fremddorf") => {
                wappen::aufziehen_wenn_leer(&t.haeuser.stoffe);
                let burg = |strich: u8, saat: u64, nr: u8, gemuet: usize| {
                    let plan = Burgplan::ALLE.iter().find(|p| p.0 == l.get(1).map_or("", |w| w)).map_or(Burgplan::Rundling, |p| p.1);
                    let gemuet = [Gemuet::Ruhig, Gemuet::Wehrhaft, Gemuet::Prunk][gemuet % 3];
                    let b =
                        Fremdburg { plan, gemuet, stufe: zahl(2).min(3), saat, strich: strich % 10, tuch: wappen::farbe(nr), fahne: wappen::fahne(nr), behang: wappen::behang(nr) };
                    (Art::Burg, haeuser::nachbarn::burgschluessel(&b))
                };
                // What, where and how it is turned.
                let mut alle: Vec<((Art, u64), [f32; 2], f32)> = vec![];
                match was {
                    "fremdburg" => alle.push((burg(zahl(6), z(7) as u64, zahl(8), z(9) as usize), [z(3), z(4)], z(5).to_radians())),
                    "dorfhaus" => {
                        let art = Art::ALLE.into_iter().find(|a| format!("{a:?}").eq_ignore_ascii_case(l.get(1).map_or("", |w| w))).unwrap_or(Art::Wohnhaus);
                        alle.push(((art, z(6) as u64 % 8 + haeuser::nachbarn::dort(zahl(2))), [z(3), z(4)], z(5).to_radians()));
                    }
                    _ => {
                        let (strich, mitte, saat) = (zahl(3), [z(4), z(5)], z(6) as u64);
                        alle.push((burg(strich, saat, zahl(7), saat as usize), mitte, 0.));
                        use Art::*;
                        let haeuser = [Wohnhaus, Bauernhof, Wohnhaus, Lager, Wohnhaus, Handwerkerhaus, Wohnhaus, Uferhaus, Wohnhaus, Taverne, Wohnhaus, Wachturm];
                        for (i, art) in haeuser.into_iter().enumerate() {
                            // The first gap is the way to the gate.
                            let a = (i as f32 + 1.) / (haeuser.len() as f32 + 1.) * std::f32::consts::TAU;
                            let r = 31. + (i * 5 % 3) as f32 * 2.5;
                            let ort = [mitte[0] + a.sin() * r, mitte[1] + a.cos() * r];
                            alle.push(((art, (i as u64 + saat) % 8 + haeuser::nachbarn::dort(strich)), ort, a + std::f32::consts::PI));
                        }
                    }
                }
                let mut flaechen = [0; 2];
                for ((art, schluessel), ort, dreh) in alle {
                    let hoch = self.welt.land.boden_unter(art, ort, dreh);
                    let Some((mut k, n)) = t.haeuser.muster(art, schluessel, licht) else { continue };
                    flaechen = [flaechen[0] + n[0], flaechen[1] + n[1]];
                    k.set_transform(formen::lage(ort, hoch, dreh));
                    wurzel.add_child(&k);
                    stelle(&k);
                }
                godot_print!("SPUR {was}: {} Flächen nah, {} fern", flaechen[0], flaechen[1]);
            }
            "roecke" => {
                t.leute.probe_rock = l.get(1).and_then(|w| w.parse().ok());
                t.leute.neu_ankleiden();
            }
            "trachten" => {
                let wie: Vec<String> = l.iter().skip(5).cloned().collect();
                let haltung = wie.iter().find_map(|w| serde_json::from_value(serde_json::Value::String(w.clone())).ok()).unwrap_or(regeln::leute::Haltung::Stehen);
                let alle: Vec<&str> = l.get(1).map_or(vec![], |w| w.split(',').collect());
                let (s, c) = z(4).to_radians().sin_cos();
                // Whoever stood there before makes room.
                let vorher = std::mem::take(&mut t.leute.probe_kleid);
                for m in self.welt.leute.iter_mut().filter(|m| vorher.contains_key(&m.id)) {
                    (m.ort, m.plan) = ([0., 0.], Default::default());
                }
                for (i, was) in alle.iter().enumerate() {
                    let (wer, kleid) = was.split_once(':').unwrap_or((was, ""));
                    let kopf = wer.trim_start_matches(char::is_alphabetic);
                    let art = match wer.trim_end_matches(kopf) {
                        "frau" => regeln::Wer::Frau,
                        "kind" => regeln::Wer::Kind,
                        _ => regeln::Wer::Mann,
                    };
                    let Some(m) = self.welt.leute.iter_mut().find(|m| m.wer == art && m.rolle == regeln::leute::Rolle::Dorf && !t.leute.probe_kleid.contains_key(&m.id)) else {
                        continue;
                    };
                    m.gesicht = kopf.parse().unwrap_or(i as u8 % 6);
                    let q = (i as f32 - (alle.len() - 1) as f32 / 2.) * 0.95;
                    (m.ort, m.blick) = ([z(2) + q * c, z(3) - q * s], z(4).to_radians());
                    m.plan = [regeln::leute::Tun::Tu(haltung, 6000., regeln::leute::Wirkung::Nichts)].into();
                    m.pfad.clear();
                    (m.drin, m.traegt) = (None, None);
                    t.leute.probe_kleid.insert(m.id, (kleid.to_string().leak(), wie.clone()));
                }
                t.leute.neu_ankleiden();
            }
            "musterbogen" => {
                let b = tafel::musterbogen(&t.tafel.werk, zahl(1));
                t.tafel.wurzel.add_child(&b);
                BOGEN.with_borrow_mut(|a| a.replace(b)).into_iter().filter(|b| b.is_instance_valid()).for_each(|mut b| b.queue_free());
            }
            _ => {
                PROBE.take().into_iter().filter(|k| k.is_instance_valid()).for_each(|mut k| k.queue_free());
                BOGEN.take().into_iter().filter(|b| b.is_instance_valid()).for_each(|mut b| b.queue_free());
                let kleider = !std::mem::take(&mut t.leute.probe_kleid).is_empty();
                if t.leute.probe_rock.take().is_some() || kleider {
                    t.leute.neu_ankleiden();
                }
            }
        }
        true
    }
}
thread_local!(static BOGEN: std::cell::RefCell<Option<Gd<PanelContainer>>> = const { std::cell::RefCell::new(None) });
