//! The calendar, and the only place that knows it. The village is founded on the first of April 1404. Of every month a few
//! days are lived through, each has its fixed date, and in the short night the calendar turns on to the next one.
//! A year is counted from the first day of spring, in March: so a winter is never cut in two.
mod alt;
use crate::TAG;
pub use alt::neuer_tag;
pub(crate) use alt::{FASSUNG, umrechnen};

/// Days that are lived through in each month, one to four. Everything else follows from it.
pub const JE_MONAT: u32 = 2;
/// Days of a season and of a year.
pub const JAHRESZEIT: u32 = 3 * JE_MONAT;
pub const JAHR: u32 = 4 * JAHRESZEIT;
/// What comes round every few days whatever the month: pay day, the big market, newcomers in crowds, the wishes of a family.
pub const RUNDE: u32 = 4;
/// The year of the first day.
pub const GRUENDUNG: u32 = 1404;
/// The first day is in April, the second month of spring.
const VERSATZ: u32 = JE_MONAT;
/// Dates worth living through, from March on, the most important first: so feasts lie on their true day.
const DATEN: [[u8; 4]; 12] = [
    [3, 20, 11, 27],
    [1, 16, 9, 23],
    // May tree.
    [1, 16, 9, 24],
    // Saint John.
    [24, 8, 16, 1],
    [25, 8, 16, 1],
    [10, 24, 17, 3],
    // Michaelmas.
    [29, 8, 16, 22],
    [10, 28, 18, 3],
    // The fair before winter, Saint Martin.
    [28, 11, 20, 3],
    [24, 6, 13, 30],
    // Epiphany.
    [6, 20, 13, 27],
    // Candlemas, Shrovetide.
    [2, 17, 9, 24],
];
/// As the people of the valley say it, and what we call it today.
pub const MONATE: [&str; 12] = ["Jänner", "Hornung", "März", "April", "Mai", "Brachmond", "Heumond", "Erntemond", "Herbstmond", "Weinmond", "Wintermond", "Christmond"];
pub const HEUTE: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

/// Months since March.
const fn seit_maerz(monat: u32) -> u32 {
    (monat + 9) % 12
}
/// The date in the `k`th day lived through in a month, in order.
const fn datum(monat: usize, k: u32) -> u8 {
    // The one with just `k` smaller ones before it.
    let mut i = 0;
    while i < JE_MONAT as usize {
        let (mut davor, mut j) = (0, 0);
        while j < JE_MONAT as usize {
            davor += (DATEN[monat][j] < DATEN[monat][i]) as u32;
            j += 1;
        }
        if davor == k {
            return DATEN[monat][i];
        }
        i += 1;
    }
    1
}
/// Which day of the year, counted from the first of spring, stands for this date: the last one of the month that is not after it.
pub const fn am(monat: u32, tag: u8) -> u32 {
    let m = seit_maerz(monat);
    let mut k = JE_MONAT - 1;
    while k > 0 && datum(m as usize, k) > tag {
        k -= 1;
    }
    m * JE_MONAT + k
}
/// The same as a point of the year, from nought on the first of March to one, for whatever comes and goes by and by.
pub const fn um(monat: u32, tag: u8) -> f32 {
    (seit_maerz(monat) as f32 + (tag - 1) as f32 / 31.) / 12.
}

// Days of the year that mean something in the rules.
/// The may tree fair, for whoever has the right to one in spring, and the shears: the nights are mild.
pub const MAIMARKT: u32 = am(5, 16);
pub const SCHUR: u32 = am(5, 16);
/// The last day on which summer corn still ripens.
pub const SAATSCHLUSS: u32 = am(6, 24);
/// Winter corn is ripe, and four weeks later all the rest.
pub const ROGGEN: u32 = am(7, 8);
pub const ERNTE: u32 = am(8, 10);
/// Cabbage is cut when autumn begins.
pub const KOHL: u32 = am(9, 8);
/// All dealers come once more before winter.
pub const JAHRMARKT: u32 = am(11, 28);
pub const HERBST: u32 = 2 * JAHRESZEIT;
pub const WINTER: u32 = 3 * JAHRESZEIT;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Datum {
    pub jahr: u32,
    /// 1 to 12.
    pub monat: u32,
    pub tag: u32,
}
impl Datum {
    /// `tag` counts from nought, like `Welt::tag`.
    pub fn von(tag: u32) -> Self {
        let t = im_jahr(tag);
        let m = t / JE_MONAT;
        // January and February belong to the next one.
        Self { jahr: GRUENDUNG + jahr(tag) + (m >= 10) as u32, monat: (m + 2) % 12 + 1, tag: datum(m as usize, t % JE_MONAT) as u32 }
    }
    /// The date of a day of the year, whatever the year: `ERNTE`, `JAHRMARKT` and their like.
    pub fn im(im: u32) -> Self {
        Self::von(im_jahre(1, im))
    }
    pub fn monatsname(self) -> &'static str {
        MONATE[self.monat as usize - 1]
    }
    /// What the month is called today, where its old name is another one.
    pub fn heute(self) -> Option<&'static str> {
        Some(HEUTE[self.monat as usize - 1]).filter(|h| *h != self.monatsname())
    }
    /// „Anfang April“: nobody in the valley counts the days of a month.
    pub fn kurz(self) -> String {
        let teil = match self.tag {
            0..=11 => "Anfang",
            12..=19 => "Mitte",
            _ => "Ende",
        };
        format!("{teil} {}", self.monatsname())
    }
    /// „April 1404“
    pub fn im_kalender(self) -> String {
        format!("{} {}", self.monatsname(), self.jahr)
    }
}
/// „1. April 1404“, to the day and in the names of today: for deeds and tests.
impl std::fmt::Display for Datum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}. {} {}", self.tag, HEUTE[self.monat as usize - 1], self.jahr)
    }
}
/// Day of the year, 0 on the first of spring.
pub const fn im_jahr(tag: u32) -> u32 {
    (tag + VERSATZ) % JAHR
}
/// Years since the founding, each from spring to the end of winter.
pub const fn jahr(tag: u32) -> u32 {
    (tag + VERSATZ) / JAHR
}
/// 0 spring, 1 summer, 2 autumn, 3 winter.
pub const fn jahreszeit(tag: u32) -> u32 {
    im_jahr(tag) / JAHRESZEIT
}
/// The point of the year at this time, from nought to one, without a jump at midnight.
pub fn gang(zeit: f64) -> f32 {
    gang_genau(zeit) as f32
}
pub(crate) fn gang_genau(zeit: f64) -> f64 {
    ((zeit / TAG as f64 + VERSATZ as f64) / JAHR as f64).rem_euclid(1.)
}
/// From today on the next day that has this place in the year.
pub const fn naechster(tag: u32, im: u32) -> u32 {
    tag + (im + JAHR - im_jahr(tag)) % JAHR
}
/// The day with this place in the `n`th year, counted from nought.
pub const fn im_jahre(n: u32, im: u32) -> u32 {
    (n * JAHR + im).saturating_sub(VERSATZ)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn das_erste_jahr_hat_seine_daten() {
        let v: Vec<String> = (0..JAHR + 1).map(|t| Datum::von(t).to_string()).collect();
        if JE_MONAT == 2 {
            let soll = "1. April 1404, 16. April 1404, 1. Mai 1404, 16. Mai 1404, 8. Juni 1404, 24. Juni 1404, 8. Juli 1404, 25. Juli 1404, 10. August 1404, 24. August 1404, \
                8. September 1404, 29. September 1404, 10. Oktober 1404, 28. Oktober 1404, 11. November 1404, 28. November 1404, 6. Dezember 1404, 24. Dezember 1404, \
                6. Januar 1405, 20. Januar 1405, 2. Februar 1405, 17. Februar 1405, 3. März 1405, 20. März 1405, 1. April 1405";
            assert_eq!(v.join(", "), soll);
        }
        assert_eq!(v[0], "1. April 1404");
        assert_eq!([0, 1, 5, 16].map(|t| Datum::von(t).kurz()).join(", "), "Anfang April, Mitte April, Ende Brachmond, Anfang Christmond");
        assert_eq!((Datum::von(16).im_kalender().as_str(), Datum::von(16).heute(), Datum::von(0).heute()), ("Christmond 1404", Some("Dezember"), None));
        assert!((0..5 * JAHR).all(|t| Datum::von(t) < Datum::von(t + 1)), "kein Tag kommt zweimal");
    }
    /// The season by the month, for every day.
    #[test]
    fn jahreszeiten_gehen_nach_monaten() {
        for t in 0..3 * JAHR {
            let soll = [3, 3, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3][Datum::von(t).monat as usize - 1];
            assert_eq!(jahreszeit(t), soll, "{}", Datum::von(t));
            assert_eq!((gang((t as f64 + 0.5) * TAG as f64) * 4.) as u32, soll, "{}", Datum::von(t));
        }
        assert_eq!(gang(0.), VERSATZ as f32 / JAHR as f32);
    }
    #[test]
    fn hin_und_zurueck() {
        for t in 0..3 * JAHR {
            let d = Datum::von(t);
            assert_eq!(am(d.monat, d.tag as u8), im_jahr(t), "{d}");
            assert_eq!(naechster(t, im_jahr(t)), t);
            assert_eq!(im_jahre(jahr(t), im_jahr(t)), t);
            assert!((1..=JAHR).contains(&(naechster(t + 1, im_jahr(t)) - t)));
        }
        // The point of the year of a date lies in the half month the day stands for.
        assert!(um(3, 1) == 0. && um(12, 1) == 0.75 && um(6, 1) == 0.25 && um(2, 28) < 1.);
        assert!(SAATSCHLUSS < ROGGEN && ROGGEN < ERNTE && ERNTE < KOHL && JAHRMARKT < WINTER && MAIMARKT < JAHRESZEIT);
    }
}
