//! How three real villages lie: what stands where, beyond the five houses each valley begins with. Taken from played games, walls left out.
use regeln::Art::{self, *};

pub type Haus = (Art, f32, f32, f32);
/// 30 heads.
#[rustfmt::skip]
pub const WEILER: &[Haus] = &[
    (Forsthuette, 27.1, -34.2, -0.61), (Holzfaeller, 27.8, -25.7, -0.61), (Saege, 32.5, -30.4, 0.96), (Uferhaus, 26.7, 26.6, -3.22), (Holzfaeller, 30.9, -39.6, 2.53),
    (Fischer, 34.5, 26.6, 1.62), (Wohnhaus, -30.0, 0.0, 1.93), (Wohnhaus, -28.0, 19.0, 0.79), (Wohnhaus, -30.0, -18.0, 1.55), (Berghuette, 44.0, -24.0, -1.33),
    (Steinbruch, 40.4, -36.3, 0.06), (Bauernhof, -4.1, 31.3, 2.76), (Fischer, 32.2, 21.1, 1.39), (Acker, 5.8, 37.2, 2.76),
];
/// 70 heads.
#[rustfmt::skip]
pub const FLECKEN: &[Haus] = &[
    (Forsthuette, -3.5, -26.3, 0.17), (Holzfaeller, 3.1, -20.7, 0.17), (Saege, 3.0, -27.4, 1.74), (Uferhaus, 20.7, 14.3, -2.35), (Holzfaeller, -9.5, -25.3, 4.88),
    (Fischer, 28.9, 19.0, 1.33), (Wohnhaus, 10.3, 15.0, -2.69), (Wohnhaus, 24.3, -9.4, -1.43), (Wohnhaus, -26.9, -10.0, 1.42), (Wohnhaus, -18.6, 16.5, 2.45),
    (Berghuette, 26.5, -19.8, -1.09), (Steinbruch, 40.3, -34.7, -0.01), (Wohnhaus, -10.2, 22.0, 2.79), (Wohnhaus, -27.3, -20.6, 1.08), (Bauernhof, 30.4, 8.2, -2.01),
    (Acker, 40.2, -2.5, -2.01), (Acker, 20.7, 27.5, -2.01), (Wohnhaus, -28.4, 6.8, 1.99), (Wohnhaus, 16.6, -35.0, -0.52), (Muehle, 3.8, 29.3, -3.04),
    (Handwerkerhaus, -37.9, -11.8, 1.42), (Wohnhaus, -25.4, 24.4, 2.45), (Wohnhaus, -13.9, 31.6, 2.79), (Acker, 43.5, -14.5, -2.01), (Wohnhaus, -27.0, -36.1, 0.73),
    (Backstube, 4.5, 36.4, 0.11), (Schmiede, -36.8, -19.3, 2.99), (Lager, -36.3, 15.3, 2.10), (Marktplatz, -30.8, 39.6, 2.55), (Karrenschuppen, 10.5, -48.0, 1.69),
    (Taverne, -43.6, 2.2, 1.76), (Braukeller, -46.4, -13.1, 4.56), (Wachturm, 5.3, -11.8, -0.74), (Wohnhaus, 26.6, -41.5, -0.64), (Wohnhaus, -42.6, -29.4, 1.07),
    (Wohnhaus, 15.5, 40.1, -2.82), (Wohnhaus, -6.6, 43.3, 3.01), (Uferhaus, 55.5, -6.3, -1.57), (Bauernhof, -50.7, 15.8, 1.98), (Fischer, 61.6, -2.8, 0.08),
    (Acker, -49.4, 26.9, 1.98), (Salzerei, 55.5, -12.9, 3.15), (Keller, 12.4, -23.6, 3.51), (Weide, -58.1, 5.6, 1.98), (Ochsenstall, -60.5, 19.9, 5.12),
    (Wohnhaus, 52.5, -25.0, -1.22), (Wohnhaus, 28.9, -54.4, -0.54), (Forsthuette, -41.1, -43.3, 0.83), (Wohnhaus, 18.3, 50.1, -2.83), (Holzfaeller, -32.5, -43.0, 0.83),
];
/// 140 heads.
#[rustfmt::skip]
pub const STADT: &[Haus] = &[
    (Forsthuette, 22.3, -6.6, -1.54), (Holzfaeller, 22.5, -0.5, 0.03), (Saege, 29.4, -6.8, 1.60), (Wohnhaus, -26.9, -10.0, 1.42), (Uferhaus, -29.8, 16.5, 2.22),
    (Wohnhaus, -18.5, 19.2, 2.51), (Fischer, -41.2, 19.6, -0.95), (Wohnhaus, 6.5, 22.7, -2.92), (Holzfaeller, 26.2, 4.1, -1.94), (Wohnhaus, 19.8, 18.6, -2.46),
    (Wohnhaus, -31.5, 0.2, 1.76), (Wohnhaus, -23.9, -27.0, 0.85), (Fischer, -39.3, 26.0, -1.65), (Bauernhof, 29.1, -25.6, -0.98), (Wohnhaus, -36.3, -20.6, 1.19),
    (Wohnhaus, 38.4, 2.2, -1.78), (Acker, 38.3, -16.6, -0.98), (Acker, 41.3, -46.7, -2.97), (Acker, 50.1, -9.0, -0.98), (Berghuette, -51.5, -39.4, 1.00),
    (Wohnhaus, -0.5, 34.5, 3.13), (Lager, 22.8, 30.5, -2.58), (Steinbruch, -56.8, -48.7, -2.49), (Wohnhaus, -18.9, 31.3, 2.67), (Muehle, 46.4, -31.3, -1.07),
    (Wohnhaus, -43.3, -2.9, 1.64), (Wohnhaus, 9.1, 35.7, -2.93), (Wohnhaus, 35.5, 16.0, -2.13), (Backstube, 49.8, -25.1, 0.50), (Wohnhaus, -40.7, -35.0, 0.95),
    (Marktplatz, -52.5, -21.1, 1.68), (Uferhaus, 48.6, 25.0, -2.14), (Bauernhof, -22.6, 51.8, 2.77), (Handwerkerhaus, -43.3, 7.4, 1.87), (Acker, -12.7, 57.8, 2.77),
    (Acker, -30.6, 64.3, -1.84), (Acker, -33.8, 47.5, 2.77), (Schmiede, -53.1, 2.2, 1.72), (Taverne, 65.1, 17.9, -1.92), (Karrenschuppen, 10.5, -48.0, 1.69),
    (Wachturm, 6.7, -28.5, -0.29), (Braukeller, 62.1, 26.0, -0.35), (Salzerei, -35.4, 20.8, 5.36), (Keller, 9.8, -8.0, -1.20), (Stollen, -79.0, -64.0, 0.86),
    (Wohnhaus, 25.5, 50.0, -2.71), (Wohnhaus, 5.3, 63.4, -3.07), (Wohnhaus, -25.8, -42.7, 0.61), (Forsthuette, -1.6, -69.5, 0.03), (Wohnhaus, -67.2, 5.1, 1.73),
    (Holzfaeller, 4.5, -69.7, 1.60), (Saege, -1.8, -76.6, 3.17), (Fischer, 50.8, 33.3, 0.90), (Wohnhaus, 21.1, 61.6, -2.84), (Wohnhaus, 14.3, -73.4, -0.21),
    (Wohnhaus, 68.4, 2.5, -1.69), (Backstube, 52.7, -34.7, 2.07), (Wohnhaus, -32.3, -69.1, 0.47), (Foerster, -7.7, -69.4, 4.74), (Wohnhaus, 67.5, -29.1, -1.24),
    (Lager, 71.3, -13.3, -1.47), (Wohnhaus, 64.1, -45.6, -1.02), (Wohnhaus, -74.1, -20.2, 1.38), (Wohnhaus, -26.7, -78.9, 0.35), (Wohnhaus, -51.9, 51.5, 2.41),
    (Wohnhaus, -9.4, -80.5, 0.13), (Wohnhaus, 38.8, 61.4, -2.62), (Wohnhaus, -75.3, -30.0, 1.26), (Wohnhaus, -77.8, -3.2, 1.61), (Wohnhaus, -50.5, -67.0, 0.69),
    (Wohnhaus, -77.5, 5.7, 1.72), (Lager, -4.1, 73.1, 3.09),
];
