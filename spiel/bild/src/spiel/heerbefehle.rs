//! The orders of a trace about other lords and troops: they put into the picture what would take long to play for.
use crate::merk::{Merk, Merken as _};
use crate::*;
use regeln::Ware;
use regeln::herrschaft::rotte::{Klick, Rottenbefehl, Truppenart};
use tafel::Raubentwurf;
use zimmerei::heraldik::{Rottenzeichen, Wappen};
use zimmerei::{Burgplan, Fremdburg, Gemuet};

thread_local!(static PROBE: Merk<Vec<Gd<Node3D>>> = const { Merk::neu(vec![]) });

impl Spiel {
    /// wappen FIGURE DIVISION CLOTH CLOTH [the next lord …]: these arms are on the cloths of lord 0, 1 …
    /// mast LORD X Z TURN [HEIGHT]: his flag on a mast, his long cloth on a board below. rottenfahne WHO X Z [LORD]: WHO is wache, spiess, bogen, landsturm or herr.
    /// roecke CLOTH|aus: everybody wears this colour, 0 red to 5 white. musterbogen [N]: all shields and signs. ablegen: all of it goes away.
    /// fremdburg PLAN STAGE X Z TURN [LANDSCAPE] [SEED] [LORD] [TEMPER]: PLAN is turmhuegel, rundling, wasserburg, hoehenburg or gutshof.
    /// dorfhaus KIND LANDSCAPE X Z TURN [SEED]. fremddorf PLAN STAGE LANDSCAPE X Z [SEED] [LORD]: such a castle with its village around.
    /// trachten LIST X Z TURN [WORD …]: lines people up in these clothes, facing TURN. LIST is mann3,frau:wirt,mann2:schmied: whose face, and
    /// after the colon the dress from bewegung/tracht.py. WORD: winter, regen, arm, barhaupt, rang, verband, buendel, kind, or a posture.
    /// nachbar [NR] [WALL] [SHARE]: where the real lords live and what they are drawn with; WALL 0 to 3 for the castle of NR, SHARE 0 to 1 for his last home.
    /// rotte KIND NUMBER [X Z]: calls one up with its weapons in store, chooses it, sends it there. feind NR: this lord is at war with us for four days.
    /// kommen NR HEADS: so many of his people are nearly here, to rob us.
    /// gunst NR DEED [MASS]: we did this to that lord today, by the name of the deed in the rules (handel, geschenk, brand …).
    /// raub NR [KIND]: the sheet of a raid on that lord, on his first house of this kind. raub NR KIND los: six people are ready at once and set out with it.
    /// raub frage|hetze: the raid lies in sight, or has somebody at its heels, and asks. Stand the time still to read it.
    pub(crate) fn heerbefehl(&mut self, l: &[String]) -> bool {
        let z = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let zahl = |i: usize| z(i).max(0.) as u8;
        // raub X Z HEADS [GAP] is the staged fight of werkzeug/runde and the benchmark, see pruefbefehle.
        if l[0] == "raub" && l.len() >= 4 && l[1..4].iter().all(|n| n.parse::<f32>().is_ok()) {
            return false;
        }
        if !matches!(
            l[0].as_str(),
            "wappen"
                | "mast"
                | "rottenfahne"
                | "roecke"
                | "trachten"
                | "musterbogen"
                | "ablegen"
                | "fremdburg"
                | "dorfhaus"
                | "fremddorf"
                | "nachbar"
                | "rotte"
                | "feind"
                | "kommen"
                | "sturm"
                | "gunst"
                | "raub"
        ) {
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
                    let b = Fremdburg {
                        plan,
                        gemuet,
                        stufe: zahl(2).min(3),
                        saat,
                        strich: strich % 10,
                        tuch: wappen::farbe(nr),
                        fahne: wappen::fahne(nr),
                        behang: wappen::behang(nr),
                        ohne_ring: false,
                    };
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
            // One of ours with its weapons in store, chosen and perhaps on its way.
            "rotte" => {
                let art = match l.get(1).map_or("", |w| w) {
                    "bogen" => Truppenart::Bogen,
                    "landsturm" => Truppenart::Landsturm,
                    _ => Truppenart::Spiess,
                };
                let n = zahl(2).clamp(4, 10);
                if art != Truppenart::Landsturm {
                    self.welt.probenhand().bauten[0].einlagern(Ware::Waffen, n as u16);
                }
                let geht = self.welt.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art, zahl: n, zwang: u8::MAX }));
                let id = self.welt.unsere_rotten().map(|r| r.id).max();
                if let (Ok(()), Some(id)) = (&geht, id) {
                    (self.modus, self.wahl) = (Modus::Heer, Wahl::Nichts);
                    self.fuehrung.wahl.push(id);
                    if l.len() > 4 {
                        let o = Klick::Boden([z(3), z(4)]);
                        godot_print!("SPUR Ziel {:?}", self.welt.befehl(Befehl::Rotte(Rottenbefehl::Ziel(id, o))));
                    }
                }
                let mitte = id.and_then(|i| self.welt.rotte(i)).map(|r| r.sammelplatz);
                godot_print!("SPUR Rotte {geht:?} {id:?}, Sammelplatz {mitte:.0?}, {} Leute frei", self.welt.aufgebot().len());
            }
            // Everybody under arms against this castle, as if one had clicked on its gate. Without a number: how it stands.
            "sturm" => {
                let ziel =
                    self.welt.herrschaft(zahl(1)).filter(|_| l.len() > 1).and_then(|h| h.dorf.bauten.iter().find(|b| b.art == Art::Tor).or(h.dorf.bauten.first())).map(|b| b.id);
                let alle: Vec<u32> = self.welt.unsere_rotten().map(|r| r.id).collect();
                for (&id, b) in alle.iter().zip(std::iter::repeat(ziel)).filter_map(|(id, b)| Some((id, b?))) {
                    godot_print!("SPUR Sturm {:?}", self.welt.befehl(Befehl::Rotte(Rottenbefehl::Ziel(id, Klick::Bau(b)))));
                }
                for r in self.welt.unsere_rotten() {
                    let (o, n) = (self.welt.rottenmitte(r), self.welt.rottenleute(r).count());
                    godot_print!("SPUR Rotte {}: {n} Leute bei {:.0} {:.0}, {:?}, {:?}", r.id, o[0], o[1], r.stand, r.auftrag);
                }
                for h in self.welt.herrschaften.liste.iter().filter(|h| h.besiegt || h.bedraengt > 0. || h.vogtei.is_some()) {
                    godot_print!("SPUR {} {}: bedrängt {:.0} von 25, besiegt {}, unser {}", h.nr, h.name, h.bedraengt, h.besiegt, h.vogtei.is_some());
                }
            }
            // From now on this lord is at war with us.
            "feind" => {
                let bis = self.welt.zeit + 4. * regeln::TAG as f64;
                self.welt.probenhand().herrschaften.liste.iter_mut().filter(|h| h.nr == zahl(1)).for_each(|h| h.offen_bis = bis);
                let alle: Vec<u32> = self.welt.unsere_rotten().map(|r| r.id).collect();
                godot_print!("SPUR Feind {}, Aussicht mit allen {:.2}", zahl(1), self.welt.aussicht_gegen(&alle, zahl(1)));
            }
            "kommen" => {
                self.welt.probenhand().sie_kommen(zahl(1), z(2).max(3.) as u16);
                if let Some(z) = self.welt.herrschaften.zuege.last() {
                    godot_print!("SPUR Zug von {} mit {} bei {:.0?}", zahl(1), z.koepfe, z.wo);
                }
            }
            "raub" if matches!(l.get(1).map_or("", |w| w), "frage" | "hetze") => {
                use regeln::herrschaft::zug::Zugstand;
                let zeit = self.welt.zeit;
                if let Some(z) = self.welt.probenhand().herrschaften.zuege.last_mut() {
                    (z.seit, z.wort) = (zeit, None);
                    (z.stand, z.verfolgt) = if l[1] == "frage" { (Zugstand::InSicht, 0.) } else { (Zugstand::Rueckweg, 1.) };
                    if l[1] == "hetze" {
                        (z.taler, z.bemerkt) = (z.taler.max(24), true);
                    }
                }
                godot_print!("SPUR Raub {:?}", self.welt.herrschaften.zuege.last().map(|z| (z.id, z.stand)));
            }
            "raub" => {
                let art = |b: &&regeln::Bau| l.get(2).is_none_or(|w| tafel::schluessel(b.art.name()) == *w);
                let Some(id) = self.welt.herrschaft(zahl(1)).and_then(|h| h.dorf.bauten.iter().find(art)).map(|b| b.id) else {
                    godot_print!("SPUR ERROR {}: gibt es nicht", l.join(" "));
                    return true;
                };
                if l.get(3).is_some_and(|w| w == "los") {
                    let geht = self.welt.befehl(Befehl::Rotte(Rottenbefehl::Aufstellen { art: Truppenart::Landsturm, zahl: 6, zwang: u8::MAX }));
                    for r in self.welt.probenhand().herrschaften.rotten.iter_mut().filter(|r| r.stand == regeln::herrschaft::rotte::Stand::Sammelt) {
                        r.stand = regeln::herrschaft::rotte::Stand::Bereit;
                    }
                    let plan = Raubentwurf::neu(&self.welt, id).map(|e| e.plan(&self.welt));
                    let rat = plan.as_ref().map(|p| self.welt.raubrat(p));
                    godot_print!("SPUR Raub {geht:?}, {rat:?}, {:?}", plan.map(|p| self.welt.befehl(Befehl::Raubzug(p))));
                } else {
                    (self.modus, self.wahl) = (Modus::Schau, Wahl::Nachbar(id));
                    t.tafel.raub = Raubentwurf::neu(&self.welt, id);
                }
            }
            "gunst" => {
                use regeln::herrschaft::{Seite, gedaechtnis::Tat};
                let tag = self.welt.tag();
                let tat = Tat::ALLE.into_iter().find(|t| format!("{t:?}").eq_ignore_ascii_case(l.get(2).map_or("", |w| w)));
                if let (Some(t), Some(h)) = (tat, self.welt.probenhand().herrschaften.liste.iter_mut().find(|h| h.nr == zahl(1))) {
                    h.gedaechtnis.merke(Seite::Wir, t, if l.len() > 3 { z(3) } else { 1. }, tag, h.wesen.gedaechtnis);
                }
                godot_print!("SPUR Gunst {}: {:.1}, {:?}", zahl(1), self.welt.gunst_von(zahl(1), Seite::Wir), self.welt.gunst_grund(zahl(1), Seite::Wir));
            }
            "nachbar" => {
                let liste = &mut self.welt.probenhand().herrschaften.liste;
                if let Some(h) = l.get(1).and_then(|n| n.parse::<usize>().ok()).and_then(|n| liste.get_mut(n)) {
                    h.buch.mauer = l.get(2).and_then(|n| n.parse().ok()).unwrap_or(h.buch.mauer).min(3);
                    if let (Some(n), Some(b)) = (l.get(3).and_then(|n| n.parse().ok()), h.dorf.bauten.iter_mut().rfind(|b| b.art == Art::Wohnhaus)) {
                        b.stelle_bau(n, None);
                    }
                }
                self.welt.probenhand().burgen_ausrichten();
                for h in &self.welt.herrschaften.liste {
                    let o = h.platz.ort;
                    let plan = h.dorf.bauten.first().map(|b| haeuser::nachbarn::burg_von(&self.welt, h, b).plan);
                    let (dreh, bauten) = (h.platz.dreh.to_degrees() + 25., h.dorf.bauten.len());
                    godot_print!(
                        "SPUR Nachbar {} {}: {:?} in {:?}, Mauer {}, {bauten} Bauten; sicht {:.0} {:.0} {dreh:.0} 75 .5",
                        h.nr,
                        h.name,
                        plan,
                        h.platz.strich,
                        h.buch.mauer,
                        o[0],
                        o[1]
                    );
                }
                godot_print!("SPUR {}", t.haeuser.doerfer_zaehlen());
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
                for m in self.welt.probenhand().leute.iter_mut().filter(|m| vorher.contains_key(&m.id)) {
                    m.ort = [0., 0.];
                    m.plan_abbrechen();
                }
                for (i, was) in alle.iter().enumerate() {
                    let (wer, kleid) = was.split_once(':').unwrap_or((was, ""));
                    let kopf = wer.trim_start_matches(char::is_alphabetic);
                    let art = match wer.trim_end_matches(kopf) {
                        "frau" => regeln::Wer::Frau,
                        "kind" => regeln::Wer::Kind,
                        _ => regeln::Wer::Mann,
                    };
                    let Some(m) =
                        self.welt.probenhand().leute.iter_mut().find(|m| m.wer == art && m.rolle == regeln::leute::Rolle::Dorf && !t.leute.probe_kleid.contains_key(&m.id))
                    else {
                        continue;
                    };
                    m.gesicht = kopf.parse().unwrap_or(i as u8 % 6);
                    let q = (i as f32 - (alle.len() - 1) as f32 / 2.) * 0.95;
                    (m.ort, m.blick) = ([z(2) + q * c, z(3) - q * s], z(4).to_radians());
                    m.neuer_plan([regeln::leute::Tun::Tu(haltung, 6000., regeln::leute::Wirkung::Nichts)].into());
                    m.pfad_verwerfen();
                    m.drin = None;
                    m.hergeben();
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
thread_local!(static BOGEN: Merk<Option<Gd<PanelContainer>>> = const { Merk::neu(None) });
