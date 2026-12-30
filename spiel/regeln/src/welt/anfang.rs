//! The first day: names, families, the valley.
use super::{BEGINN, Buch, Geschichte, Haushalt, Welt};
use crate::bauen::{Art::*, Bau};
use crate::land::{BURG, Land};
use crate::leute::{Mensch, Rolle, Wer};
use crate::weg::Karte;
use crate::wunsch::Rang;
use crate::{Ort, WAREN, Ware, Ware::*, Zufall, abstand};
use std::collections::VecDeque;
use std::f32::consts::PI;

pub const NAMEN_M: [&str; 40] = [
    "Konrad",
    "Heinrich",
    "Ulrich",
    "Bertold",
    "Dietrich",
    "Gerold",
    "Hartmut",
    "Kuno",
    "Lambert",
    "Markwart",
    "Ortwin",
    "Ruprecht",
    "Sigbert",
    "Volkmar",
    "Wenzel",
    "Eckart",
    "Gunther",
    "Hannes",
    "Jost",
    "Klaus",
    "Lorenz",
    "Matthes",
    "Niklas",
    "Peter",
    "Rudolf",
    "Stoffel",
    "Till",
    "Veit",
    "Wolfram",
    "Albrecht",
    "Balthasar",
    "Clemens",
    "Diepold",
    "Emmerich",
    "Fritz",
    "Gottfried",
    "Hilmar",
    "Jakob",
    "Kaspar",
    "Leonhard",
];
pub const NAMEN_F: [&str; 40] = [
    "Adelheid",
    "Berta",
    "Cäcilie",
    "Dorothea",
    "Elsbeth",
    "Frieda",
    "Gertrud",
    "Hedwig",
    "Irmgard",
    "Jutta",
    "Kunigunde",
    "Lisbeth",
    "Mechthild",
    "Notburga",
    "Ottilie",
    "Richilde",
    "Sophia",
    "Trude",
    "Ursula",
    "Walburga",
    "Agnes",
    "Barbara",
    "Christina",
    "Demut",
    "Engel",
    "Gisela",
    "Hildegard",
    "Ida",
    "Katharina",
    "Luitgard",
    "Margarete",
    "Neidhild",
    "Petronella",
    "Roswitha",
    "Swanhild",
    "Thekla",
    "Uta",
    "Veronika",
    "Wiltrud",
    "Apollonia",
];
pub const FAMILIEN: [&str; 44] = [
    "Rabe",
    "Haberkorn",
    "Stoltz",
    "Birnbaum",
    "Kesselring",
    "Fuchs",
    "Wiesner",
    "Ziegler",
    "Moosbach",
    "Holzapfel",
    "Kranich",
    "Dachs",
    "Lindner",
    "Quast",
    "Rübsam",
    "Schimmel",
    "Tannhäuser",
    "Unkraut",
    "Vogel",
    "Wackernagel",
    "Ackermann",
    "Bärlauch",
    "Distel",
    "Eberle",
    "Feldhase",
    "Gansler",
    "Hopfer",
    "Igel",
    "Jungblut",
    "Krautwurst",
    "Löffler",
    "Mühlbach",
    "Nussbaum",
    "Ochsner",
    "Pfefferle",
    "Rauch",
    "Specht",
    "Trautwein",
    "Ulmer",
    "Veilchen",
    "Weidlich",
    "Zapf",
    "Kuckuck",
    "Hirschmann",
];
impl Welt {
    pub fn neu(saat: u64) -> Self {
        Self::gewuerfelt(saat).0
    }
    /// The village, and what was wrong with the valleys that were thrown before this one.
    pub fn gewuerfelt(saat: u64) -> (Self, Vec<&'static str>) {
        let (w, warum, _) = Self::geworfen(saat);
        (w, warum)
    }
    /// The plan of the valley that comes out of this seed in the end.
    pub(crate) fn riss(saat: u64) -> crate::tal::Riss {
        use crate::tal::Riss;
        match Self::geworfen(saat).2 {
            Some(k) => Riss::wuerfeln(saat, k),
            None => Riss::grundtal((saat % 3) as u8, saat),
        }
    }
    /// And which throw it was, if it was thrown at all.
    fn geworfen(saat: u64) -> (Self, Vec<&'static str>, Option<u64>) {
        use crate::tal::{GRUNDTAELER, Riss};
        let mut warum = vec![];
        if saat >= GRUNDTAELER {
            // Thrown again until people can live there. The seed decides every throw, so it always ends with the same valley.
            for k in 0..400 {
                let w = Self::mit(&Riss::wuerfeln(saat, k), saat);
                match w.unbewohnbar() {
                    None => return (w, warum, Some(k)),
                    Some(m) => warum.push(m),
                }
            }
        }
        (Self::mit(&Riss::grundtal((saat % 3) as u8, saat), saat), warum, None)
    }
    /// The valley with its castle and nothing else, or just the camp below the hill.
    pub(crate) fn leeres_tal(riss: &crate::tal::Riss, saat: u64, zeltlager: bool) -> Self {
        let adern = riss.adern.clone();
        let land = Land::aus(riss, saat);
        let mut w = Welt {
            saat,
            name: String::new(),
            zeit: BEGINN,
            takt: (BEGINN * 10.) as u64,
            zufall: Zufall(saat.wrapping_mul(0x2545f4914f6cdd1d) | 1),
            adern: vec![],
            land,
            bauten: vec![],
            leute: vec![],
            haushalte: vec![],
            dinge: vec![],
            wracks: vec![],
            reste: vec![],
            graeber: vec![],
            fremde_graeber: vec![],
            haendler: vec![],
            staende: vec![],
            weihnacht: 0,
            schuld: 0,
            schuldware: Ware::Korn,
            geliehen: None,
            banden: vec![],
            vorhaben: None,
            vorfall: None,
            ohne_vorfaelle: false,
            vorfaelle: vec![],
            chronik: vec![],
            liest: None,
            eile: 1.,
            szene: None,
            szenen: vec![],
            letzte_szene: 0.,
            schwungrad: Default::default(),
            letzter_anlass: 0.,
            nachtgast: None,
            gegengabe: None,
            geruecht: None,
            gesucht: None,
            pfeile: vec![],
            beistand: vec![],
            muhme: None,
            gefolgt: vec![],
            fels_gemeldet: false,
            gruendung: None,
            holz_bleibt: false,
            tragen: vec![],
            bitten: vec![],
            meldungen: VecDeque::new(),
            gemeldet: 0,
            taler: 10,
            kerben: [None; WAREN],
            billig: [false; WAREN],
            plaene: Default::default(),
            leben: Default::default(),
            winter: Default::default(),
            fehden: Default::default(),
            jahrbuch: Default::default(),
            pegel: Default::default(),
            kasse: Default::default(),
            erlasse: Default::default(),
            steuer: Default::default(),
            handel: Default::default(),
            bestellt: [0; WAREN],
            kundschaft: [0.; 4],
            absatz: [0.; WAREN],
            gehopft: false,
            anreise: vec![],
            taten: vec![],
            offen: 1,
            fest: 0.,
            feier: None,
            buehne: None,
            rang: Rang::Weiler,
            buch: Buch::default(),
            gefuehrt: true,
            kenner: false,
            friedlich: false,
            steht: None,
            geschichte: Geschichte::default(),
            meister: vec![],
            feuer: None,
            schwung: None,
            verschlafen: vec![],
            nachtposten: vec![],
            alarmposten: vec![],
            beutel: vec![],
            vorsorge: None,
            kampfart: Default::default(),
            schonen: false,
            abbrueche: vec![],
            herren: Default::default(),
            herrschaften: Default::default(),
            regie: Default::default(),
            vergehen: Default::default(),
            dorfchronik: vec![],
            baut: false,
            zuerst: None,
            naechste: 0,
            requisiten: vec![],
            requisitenzahl: 0,
            gespielt: None,
            wehrziel: 0,
            wehr_frei: false,
            fassung: super::pruefung::FASSUNG,
            kapelle: None,
            einfahrt: None,
            ring: Default::default(),
            grund: Default::default(),
            karte: Karte::default(),
            verkehr: Default::default(),
            gelaende_neu: true,
            raub: Default::default(),
            waende_neu: true,
            gestelle: vec![],
            nass: -1.,
            kennung: 0,
            eis: Default::default(),
            bahn: None,
            keine_bahn: 0,
            ufer: (0, vec![]),
            bruecken: vec![],
            hauptweg: Default::default(),
            hauptplan: None,
            pfortenwahl: None,
            sitzholz: Default::default(),
            herberge: Default::default(),
            baumeister: Default::default(),
            vieh: Default::default(),
            nachbarfuhre: Default::default(),
            stuempfe: vec![],
            verplant: Default::default(),
        };
        w.adern_verteilen(&adern);
        w.geld_zaehlen();
        w.setze(Burg, BURG, 0.12, None, true);
        w.bauten[0].zeltlager = zeltlager;
        w
    }
    /// A village at the start of its days, in the valley that was planned.
    pub(crate) fn mit(riss: &crate::tal::Riss, saat: u64) -> Self {
        let mut w = Self::leeres_tal(riss, saat, false);
        // The same few houses around the well, in half of the valleys the other way round.
        let seite = |[x, z]: Ort, dreh: f32| if w.land.wesen.spiegel { ([2. * crate::hof::PLATZ[0] - x, z], -dreh) } else { ([x, z], dreh) };
        let haeuser = [([-15., -13.], 1.0), ([-16., 3.], 1.75), ([-3., 13.], 2.95), ([13., 3.], -1.8)].map(|(o, d)| seite(o, d));
        let (ort, dreh) = seite([15., -17.], -1.2);
        let lager = w.setze(Lager, ort, dreh, None, true);
        for (ort, dreh) in haeuser {
            w.setze(Wohnhaus, ort, dreh, None, true);
        }
        w.roden_ringsum();
        w.nach_dem_laden();
        w.stuempfe_weg();
        w.hof_geaendert();
        w.karte_pruefen();
        w.adern_erreichbar();
        for (k, n) in [4, 4, 5, 4, 3, 4].into_iter().enumerate() {
            let haus = w.bauten.get(k + 2).filter(|b| b.art == Wohnhaus).map(|b| b.id);
            w.familie(n, haus, None);
        }
        w.meister = w.meister_fuer(crate::wunsch::REIHE[1]).into_iter().collect();
        let start = [(Stamm, 20), (Brennholz, 14), (Bretter, 12), (Fisch, 6), (Kohl, 34)];
        for (ware, n) in start {
            w.bau_mut(lager).unwrap().lager[ware] = n;
            w.buch.rein[ware as usize] += n as i64;
        }
        let id = w.bauten[0].id;
        for (ware, n) in [(Kohl, 6), (Brennholz, 6), (Werkzeug, 3)] {
            w.bau_mut(id).unwrap().lager[ware] = n;
            w.buch.rein[ware as usize] += n as i64;
        }
        w.austreten();
        w
    }
    pub(crate) fn roden_ringsum(&mut self) {
        let bauten = std::mem::take(&mut self.bauten);
        self.land.baeume.retain(|b| !bauten.iter().any(|h| h.drin(b.ort, 2.5)));
        self.bauten = bauten;
    }
    /// No stump and no tree in a finished house or through what stands around it, in a wall that already stands a little or on the square, and none so close to it that stalls and wagons stand under the firs.
    pub(crate) fn stuempfe_weg(&mut self) {
        // Thousands of trees against hundreds of houses: first the cheap question. Farthest reaches the road before a gate.
        let steht = |h: &Bau| !h.art.burgteil() && (h.fertig() || h.wehr.is_some() && h.fortschritt > 0.1 || h.kirche.is_some() && h.stufe > 0);
        let hier: Vec<_> = self.bauten.iter().filter(|h| steht(h)).map(|h| (h.ort, h.mass()[0].hypot(h.mass()[1]) / 2. + if h.art == Tor { 9.5 } else { 5.5 }, h)).collect();
        let im_haus = |b: &crate::Baum| {
            hier.iter().any(|&(o, r, h)| {
                crate::platz::nah(o, b.ort, r)
                    && if h.wehr.is_some() {
                        (h.fertig() || b.gefaellt.is_none()) && h.baum_stoert(b)
                    } else {
                        h.vor_dem_burgtor(b.ort) || h.drin(b.ort, if h.art == Marktplatz { 4.5 } else { 0.6 })
                    }
            })
        };
        // Nobody sits on a bench with a trunk through it.
        let hof: Vec<_> = self
            .bauten
            .iter()
            .filter(|b| !b.art.wehr() && !b.art.reihe())
            .map(|b| (b.ort, self.hof(b)))
            .filter(|(_, s)| !s.is_empty())
            .map(|(o, s)| (o, s.iter().map(|s| abstand(o, s.ort) + s.was.mass()[0].hypot(s.was.mass()[1]) / 2. + 0.6).fold(0., f32::max), s))
            .collect();
        let im_hof = |b: &crate::Baum| hof.iter().any(|(o, r, s)| crate::platz::nah(*o, b.ort, *r) && s.iter().any(|s| s.drin(b.ort, 0.4)));
        let weg: Vec<bool> = self.land.baeume.iter().map(|b| !b.liegt() && (im_haus(b) || im_hof(b) || self.land.am_bach(b.ort, 0.6))).collect();
        if !weg.contains(&true) {
            return;
        }
        // Whoever has a tree in mind keeps the right one.
        let mut neu = vec![u32::MAX; weg.len()];
        let mut n = 0;
        for (i, w) in weg.iter().enumerate() {
            if !w {
                neu[i] = n;
                n += 1;
            }
        }
        for t in self.leute.iter_mut().flat_map(|m| m.plan.iter_mut()) {
            if let crate::leute::Tun::Tu(_, _, crate::leute::Wirkung::Baum(i) | crate::leute::Wirkung::Entasten(i, _) | crate::leute::Wirkung::Festtanne(i)) = t {
                *i = neu.get(*i as usize).copied().unwrap_or(u32::MAX);
            }
        }
        // Whose tree is gone has nothing to fell there.
        for i in 0..self.leute.len() {
            if self.leute[i].plan.iter().any(|t| matches!(t, crate::leute::Tun::Tu(_, _, crate::leute::Wirkung::Baum(u32::MAX)))) {
                let mut m = std::mem::take(&mut self.leute[i]);
                self.verwerfen(&mut m);
                self.leute[i] = m;
            }
        }
        let mut k = weg.into_iter();
        self.land.baeume.retain(|_| !k.next().unwrap());
        for i in &mut self.stuempfe {
            *i = neu[*i] as usize;
        }
        self.stuempfe.retain(|&i| i != u32::MAX as usize);
        self.gelaende_neu = true;
    }
    /// Grass trodden down around a fire, bare in the middle, ragged at the rim.
    pub(crate) fn niedertreten(&mut self, mitte: Ort, weit: f32, wie: f32) {
        let r = weit.ceil() as i32;
        for (i, j) in (-r..=r).flat_map(|i| (-r..=r).map(move |j| (i, j))) {
            let p = [mitte[0] + i as f32, mitte[1] + j as f32];
            let rand = 0.6 * (p[0] * 0.9 + p[1] * 0.5).sin() + 0.5 * (p[0] * 0.7 - p[1] * 1.3).sin();
            let soll = wie * ((weit + rand - abstand(p, mitte)) / (weit * 0.45)).clamp(0., 1.);
            let da = self.land.feld(p).map_or(1., |f| self.land.pfad[f]);
            if soll > da {
                self.land.tritt(p, (soll - da) / (1. - da));
            }
        }
    }
    /// They have lived there for years: round the fire no grass is left.
    pub(crate) fn lagerboden(&mut self, feuer: Ort) {
        self.niedertreten(feuer, 7.8, 0.92);
    }
    /// Robbers do not pitch their tents through a tree. In older valleys the wood still stood close around the fire.
    pub(super) fn lager_lichten(&mut self) {
        let lager: Vec<Ort> = self.land.gebiete.iter().filter_map(|g| g.lager).chain(self.banden.iter().filter_map(|b| b.lager.map(|_| b.start))).collect();
        lager.iter().for_each(|&l| self.lagerboden(l));
        if self.leute.iter().flat_map(|m| m.plan.iter()).any(|t| matches!(t, crate::leute::Tun::Tu(_, _, crate::leute::Wirkung::Baum(_) | crate::leute::Wirkung::Festtanne(_)))) {
            // Somebody has a tree in mind, by its number. Next time.
            return;
        }
        let vorher = self.land.baeume.len();
        self.land.baeume.retain(|t| !lager.iter().any(|&l| abstand(t.ort, l) < crate::land::LAGERPLATZ));
        if self.land.baeume.len() != vorher {
            self.stuempfe = self.land.baeume.iter().enumerate().filter_map(|(i, b)| b.gefaellt.map(|_| i)).collect();
        }
    }
    // People
    pub(crate) fn familie(&mut self, koepfe: usize, haus: Option<u32>, von: Option<Ort>) -> u32 {
        self.naechste += 1;
        let id = self.naechste;
        let name = {
            let start = self.zufall.unter(FAMILIEN.len());
            (0..FAMILIEN.len()).map(|k| FAMILIEN[(start + k) % FAMILIEN.len()]).find(|n| !self.haushalte.iter().any(|h| h.name == *n)).unwrap_or(FAMILIEN[start])
        };
        self.haushalte.push(Haushalt {
            id,
            name: name.into(),
            haus,
            unter: None,
            gespart: 0.,
            hunger: 0.,
            gegessen: 0,
            kalt: 0.,
            glut: 0.4,
            satt: 0.,
            laune: 0.2,
            gruende: vec![],
            speisen: vec![],
            bier: 0.,
            tuch: 0.,
            versprechen: 0.,
            abgewiesen: 0.,
            trauer: 0.,
            koffer: false,
            zieht_fort: false,
            gepackt: 0,
            seit: self.tag(),
            zank: 0.,
            dank: 0.,
            kind: None,
            geburt: 0,
            gebeten: vec![],
            beutel: 0,
            verdient: 0,
            schuldet: 0,
            saeumig: 0,
            verdrossen: 0,
            besteuert: 0,
            gestundet: 0,
        });
        let vor = haus.and_then(|h| self.bau(h)).or(self.bauten.first()).map_or([0.; 2], |b| b.tuer());
        for k in 0..koepfe {
            let wer = match k {
                0 => Wer::Mann,
                1 => Wer::Frau,
                2 if koepfe != 4 || self.zufall.zahl() < 0.35 => [Wer::Mann, Wer::Frau][self.zufall.unter(2)],
                _ => Wer::Kind,
            };
            let liste = match wer {
                Wer::Mann => &NAMEN_M,
                Wer::Frau => &NAMEN_F,
                Wer::Kind if self.zufall.zahl() < 0.5 => &NAMEN_M,
                _ => &NAMEN_F,
            };
            let start = self.zufall.unter(40);
            let vorname = (0..40).map(|i| liste[(start + i) % 40]).find(|n| !self.leute.iter().any(|m| m.name == *n)).unwrap_or(liste[start]);
            let um = self.zufall.zwischen(0., 6.28);
            let r = self.zufall.zwischen(0.5, 2.);
            let mitte = von.unwrap_or(vor);
            // Before the door, not in the wall beside it, and in nobody's place.
            let um_die_tuer = (0..24).map(|k| (um + (k as f32 * 3.625) * PI, r + 0.7 * (k / 8) as f32)).map(|(w, r)| [mitte[0] + r * w.sin(), mitte[1] + r * w.cos()]);
            let draussen = |o: &Ort| !self.bauten.iter().any(|b| b.drin(*o, 0.3));
            let ort = um_die_tuer.clone().find(|o| draussen(o) && self.frei_fuer(0, *o)).or_else(|| um_die_tuer.clone().find(draussen)).unwrap_or(mitte);
            // A face nobody has yet, or the one that is rarest here.
            let gesicht = {
                let (g, n) = (self.zufall.unter(64) as u8, crate::leute::koepfe(wer));
                let hat = |f: u8| self.leute.iter().filter(|m| m.wer == wer && m.gesicht % n == f % n).map(|m| 1 + 64 * (m.gesicht / n % 4 == f / n % 4) as u32).sum::<u32>();
                let passt = |f: &u8| wer != Wer::Kind || crate::leben::kindskoepfe(vorname).contains(&(f % n));
                (0..4 * n).map(|k| (g + k) % (4 * n)).filter(passt).min_by_key(|&f| hat(f)).unwrap_or(g)
            };
            let neu = self.mensch(vorname, wer, id, Rolle::Dorf, ort, gesicht);
            if let Some(m) = self.leute.last_mut().filter(|m| von.is_some() && m.id == neu) {
                m.buendel = true;
            }
        }
        self.mitgift(id, koepfe);
        self.neu_am_tor(id);
        id
    }
    pub(crate) fn mensch(&mut self, name: &str, wer: Wer, haushalt: u32, rolle: Rolle, ort: Ort, gesicht: u8) -> u32 {
        self.naechste += 1;
        let ort = if self.frei_fuer(0, ort) { ort } else { self.daneben(self.naechste, ort).unwrap_or(ort) };
        let mut m = Mensch::am(self.naechste, ort).gesund();
        (m.name, m.wer, m.haushalt, m.rolle, m.gesicht) = (name.into(), wer, haushalt, rolle, gesicht);
        m.tagwerk.tag = self.tag() + 1;
        m.da = self.tag() + 1;
        self.leute.push(m);
        self.naechste
    }
}
