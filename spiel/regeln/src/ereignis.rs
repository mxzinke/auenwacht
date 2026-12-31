//! What happened in the village, heard at once in the order in which it acts.
use crate::welt::Tod;
use crate::{Art, Mensch, Ort, Welt};
use std::collections::HashSet;

pub(crate) enum Ereignis<'a> {
    /// `mensch` as he was in his last moment, `ursprung` and `blick` how he lies now.
    Gestorben { mensch: &'a Mensch, woran: Tod, ursprung: Ort, blick: f32, grab: Ort },
    /// Out of the valley, or carried to the grave: with everything he has on him.
    Fortgegangen { mensch: &'a Mensch },
    /// All who went in this step are off the list. `da`: whoever remains.
    Ausgetragen { alle: &'a [Mensch], da: &'a HashSet<u32> },
    /// The builder is out of the list during this step and may be the new master.
    HausFertig { id: u32, art: Art, tuer: Ort, baut: &'a mut Mensch },
    /// All of these have left the list together. A workshop may now find another house.
    HausFort { weg: &'a [u32] },
}

impl Welt {
    /// Whoever is gone leaves the list. The dead do so only when they are buried.
    pub(crate) fn austragen(&mut self) {
        let alle: Vec<_> = self.leute.iter().filter(|m| m.fort).cloned().collect();
        if alle.is_empty() {
            return;
        }
        for mensch in &alle {
            self.geschehen(&mut Ereignis::Fortgegangen { mensch });
        }
        self.leute.retain(|m| !m.fort);
        let da = self.leute.iter().map(|m| m.id).collect();
        self.geschehen(&mut Ereignis::Ausgetragen { alle: &alle, da: &da });
    }
    /// The one place where it is told. The order is part of the rules: some of them draw lots or take the nearest free place.
    pub(crate) fn geschehen(&mut self, e: &mut Ereignis) {
        match e {
            Ereignis::Gestorben { .. } => {
                self.beutel_hoert(e); // The purse takes the first draw, before any dropped weapons.
                self.rotte_hoert(e);
                self.nachbar_hoert(e);
                self.waffe_hoert(e); // What falls first gets the nearest free place.
                self.arbeit_hoert(e);
                self.plan_hoert(e);
                self.last_hoert(e);
                self.bande_hoert(e); // A startled robber changes plans after the fallen man's claims are gone.
                self.grab_hoert(e);
                self.geschichte_hoert(e);
                self.familie_hoert(e);
                self.bitten_hoert(e); // An open request rules out a new master.
                self.meister_hoert(e);
            }
            Ereignis::Fortgegangen { .. } => {
                self.plan_hoert(e);
                self.jagd_hoert(e);
                self.waffe_hoert(e);
                self.last_hoert(e);
                self.diebesgut_hoert(e); // Dates the theft, see `taten_hoert`.
            }
            Ereignis::Ausgetragen { .. } => {
                self.geschichte_hoert(e);
                self.familie_hoert(e);
                self.bitten_hoert(e); // An open request rules out a new master.
                self.meister_hoert(e);
                self.lehre_hoert(e);
                self.verfolgung_hoert(e);
                self.taten_hoert(e);
            }
            Ereignis::HausFertig { art, .. } if art.wehr() => {
                self.wehr_hoert(e); // The wall changes the yard before the master takes his place.
                self.meister_hoert(e);
                self.stuempfe_weg();
            }
            Ereignis::HausFertig { .. } => {
                self.meldung_hoert(e);
                self.gewerk_hoert(e);
                self.anbauten_hoert();
                self.meister_hoert(e);
                self.hof_geaendert();
                self.stuempfe_weg();
                self.burg_hoert(e); // The building site itself may go now.
            }
            Ereignis::HausFort { .. } => {
                self.anbauten_hoert();
                self.zuerst_hoert(e);
                self.familie_hoert(e);
                self.hof_geaendert();
            }
        }
    }
}

#[cfg(test)]
mod proben {
    use crate::herrschaft::rotte::{Auftrag, Rotte};
    use crate::welt::Tod;
    use crate::wunsch::{Anliegen, Bitte, Meister, Stand};
    use crate::{Art, Ware, Welt};

    #[test]
    fn haus_fort_die_saege_bleibt_und_wechselt_den_hof() {
        let mut w = Welt::neu(1);
        let haus = w.stelle_hin(Art::Wohnhaus, [21., 21.], 0.);
        let alt = w.stelle_hin(Art::Forsthuette, [32., 21.], 0.);
        let neu = w.stelle_hin(Art::Forsthuette, [49., 21.], 0.);
        let saege = w.setze(Art::Saege, [42., 21.], 0., Some(alt), true);
        w.haushalte[0].haus = Some(haus);
        w.haushalte[1].unter = Some(haus);
        w.leute[0].arbeit = Some(alt);
        w.leute[0].drin = Some(haus);
        w.zuerst = Some(alt);
        w.bau_mut(haus).unwrap().stelle_lager(Ware::Brot, 3);
        let vorher = w.alles()[Ware::Brot as usize];
        w.bauten_fort(&[haus, alt]);
        assert!(w.bau(haus).is_none() && w.bau(alt).is_none());
        assert!(w.leute[0].arbeit.is_none() && w.leute[0].drin.is_none());
        assert!(w.zuerst.is_none() && w.haushalte[0].haus.is_none());
        let gast = w.haushalte[1].id;
        assert!(w.haushalte[1].unter.is_none() && w.bau(w.heim(gast)).is_some());
        assert_eq!(w.bau(saege).unwrap().an, Some(neu));
        assert_eq!(w.alles()[Ware::Brot as usize], vorher);
    }

    fn dorf() -> (Welt, u32) {
        let mut w = Welt::neu(1);
        let id = w.dorf().find(|m| m.tauglich()).unwrap().id;
        let haus = w.bauten[0].id;
        let m = w.leute.iter_mut().find(|m| m.id == id).unwrap();
        m.arbeit = Some(haus);
        m.rotte = Some(42);
        w.herrschaften.rotten.push(Rotte { id: 42, leute: vec![id], auftrag: Auftrag::Zurueck, start: 1, herz: 1., ..Default::default() });
        w.bauten[0].lehre = Some((id, 1));
        w.meister.push(Meister { mensch: id, art: Art::Saege, bis: w.zeit + 60. });
        w.bitten.push(Bitte {
            id: 1,
            mensch: id,
            haushalt: m.haushalt,
            name: m.name.clone(),
            was: Anliegen::Holz,
            stand: Stand::Versprochen,
            bis: w.zeit + 60.,
            lohn: 0,
            dank: false,
            trotz: 0.,
            mal: 0,
            besorgt: false,
            seit: w.zeit,
            still: false,
        });
        w.leute.iter_mut().find(|m| m.id != id).unwrap().ziel = Some(id);
        w.merke_tat(id, haus, Ware::Brot, 1);
        (w, id)
    }

    fn fort(w: &mut Welt, id: u32) {
        w.leute.iter_mut().find(|m| m.id == id).unwrap().fort = true;
        w.schritt();
        assert!(w.wer(id).is_none());
        assert!(w.bauten.iter().all(|b| b.lehre.is_none_or(|(wer, _)| wer != id)));
        assert!(w.leute.iter().all(|m| m.ziel != Some(id)));
        assert!(w.taten.iter().all(|t| t.dieb != id));
        assert!(w.meister.iter().all(|x| x.mensch != id));
        assert_eq!(w.bitten[0].stand, Stand::Vorbei);
        w.rotten_sekunde();
        assert!(w.herrschaften.rotten.iter().all(|r| !r.leute.contains(&id)));
    }

    #[test]
    fn tod_einmal_und_dann_das_begraebnis() {
        let (mut w, id) = dorf();
        w.sterben(id, Tod::Kampf);
        w.sterben(id, Tod::Alter);
        assert!(w.wer(id).unwrap().arbeit.is_none());
        assert!(w.bauten[0].lehre.is_none());
        assert_eq!(w.bitten[0].stand, Stand::Vorbei);
        assert_eq!(w.geschichte.tote, 1);
        assert_eq!(w.graeber.len(), 1);
        assert_eq!(w.rotte(42).unwrap().herz, 1. - 0.7);
        // Until burial the dead are still on the list.
        assert!(w.leute.iter().any(|m| m.ziel == Some(id)));
        assert!(w.taten.iter().any(|t| t.dieb == id));
        // But the trade cannot wait: another one speaks for it at once.
        assert!(w.meister.iter().any(|x| x.art == Art::Saege) && w.meister.iter().all(|x| x.mensch != id));
        fort(&mut w, id);
    }

    #[test]
    fn zwei_diebe_gehen_zugleich_nur_einer_mit_beute() {
        let mut w = Welt::neu(1);
        w.ueberfall(w.eingang(), 2);
        let ende = w.leute.len();
        let (a, b) = (w.leute[ende - 2].id, w.leute[ende - 1].id);
        for id in [a, b] {
            w.merke_tat(id, w.bauten[0].id, Ware::Brot, 1);
            w.leute.iter_mut().find(|m| m.id == id).unwrap().fort = true;
        }
        w.leute[ende - 2].aufnehmen(Ware::Brot, 1);
        w.austragen();
        assert!(w.wer(a).is_none() && w.wer(b).is_none());
        assert_eq!(w.geschichte.raubgut, [(Ware::Brot, 1)]);
        assert_eq!(w.taten.len(), 1);
        assert!(w.taten[0].weg && w.taten[0].dieb == a);
    }

    #[test]
    fn wegzug_ohne_todesfall() {
        let (mut w, id) = dorf();
        fort(&mut w, id);
        assert_eq!(w.geschichte.tote, 0);
        assert!(w.graeber.is_empty());
    }
}
