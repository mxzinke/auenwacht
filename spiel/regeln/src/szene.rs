//! Between two decisions the night has something to look at: small scenes that ask for nothing.
//! Their words stand in the same order in bild/src/geschichten.rs.
use crate::bauen::Art::{Backstube, Fischer, Wachturm};
use crate::klein::{Mit, S, S::*, Wer, Wo, Wo::*};
use crate::leute::{Haltung::*, Tun, Wirkung};
use crate::nachtleben::Schwung;
use crate::natur::Natur;
use crate::requisit::{Akt, Auftritt, Her, Platz, Regung, Zutat};
use crate::schritte::zwischen;
use crate::welt::Was;
use crate::{Ware, Welt};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Szene {
    pub nr: u8,
    pub fassung: u8,
    pub mensch: u32,
    pub zweiter: Option<u32>,
    pub bis: f64,
    /// Its things go by this number.
    #[serde(default)]
    pub requisiten: u32,
}
pub struct Bild {
    pub zeit: (f32, f32),
    pub wer: Wer,
    pub mit: Mit,
    pub jahr: [bool; 4],
    /// What has to be about for each of the two wordings, see natur.rs.
    pub natur: [&'static [Natur]; 2],
    pub a: &'static [S],
    pub b: &'static [S],
    pub dinge: &'static [Auftritt],
}
const B: Bild = Bild { zeit: (20., 4.), wer: Wer::Alle, mit: Mit::Keiner, jahr: [true; 4], natur: [&[]; 2], a: &[], b: &[], dinge: &[] };
const fn d(was: Zutat, her: Her, platz: Platz, regung: Regung, spaeter: bool) -> Auftritt {
    Auftritt { was, her, platz, regung, spaeter }
}
const WARM: [bool; 4] = [true, true, true, false];
/// The one of the morning plan: called out before the castle, in three wordings, one for each plan.
pub const AUFRUF: u8 = 23;
/// Seen, but without a word about it.
const STILLE: u8 = 99;
/// The one where somebody carries a light.
pub const LATERNE: u8 = 20;
/// Words each scene has.
pub const FASSUNGEN: u8 = 2;
/// Quiet seconds of a night until somebody does something worth looking at, and between two scenes.
const STILL: f64 = 52.;
const ABSTAND: f64 = 125.;

pub const BILDER: &[Bild] = &[
    // 0 Two who are married sneak out.
    Bild {
        zeit: (20.5, 0.8),
        wer: Wer::Mann,
        mit: Mit::Haus,
        a: &[Geh(Brunnen), Tu(Reden, 6.), Tu(Lachen, 1.84), Tu(Stehen, 3.), Umarme, Tu(Lachen, 1.84), Geh(Tuer)],
        b: &[Geh(Ihm), Tu(Stehen, 5.), Tu(Lachen, 1.84), Tu(Stehen, 9.)],
        ..B
    },
    // 1 The baker and the oven.
    Bild { zeit: (2.4, 5.2), wer: Wer::In(Backstube), a: &[Geh(Arbeit), Tu(Strecken, 3.7), Tu(Rufen, 1.6), Tu(Zeigen, 3.26), Tu(Kneten, 12.), Tu(Strecken, 3.7)], ..B },
    // 2 The fisher says good morning to the lake.
    Bild {
        natur: [&[Natur::OffenesWasser], &[Natur::OffenesWasser, Natur::Muecke]],
        zeit: (2.6, 5.4),
        wer: Wer::In(Fischer),
        a: &[Geh(Ufer), Tu(Verbeugen, 2.4), Tu(Winken, 2.45), Tu(Stehen, 4.), Tu(Strecken, 3.7), Tu(Angeln, 16.)],
        ..B
    },
    // 3 A child and the store.
    Bild {
        zeit: (20.5, 0.5),
        wer: Wer::Kind,
        a: &[Renn(Lager), Tu(Suchen, 4.5), D(0, Akt::Nimm), Tu(Essen, 8.), D(0, Akt::Fort), Tu(Aufschrecken, 1.2), Renn(Tuer)],
        dinge: &[d(Zutat::Laib, Her::Hand, Platz::Hand, Regung::Ruht, true)],
        ..B
    },
    // 4 The fence walks.
    Bild {
        natur: [&[Natur::NichtWinter], &[Natur::NichtWinter]],
        zeit: (22., 5.),
        a: &[Geh(Beet2), Tu(Suchen, 4.5), Tu(Heben, 1.2), Tu(Ablegen, 1.2), Tu(Suchen, 3.), Tu(Strecken, 3.7), Geh(Tuer)],
        ..B
    },
    // 5 Counting somebody else's cabbages.
    Bild {
        natur: [&[Natur::KohlImBeet], &[Natur::KohlImBeet]],
        zeit: (20., 1.),
        jahr: WARM,
        a: &[Geh(Beet2), Tu(Zeigen, 3.26), Tu(Suchen, 4.5), Tu(Zeigen, 3.26), Tu(Staunen, 2.5), Geh(Tuer)],
        ..B
    },
    // 6 Practises to dance.
    Bild { zeit: (20., 0.5), a: &[Geh(Burg), Tu(Verbeugen, 2.4), Tu(Tanzen, 14.), Tu(Verbeugen, 2.4), Tu(Tanzen, 8.)], ..B },
    // 7 The guard has caught a hedgehog.
    Bild {
        zeit: (22., 4.),
        wer: Wer::In(Wachturm),
        a: &[
            Geh(Lager),
            Tu(Rufen, 1.6),
            D(0, Akt::Tut(Regung::Rollt)),
            Tu(Zeigen, 3.26),
            Tu(Suchen, 4.5),
            Tu(Staunen, 2.5),
            D(0, Akt::Tut(Regung::Ruht)),
            Tu(Verbeugen, 2.4),
            D(0, Akt::Geht),
            Tu(Winken, 2.45),
        ],
        dinge: &[d(Zutat::Igel, Her::Wald, Platz::Vorn(1., 2.5), Regung::Ruht, false)],
        ..B
    },
    // 8 A child shows somebody the moon.
    Bild {
        natur: [&[Natur::Sterne], &[Natur::Sterne]],
        zeit: (20.2, 24.),
        wer: Wer::Kind,
        mit: Mit::Haus,
        a: &[Geh(Beet), Tu(Zeigen, 3.26), Tu(Rufen, 1.6), Tu(Zeigen, 3.26), Tu(Staunen, 5.), Tu(Zeigen, 3.26)],
        b: &[Geh(Ihm), Tu(Stehen, 4.), Tu(Zeigen, 3.26), Tu(Stehen, 4.), Tu(Lachen, 1.84)],
        ..B
    },
    // 9 Sleeps outside because of the snoring.
    Bild {
        natur: [&[Natur::Lauwarm], &[Natur::Lauwarm]],
        zeit: (22., 3.),
        jahr: WARM,
        mit: Mit::Haus,
        a: &[Geh(Tuer), Tu(Zeigen, 3.26), Tu(Ablegen, 1.2), D(0, Akt::Leg), Tu(Nickerchen, 40.), Tu(Strecken, 3.7)],
        dinge: &[d(Zutat::Kissen, Her::Hand, Platz::Hand, Regung::Ruht, false)],
        ..B
    },
    // 10 Two drink to a third.
    Bild {
        zeit: (19.8, 0.5),
        mit: Mit::Kollege,
        a: &[Geh(Taverne), Tu(Reden, 6.), Tu(Anstossen, 2.65), Tu(Trinken, 7.), Tu(Reden, 5.), Tu(Lachen, 1.84)],
        b: &[Geh(Ihm), Tu(Reden, 5.), Tu(Anstossen, 2.65), Tu(Trinken, 7.), Tu(Lachen, 1.84), Tu(Trinken, 4.)],
        ..B
    },
    // 11 Runs from a shadow.
    Bild { zeit: (21., 5.), a: &[Geh(Brunnen), Tu(Stehen, 3.), Tu(Aufschrecken, 1.2), Renn(Tuer), Tu(Aufschrecken, 1.2), Tu(Klopfen, 2.5), Tu(Klopfen, 2.5)], ..B },
    // 12 Water in the nightshirt.
    Bild {
        natur: [&[Natur::NichtWinter], &[Natur::NichtWinter]],
        zeit: (3.4, 5.8),
        a: &[Geh(Brunnen), Tu(Frieren, 3.), Tu(Schoepfen, 9.), Tu(Heben, 1.2), Tu(Frieren, 3.), Geh(Tuer)],
        ..B
    },
    // 13 Late home.
    Bild {
        zeit: (22.4, 2.),
        wer: Wer::Mann,
        mit: Mit::Haus,
        a: &[Geh(Taverne), Tu(Winken, 2.45), Geh(Tuer), Tu(Klopfen, 2.5), Tu(Verbeugen, 2.4), Tu(Reden, 5.)],
        b: &[Geh(Tuer), Tu(Stehen, 14.), Tu(Zeigen, 3.26), Tu(Rufen, 1.6), Tu(Zeigen, 3.26), Tu(Lachen, 1.84)],
        ..B
    },
    // 14 A song under a window, and what comes out of it.
    Bild {
        zeit: (20.4, 0.5),
        wer: Wer::Mann,
        mit: Mit::Nachbar,
        a: &[Geh(Drueben), Tu(Verbeugen, 2.4), Tu(Singen, 45.)],
        b: &[Tu(Stehen, 9.), Eimer, Geh(Ihm), Guss, Tu(Lachen, 1.84)],
        ..B
    },
    // 15 Hammers at bedtime.
    Bild {
        zeit: (19.9, 23.),
        mit: Mit::Nachbar,
        a: &[Geh(Tuer), Tu(Haemmern, 12.), Tu(Verbeugen, 2.4), Tu(Haemmern, 8.)],
        b: &[Tu(Strecken, 3.7), Geh(Ihm), Tu(Rufen, 1.6), Tu(Zeigen, 3.26), Tu(Rufen, 1.6)],
        ..B
    },
    // 16 A race nobody asked for.
    Bild {
        zeit: (19.8, 23.4),
        mit: Mit::Nachbar,
        a: &[Geh(Burg), Tu(Zeigen, 3.26), Renn(Brunnen), Renn(Tuer), Renn(Brunnen), Tu(Jubeln, 2.4)],
        b: &[Geh(Burg), Tu(Zeigen, 3.26), Renn(Brunnen), Renn(Tuer), Tu(Strecken, 3.7)],
        ..B
    },
    // 17 Wakes the cock for a change.
    Bild {
        zeit: (2.6, 5.4),
        a: &[Geh(Beet2), Tu(Rufen, 1.6), D(0, Akt::Kommt), Tu(Stehen, 4.), Tu(Rufen, 1.6), Tu(Rufen, 1.6), D(0, Akt::Tut(Regung::Schmollt)), Tu(Lachen, 1.84), Renn(Tuer)],
        dinge: &[d(Zutat::Hahn, Her::Hof, Platz::Vorn(1.7, 0.4), Regung::Ruht, true)],
        ..B
    },
    // 18 Sweeps before somebody else's door.
    Bild { zeit: (19.8, 23.4), a: &[Geh(Drueben), Tu(Fegen, 16.), Tu(Strecken, 3.7), Tu(Fegen, 8.), Geh(Tuer)], ..B },
    // 19 Nobody wants to be the first to go.
    Bild {
        zeit: (20.4, 0.8),
        mit: Mit::Nachbar,
        a: &[Geh(Brunnen), Tu(Winken, 2.45), Tu(Reden, 7.), Tu(Winken, 2.45), Tu(Reden, 7.), Tu(Winken, 2.45), Tu(Reden, 6.)],
        b: &[Geh(Ihm), Tu(Reden, 5.), Tu(Winken, 2.45), Tu(Reden, 7.), Tu(Winken, 2.45), Tu(Reden, 8.)],
        ..B
    },
    // 20 Looks for the lantern.
    Bild { zeit: (20.4, 5.2), a: &[Geh(Brunnen), Tu(Suchen, 4.5), Geh(Lager), Tu(Suchen, 4.5), Tu(Staunen, 2.5), Geh(Tuer)], ..B },
    // 21 Two plan something big.
    Bild {
        zeit: (19.8, 23.),
        mit: Mit::Kollege,
        a: &[Geh(Burg), Tu(Zeigen, 3.26), Tu(Reden, 5.), Tu(Zeigen, 3.26), Tu(Reden, 6.), Tu(Lachen, 1.84)],
        b: &[Geh(Ihm), Tu(Reden, 4.), Tu(Zeigen, 3.26), Tu(Reden, 5.), Tu(Zeigen, 3.26)],
        ..B
    },
    // 22 The tongue and the winter.
    Bild { zeit: (20., 5.), jahr: [false, false, false, true], a: &[Geh(Brunnen), Tu(Suchen, 3.), Tu(Frieren, 12.), Tu(Aufschrecken, 1.2), Tu(Frieren, 5.), Renn(Tuer)], ..B },
    // 23 What comes first today.
    Bild { zeit: (0., 0.), a: &[Geh(Burg), Tu(Rufen, 1.6), Tu(Rufen, 1.6), Alle(Strecken, 3.7), Tu(Zeigen, 3.26), Tu(Rufen, 1.6), Tu(Jubeln, 2.4)], ..B },
];

impl Welt {
    /// Every second: does the night show something?
    pub(crate) fn szene_sekunde(&mut self) {
        self.schwung_sekunde();
        if let Some(s) = &self.szene {
            // Over once both have done their part.
            let fertig = |id: u32| self.wer(id).is_none_or(|m| m.plan().is_empty() || m.plan().iter().any(|t| matches!(t, Tun::Bis(..))));
            if self.zeit > s.bis || fertig(s.mensch) && s.zweiter.is_none_or(fertig) {
                self.szene = None;
            }
            return;
        }
        let h = self.stunde();
        if self.ohne_vorfaelle
            || !self.vorfall.as_ref().is_none_or(|v| v.stand == crate::vorfall::Stand::Laeuft)
            || self.zeit.round() as u64 % 4 != 0
            || self.her(self.letzter_anlass) < STILL
            || self.her(self.letzte_szene) < ABSTAND
            || !zwischen(h, (19.8, 5.9))
            || self.feiert().is_some()
            || self.zeit < 0.7 * crate::TAG as f64
            || self.banden.iter().any(|b| b.lager.is_none() && !b.haust())
        {
            return;
        }
        let tag = self.tag();
        let mut arten: Vec<(u8, u8)> = vec![];
        let jetzt = self.szenen_jetzt();
        for &(nr, f) in &jetzt {
            let eben = self.szenen.iter().any(|s| s.0 == nr && s.2 + 4 > tag);
            let alt = self.szenen.iter().any(|s| s.0 == nr && s.1 == f && s.2 + 16 > tag);
            if !eben && !alt && arten.last().is_none_or(|a| a.0 != nr) {
                arten.push((nr, f));
            }
        }
        while !arten.is_empty() {
            let (nr, f) = arten.swap_remove(self.zufall.unter(arten.len()));
            if self.szene_beginnt(nr, f, None) {
                return;
            }
        }
        // Every word has been heard this year, or nobody is there for the rest: then it is only seen, without a slip.
        let mut wieder: Vec<u8> = jetzt.iter().map(|x| x.0).filter(|&nr| !self.szenen.iter().any(|s| s.0 == nr && s.2 + 2 > tag)).collect();
        wieder.dedup();
        while !wieder.is_empty() {
            let nr = wieder.swap_remove(self.zufall.unter(wieder.len()));
            if self.szene_beginnt(nr, STILLE, None) {
                return;
            }
        }
    }
    /// Every scene that this hour, this season and the weather allow, with its wordings.
    pub fn szenen_jetzt(&self) -> Vec<(u8, u8)> {
        let passt = |nr: u8, f: u8| self.passt_zu(BILDER[nr as usize].natur[f as usize], BILDER[nr as usize].dinge);
        let zeit = |nr: u8| zwischen(self.stunde(), BILDER[nr as usize].zeit) && BILDER[nr as usize].jahr[self.jahreszeit() as usize];
        // The call of the morning only follows from a plan.
        (0..BILDER.len() as u8).filter(|&nr| nr != AUFRUF && zeit(nr)).flat_map(|nr| (0..FASSUNGEN).map(move |f| (nr, f))).filter(|&(nr, f)| passt(nr, f)).collect()
    }
    /// Lets it begin at once, if there is somebody for it.
    pub fn szene_beginnt(&mut self, nr: u8, fassung: u8, wer: Option<u32>) -> bool {
        let Some(b) = BILDER.get(nr as usize) else { return false };
        let los = self.zufall.unter(1000);
        let Some((a, z)) = wer.map(|w| (w, None)).or_else(|| self.rollen(b.wer, b.mit, None, los)) else { return false };
        // Not across half the valley: the scene would be over before anybody arrives.
        let weit = |w: &Welt, wo: Wo| w.wohin(a, z, w.bauten[0].ort, wo).zip(w.wer(a)).is_none_or(|(o, m)| crate::abstand(o.0, m.ort) > 75. || w.karte.suche(m.ort, o.0).is_none());
        if b.a.iter().any(|s| matches!(s, Geh(o) | Renn(o) if weit(self, *o))) {
            return false;
        }
        let Some(ort) = self.wer(a).map(|m| m.ort) else { return false };
        let name = |id: u32| self.wer(id).map_or(String::new(), |m| m.name.clone());
        let namen = z.map_or(name(a), |z| format!("{}|{}", name(a), name(z)));
        let nummer = self.szenennummer();
        self.szene = Some(Szene { nr, fassung, mensch: a, zweiter: z, bis: self.spaeter(170.), requisiten: nummer });
        let erstes = b.a.iter().find_map(|s| if let Geh(o) | Renn(o) = s { self.wohin(a, z, ort, *o) } else { None });
        let (platz, hin) = erstes.unwrap_or((ort, crate::hof::PLATZ));
        self.auftreten(crate::requisit::szenenbild(nr, fassung), nummer, a, z, platz, hin);
        let sagt: Option<&[S]> = match (nr, fassung) {
            (AUFRUF, 4) => Some(&[Geh(Burg), Tu(Haemmern, 6.), Alle(Strecken, 3.7), Tu(Rufen, 1.6), Tu(Haemmern, 4.), Tu(Jubeln, 2.4)]),
            (AUFRUF, 7) => Some(&[Geh(Burg), Tu(Singen, 7.), Alle(Strecken, 3.7), Tu(Singen, 9.), Tu(Jubeln, 2.4)]),
            _ => None,
        };
        self.beide(a, z, sagt.unwrap_or(b.a), b.b, 0);
        self.szenen.push((nr, fassung, self.tag()));
        if self.szenen.len() > 90 {
            self.szenen.remove(0);
        }
        // Only seen, not asked: the next question does not wait any longer for it.
        self.letzte_szene = self.zeit;
        if fassung != STILLE {
            self.melde(Was::Szene(nr, namen), ort);
        }
        true
    }
    /// The plan of last evening shows: called out in the morning, counted at noon.
    fn schwung_sekunde(&mut self) {
        let Some((s, tag)) = self.schwung.filter(|s| s.1 == self.tag()) else { return };
        let _ = tag;
        let h = self.stunde();
        let stand = self.schwung_menge(s);
        if h < 4.5 {
            self.schwungrad = Schwungrad { ab: stand, wer: self.schwungrad.wer, ..Default::default() };
            return;
        }
        let w = &self.schwungrad;
        if !w.gerufen && h > self.sonne().0.max(5.6) - 0.6 {
            // Always the same plan: after the third time nobody writes it down any more, but it is still called out.
            let neu = |i: &u8| !self.szenen.iter().any(|x| x.0 == AUFRUF && x.1 == s as u8 + 3 * i);
            let fassung = (0..3).find(neu).map_or(STILLE, |i| s as u8 + 3 * i);
            let wer = w.wer.filter(|&id| self.wer(id).is_some_and(Self::rufbar)).or_else(|| self.helfer(crate::hof::PLATZ, &[]).first().copied());
            if let Some(id) = wer.filter(|_| self.vorfall.as_ref().is_none_or(|v| Some(v.mensch) != wer))
                && self.szene_beginnt(AUFRUF, fassung, Some(id))
            {
                self.schwungrad.gerufen = true;
            }
        }
        if s == Schwung::Bauen && h < 12. {
            let neu: Vec<u32> = self.dorf().filter(|m| m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bauen(_) | Wirkung::Decken(_))))).map(|m| m.id).collect();
            for id in neu {
                if !self.schwungrad.haende.contains(&id) {
                    self.schwungrad.haende.push(id);
                }
            }
        }
        if h >= 12. && !self.schwungrad.gezaehlt {
            self.schwungrad.gezaehlt = true;
            let n = if s == Schwung::Bauen { self.schwungrad.haende.len() as u32 } else { stand.saturating_sub(self.schwungrad.ab) };
            if n > 0 {
                self.melde(Was::Geschafft(s, n), self.bauten[0].tuer());
            }
        }
    }
    fn schwung_menge(&self, s: Schwung) -> u32 {
        let summe = |v: &[Ware]| v.iter().map(|&w| self.geschichte.gemacht[w as usize]).sum();
        match s {
            Schwung::Holz => summe(&[Ware::Stamm]),
            Schwung::Essen => summe(&Ware::ESSEN),
            Schwung::Bauen => 0,
        }
    }
}
/// What the plan for today has brought so far.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Schwungrad {
    pub wer: Option<u32>,
    ab: u32,
    gerufen: bool,
    gezaehlt: bool,
    haende: Vec<u32>,
}
