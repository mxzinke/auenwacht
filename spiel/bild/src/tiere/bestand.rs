//! Who lives where, and who comes and goes.
use super::*;

/// What lives at a house: the poorer the house, the fewer.
pub(super) fn soll(welt: &Welt) -> Vec<(u32, Sorte, u32)> {
    let mut v = vec![];
    // Young ones are born in spring and grown by autumn.
    let jung = |n: Natur, zahl: u32| if n.zeit_im_jahr(welt.uhr()) { zahl } else { 0 };
    for b in mit_vieh(welt).filter(|b| b.fertig()) {
        let fremd = welt.bau(b.id).is_none();
        let mut her = |s: Sorte, n: u32| (0..n).for_each(|i| v.push((b.id, s, i)));
        match b.art {
            // A hen or two show that somebody lives there.
            Art::Wohnhaus if fremd => her(Sorte::Huhn, 1 + b.id % 2),
            Art::Wohnhaus if welt.haushalte.iter().any(|h| h.haus == Some(b.id)) => {
                her(Sorte::Huhn, 2 + (b.id % 3));
                match b.id % 5 {
                    0 | 3 => her(Sorte::Katze, 1),
                    1 => her(Sorte::Hund, 1),
                    _ => {}
                }
            }
            Art::Bauernhof if fremd => {
                her(Sorte::Huhn, 3);
                her(Sorte::Schwein, 1);
                her(Sorte::Hund, 1);
            }
            Art::Bauernhof => {
                her(Sorte::Huhn, KUEKEN + jung(Natur::Kueken, 3));
                her(Sorte::Schwein, FERKEL + jung(Natur::Ferkel, 3));
                her(Sorte::Hund, 1);
            }
            Art::Weide => her(Sorte::Schaf, LAMM + jung(Natur::Lamm, 2)),
            Art::Ochsenstall if fremd => {}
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
/// Whether somebody still keeps it. The crows on the square belong to it as long as there is one.
fn gehoert_her(welt: &Welt, v: &[(u32, Sorte, u32)], sorte: Sorte, heim: u32, nr: u32) -> bool {
    heim == 0 || if sorte == Sorte::Kraehe { welt.bau(heim).is_some() } else { v.contains(&(heim, sorte, nr)) }
}
/// The yard a new beast is led from: the nearest farm, else the castle.
fn herkunft(welt: &Welt, b: &regeln::Bau) -> Option<Ort> {
    let hof = mit_vieh(welt).filter(|h| h.art == Art::Bauernhof && h.fertig()).min_by(|p, q| abstand(p.ort, b.ort).total_cmp(&abstand(q.ort, b.ort)));
    hof.or(welt.bauten.first()).map(|h| h.tuer()).filter(|o| welt.karte_frei(*o))
}
/// The middle of the side that looks towards where they come from, a step before it.
fn eingang(b: &regeln::Bau, von: Ort) -> Ort {
    let m = b.art.plan().mass;
    let seiten = [[0., m[1] / 2. + 1.2], [0., -m[1] / 2. - 1.2], [m[0] / 2. + 1.2, 0.], [-m[0] / 2. - 1.2, 0.]].map(|p| b.welt(p));
    seiten.into_iter().min_by(|p, q| abstand(*p, von).total_cmp(&abstand(*q, von))).unwrap()
}
impl Tiere {
    /// Who is missing comes out of the house, who has no house any more goes.
    pub(super) fn zaehle(&mut self, welt: &Welt) {
        let v = soll(welt);
        self.herde.retain_mut(|t| {
            t.scheidet = !gehoert_her(welt, &v, t.sorte, t.heim, t.nr);
            // Nobody vanishes while somebody looks. The ox does not go, it stands before the cart.
            let bleibt = !t.scheidet || t.zeigt && t.sichtbar && (t.sorte != Sorte::Ochse || haus(welt, t.heim).is_none());
            if !bleibt {
                if let Some(mut ding) = t.napf.clone() {
                    ding.queue_free();
                }
                t.knoten.clone().queue_free();
            }
            bleibt
        });
        // The first of them last, for they are taken from the end.
        if self.fehlen.is_empty() {
            self.fehlen = v.into_iter().filter(|(heim, s, n)| !self.herde.iter().any(|t| t.heim == *heim && t.sorte == *s && t.nr == *n)).rev().collect();
        }
        // Each new body costs a millisecond or two: while the game runs one in a picture, and the next one in the next.
        let eins = |s: &mut Self| {
            if s.da {
                s.takt = 0.;
            }
            s.da
        };
        // Deer in the deep wood and crows where nobody walks.
        for (s, anzahl) in [(Sorte::Reh, 6), (Sorte::Kraehe, 7)] {
            for n in self.herde.iter().filter(|t| t.sorte == s && t.heim == 0).count() as u32..anzahl {
                // Deer stand in threes.
                let trupp = self.herde.iter().filter(|t| t.sorte == s).nth((n / 3 * 3) as usize).filter(|_| s == Sorte::Reh && n % 3 > 0).map(|t| t.ort);
                let o = (0..40).map(|_| [self.z() * 190. - 95., self.z() * 190. - 95.]).find(|&o| welt.karte_frei(o) && welt.bauten.iter().all(|b| abstand(b.ort, o) > 40.));
                let o = trupp.map(|o| [o[0] + self.z() * 5. - 2.5, o[1] + self.z() * 5. - 2.5]).or(o);
                if let Some(mut t) = o.and_then(|o| self.tier(s, None, 0, n, o)) {
                    if s == Sorte::Reh {
                        // The map of paths allows passing a tree. A whole deer needs room to stand and turn.
                        let frei = |p: Ort| {
                            welt.karte_frei(p)
                                && self.herde.iter().filter(|a| a.sorte == s).all(|a| abstand(a.ort, p) > 1.6)
                                && welt.land.baeume.iter().all(|b| b.gefaellt.is_some() || b.wuchs < 0.3 || (b.ort[0] - p[0]).abs() > 1.4 || abstand(b.ort, p) > 1.4)
                        };
                        if !frei(t.ort) {
                            let [x, z] = t.ort;
                            t.ort = (1..=24)
                                .map(|i| {
                                    let (sin, cos) = (2.4 * i as f32).sin_cos();
                                    let r = (i as f32).sqrt();
                                    [x + r * sin, z + r * cos]
                                })
                                .find(|&p| frei(p))
                                .unwrap_or(t.ort);
                        }
                        // Until the first decision, stand on all four hooves instead of holding the rig pose.
                        t.clip = "stehen";
                        t.spieler.play_ex().name(t.clip).done();
                    }
                    self.herde.push(t);
                    if eins(self) {
                        return;
                    }
                }
            }
        }
        // Three crows have found out where crumbs fall: they live on the market square.
        if let Some(m) = welt.bauten.iter().find(|b| b.art == Art::Marktplatz && b.fertig()) {
            for n in self.herde.iter().filter(|t| t.sorte == Sorte::Kraehe && t.heim == m.id).count() as u32..3 {
                // Around the well, not in it.
                let (w, r) = (self.z() * 6.283, 2.6 + 4. * self.z());
                let o = m.welt([r * w.sin(), r * w.cos()]);
                // They fly in from the wood.
                let wald = self.herde.iter().filter(|t| t.sorte == Sorte::Kraehe && t.heim == 0).map(|t| t.ort).nth(n as usize).filter(|_| self.da);
                if let Some(mut t) = self.tier(Sorte::Kraehe, None, m.id, 100 + n, wald.unwrap_or(o)) {
                    if wald.is_some() {
                        (t.ziel, t.eilig) = (Some(o), true);
                    }
                    self.herde.push(t);
                    if eins(self) {
                        return;
                    }
                }
            }
        }
    }
    /// One who is missing gets its place.
    pub(super) fn kommt(&mut self, welt: &Welt, feld: &Blickfeld, (heim, s, n): (u32, Sorte, u32)) {
        landschaft::atem::atme();
        if self.herde.iter().any(|t| t.heim == heim && t.sorte == s && t.nr == n) {
            return;
        }
        let Some(b) = haus(welt, heim) else { return };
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
            let leer = |p: &Ort| abstand(*p, trog) > 1.6 && !dinge.iter().any(|d| d.drin(*p, 0.5)) && !mit_vieh(welt).any(|n| n.id != b.id && n.drin(*p, 0.5));
            let platz = |p: &Ort| andere.iter().map(|o| abstand(*o, *p)).fold(1.5, f32::min);
            // The roomiest of the free spots. A yard shut in by houses has none on the map of ways, there an empty one will do.
            let v: Vec<Ort> =
                (0..40).map(|_| b.welt([self.z() * 7. - 3.5, vorn + 1.4 + self.z() * 3.4])).filter(|p| leer(p) && !(s == Sorte::Schwein && am_kram(welt, *p))).collect();
            let bester = |v: &mut dyn Iterator<Item = Ort>| v.max_by(|p, q| platz(p).total_cmp(&platz(q)));
            bester(&mut v.iter().copied().filter(|p| welt.karte_frei(*p) && !im_mauerwerk(welt, *p))).or_else(|| bester(&mut v.iter().copied())).unwrap_or(b.tuer())
        };
        let p = if s == Sorte::Ochse { Welt::ochsenplatz(b) } else { p };
        // After dark hens and pigs are in already, whoever loads a village at midnight finds none about.
        let zu_haus = schluepft(s) && (self.da || zieht_sich_zurueck(s, Wetter::von(welt)));
        let mut p = if zu_haus { nachtlager(welt, b, s, n) } else { p };
        // Sit clear of the last step. Spread the litter out when they come out together.
        let ferkel = s == Sorte::Schwein && n >= FERKEL;
        if zu_haus && ferkel || s == Sorte::Katze && abstand(p, b.tuer()) < 1.2 {
            let [x, z] = b.lokal(if ferkel { b.tuer() } else { p });
            let seite = if ferkel { (n - FERKEL) as f32 - 1. } else { 0. };
            p = [0.72, 1.15, 1.6]
                .into_iter()
                .map(|vor| b.welt([x + seite * 0.78, z + vor]))
                // In a narrow alley the opposite wall leaves room only beside the stairs.
                .chain([1.7, -1.7, 2.2, -2.2].into_iter().filter(|_| !ferkel).map(|quer| b.welt([x + quer, z - 0.15])))
                .find(|&q| !welt.land.nass(q) && !mit_vieh(welt).any(|h| h.id != b.id && h.drin(q, 0.3)))
                .unwrap_or(p);
        }
        let mut anreise = vec![];
        if self.da && !zu_haus {
            // While the game runs a dog comes out at the door, and the herd from the farm it was bought at. Else it waits until nobody looks.
            let sieht = |o: Ort| feld.sieht(Vector3::new(o[0], welt.land.y(o), o[1]), 1.6, 160.);
            let von = herkunft(welt, b);
            if s == Sorte::Hund {
                p = b.tuer();
            // At the neighbours' they have been all along, only too far off to be seen.
            } else if sieht(p) && welt.bau(heim).is_some() {
                let Some(von) = von else { return };
                let frei = |q: Ort| welt.karte_frei(q);
                anreise = futterweg(von, eingang(b, von), frei);
                if anreise.is_empty() {
                    return;
                }
                anreise.insert(0, p);
                p = von;
            }
        }
        if let Some(mut t) = self.tier(s, Some(b.art), heim, n, p) {
            t.anreise = anreise;
            if zu_haus {
                t.noch = 200.;
            }
            if s == Sorte::Ochse {
                t.blick = b.dreh + std::f32::consts::PI;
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
}

#[cfg(test)]
mod tests {
    use super::*;
    /// They were counted out every four seconds and set down again somewhere else.
    #[test]
    fn die_kraehen_vom_markt_bleiben() {
        let mut w = Welt::neu(1);
        let markt = w.stelle_hin(Art::Marktplatz, [40., 40.], 0.);
        let v = soll(&w);
        assert!(gehoert_her(&w, &v, Sorte::Kraehe, markt, 101));
        assert!(gehoert_her(&w, &v, Sorte::Reh, 0, 3));
        assert!(!gehoert_her(&w, &v, Sorte::Huhn, markt, 0));
        assert!(v.iter().all(|x| gehoert_her(&w, &v, x.1, x.0, x.2)));
    }
    /// The herd finds its way from the farm into the pasture on open ground.
    #[test]
    fn neue_schafe_kommen_vom_hof() {
        let mut w = Welt::neu(1);
        let frei = |w: &Welt, o: Ort| {
            (0..12).all(|k| w.karte_frei([o[0] + 9. * (k as f32 * 0.52).sin(), o[1] + 9. * (k as f32 * 0.52).cos()])) && w.bauten.iter().all(|b| abstand(b.ort, o) > 20.)
        };
        let orte: Vec<Ort> = (0..900).map(|k| [(k % 30) as f32 * 7. - 105., (k / 30) as f32 * 7. - 105.]).filter(|o| frei(&w, *o)).collect();
        let (hof, weide) = orte.iter().flat_map(|a| orte.iter().map(move |b| (*a, *b))).find(|(a, b)| (24. ..40.).contains(&abstand(*a, *b))).unwrap();
        w.stelle_hin(Art::Bauernhof, hof, 0.);
        let id = w.stelle_hin(Art::Weide, weide, 0.4);
        w.nach_dem_laden();
        let b = w.bau(id).unwrap();
        let von = herkunft(&w, b).unwrap();
        assert!(abstand(von, hof) < 12., "{von:?} {hof:?}");
        let weg = futterweg(von, eingang(b, von), |p| w.karte_frei(p));
        assert!(!weg.is_empty(), "kein Weg von {von:?} nach {:?}", eingang(b, von));
    }
}
