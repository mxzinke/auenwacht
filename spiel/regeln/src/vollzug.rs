//! What comes of a verdict takes its time. At once there is only what can happen at once: a face, a sentence, a coin on the table, and they
//! set off. What has to be built, dug, fetched or sung comes when the people there have visibly done it, and only then does anybody say how
//! it went. What the village makes of it days later is in nachspiel.rs.
use crate::gelegenheit::{Fall, Folge, Gelegenheit};
use crate::leute::{Haltung, Mensch, Tun, Wer, Wirkung};
use crate::{Ort, TAG, Welt, abstand};
use serde::{Deserialize, Serialize};

/// What they have to do until it is done.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Art {
    /// Nothing: with the word of the lord it is so.
    Gleich,
    Bauen,
    Graben,
    Hacken,
    Pflanzen,
    /// From the store to where it is wanted.
    Tragen,
    Sammeln,
    Feiern,
    Reden,
    Putzen,
    /// Somebody is away for it, or it takes the night: nothing to watch, but nothing to tell either before it is over.
    Weile,
}
/// One word for every case in faelle.rs, one letter for each of its ways. In capitals the other one does it.
const ARTEN: [&str; 153] = [
    "tst", "ssT", "tf", "Gsg", "sps", "ssb", "Tsb", "hs", "bBs", "sss", "sb", "rrs", "sss", "TTH", "sTH", "sss", "tBs", "ss", "tss", "sss", "rrs", "TBs", "ss", "bbs", "tss",
    "sss", "hs", "uB", "sts", "uur", "bbs", "btb", "ts", "ttt", "ssb", "sss", "sss", "sss", "usu", "THt", "sss", "rsT", "ssb", "ss", "ssT", "ssB", "sss", "ssP", "ssB", "ssss",
    "sss", "fs", "ssf", "bbb", "sst", "uUf", "usu", "tst", "GgG", "gts", "sss", "fs", "rs", "fs", "bBs", "zs", "fss", "bs", "ss", "ssh", "sss", "sfs", "ttb", "gts", "Tss", "ts",
    "hh", "sss", "Gsb", "fss", "sss", "Tss", "sst", "rss", "rsb", "sss", "sss", "Bgb", "sss", "usu", "swf", "Tss", "zsz", "tts", "usu", "tsz", "sss", "ssb", "tbb", "zss", "sbB",
    "szb", "gsp", "sst", "www", "sss", "wsw", "sss", "ssf", "fsf", "zsz", "bsb", "zsz", "zsz", "sss", "bsb", "tts", "TBH", "sss", "ssB", "sss", "bbbs", "ttt", "ssf", "suu", "sWs",
    "fsf", "bbb", "sst", "ssb", "ggg", "ths", "sss", "ssb", "sts", "tss", "zzz", "tst", "bsb", "zzs", "fsf", "fss", "bbb", "ss", "bbs", "ss", "hs", "ts", "Ffs", "tts", "ss",
    "UUs", "uus",
];
/// Seconds of work at the place itself.
const MUEHE: f32 = 9.;
/// Real seconds they are glad or cross first, and the limit for matters with no goods to make.
const ERST: f64 = 7.;
const LAENGSTENS: f64 = 1200.;
/// How near is there.
const DA: f32 = 2.6;
/// Real seconds a sentence hangs over a head.
const SPRUCH: f64 = 11.;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vollzug {
    pub frage: Gelegenheit,
    pub weg: u8,
    pub art: Art,
    /// The first one leads.
    pub wer: Vec<u32>,
    pub ort: Ort,
    /// Seconds of work done, since when by `spielzeit`, and for a while until when by the calendar.
    pub getan: f32,
    seit: f64,
    pub bis: f64,
}
/// What somebody says over their head.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Sagt {
    /// They set off for it, willingly or not.
    Los(Art, bool),
    /// So it went.
    Ausgang,
    /// Days later: they come back to it, and are glad of it or not.
    Wieder(crate::nachspiel::Wo, bool),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spruch {
    pub mensch: u32,
    pub was: Fall,
    pub namen: String,
    pub weg: Option<u8>,
    pub sagt: Sagt,
    pub bis: f64,
}
impl Art {
    fn haltung(self) -> Haltung {
        match self {
            Art::Gleich | Art::Weile => Haltung::Stehen,
            Art::Bauen => Haltung::Haemmern,
            Art::Graben => Haltung::Graben,
            Art::Hacken => Haltung::Hacken,
            Art::Pflanzen => Haltung::Setzen,
            Art::Tragen => Haltung::Ablegen,
            Art::Sammeln => Haltung::Suchen,
            Art::Feiern => Haltung::Lachen,
            Art::Reden => Haltung::Reden,
            Art::Putzen => Haltung::Fegen,
        }
    }
}
/// How this way out of it is carried out, and whether the other one does it.
pub fn art(was: Fall, weg: u8) -> (Art, bool) {
    let Fall::Dorf(k) = was else { return (Art::Gleich, false) };
    let c = ARTEN.get(k as usize).and_then(|x| x.as_bytes().get(weg as usize)).copied().unwrap_or(b's');
    let art = match c.to_ascii_lowercase() {
        b'b' => Art::Bauen,
        b'g' => Art::Graben,
        b'h' => Art::Hacken,
        b'p' => Art::Pflanzen,
        b't' => Art::Tragen,
        b'u' => Art::Sammeln,
        b'f' => Art::Feiern,
        b'r' => Art::Reden,
        b'w' => Art::Putzen,
        b'z' => Art::Weile,
        _ => Art::Gleich,
    };
    (art, c.is_ascii_uppercase())
}
/// How many ways of it have a letter, for probes.
pub fn wege(k: u8) -> usize {
    ARTEN.get(k as usize).map_or(0, |x| x.len())
}
/// What is there only once it is done.
pub(crate) fn erst_getan(f: &Folge) -> bool {
    matches!(f, Folge::Ware(_, n) if *n > 0) || matches!(f, Folge::Spaeter(..))
}
impl Welt {
    /// What hangs over whose head right now.
    pub fn sprueche(&self) -> impl Iterator<Item = &Spruch> {
        let jetzt = self.spielzeit();
        self.regie.sprueche.iter().filter(move |s| s.bis > jetzt)
    }
    pub fn im_gang(&self) -> &[Vollzug] {
        &self.regie.vollzug
    }
    pub(crate) fn spricht(&mut self, mensch: u32, was: Fall, namen: &str, weg: Option<u8>, sagt: Sagt) {
        let jetzt = self.spielzeit();
        // One voice for each matter, and the newest is heard.
        self.regie.sprueche.retain(|s| s.bis > jetzt && s.mensch != mensch && s.was != was);
        self.regie.sprueche.push(Spruch { mensch, was, namen: namen.into(), weg, sagt, bis: jetzt + SPRUCH });
    }
    /// They have their verdict and set off.
    pub(crate) fn vollzug_beginnt(&mut self, g: &Gelegenheit, weg: u8, bund: f32) {
        let (art, andere) = art(g.was, weg);
        let mut wer = vec![g.mensch];
        if let Some(z) = g.zweiter {
            if andere {
                wer = vec![z];
            }
            if bund > 0. {
                wer.push(if andere { g.mensch } else { z });
            }
        }
        let folgen = &g.wege[weg as usize].folgen;
        let mag = |id: u32| {
            let seite = if id == g.mensch { crate::gelegenheit::Seite::Er } else { crate::gelegenheit::Seite::Sie };
            folgen.iter().all(|f| !matches!(f, Folge::Dank(s, x) if *s == seite && *x < 0.))
        };
        let gern = mag(wer[0]);
        self.spricht(wer[0], g.was, &g.namen, Some(weg), Sagt::Los(art, gern));
        // Not to be told by the clock when they are back.
        let bis = self.zeit + (self.zufall.zwischen(0.3, 0.8) * TAG) as f64;
        let ort = self.im_freien(g.ort, 0.6);
        self.regie.vollzug.push(Vollzug { frage: g.clone(), weg, art, wer, ort, getan: 0., seit: self.spielzeit(), bis });
    }
    /// Once a second.
    pub(crate) fn vollzug_sekunde(&mut self) {
        let jetzt = self.spielzeit();
        self.regie.sprueche.retain(|s| s.bis > jetzt);
        if self.regie.vollzug.is_empty() || self.regie_ruht() {
            return;
        }
        let mut fertig = vec![];
        for i in 0..self.regie.vollzug.len() {
            let v = self.regie.vollzug[i].clone();
            // Dead or gone: the family sees to it, or nobody.
            let da: Vec<u32> = v.wer.iter().copied().filter(|&id| self.lebt_hier(id)).collect();
            if da.len() < v.wer.len() {
                let erbe = v.wer.iter().find_map(|&id| self.erbe(id));
                self.regie.vollzug[i].wer = if da.is_empty() { erbe.into_iter().collect() } else { da };
            }
            let v = self.regie.vollzug[i].clone();
            let Some(&erster) = v.wer.first() else {
                fertig.push((v, false));
                continue;
            };
            // With nobody there to talk to he only stands and waits. That counts as well, or he would wait all day and leave his work.
            let wartet = |m: &Mensch| matches!(v.art, Art::Reden | Art::Feiern) && m.haltung == Haltung::Stehen && Self::beim_vollzug(m, &v);
            let am_werk = v.art != Art::Weile && self.wer(erster).is_some_and(|m| (m.haltung == v.art.haltung() || wartet(m)) && abstand(m.ort, v.ort) < DA);
            self.regie.vollzug[i].getan += am_werk as u8 as f32;
            // The passage of time alone cannot put a finished spear on the ground at an empty forge.
            let um = if v.art == Art::Weile {
                self.zeit >= v.bis && self.vollzug_zeit(&v)
            } else if v.frage.wege[v.weg as usize].folgen.iter().any(|f| matches!(f, Folge::Ware(_, n) if *n > 0)) {
                am_werk && v.getan >= MUEHE
            } else {
                v.getan >= MUEHE || jetzt > v.seit + LAENGSTENS
            };
            if um {
                fertig.push((v, true));
                continue;
            }
            if v.art == Art::Weile || jetzt < v.seit + ERST || !self.vollzug_zeit(&v) {
                continue;
            }
            for (k, &id) in v.wer.iter().enumerate() {
                // Let the winter relief run finish, even on the way to pick up the logs.
                // Otherwise pflegen sends the smith for them again every time he turns back.
                let frei = |m: &Mensch| {
                    Self::rufbar(m)
                        && self.nichts_vor(m)
                        && m.tauglich()
                        && !Self::beim_vollzug(m, &v)
                        && !m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Nimm(_, w, _)) if w.essbar() || matches!(w, crate::Ware::Brennholz | crate::Ware::Kohle)))
                };
                if self.wer(id).is_some_and(frei) {
                    let p = self.vollzug_wege(&v, k);
                    self.rufe(id, p);
                }
            }
        }
        for (v, gut) in fertig {
            self.regie.vollzug.retain(|x| x.frage.id != v.frage.id);
            if gut {
                self.vollbracht(&v);
            }
        }
    }
    fn lebt_hier(&self, id: u32) -> bool {
        self.wer(id).is_some_and(|m| m.tot().is_none() && !m.fort)
    }
    /// A grown-up of the same house.
    fn erbe(&self, id: u32) -> Option<u32> {
        let haus = self.wer(id)?.haushalt;
        self.erbe_im(haus, id)
    }
    pub(crate) fn erbe_im(&self, haus: u32, id: u32) -> Option<u32> {
        self.dorf().find(|m| m.haushalt == haus && m.id != id && m.wer != Wer::Kind && m.tauglich() && self.lebt_hier(m.id)).map(|m| m.id)
    }
    /// Not in the middle of the night, unless it came up there.
    fn vollzug_zeit(&self, v: &Vollzug) -> bool {
        (6. ..21.5).contains(&self.stunde()) || self.spielzeit() < v.seit + 150.
    }
    fn beim_vollzug(m: &Mensch, v: &Vollzug) -> bool {
        m.plan().iter().any(|t| matches!(t, Tun::Tu(h, _, Wirkung::Nichts) if *h == v.art.haltung()))
    }
    /// The way there, over the store if something is needed from it, and the work.
    fn vollzug_wege(&self, v: &Vollzug, k: usize) -> Vec<Tun> {
        let platz = if k == 0 { v.ort } else { self.gegenueber(v.ort, [v.ort[0] + 2., v.ort[1] + 1.]) };
        let tu = |h: Haltung, s: f32| Tun::Tu(h, s, Wirkung::Nichts);
        let mut p = vec![];
        if k == 0 && v.getan == 0. && matches!(v.art, Art::Bauen | Art::Tragen) {
            let lager = self.bauten.iter().filter(|b| b.fertig() && b.art.lager());
            if let Some(b) = lager.min_by(|a, b| abstand(a.ort, v.ort).total_cmp(&abstand(b.ort, v.ort))) {
                p.extend([Tun::Geh(self.im_freien(b.tuer(), 0.6)), Tun::Schau(b.ort), tu(Haltung::Heben, crate::schritte::dauer(Haltung::Heben))]);
            }
        }
        let blick = if k == 0 && v.wer.len() > 1 { self.gegenueber(v.ort, [v.ort[0] + 2., v.ort[1] + 1.]) } else { v.frage.ort };
        p.extend([Tun::Geh(platz), Tun::Schau(if k == 0 { blick } else { v.ort })]);
        p.push(tu(v.art.haltung(), MUEHE - v.getan.min(MUEHE - 1.) + 2.));
        p
    }
    /// Whoever comes with a full load every time puts it down once, and then sees to this.
    pub(crate) fn vollzug_plan(&self, m: &Mensch) -> Option<Vec<Tun>> {
        let v = self.regie.vollzug.iter().find(|v| v.art != Art::Weile && v.wer.contains(&m.id))?;
        let k = v.wer.iter().position(|&x| x == m.id)?;
        let darf = !self.regie_ruht() && self.vollzug_zeit(v) && self.spielzeit() >= v.seit + ERST;
        darf.then(|| self.vollzug_wege(v, k))
    }
    /// Done, for all to see: what it brings lies there, and somebody says how it went.
    pub(crate) fn vollbracht(&mut self, v: &Vollzug) {
        let g = &v.frage;
        // A new building site can overtake even an accepted order while they are on the way.
        if !self.ort_bleibt(g) {
            return;
        }
        let spaet: Vec<Folge> = g.wege[v.weg as usize].folgen.iter().copied().filter(erst_getan).collect();
        self.folgen_tragen(g, Some(v.weg), &spaet);
        self.besonderes(g, v.weg);
        self.ausgegangen(g, Some(v.weg), v.wer.first().copied());
    }
    /// How it went is said over their heads, on the slip and in the chronicle.
    pub(crate) fn ausgegangen(&mut self, g: &Gelegenheit, weg: Option<u8>, sagt: Option<u32>) {
        let wer = sagt.filter(|&i| self.wer(i).is_some()).unwrap_or(g.mensch);
        let ort = self.wer(wer).map_or(g.ort, |m| m.ort);
        self.melde(crate::welt::Was::Beschluss(g.was, g.namen.clone(), weg), ort);
        self.spricht(wer, g.was, &g.namen, weg, Sagt::Ausgang);
        self.chronik_schreibt(g, weg);
    }
}

/// Konrad was called back from fetching logs every second. At night the time limit made a spear while he slept.
#[test]
fn dauerlauf_erst_holz_holen_dann_schmieden_auch_nach_der_frist() {
    use crate::{Ware::*, gelegenheit::Weg, welt::Stelle};
    let mut w = Welt::neu(10);
    w.zeit = 1.4 * TAG as f64;
    w.ohne_vorfaelle = true;
    let id = w.dorf().find(|m| m.tauglich() && Welt::rufbar(m)).unwrap().id;
    let ort = w.im_freien([4., 32.], 0.6);
    let g = Gelegenheit::neu(Fall::Dorf(crate::faelle::ESSE), id).bei(ort).weg(Weg::neu(&[Folge::Ware(Waffen, 1)]));
    w.vollzug_beginnt(&g, 0, 0.);
    let n = w.buch.rein[Waffen as usize];
    let weg = vec![Tun::Geh([15., -17.]), Tun::Tu(Haltung::Heben, 1., Wirkung::Nimm(Stelle::Bau(2), Brennholz, 1))];
    assert!(w.rufe(id, weg.clone()));
    w.takt += 12010;
    w.vollzug_sekunde();
    assert_eq!(w.buch.rein[Waffen as usize], n);
    assert_eq!(w.wer(id).unwrap().plan(), &weg);
    // Once the errand is over, work resumes in person, even after the time limit.
    assert!(w.rufe(id, vec![]));
    for _ in 0..3000 {
        w.schritt();
        if w.im_gang().is_empty() {
            let m = w.wer(id).unwrap();
            assert!(abstand(m.ort, ort) < 3. && m.haltung == Haltung::Haemmern);
            assert_eq!(w.buch.rein[Waffen as usize], n + 1);
            return;
        }
    }
    panic!("still waiting for the smith");
}
