//! The director: watches how much is open and how long it has been quiet, brings one thing after the other, and holds back when it gets
//! crowded. He makes nothing up: everything he shows was registered by some module or follows from who lives here and what they have.
use crate::faelle::{FAELLE, Klage, Thema, UNTER_SICH};
use crate::gelegenheit::{Drang, Fall, Folge, Gelegenheit, Leumund, Urteil};
use crate::leute::{Haltung, Mensch, Tun, Wirkung};
use crate::welt::Was;
use crate::wunsch::Stand;
use crate::{SCHRITT, TAG, Welt};
use serde::{Deserialize, Serialize};

/// So long people wait for an answer that does not hurry, in real seconds. Then they see to it themselves.
const GEDULDIG: f32 = 240.;
/// Never two questions at once.
pub const OFFEN: usize = 1;
pub const MIT_FRIST: usize = 1;
/// Seconds before the screen between two questions, whoever asks. The lord has a village to build, and a question is only worth something
/// if there are few of them. Never by the clock: one pause is longer than the other.
pub const ATEM: (f32, f32) = (210., 330.);
/// By day anything may come. By night only what keeps somebody awake, and that once.
const TAGS: std::ops::Range<f32> = 5.6..22.4;
/// Even a departing dealer leaves three minutes after the last question.
const LUFT: f32 = 180.;
/// Nobody asks the lord anything before he has seen his valley. The steps are counted from midnight, and he comes in the morning.
const ANKUNFT: f64 = 150.;
/// And nobody quarrels before him in the first ten minutes, except the two families over the one house.
const SCHONFRIST: f64 = 600.;
/// Until the same may come up again among other people: longer than anybody plays in one go.
const WIEDER: f64 = 4. * 3600.;
/// Registered but never shown: longer nobody waits for his turn.
const WARTESCHLANGE: usize = 24;
/// Every so many seconds whoever has a question lifts an arm.
const WINKT: u64 = 30;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Regie {
    pub offen: Vec<Gelegenheit>,
    pub(crate) wartet: Vec<Gelegenheit>,
    pub urteile: Vec<Urteil>,
    /// Already asked, then overtaken by events. There was no decision to record.
    #[serde(default)]
    zurueckgezogen: Vec<(u8, f64)>,
    /// How two houses stand to each other, the smaller number first.
    pub bande: Vec<(u32, u32, f32)>,
    pub leumund: Leumund,
    #[serde(default)]
    pub(crate) waldfeuer: Option<(crate::Ort, f64)>,
    #[serde(default)]
    pub(crate) geschont: Vec<crate::Ort>,
    /// First day off and, if the rest is voluntary, the one who asked for it.
    #[serde(default)]
    pub(crate) ruhetag: Option<(u32, Option<u32>)>,
    #[serde(default)]
    pub(crate) andacht: bool,
    /// Retired axe hands and those who still help at home.
    #[serde(default)]
    pub(crate) ruhestand: Vec<(u32, bool)>,
    /// The child is away with the rafters, with all belongings and its date of return.
    #[serde(default)]
    pub(crate) reise: Option<(Box<Mensch>, f64)>,
    /// Smaller helpings until spring, because somebody asked for them.
    #[serde(default)]
    pub(crate) knappe_schuesseln: bool,
    /// The family promised the next vacant house.
    #[serde(default)]
    pub(crate) naechstes_haus: Option<u32>,
    /// The step of the last new question of any kind, and which story and request that was.
    letzte: u64,
    gesehen: [u32; 2],
    /// Who had something to say last.
    #[serde(default)]
    pub(crate) gesichter: Vec<u32>,
    /// The step after which the next one is looked for.
    #[serde(default)]
    versuch: u64,
    /// The night in which somebody could not sleep last.
    #[serde(default)]
    nacht: u32,
    /// How long it has been quiet before the screen, see `eile`.
    #[serde(default)]
    ruhe: f32,
    /// And how long it stays quiet this time.
    #[serde(default)]
    pause: f32,
    /// Two houses that have already taken their old quarrel into the street.
    #[serde(default)]
    strassenzank: Option<(u32, u32, u32)>,
    /// What verdicts have left behind, see nachspiel.rs.
    #[serde(default)]
    pub nachspiele: Vec<crate::nachspiel::Nachspiel>,
    #[serde(default)]
    pub(crate) regungen: Vec<crate::nachspiel::Regung>,
    /// What they are just carrying out, and what is said over their heads, see vollzug.rs.
    #[serde(default)]
    pub vollzug: Vec<crate::vollzug::Vollzug>,
    #[serde(default)]
    pub(crate) sprueche: Vec<crate::vollzug::Spruch>,
}
impl Welt {
    /// Real seconds played so far. All patience of the director is measured by it, never by the calendar: a night goes by in two minutes, and
    /// then everything would be due at once.
    pub fn spielzeit(&self) -> f64 {
        self.takt as f64 * SCHRITT as f64
    }
    /// The fire against wolves burns at the edge of the forest until sunrise.
    pub fn waldfeuer(&self) -> Option<crate::Ort> {
        self.regie.waldfeuer.filter(|&(_, bis)| self.uhr() < bis).map(|(o, _)| o)
    }
    /// Registers something to decide. The director shows it when there is room, at the earliest at `ab`. False if that is known already.
    pub fn anmelden(&mut self, mut g: Gelegenheit) -> bool {
        let doppelt = |x: &Gelegenheit| x.was == g.was && x.mensch == g.mensch;
        if g.wege.is_empty() || self.regie.offen.iter().chain(&self.regie.wartet).any(doppelt) || self.wer(g.mensch).is_none() {
            return false;
        }
        self.naechste += 1;
        g.id = self.naechste;
        g.ab += self.spielzeit();
        g.verfaellt += self.spielzeit();
        self.regie_nennt(&mut g);
        self.regie.wartet.push(g);
        if self.regie.wartet.len() > WARTESCHLANGE {
            // The one that hurries least gives way.
            let k = (0..self.regie.wartet.len()).min_by(|&a, &b| {
                let w = &self.regie.wartet;
                w[a].drang.cmp(&w[b].drang).then(w[b].ab.total_cmp(&w[a].ab))
            });
            k.map(|k| self.regie.wartet.remove(k));
        }
        true
    }
    /// Takes back what no longer holds, shown or not.
    pub fn frage_zurueck(&mut self, was: Fall) {
        self.regie.offen.retain(|g| g.was != was);
        self.regie.wartet.retain(|g| g.was != was);
    }
    /// How a case was decided the last time: for what other modules make of it.
    pub fn urteil(&self, was: Fall) -> Option<&Urteil> {
        self.regie.urteile.iter().rev().find(|u| u.was == was)
    }
    /// All that waits for a word of the lord, whoever brought it up.
    pub fn offene_fragen(&self) -> usize {
        self.regie.offen.len()
            + self.vorfall_fragt().is_some() as usize
            + self.bitten.iter().filter(|b| b.stand == Stand::Offen).count()
            + self.fehde().is_some_and(|f| f.pfahl && f.antwort.is_none()) as usize
    }
    /// All that is lost or broken after a certain hour, words the lord has given among them.
    pub fn laufende_fristen(&self) -> usize {
        self.offene_fragen() - self.regie.offen.iter().filter(|g| g.frist.is_none()).count()
            + self.bitten.iter().filter(|b| b.stand == Stand::Versprochen && !b.besorgt && !b.still).count()
    }
    /// Room for one more question, with a clock or without.
    pub(crate) fn frage_passt(&self, mit_frist: bool) -> bool {
        // Whoever is still learning gets one after the other.
        let hoechstens = if self.wird_gelehrt() { 1 } else { OFFEN };
        // Somebody who is still on the way with a question has the next turn.
        let kommt = self.vorfall.as_ref().is_some_and(|v| v.stand == crate::vorfall::Stand::Kommt && !v.was.von_allein());
        self.offene_fragen() + (kommt as usize) < hoechstens && (!mit_frist || self.laufende_fristen() < MIT_FRIST)
    }
    /// A fight, a fire, or the lord has a house in his hands: nobody comes with anything, and no clock runs.
    pub fn regie_ruht(&self) -> bool {
        // One thing after the other: first the fire.
        self.lehre() == Some(crate::einleitung::Lehre::Feuer)
            // Nor with small matters before the first house is staked out.
            || self.vor_dem_ersten_haus()
            || self.baut
            || self.alarm()
            || self.bauten.iter().any(|b| b.brand() > 0.)
            || self.dorf().any(|m| m.gegner.is_some())
            || self.banden.iter().any(|b| b.lager.is_none() && !b.dieb && !b.haust())
    }
    /// Time to bring something new. Whoever makes the days go by faster is not asked more often for it.
    pub(crate) fn herr_hat_ruhe(&self) -> bool {
        self.regie.ruhe >= self.regie.pause.max(ATEM.0)
    }
    /// Quiet for longer than a pause should be: then whoever has something is looked for further.
    pub(crate) fn lange_nichts(&self) -> bool {
        self.regie.ruhe > 1.3 * ATEM.1
    }
    /// So long the same matter rests. In a real lull half of that has to do.
    fn wieder(&self) -> f64 {
        if self.regie.ruhe > 2. * ATEM.1 { WIEDER / 2. } else { WIEDER }
    }
    fn regie_atmet(&mut self) {
        (self.regie.letzte, self.regie.ruhe) = (self.takt, 0.);
        self.regie.pause = self.zufall.zwischen(ATEM.0, ATEM.1);
    }
    pub(crate) fn frage_hat_luft(&self) -> bool {
        self.regie.letzte == 0 || self.regie.ruhe >= LUFT
    }
    /// What holds up a question. The shorter rest after any command in vorfall_wartet only concerns incidental stories.
    pub fn regie_wartet(&self) -> &'static str {
        if self.regie_ruht() {
            "Gefahr oder Bauen"
        } else if self.offene_fragen() > 0 {
            "Frage offen"
        } else if !self.frage_passt(false) {
            "Fragender unterwegs"
        } else if self.schonfrist() || self.besuch_hat_vorrang() {
            "Anfang"
        } else if !self.herr_hat_ruhe() {
            "Fragenpause"
        } else if !TAGS.contains(&self.stunde()) {
            "Nacht"
        } else {
            "Fall, Besetzung oder nächster Versuch"
        }
    }
    /// Once a second.
    pub(crate) fn regie_sekunde(&mut self) {
        self.heimkehr();
        self.regie_abgang();
        self.handel_fragt();
        self.regie.ruhe += 1. / self.eile.max(1.);
        // Only a new question restarts the clock, never an old petition falling off the list.
        let neu = [
            self.vorfall_fragt().map_or(self.regie.gesehen[0], |v| v.id),
            self.bitten.iter().find(|b| !b.still && b.stand == Stand::Offen).map_or(self.regie.gesehen[1], |b| b.id),
        ];
        if neu != self.regie.gesehen {
            self.regie.gesehen = neu;
            self.regie_atmet();
        }
        if self.regie_ruht() {
            return;
        }
        self.regie_fristen();
        self.regie_winken();
        if self.ohne_vorfaelle || self.besuch_hat_vorrang() || self.nur_kinder_da() || self.spielzeit() < crate::welt::BEGINN + ANKUNFT || self.takt < self.regie.versuch {
            return;
        }
        let tags = TAGS.contains(&self.stunde());
        // One number from noon to noon.
        let nacht = (self.zeit / TAG as f64 + 0.5) as u32;
        self.regie.versuch = self.takt + 50;
        // Continue the visits and the theft at the cart. Villages starting with a built castle
        // have their own balance of merchants, quarrels and raids from the first day.
        let vom_wagen = self.gruendung.is_some();
        if vom_wagen && self.regie.ruhe >= 150. && self.frage_passt(false) && !self.schonfrist() {
            if self.regie.ruhe >= 240. {
                self.dieb_am_waldrand();
            }
            if !self.herr_hat_ruhe() && self.vorfall.is_none() {
                self.alter_streit();
                self.raeumt_aus();
            }
        }
        if !tags {
            if self.herr_hat_ruhe() && self.regie.nacht != nacht && self.frage_passt(false) {
                if let Some(g) = self.regie_sucht() {
                    self.regie.nacht = nacht;
                    self.regie_zeigt(g);
                }
            }
            return;
        }
        let zeit = self.spielzeit();
        self.regie.wartet.retain(|g| zeit <= g.verfaellt);
        self.regie_erledigt();
        // Registered first, the most urgent before the rest; then what the people have among themselves.
        let mut dran: Vec<usize> = (0..self.regie.wartet.len())
            .filter(|&i| {
                self.regie.wartet[i].ab <= zeit
                    && !matches!(self.regie.wartet[i].was, Fall::Dorf(k) if UNTER_SICH.contains(&k))
                    && (self.herr_hat_ruhe() || self.regie.wartet[i].drang == Drang::Jetzt && self.frage_hat_luft())
            })
            .collect();
        dran.sort_by(|&a, &b| {
            let w = &self.regie.wartet;
            w[b].drang.cmp(&w[a].drang).then(w[a].ab.total_cmp(&w[b].ab))
        });
        for i in dran {
            let g = &self.regie.wartet[i];
            if self.frage_passt(g.frist.is_some()) && self.regie_frei(g) {
                let g = self.regie.wartet.remove(i);
                return self.regie_zeigt(g);
            }
        }
        if self.herr_hat_ruhe() && self.frage_passt(false) {
            if let Some(g) = self.regie_sucht() {
                self.regie_zeigt(g);
            } else if vom_wagen {
                // In a village where the suitable cases have all been heard, people still meet in the street.
                self.raeumt_aus();
                self.alter_streit();
            }
        }
    }
    /// An unwatched store in the dark. Use the usual approach through the woods at eleven.
    /// The roll is the same all evening, however often the director looks.
    fn dieb_am_waldrand(&mut self) {
        let tag = self.tag();
        if !(20. ..23.).contains(&self.stunde())
            || tag < 4
            || self.vorhaben.is_some()
            || tag < self.geschichte.letzter_dieb + 3
            || tag < self.geschichte.letzter_ueberfall + 2
            || self.fehde().is_some()
            || self.herr_kommt()
            || self.raub_vor_ort()
            || self.ring.zu
            || self.banden.iter().any(|b| b.lager.is_none())
            || self.verlockung() <= 60.
        {
            return;
        }
        let los = self.tageslos(tag, 94) as f32 / 65536.;
        if los >= self.diebesgefahr() || !self.diebesgut(&|_| true).is_some_and(|(_, id, ..)| self.diebstahlgruende(id).is_some_and(|g| g.unbewacht && g.dunkel)) {
            return;
        }
        let start = self.versteck_nach(los);
        self.vorhaben = Some(crate::nacht::Vorhaben { start, koepfe: 0, frueh: false });
    }
    /// Two people who remember a bad verdict run into each other. If there is no suitable case left,
    /// neighbours may also have an ordinary quarrel in the street. Friends have no reason to fall out.
    fn alter_streit(&mut self) {
        let tag = self.tag();
        let lang = self.herr_hat_ruhe();
        if tag < 2
            || self.regie.strassenzank.is_some_and(|(_, _, t)| tag < t + if lang { 1 } else { 3 })
            || !lang && self.regie.bande.is_empty()
            || self.nacht()
            || !(7. ..19.).contains(&self.stunde())
            || self.fest > 0.
            || self.geruecht.as_ref().is_some_and(|g| g.tag == tag)
            || self.gehoertes().is_some()
            || !lang && self.haushalte.iter().any(|h| h.zank() > 0.)
        {
            return;
        }
        let frei = |m: &Mensch| {
            m.drin.is_none()
                && self.haushalt(m.haushalt).is_some_and(|h| !h.koffer() && h.trauer() <= 0. && h.zank() <= 0.)
                && !m.fest
                && m.rotte.is_none()
                && m.bote.is_none()
                && !self.ist_wache(m)
                && self.ansprechbar(m)
                && m.plan().iter().all(|t| matches!(t, Tun::Geh(_) | Tun::Schau(_) | Tun::Tu(_, _, Wirkung::Nichts)))
        };
        let leute: Vec<_> = self.dorf().filter(|m| frei(m)).collect();
        let paar = leute
            .iter()
            .flat_map(|m| leute.iter().map(move |n| (*m, *n)))
            .filter_map(|(m, n)| {
                let (a, b) = (m.haushalt, n.haushalt);
                if a >= b || self.regie.strassenzank.is_some_and(|(x, y, _)| (a, b) == (x, y)) || crate::abstand(m.ort, n.ort) >= 6. || !self.karte.sieht(m.ort, n.ort) {
                    return None;
                }
                let bund = self.bund(a, b);
                (bund < 0. || lang && bund == 0.).then_some((bund, m, n))
            })
            .min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((bund, m, n)) = paar else { return };
        let (a, b, er, sie, name, hier, dort) = (m.haushalt, n.haushalt, m.id, n.id, m.name.clone(), m.ort, n.ort);
        let grund = if bund < 0. { 6 } else { (self.tageslos(tag, 95) % 6) as u8 };
        let da = self.gegenueber(hier, dort);
        let tu = |h| Tun::Tu(h, crate::schritte::dauer(h), Wirkung::Nichts);
        use Haltung::{Reden, Rufen, Staunen, Zeigen};
        self.rufe(er, vec![Tun::Schau(da), tu(Rufen), tu(Zeigen), tu(Reden), tu(Staunen), tu(Rufen), tu(Zeigen)]);
        self.rufe(sie, vec![Tun::Geh(da), Tun::Schau(hier), tu(Staunen), tu(Rufen), tu(Zeigen), tu(Reden), tu(Rufen)]);
        self.regie.strassenzank = Some((a, b, tag));
        self.geruecht = Some(crate::nacht::Geruecht { mensch: er, name, was: crate::nacht::Klatsch::Zank(a, b, grund), gehoert: true, tag });
        for h in self.haushalte.iter_mut().filter(|h| h.id == a || h.id == b) {
            h.streiten(3.);
        }
        self.launen();
    }
    /// What is owed is paid back without a word from the lord: nobody has to nod to that.
    fn regie_erledigt(&mut self) {
        let zeit = self.spielzeit();
        let klein = |g: &Gelegenheit| matches!(g.was, Fall::Dorf(k) if UNTER_SICH.contains(&k));
        // An advance can be paid back only when the family has saved the money.
        let faellig = |w: &Self, g: &Gelegenheit| g.ab <= zeit && klein(g) && (g.was != Fall::Dorf(crate::faelle::RUECKZAHLUNG) || w.weg_moeglich(g, 0));
        while let Some(i) = self.regie.wartet.iter().position(|g| faellig(self, g)) {
            let g = self.regie.wartet.remove(i);
            let id = g.id;
            self.regie.offen.push(g);
            if !self.richte(id, 0) {
                self.regie.offen.retain(|g| g.id != id);
            }
        }
    }
    /// In no story or scene: a gesture in between would wipe out what they are about to do there.
    pub(crate) fn nichts_vor(&self, m: &Mensch) -> bool {
        let szene = self.szene.as_ref().is_some_and(|s| s.mensch == m.id || s.zweiter == Some(m.id));
        let vorfall = self.vorfall.as_ref().is_some_and(|v| v.mensch == m.id || v.zweiter == Some(m.id));
        !szene && !vorfall && !Self::beauftragt(m)
    }
    /// Awake, on their feet and not busy with another story.
    pub(crate) fn ansprechbar(&self, m: &Mensch) -> bool {
        let schon = self.regie.offen.iter().any(|g| g.mensch == m.id || g.zweiter == Some(m.id));
        m.id != 0
            && m.tauglich()
            && Self::rufbar(m)
            && self.nichts_vor(m)
            && (m.haltung != Haltung::Liegen || !TAGS.contains(&self.stunde()))
            && !schon
            && !self.am_tor(m)
            && !self.hat_urteil(m.id)
            && !self.liegt_im_sterben(m)
    }
    fn regie_frei(&self, g: &Gelegenheit) -> bool {
        // Whoever is not from here stands where the module has put them.
        let geht = |id: u32| self.wer(id).is_some_and(|m| m.rolle != crate::leute::Rolle::Dorf && m.tot().is_none() && !m.fort || self.ansprechbar(m));
        geht(g.mensch) && g.zweiter.is_none_or(geht) && self.frage_gilt(g)
    }
    /// Too early for quarrels and offences.
    pub(crate) fn schonfrist(&self) -> bool {
        self.spielzeit() < crate::welt::BEGINN + SCHONFRIST
    }
    /// Something the people have among themselves, never twice the same and never the same matter twice in a row.
    fn regie_sucht(&mut self) -> Option<Gelegenheit> {
        if self.schonfrist() {
            return None;
        }
        let (eng, tags) = (!self.frage_passt(true), TAGS.contains(&self.stunde()));
        let zuletzt: Vec<Thema> = self
            .regie
            .urteile
            .iter()
            .rev()
            .filter_map(|u| faelle(u.was))
            .take(2 - self.lange_nichts() as usize)
            .map(|k| k.thema)
            .chain(self.regie.offen.iter().filter_map(|g| faelle(g.was)).map(|k| k.thema))
            .collect();
        let wieder = self.wieder();
        let mut v: Vec<(f32, u8)> = vec![];
        for (k, f) in FAELLE.iter().enumerate() {
            let was = Fall::Dorf(k as u8);
            let neulich = |u: &Urteil| u.was == was && self.spielzeit() - u.zeit < wieder;
            if f.danach
                || UNTER_SICH.contains(&(k as u8))
                || tags == f.wenn.contains(&crate::faelle::NACHTS)
                || eng && f.frist > 0.
                || zuletzt.contains(&f.thema)
                || self.regie.urteile.iter().any(neulich)
                || self.regie.zurueckgezogen.iter().any(|&(nr, zeit)| nr as usize == k && self.spielzeit() - zeit < wieder)
                || self.regie.offen.iter().chain(&self.regie.wartet).any(|g| g.was == was)
                || !self.fall_passt(f)
            {
                continue;
            }
            // What depends on more fits better just now.
            // What there is only in a camp goes first: that is over soon.
            let lager = f.wenn.contains(&crate::faelle::Wenn::ImLager) as u8 as f32;
            v.push((f.wenn.len().min(3) as f32 + 2. * lager, k as u8));
        }
        for x in &mut v {
            x.0 += self.zufall.zwischen(0., 2.5);
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        v.into_iter().find_map(|(_, k)| self.fall_besetzt(k))
    }
    /// Who it is about, unless whoever asked has already said so.
    fn regie_nennt(&self, g: &mut Gelegenheit) {
        if g.namen.is_empty() {
            let name = |id: u32| self.wer(id).map_or(String::new(), |m| m.name.clone());
            g.namen = g.zweiter.map_or_else(|| name(g.mensch), |z| format!("{}|{}", name(g.mensch), name(z)));
        }
    }
    pub(crate) fn regie_zeigt(&mut self, mut g: Gelegenheit) {
        self.regie_nennt(&mut g);
        match g.was {
            Fall::Dorf(3) => self.zaun_ruecken(&g, 0.8),
            Fall::Dorf(47) => self.drei_stuempfe(g.mensch),
            _ => {}
        }
        self.regie_atmet();
        if g.id == 0 {
            self.naechste += 1;
            g.id = self.naechste;
        }
        let (wer, z, ort) = (g.mensch, g.zweiter, g.ort);
        self.melde(Was::Frage(g.was, g.namen.clone()), ort);
        self.regie.offen.push(g);
        // They come together where it is about, and go on with their work after a while. The question stays.
        let dorf = |w: &Self, id: u32| w.wer(id).is_some_and(|m| m.rolle == crate::leute::Rolle::Dorf);
        let tu = |h: Haltung| Tun::Tu(h, crate::schritte::dauer(h), Wirkung::Nichts);
        if dorf(self, wer) {
            let blick = z.map_or(self.bauten[0].tuer(), |_| ort);
            self.rufe(wer, vec![Tun::Geh(ort), Tun::Schau(blick), tu(Haltung::Zeigen), tu(Haltung::Reden), tu(Haltung::Winken), tu(Haltung::Reden)]);
        }
        if let Some(z) = z.filter(|&z| dorf(self, z)) {
            let da = self.wer(z).map_or(ort, |m| m.ort);
            let daneben = self.gegenueber(ort, da);
            self.rufe(z, vec![Tun::Geh(daneben), Tun::Schau(ort), tu(Haltung::Reden), tu(Haltung::Zeigen), tu(Haltung::Reden), tu(Haltung::Winken)]);
        }
    }
    /// Who is dead, ill or gone asks nothing any more.
    fn regie_abgang(&mut self) {
        let da = |id: u32| self.leute.iter().any(|m| m.id == id && m.tot().is_none() && !m.fort && !m.krank());
        let weg: Vec<u32> = self.regie.offen.iter().filter(|g| !da(g.mensch) || g.zweiter.is_some_and(|z| !da(z)) || !self.frage_gilt(g)).map(|g| g.id).collect();
        if !weg.is_empty() {
            let jetzt = self.spielzeit();
            self.regie.zurueckgezogen.retain(|&(_, zeit)| jetzt - zeit < WIEDER);
            for g in &self.regie.offen {
                if let Fall::Dorf(nr) = g.was
                    && weg.contains(&g.id)
                {
                    self.regie.zurueckgezogen.push((nr, jetzt));
                }
            }
            self.regie.offen.retain(|g| !weg.contains(&g.id));
        }
    }
    /// The clocks run in real seconds, not while the lord reads it. What nobody answers is settled without the lord, and nobody bears him a grudge.
    fn regie_fristen(&mut self) {
        let (liest, schritt) = (self.liest, 1. / self.eile.max(1.));
        let mut um = vec![];
        for g in &mut self.regie.offen {
            let gelesen = liest.is_some_and(|m| m == g.mensch || Some(m) == g.zweiter);
            if !gelesen && !matches!(g.was, crate::stunde::GRUSS | crate::stunde::KRAEMER) {
                g.steht += schritt;
                if g.steht >= g.frist.unwrap_or(GEDULDIG) {
                    um.push(g.id);
                }
            }
        }
        for id in um {
            let Some(i) = self.regie.offen.iter().position(|g| g.id == id) else { continue };
            let g = self.regie.offen.remove(i);
            match g.quelle {
                Some(q) => self.anlass_vorbei(q),
                None => {
                    if g.was == Fall::Dorf(3) {
                        self.zaun_ruecken(&g, 0.4);
                    }
                    self.folgen_tragen(&g, None, &g.sonst)
                }
            }
            self.beschlossen(&g, None);
        }
    }
    pub(crate) fn beschlossen(&mut self, g: &Gelegenheit, weg: Option<u8>) {
        self.sogleich(g, weg);
        self.ausgegangen(g, weg, None);
    }
    /// What shows at once: who is content with it. Says how the two stand to each other now.
    pub(crate) fn sogleich(&mut self, g: &Gelegenheit, weg: Option<u8>) -> f32 {
        self.regie.urteile.push(Urteil { was: g.was, weg, zeit: self.spielzeit() });
        if self.regie.urteile.len() > 400 {
            self.regie.urteile.remove(0);
        }
        let folgen = weg.and_then(|k| g.wege.get(k as usize)).map_or(&[][..], |w| &w.folgen);
        let froh = |s| folgen.iter().map(|f| if let Folge::Dank(x, n) = f { if *x == s { *n } else { 0. } } else { 0. }).sum::<f32>();
        let wege = [froh(crate::gelegenheit::Seite::Er), froh(crate::gelegenheit::Seite::Sie)];
        let bund = folgen.iter().map(|f| if let Folge::Bund(n) = f { *n } else { 0. }).sum();
        self.nach_dem_urteil(g, wege, bund);
        self.nachspiel_beginnt(g, wege, folgen.iter().any(|f| matches!(f, Folge::Spaeter(..))));
        bund
    }
    /// What comes of it later waits in the queue with everything else.
    pub(crate) fn spaeter_mehr(&mut self, g: &Gelegenheit, weg: Option<u8>, was: Fall, tage: f32) {
        // Nobody knows the day beforehand.
        let ab = (tage * self.zufall.zwischen(0.8, 1.7) * TAG) as f64;
        let neu = match was {
            // The one who kept the chest finds its hidden compartment and asks first.
            Fall::Dorf(k @ crate::faelle::DOPPELBODEN) if weg == Some(1) => g.zweiter.and_then(|z| self.fall_mit(k, z, Some(g.mensch))),
            Fall::Dorf(k) => self.fall_mit(k, g.mensch, g.zweiter),
            // Other modules register their own, see `eigene_folge`.
            _ => None,
        };
        if let Some(neu) = neu {
            self.anmelden(Gelegenheit { ab, verfaellt: ab + 6. * TAG as f64, drang: Drang::Bald, ..neu });
        }
    }
    /// Now and then whoever waits lifts an arm, if there is nothing else in the hands.
    fn regie_winken(&mut self) {
        if self.takt / 10 % WINKT != 0 {
            return;
        }
        let ruht = |m: &Mensch| Self::rufbar(m) && m.drin.is_none() && m.plan().iter().all(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nichts) | Tun::Schau(_)));
        for id in self.regie.offen.iter().map(|g| g.mensch).collect::<Vec<_>>() {
            if self.wer(id).is_some_and(|m| ruht(m) && self.nichts_vor(m)) {
                self.rufe(id, vec![Tun::Tu(Haltung::Winken, 2.45, Wirkung::Nichts)]);
            }
        }
    }
}
fn faelle(was: Fall) -> Option<&'static Klage> {
    if let Fall::Dorf(k) = was { FAELLE.get(k as usize) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wunsch::{Anliegen, Bitte};

    #[test]
    fn ein_dieb_am_dunklen_lager_laesst_sich_verscheuchen() {
        let mut w = Welt::neu(1);
        let tag = (8..24).find(|&t| (w.tageslos(t, 94) as f32) < 65536. * w.diebesgefahr()).unwrap();
        w.zeit = (tag as f64 + 21. / 24.) * TAG as f64;
        let lager = w.stelle_hin(crate::Art::Lager, [25., 22.], 0.);
        w.bau_mut(lager).unwrap().stelle_lager(crate::Ware::Wein, 24);
        w.taler = 120;
        w.ring.zu = true;
        w.dieb_am_waldrand();
        assert!(w.vorhaben.is_none());
        w.ring.zu = false;
        w.dieb_am_waldrand();
        assert!(w.vorhaben.as_ref().is_some_and(|v| v.koepfe == 0));
        w.zeit = (tag as f64 + 23. / 24.) * TAG as f64;
        w.nacht_stunde(23);
        let dieb = w.leute.iter().find(|m| w.ist_dieb(m)).unwrap().id;
        w.befehl(crate::Befehl::Haltet(dieb)).unwrap();
        assert!(w.banden.iter().any(|b| b.dieb && b.flieht));
        assert_eq!(w.offene_fragen(), 0);
    }

    #[test]
    fn alter_streit_ist_zu_hoeren_aber_keine_frage() {
        let mut w = Welt::neu(2);
        w.zeit = 4.5 * TAG as f64;
        let (a, b) = (w.haushalte[0].id, w.haushalte[1].id);
        let ort = w.im_freien(w.bauten[0].tuer(), 2.);
        let daneben = w.gegenueber(ort, w.bauten[0].ort);
        for (haus, platz) in [(a, ort), (b, daneben)] {
            let m = w.leute.iter_mut().find(|m| m.haushalt == haus && m.tauglich() && m.id != 0).unwrap();
            (m.drin, m.ort, m.haltung) = (None, platz, Haltung::Stehen);
            m.plan_abbrechen();
        }
        w.alter_streit();
        assert!(w.gehoertes().is_none());
        w.verbinde(a, b, -0.3);
        w.alter_streit();
        let g = w.gehoertes().unwrap();
        assert!(w.wer(g.mensch).unwrap().plan().iter().any(|t| matches!(t, Tun::Tu(Haltung::Rufen, ..))));
        assert!(w.getuschel().is_none() && w.offene_fragen() == 0);
        assert!(w.haushalt(a).unwrap().zank() > 0. && w.haushalt(b).unwrap().zank() > 0.);
        w.befehl(crate::Befehl::Schlichten(crate::nacht::Urteil::Recht(a))).unwrap();
        assert!(w.haushalt(a).unwrap().zank() == 0. && w.haushalt(b).unwrap().zank() > 0.);
        assert!(w.gehoertes().is_none());
    }

    #[test]
    fn eine_vergessene_bitte_beginnt_keine_neue_pause() {
        let mut w = Welt::neu(1);
        let m = w.dorf().find(|m| m.tauglich()).unwrap().clone();
        w.bitten.push(Bitte {
            id: 123,
            mensch: m.id,
            haushalt: m.haushalt,
            name: m.name,
            was: Anliegen::Fest,
            stand: Stand::Offen,
            bis: w.zeit + 300.,
            lohn: 0,
            dank: false,
            trotz: 0.,
            mal: 0,
            besorgt: false,
            seit: w.zeit,
            still: false,
        });
        w.regie_sekunde();
        assert_eq!(w.regie.ruhe, 0.);
        w.bitten.clear();
        w.eile = 4.;
        for _ in 0..719 {
            w.takt += 10;
            w.regie_sekunde();
        }
        assert!(!w.frage_hat_luft());
        w.takt += 10;
        w.regie_sekunde();
        assert!(w.frage_hat_luft());
    }
}
