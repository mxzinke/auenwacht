//! What strangers have heard about us, and what keeps them away: by name, so that one can go there and help.
use crate::not::speisekammer;
use crate::welt::{Grund, Haushalt};
use crate::{Art::Wohnhaus, Welt};

/// More hunger than one supper missed. Whoever once comes home to an empty pot grumbles; the second evening in a row is what people tell on the road.
pub const RUFSCHAEDLICH: f32 = 1.;

/// What the next family stumbles over.
#[derive(Clone, PartialEq, Debug)]
pub enum Haelt {
    /// These still sleep in the hall. A house is theirs first.
    Dach(Vec<u32>),
    /// These have gone hungry for more than an evening, the worst first.
    Hunger(Vec<u32>),
    /// Everybody eats, but the larder is too empty for one more table.
    Vorrat,
    /// For days no word came from the castle.
    Allein,
    /// More frowns than smiles; the one who frowns most.
    Groll(u32),
}
impl Haelt {
    pub fn grund(&self) -> Grund {
        match self {
            Haelt::Dach(_) => Grund::KeinDach,
            Haelt::Hunger(_) | Haelt::Vorrat => Grund::Hunger,
            Haelt::Allein => Grund::Allein,
            Haelt::Groll(_) => Grund::Groll,
        }
    }
}
impl Welt {
    pub(crate) fn zuzug_am_feuer(&mut self) -> bool {
        if self.zuzug_haelt().is_some() || self.steuer_schreckt() <= 0. || self.einwohner() == 0 || !self.platz_am_feuer() && self.leere_haeuser() == 0 {
            return false;
        }
        let von = self.am_weg(self.beim_herrn(), 20.);
        if self.leute.iter().any(|m| m.rolle == crate::leute::Rolle::Fremder && (self.reitet(m.id) || m.fuhre != crate::leute::Fuhre::Hand) && crate::abstand(m.ort, von) < 5.) {
            return false;
        }
        let id = self.familie(4, None, Some(von));
        self.herren.siedler = self.herren.siedler.saturating_sub(1);
        let name = self.haushalt(id).unwrap().name.clone();
        self.melde(crate::welt::Was::Zuzug(name, 4), von);
        self.freischalten();
        true
    }
    /// Loads of food there are for every family, and how many strangers want to see before they come.
    pub fn essen_je_familie(&self) -> (f32, f32) {
        let essen: u32 = self.bauten.iter().map(|b| b.lager().essen() as u32).sum();
        // Before the cold everybody looks into the larder. In summer they only ask whether we all had supper:
        // fresh fish does not keep, so nobody has four days of it lying about.
        (essen as f32 / self.haushalte.len().max(1) as f32, speisekammer(self.jahreszeit() >= 2))
    }
    fn hungert_lange(h: &Haushalt) -> bool {
        h.hunger() > RUFSCHAEDLICH
    }
    /// Why nobody new comes, and whose fault it is.
    pub fn zuzug_haelt(&self) -> Option<Haelt> {
        let wer = |f: &dyn Fn(&&Haushalt) -> bool| self.haushalte.iter().filter(f).map(|h| h.id).collect::<Vec<_>>();
        let ohne = wer(&|h| h.sucht_dach() && !self.nur_kinder(h.id));
        if !ohne.is_empty() && !self.zelt_genuegt() {
            return Some(Haelt::Dach(ohne));
        }
        let mut hungrig = wer(&|h| Self::hungert_lange(h));
        if !hungrig.is_empty() {
            hungrig.sort_by(|a, b| self.haushalt(*b).map(|h| h.hunger()).partial_cmp(&self.haushalt(*a).map(|h| h.hunger())).unwrap());
            return Some(Haelt::Hunger(hungrig));
        }
        let (da, soll) = self.essen_je_familie();
        // Not for want of half a loaf.
        let familien = self.haushalte.len() as f32;
        if da * familien + 0.5 < (soll * familien).floor() {
            return Some(Haelt::Vorrat);
        }
        if self.verlassen() {
            return Some(Haelt::Allein);
        }
        let truebster = self.haushalte.iter().min_by(|a, b| a.laune().total_cmp(&b.laune()))?;
        (self.haushalte.iter().map(|h| h.laune()).sum::<f32>() < 0.).then_some(Haelt::Groll(truebster.id))
    }
    pub fn zuzug_scheut(&self) -> Option<Grund> {
        self.zuzug_haelt().map(|h| h.grund())
    }
    pub fn leere_haeuser(&self) -> usize {
        self.bauten.iter().filter(|b| b.art == Wohnhaus && b.fertig() && !self.vergabefrei_halten(b.id) && !self.haushalte.iter().any(|h| h.haus == Some(b.id))).count()
    }
}
