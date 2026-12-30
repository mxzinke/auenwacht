//! What the village needs and what it can spare: every hour somebody goes through the stores and sets the notches and the list for the next wagon.
//! The player has no part in it but the reserve in the chest and the goods he does not want to see sold.
use crate::bauen::Art::*;
use crate::bauen::Betrieb;
use crate::herren::Ziel;
use crate::{JAHRESZEIT, Ware, Ware::*, Welt};

/// Suppers there have to be before any food is sold, in the warm and in the cold half of the year, and below which some is bought.
const SPEISE: [f32; 2] = [4., 6.];
const HUNGERT: [f32; 2] = [2.2, 3.5];
/// What part of the days until spring the larder should last in autumn, and the most suppers anybody lays in.
const WINTERVORRAT: (f32, f32) = (0.6, 8.);
/// Nights of firewood below which some is bought.
const FEUER: f32 = 2.5;
/// Loads of firewood for each household on one list in winter: then everybody wants some, and the wagons come through the snow half empty.
const WINTERFUHRE: u32 = 1;
/// So many loads beyond the notch lie about that they go for less than they are worth.
const HAUFEN: u32 = 8;
/// Iron on the pile for each smithy, salt for each salter.
const VORRAT: [u32; 2] = [4, 5];
/// The hours in which somebody looks: before the dealers set out, and as long as they stand there.
const SCHAUT: std::ops::RangeInclusive<u32> = 2..=16;

impl Welt {
    fn braut(&self, b: &crate::Bau) -> bool {
        b.art == Braukeller && b.fertig() && b.heil() && b.betrieb != Betrieb::Steht && self.tag() >= b.kalt_bis && self.haende(b.id) > 0
    }
    // A new brewer shares the village demand with the others. Allow one barrel
    // per ten people a day for trade and another two per tavern for guests.
    fn erster_sud(&self) -> f32 {
        let tavernen = self.bauten.iter().filter(|b| b.art == Taverne && b.fertig() && b.betrieb != Betrieb::Steht).count();
        let brauer = self.bauten.iter().filter(|b| self.braut(b)).count();
        (self.einwohner() as f32 / 10. + 2. * tavernen as f32) / (3. * brauer.max(1) as f32)
    }
    pub(crate) fn brautag(&mut self) {
        let mut start = None;
        for i in 0..self.bauten.len() {
            let b = &self.bauten[i];
            if b.art != Braukeller || (b.sude == 0 && b.sude_am_tag.is_none() && !self.braut(b)) {
                continue;
            }
            let alt = b.sude_am_tag.unwrap_or_else(|| *start.get_or_insert_with(|| self.erster_sud()));
            let b = &mut self.bauten[i];
            let heute = std::mem::take(&mut b.sude);
            b.braupause = if heute > 0 { 0 } else { (b.braupause + 1).min(JAHRESZEIT) };
            // The first guess counts for one day. After two seasons the
            // oldest days gradually lose weight. A full season off clears it.
            let fenster = (2 * JAHRESZEIT).min(1 + 2 * (JAHRESZEIT - b.braupause));
            b.brautage = (b.brautage.max(1) + 1).min(fenster);
            b.sude_am_tag = Some(alt + (heute as f32 - alt) / b.brautage as f32);
        }
    }
    pub fn hopfen_am_tag(&self) -> f32 {
        let mut start = None;
        self.bauten.iter().filter(|b| self.braut(b)).map(|b| b.sude_am_tag.unwrap_or_else(|| *start.get_or_insert_with(|| self.erster_sud()))).sum()
    }
    pub fn bis_hopfenernte(&self) -> u32 {
        let jahr = crate::kalender::JAHR;
        (crate::not::PFLUECKEN + jahr - self.im_jahr() - 1) % jahr + 1
    }
    pub(crate) fn vorrat_stunde(&mut self, h: u32) {
        if SCHAUT.contains(&h) && !self.steuer.von_hand {
            self.haushalten();
        }
    }
    pub(crate) fn backvorrat(&self, da: impl Fn(Ware) -> u32) -> u32 {
        let besetzt = |a| self.bauten.iter().any(|b| b.art == a && b.fertig() && b.betrieb != Betrieb::Steht && self.haende(b.id) > 0);
        if !besetzt(Backstube) {
            return 0;
        }
        da(Mehl) + if besetzt(Muehle) { da(Korn) } else { 0 }
    }
    /// Suppers in store and at home, with what the ovens will still make of the corn.
    pub fn essen_mit_korn(&self) -> f32 {
        let am_tag: u32 = self.haushalte.iter().map(|h| self.portion(h.id) as u32).sum();
        let brot = 2 * self.backvorrat(|w| self.bestand(w));
        self.essen_reicht() + brot as f32 / am_tag.max(1) as f32
    }
    /// One barrel per feast until the next vintage is ready, going by last year.
    /// Leave room for a spontaneous feast even in the first year.
    pub fn weinbedarf(&self) -> u16 {
        let jahr = self.jahr();
        let wie_im_vorjahr = self.geschichte.weinfeste.iter().filter(|&&t| crate::kalender::jahr(t) + 1 == jahr && crate::kalender::im_jahr(t) >= self.im_jahr()).count();
        let versprochen = self.bitten.iter().filter(|b| b.was == crate::wunsch::Anliegen::Fest && b.stand == crate::wunsch::Stand::Versprochen).count()
            + self.herren.auftrag.as_ref().is_some_and(|a| a.ziel == Ziel::Fest) as usize;
        wie_im_vorjahr.max(versprochen).max((!self.fest_steht_an() && self.fest <= 0.) as usize) as u16
    }
    /// Sets the notches, the prices and the orders anew.
    pub fn haushalten(&mut self) {
        let kalt = (self.jahreszeit() >= 2) as usize;
        let essen = self.essen_mit_korn();
        let h = self.haushalte.len() as i32;
        // From the height of summer on nobody sells what will be missing in the last week of winter.
        let holz = self.feuer_reicht() < FEUER || self.jahresgang() > 0.375 && self.holz_fehlt() > -h;
        self.steuer.knapp = [essen < SPEISE[kalt], holz];
        for w in Ware::ALLE {
            self.verkaufsgrenze(w);
        }
        self.zettel_schreiben(essen, kalt);
    }
    pub(crate) fn verkaufsgrenze(&mut self, w: Ware) {
        // Nobody sells what his people are doing without.
        let spart = self.ration() != crate::winterlage::Ration::Voll && (w.essbar() || matches!(w, Korn | Mehl));
        let k = if spart || self.steuer.gesperrt[w as usize] { None } else { self.eigenbedarf(w) };
        self.kerben[w as usize] = k;
        self.billig[w as usize] = k.is_some_and(|k| self.bestand(w) > k as u32 + HAUFEN);
    }
    /// So much of it stays here whatever a dealer pays. None if it is nothing one sells.
    fn eigenbedarf(&self, w: Ware) -> Option<u16> {
        let h = self.haushalte.len() as u16;
        let kalt = self.jahreszeit() >= 2;
        let n = match w {
            // Trunks lie about by the dozen once the ring stands.
            Stamm => 14 + h / 2 + self.wehr_bedarf(Stamm) as u16,
            Bretter => 10 + h / 4,
            Brennholz => h * if kalt { 2 } else { 1 },
            Werkzeug => 5 + h / 8,
            Bier => 6 + h / 4,
            Wein => self.weinbedarf(),
            Hopfen => (self.hopfen_am_tag() * self.bis_hopfenernte() as f32).ceil() as u16,
            Kohle => 8,
            Salzfisch | Brot => 2 * h,
            Fisch => 3 * h / 2,
            Kohl => 4 * h,
            Korn => h * 3 * JAHRESZEIT as u16,
            Wolle => 0,
            _ => return None,
        };
        // Somebody at war pays well for it: all we can do without goes, or nothing at all, as the player has said.
        let n = match self.teuer_wie(w) {
            0 if w == Wein => n,
            0 => n / 2,
            1 => n,
            _ => return None,
        };
        // What a lord has been promised is as good as gone.
        let versprochen =
            self.herren.auftrag.as_ref().map_or(0, |a| if let Ziel::Waren(x, _) = a.ziel { if x == w { a.menge().saturating_sub(a.gebracht) } else { 0 } } else { 0 });
        // Where the tax is too high some of it never gets to the stall.
        let ueber = self.bestand(w).saturating_sub((n + versprochen) as u32) as f32;
        let versteckt = ueber * (1. - self.zahlt_im_schnitt(0.));
        Some(n + versprochen + versteckt as u16)
    }
    /// The list for the next wagon: `bestellt` in all, `amt` the part of it the chest pays.
    fn zettel_schreiben(&mut self, essen: f32, kalt: usize) {
        let h = self.haushalte.len() as u32;
        let da = self.alles().map(|n| n.max(0) as u32);
        let zahl = |a| self.bauten.iter().filter(|b| b.art == a && b.fertig() && b.betrieb != Betrieb::Steht && self.haende(b.id) > 0).count() as u32;
        let mut dorf = [0u32; crate::WAREN];
        let mut amt = [0u32; crate::WAREN];
        // While the roads are still good one lays in for the winter, a part of it on every wagon.
        let bis_maerz = 4. * JAHRESZEIT as f32 * (1. - self.jahresgang());
        let herbst = self.jahreszeit() == 2;
        let soll = if herbst { HUNGERT[kalt].max((WINTERVORRAT.0 * bis_maerz).min(WINTERVORRAT.1)) } else { HUNGERT[kalt] };
        if essen < soll {
            let am_tag: u32 = self.haushalte.iter().map(|h| self.portion(h.id) as u32).sum();
            let fehlt = ((soll + 1. - essen) * am_tag as f32).ceil() as u32;
            // As long as there is a loaf for tomorrow corn does, a load makes two of bread.
            let backt = zahl(Muehle) > 0 && zahl(Backstube) > 0 && essen > 1.5;
            if backt { dorf[Korn as usize] = fehlt.div_ceil(2) } else { dorf[Kohl as usize] = fehlt }
        }
        // Strangers look into the larder before they stay. Where the purses bear it there is something on the shelf for one more table.
        let reich = self.volksvermoegen() / (self.einwohner() as i32).max(1);
        let (je, will) = self.essen_je_familie();
        if reich >= 2 && je < will + 0.5 {
            dorf[Kohl as usize] = dorf[Kohl as usize].max((((will + 0.5 - je) * h as f32).ceil() as u32).min(h));
        }
        let feuer = self.feuer_reicht();
        if feuer < FEUER {
            let fehlt = ((FEUER + 0.7 - feuer) * self.heizbedarf() * h as f32).ceil() as u32;
            dorf[Brennholz as usize] = if self.jahreszeit() == 3 { fehlt.min(WINTERFUHRE * h) } else { fehlt };
        }
        if herbst {
            // So much for this wagon, and no second list while he stands here.
            let auf = if self.stunde() < 8. { (self.holz_fehlt().max(0) as u32).min(h / 2) } else { self.bestellt[Brennholz as usize] as u32 };
            dorf[Brennholz as usize] = dorf[Brennholz as usize].max(auf);
        }
        let bis = |soll: u32, w: Ware| soll.saturating_sub(da[w as usize]);
        // No iron without a smith who has work for it, no salt without somebody to salt.
        if self.bestand(Werkzeug) < 12 {
            dorf[Eisen as usize] = bis(VORRAT[0] * zahl(Schmiede), Eisen);
        }
        dorf[Salz as usize] = bis(VORRAT[1] * zahl(Salzerei), Salz);
        if self.bestand(Werkzeug) < 2 {
            dorf[Werkzeug as usize] = (self.werkzeugnot() as u32).clamp(1, 3);
        }
        // Cloth and wine when the purses are full, and not all coats in the same week.
        if reich >= 3 {
            let nackt = self.haushalte.iter().filter(|h| h.tuch <= 0. && h.beutel() > crate::steuer::MITGIFT).count() as u32;
            if self.einwohner() >= 60 || reich >= 6 {
                dorf[Tuch as usize] = bis(nackt.min(4), Tuch);
            }
            if self.rang >= crate::wunsch::Rang::Dorf {
                dorf[Wein as usize] = bis(1, Wein);
            }
        }
        // Sites and spears are the lord's business.
        let bruch = zahl(Steinbruch) > 0;
        let kirche = self.kirche().is_some_and(|b| b.kirche_baut());
        for w in [Eisen, Tuch, Glas, Werkzeug, Stein] {
            let n = (self.am_bau_fehlt(w) as u32).saturating_sub(self.bestand(w));
            // Our quarries are slow, and the salt carter has room for stones.
            amt[w as usize] = if w == Stein && bruch && !kirche { 0 } else { n.min(if w == Stein { 20 } else { 99 }) };
        }
        self.bestellt[Waffen as usize] = 0;
        amt[Waffen as usize] = self.spiesse_fehlen() as u32;
        // A lord on a visit expects a feast.
        if self.herren.auftrag.as_ref().is_some_and(|a| a.ziel == Ziel::Fest) {
            amt[Wein as usize] = bis(1, Wein);
        }
        // A word given at the gate is the lord's to keep.
        for b in self.bitten.iter().filter(|b| b.stand == crate::wunsch::Stand::Versprochen) {
            use crate::wunsch::Anliegen::*;
            let w = match b.was {
                Speise(w) => w,
                Fest => Wein,
                Werkzeug => Ware::Werkzeug,
                Tuch => Ware::Tuch,
                _ => continue,
            };
            if da[w as usize] == 0 && self.bringt_wann(w).is_some() {
                amt[w as usize] = amt[w as usize].max(1);
            }
        }
        for w in Ware::ALLE {
            let i = w as usize;
            let a = amt[i].max(self.steuer.zusatz[i] as u32);
            self.steuer.amt[i] = a.min(999) as u16;
            self.bestellt[i] = (a + dorf[i].saturating_sub(if a > 0 && matches!(w, Eisen | Werkzeug) { a } else { 0 })).min(999) as u16;
        }
    }
}
