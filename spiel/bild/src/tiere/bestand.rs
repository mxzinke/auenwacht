//! Who lives where, and who comes and goes.
use super::*;

/// What lives at a house: the poorer the house, the fewer.
pub(super) fn soll(welt: &Welt) -> Vec<(u32, Sorte, u32)> {
    let mut v = vec![];
    // Young ones are born in spring and grown by autumn.
    let jung = |n: Natur, zahl: u32| if n.zeit_im_jahr(welt.zeit) { zahl } else { 0 };
    for b in welt.bauten.iter().filter(|b| b.fertig()) {
        let mut her = |s: Sorte, n: u32| (0..n).for_each(|i| v.push((b.id, s, i)));
        match b.art {
            Art::Wohnhaus if welt.haushalte.iter().any(|h| h.haus == Some(b.id)) => {
                her(Sorte::Huhn, 2 + (b.id % 3));
                match b.id % 5 {
                    0 | 3 => her(Sorte::Katze, 1),
                    1 => her(Sorte::Hund, 1),
                    _ => {}
                }
            }
            Art::Bauernhof => {
                her(Sorte::Huhn, KUEKEN + jung(Natur::Kueken, 3));
                her(Sorte::Schwein, FERKEL + jung(Natur::Ferkel, 3));
                her(Sorte::Hund, 1);
            }
            Art::Weide => her(Sorte::Schaf, LAMM + jung(Natur::Lamm, 2)),
            Art::Ochsenstall if welt.haende(b.id) == 0 || !welt.leute.iter().any(|m| m.arbeit == Some(b.id) && m.fuhre == Fuhre::Ochse) => {
                her(Sorte::Huhn, 2);
                her(Sorte::Ochse, 1)
            }
            Art::Ochsenstall => her(Sorte::Huhn, 2),
            _ => {}
        }
    }
    v
}
impl Tiere {
    /// Who is missing comes out of the house, who has no house any more goes.
    pub(super) fn zaehle(&mut self, welt: &Welt) {
        let v = soll(welt);
        self.herde.retain(|t| {
            let bleibt = t.heim == 0 || v.iter().any(|(h, s, n)| *h == t.heim && *s == t.sorte && *n == t.nr)
                // A lamb does not vanish while somebody looks at it.
                || t.zeigt && t.sichtbar && Wuchs::von(t.sorte, welt.bau(t.heim).map(|b| b.art), t.nr) == Wuchs::Jung && welt.bau(t.heim).is_some();
            if !bleibt {
                if let Some(mut ding) = t.napf.clone() {
                    ding.queue_free();
                }
                t.knoten.clone().queue_free();
            }
            bleibt
        });
        for (heim, s, n) in v {
            if self.herde.iter().any(|t| t.heim == heim && t.sorte == s && t.nr == n) {
                continue;
            }
            landschaft::atem::atme();
            let Some(b) = welt.bau(heim) else { continue };
            let p = if s == Sorte::Schaf {
                // Each on its own spot of the pasture.
                let (m, (sin, cos), r) = (b.art.plan().mass, (n as f32 * 2.399 + 0.6).sin_cos(), ((n % 7) as f32 / 7. + 0.1).sqrt() * 0.42);
                let p = [sin * r * (m[0] - 1.5), cos * r * (m[1] - 1.5)];
                b.welt(if abstand(p, TROG) < 1.4 { [p[0] - 2.2, p[1]] } else { p })
            } else {
                // Spread over the yard, not in a heap before the door.
                let vorn = b.art.plan().mass[1] * 0.5;
                let (trog, dinge) = (b.welt([-2.9, vorn + 1.75]), welt.hof(b));
                let andere: Vec<Ort> = self.herde.iter().map(|t| t.ort).filter(|o| abstand(*o, b.ort) < 20.).collect();
                let leer = |p: &Ort| abstand(*p, trog) > 1.6 && !dinge.iter().any(|d| d.drin(*p, 0.5)) && !welt.bauten.iter().any(|n| n.id != b.id && n.drin(*p, 0.5));
                let platz = |p: &Ort| andere.iter().map(|o| abstand(*o, *p)).fold(1.5, f32::min);
                // The roomiest of the free spots. A yard shut in by houses has none on the map of ways, there an empty one will do.
                let v: Vec<Ort> =
                    (0..40).map(|_| b.welt([self.z() * 7. - 3.5, vorn + 1.4 + self.z() * 3.4])).filter(|p| leer(p) && !(s == Sorte::Schwein && am_kram(welt, *p))).collect();
                let bester = |v: &mut dyn Iterator<Item = Ort>| v.max_by(|p, q| platz(p).total_cmp(&platz(q)));
                bester(&mut v.iter().copied().filter(|p| welt.karte_frei(*p) && !im_mauerwerk(welt, *p, |_| true))).or_else(|| bester(&mut v.iter().copied())).unwrap_or(b.tuer())
            };
            // The ox unhitched at the stable is the same one that then stands there.
            let zurueck = self.heimkehr.filter(|h| s == Sorte::Ochse && abstand(h.0, b.ort) < 14.);
            let p = if s == Sorte::Ochse { zurueck.map_or(Welt::ochsenplatz(b), |h| h.0) } else { p };
            // After dark hens and pigs are in already, whoever loads a village at midnight finds none about.
            let schlaeft = matches!(s, Sorte::Huhn | Sorte::Schwein) && welt.nacht();
            let p = if schlaeft { nachtlager(welt, b, s, n) } else { p };
            if let Some(mut t) = self.tier(s, Some(b.art), heim, n, p) {
                if schlaeft {
                    t.noch = 200.;
                }
                if let Some((_, blick)) = zurueck {
                    t.blick = blick;
                    self.heimkehr = None;
                }
                if let Some((name, ort)) = am_haus(s, b, n, t.groesse).and_then(|f| f.ding) {
                    if let Some(mesh) = crate::haeuser::geraet(name) {
                        let mut ding = MeshInstance3D::new_alloc();
                        ding.set_mesh(&mesh);
                        ding.set_position(Vector3::new(ort[0], welt.land.y(ort), ort[1]));
                        ding.set_rotation(Vector3::UP * b.dreh);
                        sicht(&ding, 0., 45.);
                        self.wurzel.add_child(&ding);
                        t.napf = Some(ding);
                    }
                }
                self.herde.push(t);
            }
        }
        // Deer in the deep wood and crows where nobody walks.
        for (s, anzahl) in [(Sorte::Reh, 6), (Sorte::Kraehe, 7)] {
            for n in self.herde.iter().filter(|t| t.sorte == s && t.heim == 0).count() as u32..anzahl {
                // Deer stand in threes.
                let trupp = self.herde.iter().filter(|t| t.sorte == s).nth((n / 3 * 3) as usize).filter(|_| s == Sorte::Reh && n % 3 > 0).map(|t| t.ort);
                let o = (0..40).map(|_| [self.z() * 190. - 95., self.z() * 190. - 95.]).find(|&o| welt.karte_frei(o) && welt.bauten.iter().all(|b| abstand(b.ort, o) > 40.));
                let o = trupp.map(|o| [o[0] + self.z() * 5. - 2.5, o[1] + self.z() * 5. - 2.5]).or(o);
                if let Some(t) = o.and_then(|o| self.tier(s, None, 0, n, o)) {
                    self.herde.push(t);
                }
            }
        }
        // Three crows have found out where crumbs fall: they live on the market square.
        if let Some(m) = welt.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()) {
            for n in self.herde.iter().filter(|t| t.sorte == Sorte::Kraehe && t.heim == m.id).count() as u32..3 {
                // Around the well, not in it.
                let (w, r) = (self.z() * 6.283, 2.6 + 4. * self.z());
                let o = m.welt([r * w.sin(), r * w.cos()]);
                if let Some(t) = self.tier(Sorte::Kraehe, None, m.id, 100 + n, o) {
                    self.herde.push(t);
                }
            }
        }
    }
}
