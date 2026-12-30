//! What a verdict changes in the village in addition to the goods and the neighbourly feelings.
use crate::Welt;
use crate::gelegenheit::{Fall, Gelegenheit};
use crate::winterlage::{Ordnung, Ration};

impl Welt {
    pub(crate) fn dorfwort(&mut self, g: &Gelegenheit, k: u8) {
        let Fall::Dorf(nr) = g.was else { return };
        match nr {
            3 => self.zaun_ruecken(g, [0., 0.8, 0.4][k as usize]),
            7 if k == 0 => self.eiche_faellen(g.ort),
            7 => self.regie.geschont.push(g.ort),
            47 if k == 2 => {
                if let Some(orte) = self.pflanzplaetze(g.ort) {
                    self.land.baeume.extend(orte.into_iter().map(crate::Baum::setzling_fuer));
                    self.gelaende_neu = true;
                }
            }
            crate::faelle::MITGIFT if k < 2 => {
                if let Some(b) = g.zweiter {
                    self.trauung(g.mensch, b);
                    self.in_die_arme(b, g.mensch);
                }
            }
            crate::faelle::MEHR_STEUER if k == 0 => self.steuersatz(15),
            36 => self.regie.andacht = k != 1,
            107 => self.regie.ruhetag = (k != 1).then_some((self.tag() + 1, (k == 2).then_some(g.mensch))),
            50 if k != 2 => {
                if let Some((bau, nachfolger)) = self.abloesung(g.mensch) {
                    let _ = self.befehl(crate::Befehl::Umsetzen { mensch: g.mensch, bau: None });
                    let _ = self.befehl(crate::Befehl::Umsetzen { mensch: nachfolger, bau: Some(bau) });
                    self.regie.ruhestand.retain(|&(id, _)| id != g.mensch);
                    self.regie.ruhestand.push((g.mensch, k == 1));
                }
            }
            68 => {
                // "A little less" is no famine, and with the thaw it is over.
                let ration = if k == 0 { Ration::Knapp } else { Ration::Voll };
                self.winter_ordnen(Ordnung { ration, ..self.winterordnung() });
                self.regie.knappe_schuesseln = k == 0;
            }
            70 if k != 1 => {
                if let Some(id) = self.reisekind(g.mensch)
                    && self.rufe(id, vec![])
                    && let Some(i) = self.leute.iter().position(|m| m.id == id)
                {
                    let bis = self.zeit + if k == 0 { 5. } else { 3. } * crate::TAG as f64;
                    self.regie.reise = Some((Box::new(self.leute.remove(i)), bis));
                }
            }
            _ => {}
        }
    }

    /// Earlier saves contain the costs and rewards as they were when the question arose.
    pub(crate) fn alte_dorffragen(&mut self) {
        use crate::faelle::{FAELLE, MITGIFT, WIEGE};
        use crate::gelegenheit::Weg;
        // The old third question could only follow a wedding the player had already agreed to.
        let paare: Vec<_> = self.regie.offen.iter().chain(&self.regie.wartet).filter(|g| g.was == Fall::Dorf(WIEGE)).filter_map(|g| Some((g.mensch, g.zweiter?))).collect();
        for (a, b) in paare {
            if let (Some(x), Some(y)) = (self.wer(a), self.wer(b))
                && x.haushalt != y.haushalt
                && x.wer != y.wer
                && self.erwachsenes_kind(x)
                && self.erwachsenes_kind(y)
                && self.grund_bleibt(MITGIFT, a, Some(b))
            {
                self.trauung(a, b);
            }
        }
        let aktualisieren = |g: &mut Gelegenheit| {
            let Fall::Dorf(nr) = g.was else { return true };
            match nr {
                4 | 9 | 10 | 29 | 30 | 32 | 69 | WIEGE | 117 => return false,
                3 | 7 | MITGIFT | 47 | 50 | 68 | 107 => {
                    let f = &FAELLE[nr as usize];
                    g.wege = f.wege.iter().map(|w| Weg { taler: w.taler, ware: w.ware, folgen: w.folgen.to_vec() }).collect();
                }
                _ => {}
            }
            true
        };
        self.regie.offen.retain_mut(aktualisieren);
        self.regie.wartet.retain_mut(aktualisieren);
    }

    pub(crate) fn ort_bleibt(&self, g: &Gelegenheit) -> bool {
        match g.was {
            Fall::Dorf(3) => self.streitzaun(g.mensch) == Some(g.ort),
            Fall::Dorf(7) => self.eiche(g.ort).is_some() && self.faellbar(g.ort) && self.land.besitzer(self.land.gebiet(g.ort)) == crate::orte::SPIELER,
            Fall::Dorf(47) => self.pflanzplaetze(g.ort).is_some(),
            _ => true,
        }
    }

    pub(crate) fn grund_bleibt(&self, nr: u8, a: u32, b: Option<u32>) -> bool {
        match nr {
            11 | crate::faelle::MITGIFT => {
                let dabei = |x, y| x == a || y == a || Some(x) == b || Some(y) == b;
                !self.feier.as_ref().and_then(|f| f.paar).is_some_and(|(x, y)| dabei(x, y))
                    && !self.vorfall.as_ref().is_some_and(|v| v.was == crate::vorfall::Sache::Hochzeit && dabei(v.mensch, v.zweiter.unwrap_or(0)))
            }
            50 => self.abloesung(a).is_some(),
            68 => !self.erlasse.an(crate::erlass::Erlass::KleineRationen),
            70 => self.reisekind(a).is_some(),
            _ => true,
        }
    }

    fn reisekind(&self, eltern: u32) -> Option<u32> {
        if self.regie.reise.is_some() {
            return None;
        }
        let haus = self.wer(eltern)?.haushalt;
        self.dorf().find(|m| m.haushalt == haus && m.wer == crate::Wer::Kind && !m.krank() && !m.buendel && m.wund() == 0 && Self::rufbar(m) && self.nichts_vor(m)).map(|m| m.id)
    }
    pub(crate) fn heimkehr(&mut self) {
        let Some((kind, bis)) = &self.regie.reise else { return };
        // Be home before the family packs up.
        if self.zeit < *bis && self.haushalt(kind.haushalt).is_some_and(|h| !h.koffer()) {
            return;
        }
        let (mut m, _) = self.regie.reise.take().unwrap();
        if self.haushalt(m.haushalt).is_none()
            && let Some(h) = self.haushalte.first()
        {
            m.haushalt = h.id;
        }
        m.ort = self.eingang();
        m.drin = None;
        m.haltung = crate::Haltung::Stehen;
        m.buendel = true;
        let i = self.leute.iter().position(|x| x.id > m.id).unwrap_or(self.leute.len());
        self.leute.insert(i, *m);
    }

    pub(crate) fn alte_eiche(&self, a: u32) -> Option<crate::Ort> {
        let revier = self.bau(self.wer(a)?.arbeit?)?.revier;
        self.land
            .baeume
            .iter()
            .enumerate()
            .filter(|(i, b)| {
                b.form == 1
                    && b.gefaellt.is_none()
                    && b.stamm() == 2
                    && crate::abstand(b.ort, revier) <= crate::bauen::REVIER
                    && self.land.besitzer(self.land.gebiet(b.ort)) == crate::orte::SPIELER
                    && !self.regie.geschont.contains(&b.ort)
                    && !self.belegt(*i as u32)
                    && self.faellbar(b.ort)
            })
            .map(|(_, b)| b.ort)
            .min_by(|&o, &p| crate::abstand(o, revier).total_cmp(&crate::abstand(p, revier)))
    }

    pub(crate) fn eiche(&self, ort: crate::Ort) -> Option<usize> {
        self.land.baeume.iter().position(|b| b.ort == ort && b.form == 1 && b.gefaellt.is_none() && b.stamm() == 2)
    }

    fn eiche_faellen(&mut self, ort: crate::Ort) {
        let Some(i) = self.eiche(ort) else { return };
        let Some(w) = (0..32).map(|k| k as f32 * std::f32::consts::TAU / 32.).find(|&w| self.fall_frei(ort, w)) else { return };
        let b = &mut self.land.baeume[i];
        (b.gefaellt, b.sturz, b.arbeit) = (Some(0.), w, 0.01);
        self.stuempfe.push(i);
        self.gelaende_neu = true;
        self.entastet(i as u32);
    }

    /// The complaint starts at three thin saplings in this forester's district.
    pub(crate) fn jungwald(&self, a: u32) -> Option<[usize; 3]> {
        let revier = self.bau(self.wer(a)?.arbeit?)?.revier;
        let jung: Vec<_> = self
            .land
            .baeume
            .iter()
            .enumerate()
            .filter(|(i, b)| {
                b.gefaellt.is_none()
                    && b.stamm() == 0
                    && crate::abstand(b.ort, revier) <= crate::bauen::REVIER
                    && self.land.besitzer(self.land.gebiet(b.ort)) == crate::orte::SPIELER
                    && !self.belegt(*i as u32)
            })
            .map(|(i, _)| i)
            .collect();
        jung.iter().find_map(|&i| {
            let mut nah = jung.iter().copied().filter(|&j| j != i && crate::abstand(self.land.baeume[i].ort, self.land.baeume[j].ort) < 15.);
            Some([i, nah.next()?, nah.next()?])
        })
    }
    pub(crate) fn drei_stuempfe(&mut self, a: u32) {
        if let Some(jung) = self.jungwald(a) {
            for i in jung {
                let b = &mut self.land.baeume[i];
                (b.gefaellt, b.arbeit) = (Some(90.), 0.);
                self.stuempfe.push(i);
            }
            self.gelaende_neu = true;
        }
    }

    /// The six sites must be free together, including the space between the saplings.
    pub(crate) fn pflanzplaetze(&self, ort: crate::Ort) -> Option<Vec<crate::Ort>> {
        let mut neu = Vec::with_capacity(6);
        for ring in 1..=10 {
            for j in 0..6 * ring {
                let w = std::f32::consts::TAU * j as f32 / (6 * ring) as f32;
                let r = ring as f32 * 3.2;
                let o = [ort[0] + r * w.sin(), ort[1] + r * w.cos()];
                if self.land.besitzer(self.land.gebiet(o)) == crate::orte::SPIELER
                    && self.land.feld(o).is_some_and(|f| self.land.pfad[f] <= 0.15)
                    && self.karte.frei(o)
                    && !self.land.am_bach(o, 0.9)
                    && !self.geweiht(o, 3.)
                    && !self.bauten.iter().any(|b| b.drin(o, 4.) || b.im_garten(o, 0.5))
                    && !self.land.baeume.iter().any(|b| crate::abstand(b.ort, o) < 3.)
                    && !neu.iter().any(|&p| crate::abstand(o, p) < 3.)
                {
                    neu.push(o);
                    if neu.len() == 6 {
                        return Some(neu);
                    }
                }
            }
        }
        None
    }

    fn abloesung(&self, alt: u32) -> Option<(u32, u32)> {
        let b = self.bau(self.wer(alt)?.arbeit?)?;
        if b.abriss() || b.art != crate::Art::Holzfaeller || !b.fertig() {
            return None;
        }
        self.dorf().find(|m| m.frei() && !m.alt() && self.ansprechbar(m) && !self.haushalt(m.haushalt).is_some_and(|h| h.koffer())).map(|m| (b.id, m.id))
    }

    /// Once a week from noon on. A whole day without a stroke of work was a quarter of an hour in which nothing grew.
    pub(crate) fn hat_frei(&self, id: u32) -> bool {
        self.stunde() >= 13. && self.regie.ruhetag.is_some_and(|(ab, wer)| wer.is_none_or(|x| x == id) && self.tag().checked_sub(ab).is_some_and(|n| n % 7 == 0))
    }
    pub(crate) fn andacht(&self) -> bool {
        self.regie.andacht && (17. ..18.).contains(&self.stunde()) && self.hat(crate::Art::Kapelle)
    }
    pub fn schankpause(&self) -> bool {
        self.sperrstunde() || self.andacht()
    }

    pub(crate) fn streitzaun(&self, a: u32) -> Option<crate::Ort> {
        let b = self.bau(self.haushalt(self.wer(a)?.haushalt)?.haus?)?;
        if !b.hat_garten() || b.abriss() || b.hof_steht != crate::bauen::ALLES {
            return None;
        }
        let ort = b.garten([0., -0.55]);
        (self.gartenzaun(b, |s| crate::abstand(s.ort, ort) < 1.6).count() == 2).then_some(ort)
    }
    pub(crate) fn zaun_ruecken(&mut self, g: &Gelegenheit, versatz: f32) {
        if let Some(b) = self.bauten.iter_mut().find(|b| b.hat_garten() && b.garten([0., -0.55]) == g.ort) {
            b.zaunversatz = versatz;
            self.hof_geaendert();
        }
    }
}
