//! What a verdict changes in the village in addition to the goods and the neighbourly feelings.
use crate::Welt;
use crate::gelegenheit::{Fall, Gelegenheit};
use crate::winterlage::{Ordnung, Ration};

impl Welt {
    pub(crate) fn dorfwort(&mut self, g: &Gelegenheit, k: u8) {
        let Fall::Dorf(nr) = g.was else { return };
        match nr {
            crate::faelle::MITGIFT if k < 2 => {
                if let Some(b) = g.zweiter {
                    self.trauung(g.mensch, b);
                    self.in_die_arme(b, g.mensch);
                }
            }
            68 => {
                let ration = if k == 0 { Ration::Not } else { Ration::Voll };
                self.winter_ordnen(Ordnung { ration, ..self.winterordnung() });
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
}

impl Welt {
    /// Earlier saves contain the costs and rewards as they were when the question arose.
    pub(crate) fn alte_dorffragen(&mut self) {
        use crate::faelle::{FAELLE, MITGIFT, WIEGE};
        use crate::gelegenheit::Weg;
        let aktualisieren = |g: &mut Gelegenheit| {
            let Fall::Dorf(nr) = g.was else { return true };
            match nr {
                9 | 10 | 29 | 30 | 32 | 69 | WIEGE | 117 => return false,
                MITGIFT | 68 => {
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
}

impl Welt {
    pub(crate) fn grund_bleibt(&self, nr: u8, a: u32, b: Option<u32>) -> bool {
        match nr {
            11 | crate::faelle::MITGIFT => {
                let dabei = |x, y| x == a || y == a || Some(x) == b || Some(y) == b;
                !self.feier.as_ref().and_then(|f| f.paar).is_some_and(|(x, y)| dabei(x, y))
                    && !self.vorfall.as_ref().is_some_and(|v| v.was == crate::vorfall::Sache::Hochzeit && dabei(v.mensch, v.zweiter.unwrap_or(0)))
            }
            68 => !self.erlass_gilt(crate::erlass::Erlass::KleineRationen),
            70 => self.reisekind(a).is_some(),
            _ => true,
        }
    }
}

impl Welt {
    fn reisekind(&self, eltern: u32) -> Option<u32> {
        if self.regie.reise.is_some() {
            return None;
        }
        let haus = self.wer(eltern)?.haushalt;
        self.dorf().find(|m| m.haushalt == haus && m.wer == crate::Wer::Kind && !m.krank && !m.buendel && m.wund == 0 && Self::rufbar(m) && self.nichts_vor(m)).map(|m| m.id)
    }
    pub(crate) fn heimkehr(&mut self) {
        let Some((kind, bis)) = &self.regie.reise else { return };
        // Be home before the family packs up.
        if self.zeit < *bis && self.haushalt(kind.haushalt).is_some_and(|h| !h.koffer) {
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
}
