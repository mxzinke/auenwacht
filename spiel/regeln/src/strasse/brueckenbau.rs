//! A click lays the same road a player could draw from bank to bank.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Brueckenfehler {
    KeinBach,
    ZuBreit,
    Grund(Nein),
}
impl From<Nein> for Brueckenfehler {
    fn from(n: Nein) -> Self {
        Self::Grund(n)
    }
}

impl Land {
    /// Snap to a cell, so a small hand movement does not turn the deck. The long
    /// axis of the wet cells follows the stream even on old maps without lines.
    fn bachquer(&self, p: Ort) -> Result<(Ort, Ort), Brueckenfehler> {
        let nass = |q| self.feld(q).filter(|&f| self.bach.get(f).is_some_and(|&b| b > 100)).map(|f| self.ort(f));
        let kreis =
            |p: Ort, r: i32| (-r..=r).flat_map(move |i| (-r..=r).map(move |j| [p[0] + i as f32, p[1] + j as f32])).filter_map(nass).filter(move |&q| abstand(p, q) <= r as f32);
        let Some(m) = kreis(p, 6).min_by(|&a, &b| abstand(a, p).total_cmp(&abstand(b, p))) else {
            return Err(if self.nass(p) { Brueckenfehler::ZuBreit } else { Brueckenfehler::KeinBach });
        };
        let mut sum = [0.; 5];
        for q in kreis(m, 5) {
            let [x, z] = [q[0] - m[0], q[1] - m[1]];
            for (s, v) in sum.iter_mut().zip([1., x, z, x * x - z * z, 2. * x * z]) {
                *s += v;
            }
        }
        let [n, x, z, d, k] = sum;
        let winkel = 0.5 * (k - 2. * x * z / n).atan2(d - (x * x - z * z) / n);
        Ok((m, [-winkel.sin(), winkel.cos()]))
    }
}

impl Welt {
    pub fn brueckenvorschlag(&self, p: Ort, decke: Decke) -> Result<(Bruecke, Vorschlag), Brueckenfehler> {
        use Brueckenfehler::*;
        if !self.erlaubt(Weg) || decke == Decke::Pflaster && !self.pflaster_erlaubt() {
            return Err(Nein::Gesperrt.into());
        }
        let (m, r) = self.land.bachquer(p)?;
        let ort = |s: f32| [m[0] + r[0] * s, m[1] + r[1] * s];
        let mut quer = vec![];
        self.land.querungen(&[ort(-9.), ort(9.)], Some(decke), &mut quer);
        let b = quer.iter().find(|b| b.hoehe(m).is_some()).ok_or(ZuBreit)?;
        if b.lang() > 11. {
            return Err(ZuBreit);
        }
        let zug = vec![ort(-abstand(m, b.von) - 1.), ort(abstand(m, b.nach) + 1.)];
        for q in gleichmaessig(&zug, 0.5) {
            if self.land.nass(q) || self.land.enge(q).is_some() {
                return Err(ZuBreit);
            }
            self.strasse_frei(q)?;
        }
        let v = self.vorschlag(&[zug], decke);
        if let Some(n) = v.nein {
            return Err(n.into());
        }
        let [z] = v.neu.as_slice() else { return Err(Nein::Belegt.into()) };
        if !self.ueber_bach(z) {
            return Err(Nein::Belegt.into());
        }
        // Use the very same clearances as the completed road, including
        // neighbouring decks still under construction. Fords may be replaced.
        let mut alt: Vec<_> = self.bruecken().iter().copied().filter(|b| b.decke.is_some()).chain(self.bruecken_im_bau().into_iter().map(|(b, _)| b)).collect();
        let anzahl = alt.len();
        self.land.querungen(z, Some(decke), &mut alt);
        let [b] = &alt[anzahl..] else { return Err(Nein::Belegt.into()) };
        if self.land.im_bach(b.von) || self.land.im_bach(b.nach) || b.hoehe(m).is_none() {
            return Err(ZuBreit);
        }
        Ok((*b, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Befehl, wunsch::REIHE};

    fn tal() -> Welt {
        let mut w = Welt::neu(5008);
        w.offen = REIHE.len() - 1;
        w.schritt();
        w
    }
    fn plaetze(w: &Welt) -> impl Iterator<Item = Ort> + '_ {
        w.land.laeufe.iter().flatten().map(|q| [q[0], q[1]]).filter(|&p| w.land.im_bach(p) && w.land.gebiete[w.land.gebiet(p)].eigen)
    }

    #[test]
    fn gleicher_preis_bis_zum_abriss() {
        for d in [Decke::Kies, Decke::Pflaster] {
            let mut w = tal();
            let p = plaetze(&w).find(|&p| w.brueckenvorschlag(p, d).is_ok()).expect("kein Platz");
            let (b, v) = w.brueckenvorschlag(p, d).unwrap();
            assert_eq!(v.kosten[Stamm], if d == Decke::Kies { 2 } else { 0 });
            assert_eq!(v.kosten[Bretter], if d == Decke::Kies { 3 } else { 0 });
            assert_eq!(v.kosten[Stein], kosten(v.laenge, d, false)[0].1 + if d == Decke::Pflaster { 5 } else { 0 });
            for (ware, n) in v.kosten.paare() {
                w.bauten[0].einlagern(ware, n);
                w.buch.rein[ware as usize] += n as i64;
            }
            w.befehl(Befehl::Strasse { zuege: v.zuege.clone(), decke: d }).unwrap();
            assert_eq!(w.bauten.iter().find(|b| b.bruecke).unwrap().preis(), v.kosten);
            assert!(matches!(w.brueckenvorschlag(p, d), Err(Brueckenfehler::Grund(Nein::Belegt))));
            let mut w = Welt::laden(&w.speichern()).unwrap();
            let bis = w.zeit + 9. * crate::TAG as f64;
            while w.bauten.iter().any(|b| b.bruecke) {
                w.schritt();
                assert!(w.zeit < bis, "Brücke wird nicht fertig bei {p:?}");
            }
            w.bilanz().unwrap();
            let mut w = Welt::laden(&w.speichern()).unwrap();
            assert!(w.bruecken().iter().any(|a| a.decke == Some(d) && abstand(a.von, b.von) < 0.3 && abstand(a.nach, b.nach) < 0.3));
            assert!(w.brueckenvorschlag(p, Decke::Pflaster).is_err());
            w.befehl(Befehl::Rueckbau(v.zuege[0].clone())).unwrap();
            assert!(w.bruecken().iter().all(|b| b.decke.is_none()));
        }
    }

    #[test]
    fn kein_wegstueck_auf_fremdem_land_oder_im_see() {
        let mut w = tal();
        let p = plaetze(&w).find(|&p| w.brueckenvorschlag(p, Decke::Kies).is_ok()).unwrap();
        let g = w.land.gebiet(p);
        w.land.gebiete[g].eigen = false;
        assert!(matches!(w.brueckenvorschlag(p, Decke::Kies), Err(Brueckenfehler::Grund(Nein::Fremd))));
        assert!(matches!(w.brueckenvorschlag(PLATZ, Decke::Kies), Err(Brueckenfehler::KeinBach)));
        let see = (0..w.land.felder()).map(|f| w.land.ort(f)).find(|&p| w.land.y(p) < -0.5).unwrap();
        assert!(matches!(w.brueckenvorschlag(see, Decke::Kies), Err(Brueckenfehler::ZuBreit)));
    }

    #[test]
    fn leute_und_ochsenkarren_nehmen_die_abkuerzung() {
        let mut w = tal();
        let wege = |w: &mut Welt, von, nach| {
            let fuss = w.karte.suche(von, nach).unwrap();
            let wagen = w.karte.fuer_wagen().laufweg(von, nach).unwrap();
            [fuss, wagen]
        };
        let zuege: Vec<_> = plaetze(&w).filter_map(|p| w.brueckenvorschlag(p, Decke::Pflaster).ok()).collect();
        let (b, v, vorher) = zuege
            .into_iter()
            .find_map(|(b, v)| {
                let z = &v.zuege[0];
                let vorher = wege(&mut w, z[0], z[1]);
                vorher.iter().all(|weg| laenge(weg) > laenge(z) + 0.4).then_some((b, v, vorher))
            })
            .expect("kein Umweg am Bach");
        let z = &v.zuege[0];
        w.land.strasse_legen(&v.neu[0], Decke::Pflaster);
        w.bruecken_neu();
        w.hof_geaendert();
        w.karte_pruefen();
        for (alt, neu) in vorher.iter().zip(wege(&mut w, z[0], z[1])) {
            assert!(laenge(&neu) < laenge(alt), "{alt:?} -> {neu:?}");
            let schritte = gleichmaessig(&neu, 0.2);
            assert!(schritte.iter().any(|&p| w.land.im_bach(p)));
            assert!(schritte.iter().filter(|&&p| w.land.im_bach(p)).all(|&p| b.hoehe(p).is_some()), "nasse Füße auf {neu:?}, {b:?}");
        }
    }
}
