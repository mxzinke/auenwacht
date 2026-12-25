//! Three councils. One order every twenty seconds, at most one new site a minute.
mod bitte;
mod wehrbau;
use regeln::{
    Art::*,
    Ware::*,
    markt::Gast,
    wunsch::{Anliegen, Stand},
    *,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weg {
    Bauern,
    Bergbau,
    Handel,
}
use self::Weg::*;

pub struct Rat {
    weg: Weg,
    stand: (usize, usize, usize),
    gesucht: Vec<Art>,
}
impl Rat {
    pub fn neu(weg: Weg) -> Self {
        Self { weg, stand: (0, 0, 0), gesucht: vec![] }
    }
    // A warning at the inn gives time to meet the band in the open.
    fn wache(w: &Welt) -> Option<Befehl> {
        let leute = || w.dorf().filter(|m| m.tauglich() && m.arbeit.and_then(|id| w.bau(id)).is_some_and(|b| b.art == Wachturm));
        if w.getuschel().is_some() && leute().next().is_some() {
            return Some(Befehl::Zuhoeren);
        }
        let ziel = match w.gehoertes() {
            Some(nacht::Geruecht { was: nacht::Klatsch::Raeuber(o, _), tag, .. }) if *tag == w.tag() => Some(o.map(|x| x * 0.75)),
            _ if (5. ..18.).contains(&w.stunde()) => None,
            _ => return None,
        };
        let ids: Vec<_> = leute().filter(|m| m.posten != ziel).map(|m| m.id).collect();
        (!ids.is_empty()).then_some(Befehl::Wache(ids, ziel))
    }
    pub fn entscheide(&mut self, w: &Welt) -> Option<Befehl> {
        if let Some(v) = w.vorfall_offen() {
            use vorfall::Sache::*;
            let k = match v.was {
                Fund => 1,
                Wette if w.taler < 10 => 2,
                Wette => (w.tag() % 2) as u8,
                Nachbar | Hochzeit if v.ware.is_some_and(|(x, n)| w.bestand(x) < n as u32 + w.ziel(x) / 2) => 1,
                _ => 0,
            };
            return [k, 1, 2].into_iter().find(|&k| w.wahl_moeglich(k)).map(Befehl::Entscheide);
        }
        let h = w.haushalte.len() as u16;
        let essen = Ware::ESSEN.iter().map(|&x| w.bestand(x)).sum::<u32>();
        if let Some(b) = w.bitten.iter().find(|b| b.stand == Stand::Offen) {
            let ja = match b.was {
                Anliegen::Essen => essen >= h as u32,
                Anliegen::Holz => w.bestand(Brennholz) >= h as u32,
                Anliegen::Dach => !w.erlaubt(Wohnhaus) || w.bauten.iter().filter(|b| b.art == Wohnhaus).count() >= h as usize,
                Anliegen::Speise(x) => w.bestand(x) >= h as u32,
                Anliegen::Bier => w.bestand(Bier) > 3,
                Anliegen::Tuch => w.bestand(Tuch) > 0,
                Anliegen::Werkzeug => w.bestand(Werkzeug) > 0,
                Anliegen::Wache => w.bauten.iter().any(|b| b.art == Wachturm),
                Anliegen::Weg | Anliegen::Fest => bitte::moeglich(w, b),
            };
            return Some(if ja { Befehl::Versprich(b.id) } else { Befehl::Ablehnen(b.id) });
        }
        if let Some(b) = bitte::einloesen(w) {
            return Some(b);
        }
        if self.weg == Bergbau && w.erlaubt(Wachturm) {
            if let Some(b) = Self::wache(w) {
                return Some(b);
            }
        }
        let kerben = match self.weg {
            // The farms feed themselves. Only surplus loaves pay for cloth.
            Bauern => &[(Brot, h)][..],
            Bergbau => &[(Bretter, 24), (Werkzeug, 6), (Kohle, 6)][..],
            Handel => &[(Bretter, 12), (Bier, 4), (Salzfisch, 6), (Wolle, 0), (Brennholz, 6 * h)][..],
        };
        for &(x, n) in kerben {
            if w.kerben[x as usize] != Some(n) {
                return Some(Befehl::Kerbe(x, Some(n)));
            }
        }
        let adern: Vec<_> = w.adern.iter().enumerate().filter(|(_, a)| w.land.gebiete[w.land.gebiet(a.ort)].eigen).collect();
        if self.weg == Bergbau && w.erlaubt(Berghuette) {
            if let Some(&(i, _)) = adern.iter().find(|(_, a)| !a.auftrag && a.wissen != gebiet::Wissen::Sicher) {
                return Some(Befehl::Schuerfen(i as u32));
            }
        }
        for gast in w.haendler.iter().filter(|g| g.da) {
            let markt = w.bau(w.marktort()).unwrap();
            if markt.frei() == 0 {
                continue;
            }
            let da = |x| w.bestand(x) + if markt.art == Marktplatz { markt.lager[x] as u32 } else { 0 };
            let handel = self.weg == Handel;
            let knapp = self.weg != Bauern && essen < h as u32 * 2;
            for (ware, soll) in [
                (Kohl, if knapp { h } else { 0 }),
                (Mehl, if knapp && self.weg == Bergbau { 6 } else { 0 }),
                (Eisen, if self.weg == Bergbau { 8 } else { 0 }),
                (Salz, if handel && w.erlaubt(Salzerei) { 9 } else { 0 }),
                (Korn, if handel && gast.gast == Gast::Kornhaendler { 24 } else { 0 }),
                (Werkzeug, if handel { 4 } else { 0 }),
                (Tuch, if h >= 14 { h } else { 0 }),
                (Wein, if handel && w.taler > 60 { 2 } else { 0 }),
            ] {
                if da(ware) < soll as u32 && gast.wagen[ware] > 0 && w.taler >= w.kaufpreis(gast, ware) {
                    return Some(Befehl::Kaufe { haendler: gast.id, ware, menge: 1 });
                }
            }
            if knapp && w.leiht(gast) {
                return Some(Befehl::Leihen(gast.id));
            }
        }
        if self.weg == Handel && w.fest <= 0. && w.bestand(Wein) > 0 && (17. ..18.).contains(&w.stunde()) && w.frohe() < 0.75 {
            return Some(Befehl::Fest);
        }
        if (w.zeit / 20.).round() as u64 % 3 != 0 {
            return None;
        }
        // Move the axe when the local wood is gone, even with both sites busy.
        if w.bestand(Stamm) == 0 && w.bauten.iter().any(|b| !b.fertig() && b.fehlt(Stamm) > 0) {
            for b in w.bauten.iter().filter(|b| b.art == Holzfaeller && w.lage(b.id) == Lage::KeinBaum) {
                let reif = w.land.baeume.iter().filter(|t| t.reif() && abstand(t.ort, b.ort) <= 90. && w.land.gebiete[w.land.gebiet(t.ort)].eigen);
                if !reif.clone().any(|t| abstand(t.ort, b.revier) < bauen::REVIER) {
                    if let Some(t) = reif.min_by(|a, c| abstand(a.ort, b.ort).total_cmp(&abstand(c.ort, b.ort))) {
                        return Some(Befehl::Revier(b.id, t.ort));
                    }
                }
            }
        }
        if let Some(b) = bitte::hauptstrasse(w).or_else(|| wehrbau::naechster(w, 2)) {
            return Some(b);
        }
        let offen = w.bauten.iter().filter(|b| !b.fertig() && b.art != Art::Weg && !b.art.wehr()).count();
        if offen >= 2 {
            return None;
        }
        if self.weg == Bergbau {
            use bauen::Betrieb;
            let ausbau = w.burg_naechstes();
            let mehr = ausbau.is_some_and(|a| a.plan().preis.iter().any(|&(x, n)| x == Stein && n as u32 > w.ziel(x) && w.bestand(x) < n as u32));
            let soll = if mehr { Betrieb::Immer } else { Betrieb::Bedarf };
            if let Some(b) = w.bauten.iter().find(|b| b.art == Steinbruch && b.fertig() && b.betrieb != soll) {
                return Some(Befehl::Betrieb(b.id, soll));
            }
            if ausbau.is_some_and(|a| a.plan().preis.iter().all(|&(x, n)| w.bestand(x) >= n as u32)) {
                return Some(Befehl::Burg);
            }
        }
        let stand = (w.bauten.len(), offen, w.land.gebiete.iter().filter(|g| g.eigen).count());
        if self.stand != stand {
            self.stand = stand;
            self.gesucht.clear();
        }
        let n = w.dorf().count();
        let zahl = |a| w.bauten.iter().filter(|b| b.art == a).count();
        let mut plan = vec![
            (Forsthuette, 1),
            (Holzfaeller, 1),
            (Saege, 1),
            (Uferhaus, 1),
            (Fischer, 1),
            (Wohnhaus, 8),
            (Holzfaeller, 2),
            (Berghuette, 1),
            (Steinbruch, 1),
            (Wohnhaus, 11),
            (Forsthuette, 2),
            (Holzfaeller, 3),
            (Foerster, 1),
            (Fischer, 2),
            (Lager, 2),
        ];
        // Keep enough timber and a free corner for the saw.
        if !w.erlaubt(Saege) {
            plan.retain(|&(art, soll)| !(art == Forsthuette && soll > 1 || art == Holzfaeller && soll > 1));
        }
        let nach_grundbedarf = plan.len();
        match self.weg {
            Bauern => plan.extend([
                (Bauernhof, 1),
                (Acker, 3),
                (Muehle, 1),
                (Backstube, 1),
                (Marktplatz, 1),
                (Bauernhof, 2),
                (Acker, 6),
                (Backstube, 2),
                (Karrenschuppen, 1),
                (Keller, 1),
                (Taverne, 1),
                (Braukeller, 1),
            ]),
            Bergbau => plan.extend([
                (Handwerkerhaus, 1),
                (Schmiede, 1),
                (Steinbruch, 2),
                (Uferhaus, 2),
                (Fischer, 3),
                (Berghuette, 1 + adern.len()),
                (Stollen, adern.len()),
                (Wachturm, 2),
                (Karrenschuppen, 1),
                (Marktplatz, 1),
                (Bauernhof, 1),
                (Acker, 2),
                (Muehle, 1),
                (Backstube, 1),
            ]),
            Handel => plan.extend([
                (Uferhaus, 2),
                (Fischer, 3),
                (Saege, 2),
                (Marktplatz, 1),
                (Karrenschuppen, 1),
                (Taverne, 1),
                (Braukeller, 1),
                (Salzerei, 1),
                (Bauernhof, 1),
                (Weide, 2),
                (Keller, 1),
                (Gaestekammer, 1),
            ]),
        }
        if n > 45 {
            plan.insert(nach_grundbedarf + 1, (Lager, 3));
        }
        if n > 60 {
            plan.extend([(Lager, 4), (Forsthuette, 3), (Holzfaeller, 4)]);
        }
        // Compare the economies at the same scale, with room for two newcomers.
        if zahl(Wohnhaus) < (h as usize + 2).min(20) {
            plan.insert(nach_grundbedarf + 2, (Wohnhaus, h as usize + 2));
        }
        // A busy yard may have no room left for the first saw or bakery.
        if w.erlaubt(Saege) && zahl(Saege) == 0 && zahl(Forsthuette) >= 2 && offen == 0 {
            plan.push((Forsthuette, zahl(Forsthuette) + 1));
        }
        if self.weg == Bauern && w.erlaubt(Backstube) && zahl(Backstube) == 0 && zahl(Muehle) > 0 {
            plan.push((Handwerkerhaus, 1));
        }
        for (art, soll) in plan {
            if !w.erlaubt(art) || zahl(art) >= soll || self.gesucht.contains(&art) {
                continue;
            }
            self.gesucht.push(art);
            if art.anbau() {
                let plaetze = w.anbauplaetze(art);
                let platz = match art {
                    Acker => plaetze.iter().max_by(|a, b| w.boden(a.0).total_cmp(&w.boden(b.0))),
                    Stollen => plaetze.iter().find(|(ort, _)| !w.bauten.iter().any(|b| b.art == Stollen && w.ader_bei(b.ort) == w.ader_bei(*ort))),
                    _ => plaetze.first(),
                };
                if let Some(&(ort, dreh)) = platz {
                    return Some(Befehl::Bau { art, ort, dreh });
                }
                if art == Stollen {
                    for &(i, a) in &adern {
                        if a.menge == 0 || w.bauten.iter().any(|b| b.art == Stollen && w.ader_bei(b.ort) == Some(i)) {
                            continue;
                        }
                        for k in 0..180 {
                            let dreh = k as f32 * 2.399;
                            let r = k as f32 / 20.;
                            let ort = [a.ort[0] + r * dreh.sin(), a.ort[1] + r * dreh.cos()];
                            if w.pruefe(art, ort, dreh).is_ok() {
                                return Some(Befehl::Bau { art, ort, dreh });
                            }
                        }
                    }
                }
                // If the suggested corners are taken, try the other side of the yard.
                if matches!(art, Saege | Backstube | Schmiede | Salzerei | Braukeller) {
                    for b in w.bauten.iter().filter(|b| b.fertig() && art.plan().an.contains(&b.art)) {
                        for i in 0..180 {
                            let dreh = i as f32 * 2.399;
                            let r = 6. + i as f32 * (art.plan().weit - 3.) / 180.;
                            let ort = [b.ort[0] + r * dreh.sin(), b.ort[1] + r * dreh.cos()];
                            if w.pruefe(art, ort, dreh).is_ok() {
                                return Some(Befehl::Bau { art, ort, dreh });
                            }
                        }
                    }
                }
                continue;
            }
            let mitte = match art {
                Berghuette if zahl(art) > 0 => adern[zahl(art) - 1].1.ort,
                Berghuette => land::TAELER[w.land.tal as usize].klippen[0],
                Uferhaus => [20., 13.],
                Bauernhof => [-32., 20.],
                Marktplatz => [-22., 24.],
                _ => [0., -6.],
            };
            for i in 0..if art == Marktplatz { 5000 } else { 1800 } {
                let (s, c) = (i as f32 * 2.399).sin_cos();
                let ab = if art == Berghuette && zahl(art) > 0 { 12. } else { 6. };
                let r = ab + (i as f32).sqrt() * 1.7;
                let ort = [mitte[0] + s * r, mitte[1] + c * r];
                let dreh = (-ort[0]).atan2(-6. - ort[1]);
                if w.pruefe(art, ort, dreh).is_ok() {
                    return Some(Befehl::Bau { art, ort, dreh });
                }
                if art == Marktplatz && w.pruefe(art, ort, 0.).is_ok() {
                    return Some(Befehl::Bau { art, ort, dreh: 0. });
                }
            }
            if art == Marktplatz && w.erlaubt(Vorposten) && zahl(Vorposten) == 0 {
                let t = &land::TAELER[w.land.tal as usize];
                let g = &w.land.gebiete[t.kornkammer];
                if g.kauf.is_some() && !g.eigen {
                    return None;
                }
                if !g.eigen && w.taler >= g.preis {
                    return Some(Befehl::Gebiet(t.kornkammer));
                }
                if !g.eigen && w.pruefe(Vorposten, g.mitte, 0.).is_ok() {
                    return Some(Befehl::Bau { art: Vorposten, ort: g.mitte, dreh: 0. });
                }
            }
        }
        None
    }
}
