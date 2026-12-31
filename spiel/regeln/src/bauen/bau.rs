//! One building, from the first stakes to the last board.
mod baustelle;
mod feuer;
mod vorrat;
mod werkzeug;
use super::{Art, Betrieb, Dach, alles};
use crate::{Ort, Vorrat, Ware, strasse::Decke};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Bau {
    pub id: u32,
    pub art: Art,
    pub ort: Ort,
    pub dreh: f32,
    pub saat: u64,
    /// The house it leans on.
    pub an: Option<u32>,
    /// 0 staked out, 1 done.
    fortschritt: f32,
    /// When the house was finished, so its garden keeps growing across a save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fertig_seit: Option<f64>,
    lager: Vorrat,
    /// What of the price is already in its walls.
    verbaut: Vorrat,
    pub betrieb: Betrieb,
    /// Where the woodcutter goes to, moved with the mouse.
    pub revier: Ort,
    /// Tools wear down; below zero the work goes slowly.
    geschirr: f32,
    /// Growth on field, garden and pasture; ore left in the mountain.
    pub wuchs: f32,
    /// Loads that stand ripe.
    pub reif: u16,
    /// How many it bore when it got ripe. Zero again as soon as the stubble is dug over.
    #[serde(default)]
    pub garben: u16,
    #[serde(default)]
    pub ranken_gepflegt: bool,
    #[serde(default, skip_serializing_if = "crate::wein::Weinbau::leer")]
    pub wein: crate::wein::Weinbau,
    /// Finished brews today, daily mean and days since the last brew.
    #[serde(default)]
    pub sude: u16,
    #[serde(default)]
    pub sude_am_tag: Option<f32>,
    #[serde(default)]
    pub braupause: u32,
    /// Number of days behind the mean, capped at two seasons.
    #[serde(default)]
    pub brautage: u32,
    /// How many things of its yard stand already, the garden last. ALLES once nothing is missing.
    #[serde(default = "alles")]
    pub hof_steht: u8,
    /// Metres the rear fence has moved into this garden.
    #[serde(default)]
    pub zaunversatz: f32,
    /// The basket behind the anglers: 0 none, 1 empty, then one more for each fish in it.
    #[serde(default)]
    pub korb: u8,
    /// Fish and bread that already lay here at midnight.
    #[serde(default)]
    pub(crate) gestern: [u16; 2],
    pub schatz: Option<Ware>,
    /// The smith makes weapons instead of tools.
    pub waffen: bool,
    /// The guard has empty hands: weapons first, whatever the switch says.
    #[serde(default)]
    pub eilig: bool,
    /// On a field: somebody has been told to put up a scarecrow, see `faelle::KRAEHEN`.
    #[serde(default)]
    pub scheuche: bool,
    abriss: bool,
    #[serde(default)]
    pub dach: Option<Dach>,
    #[serde(default)]
    pub schmuck: Option<crate::meister::Schmuck>,
    /// Seconds since somebody last worked here.
    pub ruhe: f32,
    #[serde(default)]
    pub kalt_bis: u32,
    /// Successor and first working day.
    #[serde(default)]
    pub lehre: Option<(u32, u32)>,
    /// How far the castle has grown, 0 to 4.
    #[serde(default)]
    pub stufe: u8,
    /// The middle line of a road, what it is made of, and whether it crosses a brook.
    #[serde(default)]
    pub zug: Vec<Ort>,
    #[serde(default)]
    pub decke: Decke,
    #[serde(default)]
    pub bruecke: bool,
    #[serde(default)]
    pub wehr: Option<crate::ring::Wehr>,
    /// The castle of another lord: which one it is.
    #[serde(default)]
    pub burg: Option<crate::herrschaft::burgplan::Fremdburg>,
    /// The day, counted from one, on which each angler last chopped his hole.
    #[serde(default)]
    pub loch: [u32; 2],
    /// How high the flames are, how much the fire has eaten, and boards that lie ready to mend it.
    #[serde(default)]
    brand: f32,
    #[serde(default)]
    schaden: f32,
    #[serde(default)]
    bretter: u16,
    /// What tree each trunk of the pile comes from, see Ding.
    #[serde(default)]
    pub hoelzer: Vec<u8>,
    #[serde(default)]
    pub tenne: Option<crate::tenne::Tenne>,
    #[serde(default)]
    pub stube: Option<crate::stube::Stube>,
    /// The wash hangs on the line.
    #[serde(default)]
    pub waesche: bool,
    /// Where ox and wagon stood when they were last unhitched, and the day the axles were last greased.
    #[serde(default)]
    pub gespann: Option<[crate::Ort; 2]>,
    #[serde(default)]
    pub pflege: u32,
    #[serde(default)]
    pub kirche: Option<crate::kirche::Kirchenbau>,
    /// Nobody ordered it: it followed its house, see `folgt`.
    #[serde(default)]
    pub selbst: bool,
    /// The first building of a village without a castle: fire, tents and cart, see `gruendung`.
    #[serde(default)]
    pub zeltlager: bool,
    /// Squeezed in where no bed finds room.
    #[serde(default)]
    pub gartenlos: bool,
    /// Stands on a slope: its ground is dug level with the first spades.
    #[serde(default)]
    pub am_hang: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ausgeblendet: Vec<Art>,
    /// A click while the main house is still under construction.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vorgemerkt: Vec<(Art, Ort, f32)>,
}

impl Bau {
    pub(crate) fn neu(id: u32, art: Art, ort: Ort, dreh: f32, fortschritt: f32) -> Self {
        Self {
            id,
            art,
            ort,
            dreh,
            saat: 0,
            an: None,
            fortschritt,
            fertig_seit: None,
            lager: Vorrat::default(),
            verbaut: Vorrat::default(),
            betrieb: Betrieb::Bedarf,
            revier: [0.; 2],
            geschirr: 1.,
            wuchs: 0.,
            reif: 0,
            garben: 0,
            ranken_gepflegt: false,
            wein: Default::default(),
            sude: 0,
            sude_am_tag: None,
            braupause: 0,
            brautage: 0,
            hof_steht: 0,
            zaunversatz: 0.,
            korb: 0,
            gestern: [0; 2],
            schatz: None,
            waffen: false,
            eilig: false,
            scheuche: false,
            abriss: false,
            dach: None,
            schmuck: None,
            ruhe: 999.,
            brand: 0.,
            schaden: 0.,
            bretter: 0,
            kalt_bis: 0,
            lehre: None,
            stufe: 0,
            zug: vec![],
            decke: Decke::Kies,
            bruecke: false,
            wehr: None,
            burg: None,
            loch: [0; 2],
            hoelzer: vec![],
            tenne: Some(Default::default()),
            stube: None,
            waesche: false,
            gespann: None,
            pflege: 0,
            kirche: None,
            selbst: false,
            zeltlager: false,
            gartenlos: false,
            am_hang: false,
            ausgeblendet: vec![],
            vorgemerkt: vec![],
        }
    }
    /// A site to try out before giving it a place in the village.
    pub(crate) fn probe(art: Art, ort: Ort, dreh: f32) -> Self {
        Self::neu(0, art, ort, dreh, 0.)
    }
}
