//! A movement begins, keeps step with the ground, and hits.
use super::*;
use regeln::werk::saegt;

/// So fast the sawyer steps aside in his two clips, metres a second. Also in bewegung/arbeit.py.
const SAEGEGANG: [f32; 2] = [0.0286, 0.2333];
pub(super) const SCHNEIDE: Vector3 = Vector3::new(-0.105, 0.5, 1.01);
impl Figur {
    /// From one clip into the next.
    pub(super) fn beginne(&mut self, m: &Mensch, welt: &Welt, clip: String, buch: &Buch, paarplatz: Option<&Tanz>, laedt: bool) {
        let leer = Clip::default();
        let c = buch.clips.get(&clip).unwrap_or(&leer);
        let alt = buch.clips.get(&self.clip).unwrap_or(&leer);
        if alt.zusatz.as_ref().map(|z| &z.geraet) != c.zusatz.as_ref().map(|z| &z.geraet) || alt.dritter.as_ref().map(|z| &z.geraet) != c.dritter.as_ref().map(|z| &z.geraet) {
            // Shield and bow of a guard go to his back, see wehrzeug.rs.
            if alt.zusatz.as_ref().is_some_and(|z| !am_gurt(&z.geraet)) {
                verstauen(&mut self.knoten, &mut self.ablegen, &self.ding2, None);
            }
            if let Some((_, d)) = &self.dritte {
                verstauen(&mut self.knoten, &mut self.ablegen, d, None);
            }
            self.nebenzeit = if self.clip.is_empty() { 1. } else { 0. };
        }
        if let Some(mut k) = self.kerbe.take() {
            k.queue_free();
        }
        if let Some(c) = buch.clips.get(&clip) {
            if self.spieler.has_animation(&clip) {
                // Down to the ground and up again takes longer than a change of hands.
                let boden = |c: &str| ["_nickerchen", "_weinen", "_liegen", "_essen_boden", "_kauern"].iter().any(|x| c.ends_with(x));
                let weich = if self.clip.is_empty() || m.haltung == Haltung::Tot && m.seit > 1. {
                    0.
                } else if clip.ends_with("_hinlegen") || self.clip.ends_with("_hinlegen") || self.clip.ends_with("_liegen") && clip.ends_with("_hochkommen") {
                    // They are made to meet.
                    0.28
                } else if boden(&clip) != boden(&self.clip) && m.haltung != Haltung::Aufschrecken {
                    0.85
                } else if matches!(m.haltung, Haltung::Hinsetzen | Haltung::Aufstehen) && welt.am_tisch(m.ort) {
                    // Down behind the table and up again with a straight back.
                    if m.haltung == Haltung::Hinsetzen { 1.2 } else { 0.9 }
                } else {
                    0.28
                };
                self.spieler.play_ex().name(&clip).custom_blend(weich).done();
                self.seit = 0.;
                (self.offen, self.frisch) = (0., true);
                if self.clip.ends_with("_kauern") && clip.ends_with("_hinlegen") {
                    // He is halfway down already.
                    self.seit = 0.7;
                    self.spieler.seek(self.seit as f64);
                }
                if vom_bock(m, welt).is_some() && clip.ends_with("_heben_bretter") {
                    self.seit = BOCKZEIT;
                    self.spieler.seek(self.seit as f64);
                }
                if c.schleife && c.tempo <= 0. {
                    self.seit = if let Some(t) = paarplatz {
                        t.seit % c.dauer
                    } else if clip.ends_with("_formen") {
                        formt(m).unwrap_or(0.) % c.dauer
                    } else if m.haltung == Haltung::Sicheln {
                        (m.seit * m.sicheltempo()) % c.dauer
                    } else if m.haltung == Haltung::Dreschen {
                        // Two flails, one beat: the other one falls while this one rises.
                        ((welt.zeit % c.dauer as f64) as f32 + if welt.drischt_dagegen(m) { c.dauer / 2. } else { 0. }) % c.dauer
                    } else if matches!(m.haltung, Haltung::Faellen | Haltung::Scheren | Haltung::Ramme | Haltung::Kurbeln | Haltung::Laeuten) || clip.ends_with("_entasten") {
                        m.seit % c.dauer
                    } else if clip.ends_with("_schippen") || clip.ends_with("_graben") {
                        0.
                    } else if m.haltung == Haltung::Jaeten {
                        // Down with empty hands: what is pulled comes later.
                        c.dauer * if m.id % 2 == 0 { 0.43 } else { 0.93 }
                    } else {
                        (m.id * 37 % 100) as f32 / 100. * c.dauer * 0.3
                    };
                    self.spieler.seek(self.seit as f64);
                }
                let tat = clip.split_once('_').map_or("", |(_, tat)| tat);
                let gang = c.schleife && c.tempo > 0. && !tat.contains("steig") && tat != "reigen" && paarplatz.is_none();
                let frei = matches!(tat, "gehen" | "rennen");
                let rennt = tat.ends_with("rennen") || matches!(tat, "rennen_last" | "fangen" | "spiesslauf" | "bogenlauf");
                // The path fixes speed, so a quicker cadence means a shorter
                // step. Two bearers or a child holding hands share a beat.
                let einzeln = gang && !matches!(tat, "ramme_tragen" | "ramme_tragen_2" | "bahre" | "kind_an_hand");
                let art = m.id.wrapping_mul(0x9e3779b9);
                let streuung = |schub| ((art >> schub) & 255u32) as f32 / 127.5 - 1.;
                let (takt, arm, runde) = if m.alt() {
                    (1.072, -0.056, 0.105)
                } else if m.wer == Wer::Kind {
                    (1.025, 0.045, 0.016)
                } else {
                    (1., 0., 0.)
                };
                self.schrittfrequenz = if einzeln { takt + 0.045 * streuung(24) } else { 1. };
                let mut fuss = self.fuesse.bind_mut();
                // Keep the foot in the same part of its swing when
                // picking up a load or switching between walk and run.
                let phase = (fuss.schritt > 0.).then_some(fuss.phase);
                fuss.schritt = if gang { 1. / c.dauer } else { 0. };
                fuss.standanteil = if rennt { 0.36 } else { 0.59 };
                fuss.pendeln = if frei { arm + 0.053 * streuung(8) } else { 0. };
                fuss.vorlage = if frei { runde + 0.021 * streuung(16) } else { 0. };
                if einzeln && !laedt {
                    // Start with one foot under the hips, not in the splits.
                    let start = if rennt { 0.16 } else { 0.29 } + if art & 1 == 0 { 0. } else { 0.5 } + 0.052 * streuung(0);
                    self.seit = c.dauer * phase.unwrap_or(start);
                    self.spieler.seek(self.seit as f64);
                }
            }
        }
        let strick = format!("strick_{}", m.id);
        if self.ding.is_in_group(&strick) {
            self.ding.remove_from_group(&strick);
        }
        if clip.ends_with("_fuehren") || welt.am_strick(m.id) {
            self.ding.add_to_group(&format!("strick_{}", m.id));
        }
        // Lips move only while there is something to say.
        let redet = ["_reden", "_reden_2", "_sitzen_reden", "_rufen", "_verkaufen", "_kaufen", "_lachen", "_jubeln", "_musizieren", "_singen"].iter().any(|x| clip.ends_with(x));
        let zu = ["_sturz", "_sturz_2", "_bahre_liegen", "_liegen", "_nickerchen"].iter().any(|x| clip.ends_with(x));
        for mut x in self.gestell.get_children().iter_shared().filter(|x| x.is_in_group("kopf")).filter_map(|x| x.try_cast::<MeshInstance3D>().ok()) {
            x.set_instance_shader_parameter("spricht", &(if zu { -1. } else { redet as u8 as f32 }).to_variant());
        }
        self.clip = clip;
    }
    /// How fast the clip runs: the feet keep pace with the ground.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn lauf(&self, m: &Mensch, welt: &Welt, c: &Clip, handel: Option<&(f32, Option<Ware>)>, frei: bool, tritt: Option<f32>, eigen: bool) -> f32 {
        if let Some(&(zeit, _)) = handel {
            if zeit >= c.dauer - 0.01 { 0. } else { 1. }
        } else if frei || matches!(m.haltung, Haltung::Ramme | Haltung::Umarmen | Haltung::Verbeugen | Haltung::Aufschrecken | Haltung::Staunen | Haltung::Giessen) {
            1.
        } else if matches!(m.haltung, Haltung::Heben | Haltung::Ablegen) {
            match m.plan().front() {
                Some(Tun::Tu(h, dauer, _)) if *h == m.haltung && *dauer > 0. => {
                    let ganz = nur_bis(m).filter(|_| m.haltung == Haltung::Ablegen).unwrap_or(c.dauer);
                    (ganz - if vom_bock(m, welt).is_some() { BOCKZEIT } else { 0. }) / dauer
                }
                _ => 1.,
            }
        } else if m.haltung == Haltung::Sicheln {
            m.sicheltempo()
        } else if let Some((_, zug)) = saegt(m) {
            zug.abs() / SAEGEGANG[(zug < 0.) as usize]
        } else if let Some(t) = tritt.filter(|_| c.tempo > 0.) {
            t / c.tempo
        } else if c.tempo > 0. && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Zurueck(_)))) {
            // Foot behind foot.
            -m.tempo / c.tempo
        } else if c.tempo > 0. && m.tempo > 0. {
            (if eigen { self.fahrt } else { m.tempo }) * self.schrittfrequenz / c.tempo
        } else if m.gegner.is_some()
            || self.clip.ends_with("_entasten")
            || self.clip.ends_with("_formen")
            || matches!(
                m.haltung,
                Haltung::Einschiessen
                    | Haltung::Ausbacken
                    | Haltung::Aufnehmen
                    | Haltung::Abschieben
                    | Haltung::Gluehen
                    | Haltung::Abschrecken
                    | Haltung::Einmaischen
                    | Haltung::Kurbeln
                    | Haltung::Abfuellen
                    | Haltung::Dreschen
                    | Haltung::Faellen
                    | Haltung::Scheren
                    | Haltung::Fang
                    | Haltung::Schlag
                    | Haltung::Abwehr
                    | Haltung::Getroffen
                    | Haltung::Schuss
            )
        {
            // Two bodies meet to the millimetre only in the same time.
            1.
        } else {
            0.94 + 0.12 * (m.id % 7) as f32 / 7.
        }
    }
    /// What the axe, the hammer or the foot has hit since `alt`, for the ear and for the splinters.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn treffer(
        &mut self,
        m: &Mensch,
        welt: &Welt,
        c: &Clip,
        alt: f32,
        (p, blick): (Vector3, f32),
        stamm: Option<&(Vector3, f32)>,
        fackel: bool,
        schlaege: &mut Vec<Schlag>,
    ) {
        // The next handful comes from the same animation bone. Leave this
        // one on the stubble in world space while the reaper moves on.
        if self.clip.ends_with("_sicheln") && c.dauer > 0. && ((self.seit - 1.99) / c.dauer).floor() > ((alt - 1.99) / c.dauer).floor() {
            let n = self.ablegen.len();
            verstauen(&mut self.knoten, &mut self.ablegen, &self.ding2, None);
            if let Some(garbe) = self.ablegen.get_mut(n) {
                // At high speed or after loading mid-stroke the last drawn
                // pose can still be in the air. Use the landing at 1.99 s
                // from bewegung/werkstueck.py, checked in pruefen.py.
                let reihe = Basis::from_axis_angle(Vector3::UP, m.blick);
                let mut o = p + reihe * Vector3::new(0.675, 0., 0.184);
                o.y = welt.tritt_hoehe([o.x, o.z]) + 0.14;
                let flach = Basis::from_axis_angle(Vector3::BACK, -std::f32::consts::FRAC_PI_2);
                garbe.ding.set_global_transform(Transform3D::new(reihe * Basis::from_axis_angle(Vector3::UP, 0.68) * flach, o));
                garbe.zeit = -4. * c.dauer;
            }
        }
        for t in c.treffer.iter().filter(|_| c.dauer > 0.) {
            let (a, b) = ((alt - t) / c.dauer, (self.seit - t) / c.dauer);
            if b.floor() > a.floor() && self.seit >= *t && (c.schleife || b < 1.) {
                let mut ort = p;
                let vor = Vector3::new(blick.sin(), 0., blick.cos());
                match m.haltung {
                    Haltung::Faellen if matches!(m.rolle, Rolle::Raeuber(_)) => ort += Vector3::UP * 0.6 + vor * 0.8,
                    Haltung::Faellen => {
                        let k = self.kerbe.get_or_insert_with(|| kerbe(&mut self.knoten));
                        let tiefe = (m.seit / 24.).clamp(0., 1.);
                        let dick = stamm.map_or(0.3, |s| s.1);
                        // An old oak wants a wide gap before it falls.
                        let gross = Vector3::new(0.132 + 1.15 * dick * tiefe, (0.7 * dick).max(0.3), 0.076 + 0.57 * dick * tiefe);
                        // Where the edge goes in, square to the bark.
                        let mitte = Vector3::new(0., SCHNEIDE.y, regeln::Baum::hiebweite(dick));
                        let hin = flach_ein(SCHNEIDE - mitte);
                        let quer = Vector3::UP.cross(hin);
                        k.set_transform(Transform3D::new(Basis::from_cols(quer, hin, quer.cross(hin)) * Basis::from_scale(gross), mitte + hin * dick));
                        let seite = Vector3::new(blick.cos(), 0., -blick.sin());
                        ort += Vector3::UP * (SCHNEIDE.y - 0.75) + vor * (SCHNEIDE.z - 0.95) + seite * SCHNEIDE.x;
                    }
                    Haltung::Hacken if self.clip.ends_with("_entasten") => ort -= Vector3::UP * 0.27 + vor * 0.06,
                    Haltung::Hacken => ort += Vector3::UP * 0.214 + vor * 0.255,
                    Haltung::Saegen => ort += Vector3::UP * 0.358,
                    // The tongs go in left of the middle of the trough.
                    Haltung::Abschrecken => ort += Vector3::new(blick.cos(), 0., -blick.sin()) * 0.11 - vor * 0.06,
                    Haltung::Brechen if self.clip.ends_with("_halde") => ort -= Vector3::UP * 0.2,
                    // Where the hammer meets the iron, a hand to the right of the middle.
                    Haltung::Schmieden => ort += vor * 0.02 - Vector3::UP * 0.119 - Vector3::new(blick.cos(), 0., -blick.sin()) * 0.084,
                    _ => {}
                }
                let was = match laut(m) {
                    "besen" if self.clip.ends_with("_schippen") => "schippe",
                    "hammer" if m.haltung == Haltung::Haemmern => "stemmen",
                    "teig" if self.clip.ends_with("_ruehren") => "maische",
                    "schild" if self.versatz.weise == duell::Weise::Weicht => "vorbei",
                    "schild" if fackel => "schild_feuer",
                    "schild" => m.gegner.and_then(|g| welt.wer(g)).map_or("schild_holz", |g| anprall(welt, g)),
                    x => x,
                };
                schlaege.push(Schlag { was, ort, blick });
            }
        }
    }
}
