//! What everybody in the story does.
use super::{Fremd, Gastbett, NAH, Sache, Stand, Vorfall};
use crate::bauen::Art::*;
use crate::kampf::Bande;
use crate::leute::{Haltung, Mensch, Rolle, Tun, Wirkung};
use crate::welt::Was;
use crate::{Welt, abstand};
use std::collections::VecDeque;

impl Welt {
    // What those in the story do
    /// True if the story decides what this one does next.
    pub(crate) fn vorfall_plan(&mut self, m: &mut Mensch, p: &mut VecDeque<Tun>) -> bool {
        m.schlaf = false;
        if self.winker_plan(m, p) || self.meister_plan(m, p) {
            return true;
        }
        let Some(v) = self.vorfall.as_ref().filter(|v| v.mensch == m.id || v.zweiter == Some(m.id)).cloned() else { return false };
        let erster = v.mensch == m.id;
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        match (v.was, v.stand) {
            (Sache::Verlaufen, Stand::Heim) => {
                let tuer = self.vor_der_tuer(m.haushalt);
                let Some(x) = self.wer(if erster { v.zweiter.unwrap_or(0) } else { v.mensch }) else { return false };
                let (d, wartet) = (abstand(m.ort, x.ort), x.drin.is_none() && x.pfad().is_empty() && (abstand(x.ort, tuer) < 1.7 || abstand(m.ort, x.ort) < 3.2));
                let z = x.ort;
                if erster {
                    // Arms wide, eyes on the child, and no step more: where they see each other is where they meet.
                    if abstand(m.ort, tuer) > 1.4 && d > 3. {
                        p.push_back(Tun::Geh(tuer));
                    }
                    p.extend([Tun::Schau(z), tu(Haltung::Winken, if d < 3. { 0.6 } else { 1.5 })]);
                } else if wartet && d < NAH + 0.05 {
                    p.extend([Tun::Schau(z), Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(v.mensch))]);
                } else if wartet {
                    let u = [(m.ort[0] - z[0]) / d.max(0.01), (m.ort[1] - z[1]) / d.max(0.01)];
                    let z = [z[0] + u[0] * NAH, z[1] + u[1] * NAH];
                    p.push_back(if d > 1.6 { Tun::Renn(z) } else { Tun::Geh(z) });
                    p.push_back(Tun::Tu(Haltung::Stehen, 0.1, Wirkung::Umarme(v.mensch)));
                } else if abstand(m.ort, tuer) > 2.6 {
                    p.push_back(Tun::Renn([tuer[0] + (m.ort[0] - tuer[0]).signum() * 1.5, tuer[1]]));
                } else {
                    p.extend([Tun::Schau(z), tu(Haltung::Winken, 1.)]);
                }
            }
            (Sache::Verlaufen, _) if !erster => {
                if abstand(m.ort, v.ort) > 1. {
                    p.push_back(Tun::Geh(v.ort));
                }
                p.push_back(tu(Haltung::Weinen, 24.));
            }
            (Sache::Verlaufen, Stand::Offen | Stand::Laeuft) => {
                let tuer = self.vor_der_tuer(m.haushalt);
                if abstand(m.ort, tuer) > 5. {
                    p.push_back(Tun::Geh(tuer));
                } else {
                    let w = self.zufall.zwischen(0., 6.28);
                    p.push_back(Tun::Geh([tuer[0] + 2. * w.sin(), tuer[1] + 2. * w.cos()]));
                }
                p.push_back(tu(Haltung::Suchen, 8.));
            }
            (Sache::Fund, Stand::Kommt | Stand::Offen) => p.extend([tu(Haltung::Staunen, 2.5), tu(Haltung::Stehen, 4.)]),
            (Sache::Nickerchen, _) => {
                if abstand(m.ort, v.ort) > 0.9 {
                    p.push_back(Tun::Geh(v.ort));
                }
                p.push_back(tu(Haltung::Nickerchen, 30.));
            }
            (Sache::Wette, Stand::Kommt | Stand::Offen) => {
                let Some(z) = (if erster { v.zweiter } else { Some(v.mensch) }).and_then(|id| self.wer(id)).map(|x| x.ort) else { return false };
                // Two who boast stand face to face.
                let platz = if erster { v.ort } else { self.gegenueber(v.ort, m.ort) };
                if abstand(m.ort, platz) > 0.3 {
                    p.push_back(Tun::Geh(platz));
                }
                p.push_back(Tun::Schau(if erster { z } else { v.ort }));
                p.push_back(if abstand(z, v.ort) > 1.7 {
                    tu(Haltung::Winken, 2.)
                } else {
                    [tu(Haltung::Reden, 5.), tu(Haltung::Zeigen, 3.26), tu(Haltung::Lachen, 1.84)][self.zufall.unter(3)].clone()
                });
            }
            (Sache::Hochzeit, _) => {
                let (ort, hin) = self.vor_der_burg(if erster { -0.56 } else { 0.56 });
                // The spot may have been built up since: both meet where there is room now.
                if v.stand == Stand::Kommt {
                    let hier = self.vor_der_burg(-0.56).0;
                    self.vorfall.as_mut().unwrap().ort = hier;
                }
                if abstand(m.ort, ort) > 0.4 {
                    p.push_back(Tun::Geh(ort));
                }
                p.push_back(Tun::Schau(hin));
                // Eyes for the village, and more often for each other.
                let k = self.zufall.unter(5);
                match (self.wer(if erster { v.zweiter.unwrap_or(0) } else { v.mensch }), k) {
                    (Some(x), k) if k > 1 && x.pfad().is_empty() && abstand(x.ort, m.ort) < 1.6 => {
                        p.extend([Tun::Schau(x.ort), [tu(Haltung::Reden, 4.), tu(Haltung::Lachen, 1.84), tu(Haltung::Stehen, 3.)][k - 2].clone()])
                    }
                    (_, 0) => p.push_back(tu(Haltung::Winken, 2.45)),
                    _ => p.push_back(tu(Haltung::Stehen, 4.)),
                }
            }
            (Sache::Schlafwandler, _) => {
                m.schlaf = true;
                let w = self.zufall.zwischen(0., 6.28);
                let mitte = if abstand(m.ort, v.ort) > 6. { v.ort } else { [v.ort[0] + 5. * w.sin(), v.ort[1] + 5. * w.cos()] };
                p.push_back(Tun::Geh(self.karte.nah_ort(mitte).unwrap_or(mitte)));
                p.push_back(tu(Haltung::Stehen, 3.));
            }
            (Sache::Nachtsuche, _) => {
                let w = self.zufall.zwischen(0., 6.28);
                let o = [v.ort[0] + 3. * w.sin(), v.ort[1] + 3. * w.cos()];
                p.push_back(Tun::Geh(self.karte.nah_ort(o).unwrap_or(o)));
                p.push_back(tu([Haltung::Suchen, Haltung::Staunen][self.zufall.unter(2)], 4.5));
            }
            (Sache::Klein(_), _) => return self.klein_plan(&v, m, p),
            _ if v.was.nachtleben() => return self.nachtleben_plan(&v, m, p),
            _ => return false,
        }
        true
    }
    pub(super) fn aufnehmen(&mut self, v: &Vorfall, f: Fremd) {
        let tag = self.tag();
        let mut wie = 1;
        match f {
            Fremd::Soldat => {
                // He moves in where there is most room at the table.
                let wo = self.haushalte.iter().filter(|h| !h.koffer()).min_by_key(|h| (h.haus.is_none(), self.dorf().filter(|m| m.haushalt == h.id).count())).map(|h| h.id);
                if let (Some(h), Some(m)) = (wo, self.leute.iter_mut().find(|m| m.id == v.mensch)) {
                    (m.rolle, m.haushalt, m.name) = (Rolle::Dorf, h, "Humpel".into());
                    // Without the helmet he is one of the grey ones.
                    m.gesicht = 4;
                }
            }
            Fremd::Pilger => {
                if let Some(a) = self.adern.iter_mut().find(|a| a.wissen == crate::gebiet::Wissen::Vielleicht && a.menge > 0) {
                    a.wissen = crate::gebiet::Wissen::Wahrscheinlich;
                    wie = 2;
                }
            }
            _ => {}
        }
        if f != Fremd::Soldat {
            self.nachtgast = Some(Gastbett { mensch: v.mensch, wer: f, tag });
        }
        self.ausgang(v.was, v.name.clone(), wie, v.ort);
        self.rufe(v.mensch, vec![Tun::Tu(Haltung::Verbeugen, 2.4, Wirkung::Nichts)]);
    }
    /// Up the road, a bow, a bed perhaps, and on.
    pub(crate) fn fremder_plan(&mut self, m: &mut Mensch) -> VecDeque<Tun> {
        let mut p = VecDeque::new();
        let tu = |h, t| Tun::Tu(h, t, Wirkung::Nichts);
        if let Some(v) = self.vorfall.as_ref().filter(|v| v.mensch == m.id) {
            let burg = self.beim_herrn();
            if abstand(m.ort, v.ort) > 0.8 {
                p.extend([Tun::Geh(v.ort), Tun::Schau(burg), tu(Haltung::Verbeugen, 2.4)]);
            } else {
                p.push_back(tu([Haltung::Stehen, Haltung::Stehen, Haltung::Winken][self.zufall.unter(3)], 6.));
            }
            return p;
        }
        if let Some(p) = self.helfer_plan(m) {
            return p;
        }
        if let Some(p) = self.fehde_plan(m) {
            return p;
        }
        if self.herrengast_plan(m, &mut p) {
            return p;
        }
        if let Some(p) = self.viehhaendler_plan(m) {
            return p;
        }
        if let Some(p) = self.fuhrmann_plan(m) {
            return p;
        }
        if let Some(p) = self.baumeister_plan(m) {
            return p;
        }
        if let Some(p) = self.beistand_plan(m) {
            return p;
        }
        let fort = |w: &Welt| VecDeque::from([Tun::Geh(w.eingang()), Tun::Tu(Haltung::Stehen, 0.2, Wirkung::Fort)]);
        if let Some(p) = self.kirchengast_plan(m) {
            return p;
        }
        let Some(g) = self.nachtgast.filter(|g| g.mensch == m.id) else {
            return self.herbergsgast_plan(m).unwrap_or_else(|| fort(self));
        };
        let h = self.stunde();
        let abend = g.tag == self.tag() && h > 6.;
        if g.wer == Fremd::Bader && abend {
            // From door to door while somebody lies ill.
            if let Some(k) = self.leute.iter().find(|k| k.krank() && k.tot().is_none()).map(|k| (k.id, k.haushalt)) {
                let haus = self.heim(k.1);
                let [tuer, mitte] = self.bau(haus).map_or([m.ort; 2], |b| b.klopfplatz());
                p.extend([
                    Tun::Geh(tuer),
                    Tun::Schau(mitte),
                    tu(Haltung::Klopfen, 2.5),
                    Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(haus)),
                    Tun::Tu(Haltung::Kneten, 14., Wirkung::Heile(k.0)),
                ]);
                return p;
            }
        }
        if abend && h < 22.4 {
            let platz = match g.wer {
                Fremd::Spielmann => self.festplatz(),
                _ => self.bauten.iter().find(|b| b.art == Taverne && b.fertig()).map_or(crate::hof::PLATZ, |b| b.tuer()),
            };
            if g.wer == Fremd::Spielmann && h > 16. {
                if !self.fest_steht_an() && h < 19. {
                    self.feste_feiern(crate::fest::Anlass::Spielmann);
                }
                // Where the others dance, between flute and juggler.
                self.auftritt(m, 0., &mut p);
                p.push_back(tu(Haltung::Musizieren, 30.));
                return p;
            }
            let w = self.zufall.zwischen(0., 6.28);
            let o = [platz[0] + 3.4 * w.sin(), platz[1] + 3.4 * w.cos()];
            p.extend([Tun::Geh(self.karte.nah_ort(o).unwrap_or(o)), tu([Haltung::Stehen, Haltung::Reden][self.zufall.unter(2)], 14.)]);
            return p;
        }
        if m.drin.is_none() && (h > 20. || h < 1.) {
            // The one with the long fingers leaves before the bill.
            if let Some(p) = self.nachtquartier(m, (g.wer == Fremd::Gauner).then_some(1.)) {
                return p;
            }
            let b = self.bauten.iter().find(|b| b.fertig() && matches!(b.art, Gaestekammer | Taverne)).unwrap_or(&self.bauten[0]);
            p.extend([Tun::Geh(b.tuer()), Tun::Tu(Haltung::Stehen, 0.4, Wirkung::Rein(b.id))]);
            p.push_back(Tun::Bis(Haltung::Liegen, if g.wer == Fremd::Gauner { 1. } else { 6.4 }));
            return p;
        }
        self.nachtgast = None;
        if g.wer == Fremd::Gauner && h < 5. {
            // The bed is still warm, and so are his fingers.
            self.naechste += 1;
            let (id, start) = (self.naechste, self.eingang());
            self.banden.push(Bande { id, start, koepfe: 1, lager: None, flieht: false, dieb: true, gehoert: false, ..Bande::default() });
            m.rolle = Rolle::Raeuber(id);
            self.geschichte.letzter_dieb = self.tag();
            p.push_back(tu(Haltung::Stehen, 0.5));
            return p;
        }
        // Even when dawn catches him before the theft, the rogue must walk out of sight.
        m.abgang = g.wer == Fremd::Gauner;
        p.push_back(tu(Haltung::Winken, 2.));
        p.extend(fort(self));
        p
    }
    pub(crate) fn heile(&mut self, id: u32) {
        let Some(k) = self.leute.iter_mut().find(|m| m.id == id) else { return };
        k.genesen();
        let (h, name, ort) = (k.haushalt, k.name.clone(), k.ort);
        self.danke(h, 0.6);
        self.melde(Was::Gesund(name), ort);
    }
}
