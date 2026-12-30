//! One person's fate, heard at once in the order in which the village acts.
use crate::welt::Tod;
use crate::{Mensch, Ort, Welt};
use std::collections::HashSet;

pub(crate) enum Ereignis<'a> {
    Gestorben { mensch: &'a Mensch, woran: Tod, ursprung: Ort, blick: f32, grab: Ort },
    // The last one carries the whole group for the work that must wait until all are gone.
    Fortgegangen { mensch: &'a Mensch, alle: Option<&'a [Mensch]>, da: &'a HashSet<u32> },
}

impl Ereignis<'_> {
    pub(crate) fn mensch(&self) -> &Mensch {
        match self {
            Self::Gestorben { mensch, .. } | Self::Fortgegangen { mensch, .. } => mensch,
        }
    }
}

impl Welt {
    /// Leaving the list is distinct from dying. The dead leave only when buried.
    pub(crate) fn fortgegangen(&mut self) {
        let fort: Vec<_> = self.leute.iter().filter(|m| m.fort).cloned().collect();
        if fort.is_empty() {
            return;
        }
        let da = self.leute.iter().filter(|m| !m.fort).map(|m| m.id).collect();
        for (i, mensch) in fort.iter().enumerate() {
            let alle = (i + 1 == fort.len()).then_some(fort.as_slice());
            self.geschehen(&Ereignis::Fortgegangen { mensch, alle, da: &da });
        }
    }

    pub(crate) fn geschehen(&mut self, e: &Ereignis) {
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
            }
            Ereignis::Fortgegangen { alle, .. } => {
                self.plan_hoert(e);
                self.jagd_hoert(e);
                self.waffe_hoert(e);
                self.last_hoert(e);
                self.diebesgut_hoert(e); // Only a load carried clear of the valley counts as stolen.
                if alle.is_none() {
                    return;
                }
            }
        }
        self.geschichte_hoert(e);
        if let Ereignis::Fortgegangen { .. } = e {
            self.leute.retain(|m| !m.fort); // Families count whoever remains after the entire group has left.
        }
        self.familie_hoert(e);
        self.bitten_hoert(e); // An open request rules out a new master.
        self.meister_hoert(e);
        self.lehre_hoert(e);
        self.verfolgung_hoert(e);
        self.taten_hoert(e); // Successful thefts now have their date and stay on record.
    }
}

#[cfg(test)]
mod proben {
    use crate::herrschaft::rotte::{Auftrag, Rotte};
    use crate::welt::Tod;
    use crate::wunsch::{Anliegen, Bitte, Meister, Stand};
    use crate::{Art, Ware, Welt};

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
        assert!(w.meister.iter().any(|x| x.mensch == id));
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
        w.leute[ende - 2].traegt = Some((Ware::Brot, 1));
        w.fortgegangen();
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
