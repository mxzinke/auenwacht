//! One of the people: what belongs to them alone. The village decides who gets which work and which log; what a person is,
//! only the person changes. Fields without `pub` can be read and changed through the methods here and nowhere else.
use super::*;
mod gesundheit;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Mensch {
    #[serde(default)]
    pub tagwerk: Tagwerk,
    #[serde(default)]
    pub kapellentag: u32,
    #[serde(default)]
    pub bahre: Option<Box<Bahre>>,
    pub id: u32,
    pub name: String,
    pub wer: Wer,
    /// Which face, hair and clothes.
    pub gesicht: u8,
    pub haushalt: u32,
    pub rolle: Rolle,
    pub arbeit: Option<u32>,
    /// The player chose this post; nobody moves them away again.
    pub fest: bool,
    pub ort: Ort,
    pub blick: f32,
    pub haltung: Haltung,
    /// Seconds in this posture.
    pub seit: f32,
    /// Metres a second right now.
    pub tempo: f32,
    #[serde(default)]
    pub weicht: f32,
    /// Which way round the bush or the corner, 0 as long as none is chosen.
    #[serde(default)]
    pub seite: f32,
    /// Where one comes out of closed ground. Once chosen it stays.
    #[serde(default)]
    pub ausgang: Option<Ort>,
    /// Where the way was last looked for, and how often running from there: see `irrt`.
    #[serde(default)]
    pub gesucht: Option<(Ort, u8)>,
    /// Where this stretch began, the destination and how many steps without getting away.
    #[serde(default)]
    pub umweg: Option<(Ort, Ort, u16)>,
    /// For so many steps held up by a bench or a barrel table.
    #[serde(default)]
    pub am_holz: u8,
    #[serde(default)]
    pub stau: u16,
    #[serde(default)]
    pub rest: f32,
    pub drin: Option<u32>,
    pub traegt: Option<(Ware, u16)>,
    /// What tree the trunk on the shoulder comes from, see Ding.
    #[serde(default)]
    pub holz: u8,
    /// Something for a feast, no good of the village.
    #[serde(default)]
    pub festlast: Option<crate::festbau::Festlast>,
    pub fuhre: Fuhre,
    pub plan: VecDeque<Tun>,
    pub pfad: Vec<Ort>,
    /// This and the next two and `tot` belong to `gesundheit`, nobody else writes them.
    krank: bool,
    /// Life in a fight, 1 whole.
    leben: f32,
    pub gegner: Option<u32>,
    pub schlag: f32,
    /// This blow gets through.
    #[serde(default)]
    pub sitzt: bool,
    #[serde(default)]
    pub stich: bool,
    /// Carries water home.
    #[serde(default)]
    pub eimer: bool,
    /// Only one bucket, and not meant for drinking.
    #[serde(default)]
    pub guss: bool,
    /// Who walks at the hand of whom: the child knows the grown-up and the other way round.
    #[serde(default)]
    pub hand: Option<u32>,
    /// The hands have met.
    #[serde(default)]
    pub gefasst: bool,
    /// Everything they own on the back: newcomers until they are through their door, and those who leave for good.
    #[serde(default)]
    pub buendel: bool,
    /// Where the ox and the wagon of whoever leads a team are.
    #[serde(default)]
    pub zug: Option<[Ort; 2]>,
    /// The ox walks on the rope without its wagon.
    #[serde(default)]
    pub lose: bool,
    /// Walks in their sleep.
    #[serde(default)]
    pub schlaf: bool,
    /// Where the guard was sent.
    pub posten: Option<Ort>,
    /// Whom the guard was sent after.
    #[serde(default)]
    pub ziel: Option<u32>,
    /// Hours in bed until a wound has closed.
    #[serde(default)]
    wund: u8,
    /// Seconds in which nobody gets hold of them, because they have just torn themselves away.
    #[serde(default)]
    pub loest: f32,
    /// On the way to where the lord has sent them: first there, then fight.
    #[serde(default)]
    pub marsch: bool,
    /// Afternoons at the straw man, and the day of the last one, counted from one.
    #[serde(default)]
    pub geuebt: u8,
    #[serde(default)]
    pub uebung: u32,
    /// Raids they have come through sword in hand.
    #[serde(default)]
    pub siege: u8,
    #[serde(default)]
    pub gekaempft: bool,
    /// The last pay day he was at, counted from one, and how often the purse was empty since.
    #[serde(default)]
    pub sold: u32,
    #[serde(default)]
    pub offen: u8,
    /// Came into the village, found their feet and was grown up on these days, counted from one; 0 unknown or not here.
    #[serde(default)]
    pub da: u32,
    #[serde(default)]
    pub laeuft: u32,
    #[serde(default)]
    pub gross: u32,
    /// Takes up a pitchfork when the horn blows this night: 0 for no.
    #[serde(default)]
    pub miliz: u32,
    /// The Rotte they belong to, and whether they carry a weapon of their own there.
    #[serde(default)]
    pub rotte: Option<u32>,
    #[serde(default)]
    pub waffe: bool,
    /// Leads a beast on a rope.
    #[serde(default)]
    pub treibt: bool,
    /// Has a long way before him and steps out, one of many.
    #[serde(default)]
    pub marschiert: bool,
    /// Belongs to another lord and is on an errand of his.
    #[serde(default)]
    pub auswaerts: bool,
    /// Sent by a lord who stands by us, with this march.
    #[serde(default)]
    pub hilft: Option<u32>,
    /// Carries this message, see `herrschaft::boten`.
    #[serde(default)]
    pub bote: Option<u32>,
    /// 0 on the ground, 1 on top of the wall, in between on a ladder.
    #[serde(default)]
    pub hoch: f32,
    /// Seconds since death.
    tot: Option<f32>,
    /// On the last stretch from the meeting place to cover. Survives a blocked path and a reload.
    #[serde(default)]
    pub abgang: bool,
    pub fort: bool,
}
impl Mensch {
    /// A copy that differs in this: how the picture shows somebody between two steps. The one in the village stays as he is.
    pub fn anders(&self, wie: impl FnOnce(&mut Self)) -> Self {
        let mut m = self.clone();
        wie(&mut m);
        m
    }
    /// Somebody at this place, to ask what the rules would have them do there.
    pub(crate) fn am(id: u32, ort: Ort) -> Self {
        Self { id, ort, ..Default::default() }
    }
    /// Between two throws, up and down the field: slowly, the cloth at the hip.
    pub fn saet(&self) -> bool {
        let halt = |t: &&Tun| matches!(t, Tun::Geh(_) | Tun::Tu(Haltung::Stehen | Haltung::Reden | Haltung::Suchen, _, Wirkung::Nichts));
        matches!(self.plan.front(), Some(Tun::Geh(_))) && matches!(self.plan.iter().find(|t| !halt(t)), Some(Tun::Tu(Haltung::Saeen, _, Wirkung::Feld(_))))
    }
    /// On a bench: whoever sits there gets up from it afterwards.
    pub fn auf_bank(&self) -> bool {
        matches!(self.haltung, Haltung::Sitzen | Haltung::Hinsetzen | Haltung::Aufstehen) || self.plan.iter().take(2).any(|t| matches!(t, Tun::Tu(Haltung::Aufstehen, ..)))
    }
    /// A trader in bed leaves ox and wagon behind his stall.
    pub fn wagen_steht(&self) -> bool {
        matches!(self.rolle, Rolle::Haendler(_)) && (self.drin.is_some() || self.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Rein(_) | Wirkung::Karre(_)))))
    }
    pub(crate) fn frei(&self) -> bool {
        self.tauglich() && self.arbeit.is_none() && !self.fest && !self.plan.iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Bahre(_))))
    }
    /// A way was looked for from here. Again and again from the same spot means that each one found leads straight back to it.
    pub(crate) fn irrt(&mut self) -> bool {
        let (von, n) = match self.gesucht {
            Some((von, n)) if crate::abstand(von, self.ort) < 1.2 => (von, n.saturating_add(1)),
            _ => (self.ort, 1),
        };
        self.gesucht = Some((von, n));
        n > 5
    }
    /// The same without counting on.
    pub(crate) fn irrt_schon(&self) -> bool {
        self.gesucht.is_some_and(|(von, n)| n > 5 && crate::abstand(von, self.ort) < 1.2)
    }
    /// Changing corners, looking for another way and waiting for another wagon all reset
    /// the short count. None of them means the wagon has got away from this spot.
    pub(crate) fn fortschritt(&mut self) {
        let Some(Tun::Geh(z) | Tun::Renn(z)) = self.plan.front() else { return };
        let (von, ziel, n) = self.umweg.get_or_insert((self.ort, *z, 0));
        if *ziel != *z || crate::abstand(*von, self.ort) > 3. {
            (*von, *ziel, *n) = (self.ort, *z, 0);
        }
        *n = n.saturating_add(1);
    }
    /// A full minute circling one spot.
    pub(crate) fn kreist(&self) -> bool {
        self.umweg.is_some_and(|(_, _, n)| n >= 600)
    }
    pub(crate) fn steckt(&self) -> bool {
        // On the last stretch, give the wheels time to turn before choosing the same way again.
        self.fuhre == Fuhre::Hand && self.pfad.len() == 1 && self.stau > 110 || self.kreist()
    }
}
