use super::*;
use Zier::*;
use std::f32::consts::PI;
use turm::{DACHROT, GOLD};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Zier {
    Brunnen,
    Zaun,
    Flechtzaun,
    Lattenzaun,
    /// The same two between posts that somebody else sets, and such a post.
    Flechtfeld,
    Lattenfeld,
    Zaunpfosten,
    Gatter,
    Fass,
    Kiste,
    Heuhaufen,
    Holzstoss,
    Bank,
    Waescheleine,
    Bienenkorb,
    Handkarren,
    Ochsenkarren,
    Haendlerwagen,
    Ruderboot,
    Grabkreuz,
    Laterne,
    Wegweiser,
    Kapellchen,
    Bildstock,
    Hundehuette,
    Huehnerstall,
    Marktstand,
    Marktglocke,
    Marktfaehnchen,
    Buehne,
    Maibaum,
    Maikranz,
    Lichterkette,
    Kettenseil,
    Girlande,
    Kettenkorb,
    Fasstisch,
    Geruest,
    /// The same with a way through the middle.
    Torgeruest,
    Kran,
    Bretterstapel,
    Kalkgrube,
    Zelt,
    Lagerfeuer,
    /// The same gone cold, and the basket of the guard.
    Asche,
    Kaltkorb,
    Sitzstamm,
    Beutehaufen,
    Blumenzuber,
    /// The same in autumn.
    Asternzuber,
    /// The same in the cold months: a little fir.
    Tannenzuber,
    /// Hangs in a stall of the market when it gets dark.
    Standlaterne,
    /// An armful of hay on the snow of the pasture.
    Futterheu,
    Prellstein,
    Sandhaufen,
    Steinstapel,
    Strohmann,
    Pfahlwerk,
    Feuerkorb,
    Tenne,
    Misthaufen,
    /// Where the guards are paid; the chest stands at the height of the table, with another seed on the ground.
    Zahltisch,
    Zahltruhe,
    Scherben,
    /// Made before the door, and what lies in it later, bound to a back.
    Wiege,
    /// The colours of one of the three lords, the right way up or not, and the post with his letter.
    Herrenbanner,
    Beutebanner,
    Fehdebrief,
    Wickelkind,
    /// Flies towards +z; the wing reaches to +x.
    Gans,
    Gansfluegel,
    /// Fir as it comes from the wood, and as it stands on the square before Christmas.
    Tannenbaum,
    Festtanne,
    Bude,
    Budenschmuck,
    Erntekrone,
    /// What hangs from it.
    Erntekranz,
    Erntegaben,
    Kranzpfahl,
    Grossfeuer,
    /// What the great fire leaves behind.
    Grossasche,
    /// The wagon of the first days, unhitched, and split wood beside the fire (lagerplatz.rs).
    Reisewagen,
    Feuerholz,
    Sitzklotz,
}
impl Zier {
    pub const ALLE: [Self; 84] = [
        Reisewagen,
        Feuerholz,
        Sitzklotz,
        Tannenbaum,
        Festtanne,
        Bude,
        Budenschmuck,
        Erntekrone,
        Erntekranz,
        Erntegaben,
        Kranzpfahl,
        Grossfeuer,
        Grossasche,
        Tenne,
        Misthaufen,
        Herrenbanner,
        Beutebanner,
        Fehdebrief,
        Gans,
        Gansfluegel,
        Wiege,
        Wickelkind,
        Zahltisch,
        Zahltruhe,
        Scherben,
        Pfahlwerk,
        Feuerkorb,
        Strohmann,
        Brunnen,
        Zaun,
        Flechtzaun,
        Lattenzaun,
        Flechtfeld,
        Lattenfeld,
        Zaunpfosten,
        Gatter,
        Fass,
        Kiste,
        Heuhaufen,
        Holzstoss,
        Bank,
        Waescheleine,
        Bienenkorb,
        Handkarren,
        Ochsenkarren,
        Haendlerwagen,
        Ruderboot,
        Grabkreuz,
        Laterne,
        Wegweiser,
        Kapellchen,
        Bildstock,
        Hundehuette,
        Huehnerstall,
        Marktstand,
        Marktglocke,
        Marktfaehnchen,
        Buehne,
        Maibaum,
        Maikranz,
        Lichterkette,
        Kettenseil,
        Girlande,
        Kettenkorb,
        Fasstisch,
        Geruest,
        Torgeruest,
        Kran,
        Bretterstapel,
        Kalkgrube,
        Zelt,
        Lagerfeuer,
        Asche,
        Kaltkorb,
        Sitzstamm,
        Beutehaufen,
        Blumenzuber,
        Asternzuber,
        Tannenzuber,
        Standlaterne,
        Futterheu,
        Prellstein,
        Sandhaufen,
        Steinstapel,
    ];
}

pub fn ziere(art: Zier, saat: u64) -> Bau {
    let mass = match art {
        Zelt => [2.6, 3.2],
        Lagerfeuer | Asche => [1.64, 1.64],
        Sitzstamm => [1.9, 0.56],
        Beutehaufen => [2.24, 1.56],
        Zahltisch => [1.7, 0.9],
        Zahltruhe => [0.64, 0.6],
        Scherben => [2.2, 1.6],
        Wiege => [0.92, 0.62],
        Herrenbanner | Beutebanner => [1.3, 0.6],
        Fehdebrief => [0.7, 0.4],
        Wickelkind => [0.46, 0.5],
        Gans => [0.4, 1.4],
        Gansfluegel => [1.1, 0.5],
        Tannenbaum | Festtanne => [4.4, 4.4],
        Bude => [3.4, 2.6],
        // As large as the stall, so that both stand equally high on a slope.
        Budenschmuck => [2.4, 1.8],
        Erntekrone => [0.6, 0.6],
        Erntekranz => [1.5, 1.5],
        Erntegaben => [1.3, 1.2],
        Kranzpfahl => [1.3, 0.5],
        Grossfeuer => [2.4, 2.4],
        Grossasche => [2., 2.],
        Blumenzuber | Asternzuber | Tannenzuber => [0.82, 0.82],
        Standlaterne => [2.4, 1.8],
        Futterheu => [1.5, 1.3],
        Prellstein => [0.4, 0.4],
        Sandhaufen => [1.7, 1.5],
        Steinstapel => [1.3, 1.],
        Marktglocke => [1.767, 0.924],
        Marktfaehnchen => [1.67, 0.46],
        Buehne => [4.67, 4.76],
        Maibaum => [1.4, 1.4],
        Maikranz => [3.4, 3.4],
        Lichterkette => [8.0, 0.49],
        Kettenseil => [7.6, 0.4],
        Girlande => [0.3, 0.9],
        Kettenkorb => [0.5, 0.5],
        Fasstisch => [1.53, 1.53],
        Geruest | Torgeruest => [6.1, 2.54],
        Kran => [4.88, 2.16],
        Bretterstapel => [3.42, 1.36],
        Kalkgrube => [2.34, 1.76],

        Brunnen => [2.5, 2.5],
        Zaun | Lattenzaun | Flechtzaun | Flechtfeld | Lattenfeld | Gatter => [2., 0.22],
        Zaunpfosten => [0.23, 0.23],
        Fass => [0.87, 0.87],
        Kiste => [0.94, 0.727],
        Heuhaufen => [1.82, 1.82],
        Strohmann => [1.24, 0.6],
        Tenne => [4.6, 3.8],
        Misthaufen => [2., 1.8],
        Pfahlwerk => [1.9, 1.1],
        Feuerkorb | Kaltkorb => [0.7, 0.7],
        Holzstoss => [2.11, 0.853],
        Bank => [1.956, 0.528],
        Waescheleine => [4.64, 0.684],
        Bienenkorb => [0.909, 0.909],
        Handkarren => [1.32, 2.2],
        Ochsenkarren | Haendlerwagen | Reisewagen => [1.95, 3.5],
        Feuerholz => [1.1, 0.5],
        Sitzklotz => [0.56, 0.56],
        Ruderboot => [1.61, 4.6],
        Grabkreuz => [0.842, 0.392],
        Laterne => [0.486, 0.876],
        Wegweiser => [1.63, 0.592],
        Kapellchen => [3.5, 4.9],
        Bildstock => [0.869, 0.74],
        Hundehuette => [1.197, 1.52],
        Huehnerstall => [2.456, 2.329],
        Marktstand => [3.126, 2.01],
    };
    modell(mass, Los(saat), |w, bau| {
        let o = X * 0.;
        let farbe = [OXID, BLAU, STROH][(saat % 3) as usize];
        match art {
            Zelt => lager::zelt(w, (saat % 3) as usize),
            Lagerfeuer | Asche => lager::feuer(w, bau, art == Lagerfeuer),
            Sitzstamm => lager::stamm(w),
            Reisewagen => lagerplatz::reisewagen(w),
            Feuerholz => lagerplatz::feuerholz(w),
            Sitzklotz => lagerplatz::sitzklotz(w),
            Beutehaufen => lager::beute(w),
            Zahltisch => zahltisch(w),
            Zahltruhe => zahltruhe(w, if saat % 3 == 0 { 0.8 } else { 0. }),
            Scherben => scherben(w),
            Wiege => wiege(w),
            Herrenbanner => wappen::banner(w, (saat % 3) as usize, false),
            Beutebanner => wappen::banner(w, (saat % 3) as usize, true),
            Fehdebrief => wappen::brief(w, (saat % 3) as usize),
            Wickelkind => wickelkind(w, saat),
            Gans => gans(w),
            Gansfluegel => gansfluegel(w),
            Tannenbaum => festzeit::tanne(w, bau, false),
            Festtanne => festzeit::tanne(w, bau, true),
            Bude => festzeit::bude(w, bau, saat),
            Budenschmuck => festzeit::budenschmuck(w, bau),
            Erntekrone => festzeit::erntekrone(w),
            Erntekranz => festzeit::erntekranz(w),
            Erntegaben => festzeit::erntegaben(w, saat),
            Kranzpfahl => festzeit::kranzpfahl(w),
            Grossfeuer => festzeit::grossfeuer(w, bau),
            Grossasche => festzeit::grossasche(w),
            Blumenzuber => platz::zuber(w, o, platz::Kuebel::Tulpen),
            Asternzuber => platz::zuber(w, o, platz::Kuebel::Astern),
            Tannenzuber => platz::zuber(w, o, platz::Kuebel::Tanne),
            Standlaterne => {
                let h = markt::masse(w).1;
                dorf::lampe(w, bau, V(1., h - 0.5, -0.45));
            }
            Futterheu => dorf::futterheu(w, o),
            Prellstein => {
                let n = if w.nah { 9 } else { 5 };
                let c = STEIN * w.los.zw(0.95, 1.2);
                w.kranz(0.3, Bruchstein, c, o, &[(0.2, -0.25), (0.175, 0.3), (0.15, 0.52), (0.09, 0.62), (0., 0.65)], n);
            }
            Strohmann => strohmann(w),
            Pfahlwerk => lager::pfaehle(w),
            Feuerkorb | Kaltkorb => lager::korb(w, bau, art == Feuerkorb),
            Sandhaufen => baustelle::sand(w),
            Steinstapel => baustelle::steine(w),
            Marktglocke => fest::glocke(w),
            Marktfaehnchen => fest::fahne(w, farbe),
            Buehne => fest::buehne(w, bau),
            Maibaum => fest::maibaum(w),
            Maikranz => fest::maikranz(w),
            Lichterkette => fest::kette(w),
            Kettenseil => fest::kettenseil(w, bau),
            // With another seed what is brought before Christmas.
            Girlande if saat % 2 == 1 => festzeit::tannenrolle(w),
            Girlande => fest::girlande(w),
            Kettenkorb if saat % 2 == 1 => festzeit::sternkorb(w),
            Kettenkorb => fest::kettenkorb(w),
            Fasstisch => fest::fasstisch(w),
            Geruest => baustelle::geruest(w, bau, false),
            Torgeruest => baustelle::geruest(w, bau, true),
            Kran => baustelle::kran(w, bau),
            Bretterstapel => baustelle::bretter(w),
            Kalkgrube => baustelle::kalk(w, bau),

            Brunnen => brunnen::dorfbrunnen(w),
            Zaun | Flechtzaun | Lattenzaun | Gatter => land::zaun(w, 2., art == Flechtzaun || art == Zaun && saat % 2 == 1, art == Gatter),
            Flechtfeld | Lattenfeld => land::zaunfeld(w, 2., art == Flechtfeld),
            Zaunpfosten => land::zaunpfosten(w, o),
            Fass => land::fass(w, o, 0.426, 1.04),
            Kiste => kiste(w, 0.),
            Heuhaufen => heu::haufen(w, o, 0.49, (saat % 3) as usize),
            Tenne => land::tenne(w),
            Misthaufen => heu::mist(w),
            Holzstoss => {
                for r in [-1., 1.] {
                    w.pfahl(0.158, X * r * 0.992, 1.062, 0.119);
                }
                if w.nah {
                    for j in 0..5 {
                        for i in 0..9 - j % 2 {
                            let p = V((i as f32 - 4. + (j % 2) as f32 * 0.5) * 0.202, 0.104 + j as f32 * 0.176, 0.);
                            let l = w.los.zw(0.317, 0.414);
                            w.rund(0.247 + j as f32 * 0.159, Balken, EICHE, p - Z * l, p + Z * l, 0.099);
                        }
                    }
                } else {
                    w.block(0.53, Brett, HOLZ, Y * 0.459, V(1.817, 0.917, 0.798));
                }
            }
            Bank => {
                for r in [-1., 1.] {
                    w.block(0.186, Balken, EICHE, V(r * 0.706, 0.219, 0.), V(0.124, 0.438, 0.471));
                    if w.nah {
                        for j in [-1., 1.] {
                            w.brett(0.372, EICHE, V(0.697 * r, 0.134, 0.172 * j), V(0.371 * r, 0.442, 0.172 * j), 0.076);
                        }
                        w.block(0.673, Brett, HOLZ, V(0., 0.471, r * 0.133), V(1.956, 0.094, 0.246));
                        for j in [-1., 1.] {
                            w.rund(0.938, Eisen, METALL, V(r * 0.712, 0.512, j * 0.124), V(r * 0.712, 0.526, j * 0.124), 0.023);
                        }
                    }
                }
                if !w.nah {
                    w.block(0.673, Brett, HOLZ, Y * 0.47, V(1.956, 0.097, 0.519));
                }
            }
            Waescheleine => waesche(w, farbe),
            Bienenkorb => bienenbank(w, saat % 3),
            Handkarren | Ochsenkarren | Haendlerwagen => wagen(w, Some(bau), art, saat),
            Ruderboot => fischerei::boot(w, fischerei::ANSTRICH[saat as usize % fischerei::ANSTRICH.len()]),
            Grabkreuz => grab::zeichen(w, saat),
            Bildstock | Wegweiser | Laterne => pfosten(w, bau, art),
            Kapellchen => kapelle(w, bau),
            Hundehuette | Huehnerstall => huette(w, bau, art),
            Marktstand => dorf::stand(w, farbe),
        }
        // Scale the assembly interval of a standalone prop.
        let ende = w.netze.iter().flat_map(|n| &n.folge).copied().fold(0., f32::max);
        for n in &mut w.netze {
            for f in &mut n.folge {
                *f /= ende;
            }
        }
    })
}

/// Two peoples of bees on a bench, off the wet ground: under a small roof, each under its own hat of straw, or one of them in a
/// hollow log as in the wood. The hole of the left basket is where the bees of `landschaft::beet` fly in and out (`FLUGLOCH`).
fn bienenbank(w: &mut Werk, art: u64) {
    const SITZ: f32 = 0.4;
    for (x, z) in [(-0.37, -0.17), (0.37, -0.17), (-0.37, 0.17), (0.37, 0.17)] {
        w.brett(0.1, EICHE, V(x * 1.06, -0.05, z * 1.15), V(x, SITZ, z), 0.06);
    }
    for z in [-0.16, 0., 0.16] {
        w.block(0.2, Brett, HOLZ * 0.8, V(0., SITZ, z), V(0.92, 0.035, 0.155));
    }
    let auf = Y * (SITZ + 0.017);
    let klotz = art == 2;
    for x in [-0.2f32, 0.22] {
        let m = auf + X * x;
        if klotz && x > 0. {
            // The log, a door in its back, and a slit under a board against the rain.
            w.rund(0.5, Balken, EICHE * 1.3, m, m + Y * 0.52, 0.165);
            w.block(0.6, Brett, HOLZ * 0.7, m + Y * 0.545 + Z * 0.02, V(0.42, 0.035, 0.44));
            w.block(0.62, Eisen, METALL * 0.5, m + V(0., 0.16, 0.162), V(0.09, 0.022, 0.012));
            continue;
        }
        bienenkorb(w, m, if x < 0. { 1. } else { 0.92 });
        if art == 1 {
            // Rye straw tied at the top like a sheaf that lost its ears.
            let o = m + Y * if x < 0. { 0.43 } else { 0.395 };
            let n = if w.nah { 12 } else { 6 };
            w.kranz(0.8, Stroh, STROH * 0.85, o, &[(0.225, -0.17), (0.13, -0.02), (0.03, 0.06)], n);
            w.kranz(0.85, Stroh, STROH * 1.1, o, &[(0.03, 0.05), (0.055, 0.15), (0., 0.13)], if w.nah { 8 } else { 4 });
        }
    }
    if art == 0 {
        for (x, h) in [(-0.43, 0.98), (0.43, 0.98)] {
            w.brett(0.3, EICHE, V(x, 0., -0.2), V(x, h, -0.2), 0.055);
            w.brett(0.32, EICHE, V(x, 0., 0.22), V(x, h + 0.14, 0.22), 0.055);
        }
        // It drops the rain behind them, away from the holes.
        for i in 0..3 {
            let (a, b) = ((i as f32 / 3. - 0.5) * 0.66, ((i + 1) as f32 / 3. - 0.5) * 0.66 + 0.03);
            let h = |z: f32, auf: f32| 1.075 + z * 0.33 + auf;
            let o = i as f32 * 0.012;
            w.kasten(0.8 + 0.03 * i as f32, Brett, HOLZ * [0.72, 0.86, 0.78][i], V(0., h((a + b) * 0.5, o), (a + b) * 0.5 + 0.02), X * 0.52, V(0., 0.012, 0.), V(0., (h(b, 0.) - h(a, 0.)) * 0.5, (b - a) * 0.5));
        }
    }
}
/// A rope of straw, coiled and sewn, with a hole at its foot and a doorstep before it.
fn bienenkorb(w: &mut Werk, m: V, hoch: f32) {
    let (n, seiten) = (9, 14);
    let r = |t: f32| 0.2 * (1. - t.powf(2.6)).max(0.).sqrt();
    let h = 0.42 * hoch;
    if !w.nah {
        w.kranz(0.6, Tuch, STROH * 0.8, m, &[0., 0.4, 0.75, 1.].map(|t| (r(t), t * h)), 6);
        w.block(0.9, Eisen, METALL * 0.4, m + V(0., 0.1, 0.205), V(0.055, 0.05, 0.02));
        return;
    }
    for j in 0..n {
        let [a, b] = [j as f32 / n as f32, (j + 1) as f32 / n as f32];
        let c = (a + b) * 0.5;
        let hell = 0.92 + 0.1 * (j % 2) as f32;
        let bauch = 0.013;
        // Lit from above every coil shades the one below.
        w.kranz(0.4 + a * 0.4, Tuch, STROH * 0.62 * hell, m, &[(r(a), a * h), (r(c) + bauch, c * h)], seiten);
        w.kranz(0.4 + a * 0.4, Tuch, STROH * 0.98 * hell, m, &[(r(c) + bauch, c * h), (r(b), b * h)], seiten);
    }
    let z = r(0.25) + 0.012;
    w.kranz(0.85, Tuch, STROH * 0.5, m + V(0., 0.1, z - 0.015), &[(0.045, -0.02), (0.045, 0.02)], 8);
    w.block(0.9, Eisen, METALL * 0.4, m + V(0., 0.1, z), V(0.055, 0.05, 0.012));
    w.block(0.92, Brett, HOLZ * 0.9, m + V(0., 0.062, z + 0.045), V(0.12, 0.014, 0.10));
}

/// Two poles, an old sack full of straw, and on his head the pot nobody cooks in any more. He has never complained.
fn strohmann(w: &mut Werk) {
    const SACK: V = V(1.25, 0.86, 0.5);
    const RUSS: V = V(0.05, 0.03, 0.025);
    const FARBE: V = V(0.62, 0.09, 0.05);
    let n = if w.nah { 16 } else { 5 };
    let ringe = |r: &[(f32, f32)], fern: &[usize]| if n > 5 { r.to_vec() } else { fern.iter().map(|&i| r[i]).collect() };
    w.pfahl(0.31, V(0., -0.2, 0.), 1.9, 0.07);
    w.rund(0.42, Balken, EICHE, V(-0.62, 1.27, -0.02), V(0.6, 1.31, -0.02), 0.032);
    // The sack bulges over the cord at the hip and hangs in creases below it.
    let leib = [(0.13, 0.6), (0.2, 0.63), (0.243, 0.72), (0.236, 0.85), (0.2, 0.93), (0.2, 0.955), (0.232, 1.02), (0.244, 1.14), (0.232, 1.27), (0.18, 1.38), (0.075, 1.44)];
    w.kranz(0.2, Tuch, SACK, V(0., 0., 0.), &ringe(&leib, &[0, 2, 4, 8, 10]), n);
    // Sleeves of the same sack, open at the end.
    for r in [-1f32, 1.] {
        let y = |x: f32| 1.285 + 0.017 * x * r;
        if !w.nah {
            w.rund(0.6, Tuch, SACK * 0.95, V(r * 0.12, y(0.12), -0.01), V(r * 0.47, y(0.47), -0.01), 0.09);
            continue;
        }
        let aermel: Vec<Vec<V>> = [(0.12, 0.115), (0.24, 0.098), (0.36, 0.082), (0.47, 0.092)]
            .iter()
            .map(|&(x, d)| {
                (0..=8)
                    .map(|i| {
                        let k = kreis(i as f32 * PI / 4. * r);
                        V(x * r, y(x) + k.0 * d, k.2 * d - 0.01)
                    })
                    .collect()
            })
            .collect();
        w.zug_offen(0.6, Tuch, SACK * 0.95, &aermel);
    }
    // The head: a smaller sack, tied off at the neck.
    w.kranz(
        0.7,
        Tuch,
        SACK * 1.12,
        V(0., 0., 0.01),
        &ringe(&[(0.1, 1.415), (0.062, 1.445), (0.062, 1.462), (0.112, 1.5), (0.138, 1.57), (0.134, 1.65), (0.1, 1.72), (0., 1.74)], &[1, 4, 5]),
        n,
    );
    // The pot sits askew, rim, belly and one ear.
    let topf = [(0.146, 1.655), (0.166, 1.65), (0.17, 1.664), (0.15, 1.676), (0.16, 1.74), (0.15, 1.81), (0.105, 1.852), (0., 1.862)];
    let ab = w.netze.iter().map(|n| n.ort.len()).collect::<Vec<_>>();
    w.kranz(0.5, Eisen, METALL * 1.5, V(0., 0., 0.), &ringe(&topf, &[1, 4, 6, 7]), n);
    if w.nah {
        for r in [-1f32, 1.] {
            let ohr = [V(0.15 * r, 1.71, 0.), V(0.2 * r, 1.715, 0.), V(0.205 * r, 1.755, 0.), V(0.152 * r, 1.77, 0.)];
            ohr.windows(2).for_each(|p| w.rund(0.5, Eisen, METALL * 1.3, p[0], p[1], 0.009));
        }
    }
    // Tilt everything of the pot around the brow, a little to the side and back.
    if let Some((i, netz)) = w.netze.iter_mut().enumerate().find(|(_, n)| matches!(n.stoff, Eisen | Erde)) {
        let (sz, cz) = 0.13f32.sin_cos();
        let (sx, cx) = (-0.16f32).sin_cos();
        let dreh = |p: [f32; 3], y0: f32| {
            let (x, y, z) = (p[0], p[1] - y0, p[2]);
            let (x, y) = (x * cz - y * sz, x * sz + y * cz);
            [x, y * cx - z * sx + y0, y * sx + z * cx]
        };
        for k in ab.get(i).copied().unwrap_or(0)..netz.ort.len() {
            netz.ort[k] = dreh(netz.ort[k], 1.67);
            netz.normale[k] = dreh(netz.normale[k], 0.);
        }
    }
    if !w.nah {
        return;
    }
    // On the front of the head, where the surface is at this height and side.
    let vorn = |x: f32, y: f32| V(x, y, 0.014 + (0.138f32.powi(2) - x * x - ((y - 1.585) * 0.75).powi(2)).max(0.).sqrt());
    let brust = |x: f32, y: f32| V(x, y, 0.006 + (0.248f32.powi(2) - x * x - ((y - 1.17) * 0.55).powi(2)).max(0.).sqrt());
    let strich = |w: &mut Werk, c: V, p: &[V], d: f32| {
        for q in p.windows(2) {
            let (a, b) = (q[0], q[1]);
            let h = Z.kreuz(b - a).eins() * d;
            w.flaeche(0.95, Tuch, c, &[a - h, b - h, b + h, a + h]);
        }
    };
    // Somebody with a pot of tar gave him a face: a robber, and a rather pleased one.
    for r in [-1f32, 1.] {
        strich(w, RUSS, &[vorn(0.022 * r, 1.602), vorn(0.05 * r, 1.614), vorn(0.082 * r, 1.63)], 0.0075);
        let auge = if r > 0. { 0.013 } else { 0.0165 };
        for i in 0..3 {
            let k = (i as f32 - 1.) * auge * 0.75;
            strich(
                w,
                RUSS,
                &[vorn(0.05 * r - auge * (1. - (i as f32 - 1.).abs() * 0.35), 1.583 + k), vorn(0.05 * r + auge * (1. - (i as f32 - 1.).abs() * 0.35), 1.583 + k)],
                auge * 0.42,
            );
        }
        // The moustache turns up at the ends.
        strich(w, RUSS, &[vorn(0.004 * r, 1.545), vorn(0.03 * r, 1.538), vorn(0.055 * r, 1.541), vorn(0.076 * r, 1.556), vorn(0.082 * r, 1.57)], 0.007);
    }
    strich(w, FARBE, &[vorn(-0.03, 1.518), vorn(-0.008, 1.511), vorn(0.018, 1.513), vorn(0.036, 1.524)], 0.0055);
    // A heart to aim at, painted by the same hand.
    let herz: Vec<V> = (0..=18)
        .map(|i| {
            let t = i as f32 * PI / 9.;
            brust(0.045 + 0.0056 * 16. * t.sin().powi(3) * 0.95, 1.185 + 0.0056 * (13. * t.cos() - 5. * (2. * t).cos() - 2. * (3. * t).cos() - (4. * t).cos()))
        })
        .collect();
    strich(w, FARBE, &herz, 0.0085);
    // A patch, and the stitches that hold it.
    let flicken = [brust(-0.14, 1.03), brust(-0.05, 1.02), brust(-0.045, 1.11), brust(-0.145, 1.1)].map(|p| p + Z * 0.004);
    w.flaeche(0.9, Tuch, V(0.4, 0.5, 0.62), &flicken);
    for i in 0..4 {
        let (a, b) = (flicken[i], flicken[(i + 1) % 4]);
        let quer = Z.kreuz(b - a).eins() * 0.011;
        for k in 1..5 {
            let p = a + (b - a) * (k as f32 / 5.) + Z * 0.004;
            strich(w, RUSS * 2., &[p - quer, p + quer], 0.002);
        }
    }
    // Cords at hip and neck.
    for (r, y, d) in [(0.208, 0.942, 0.011), (0.07, 1.4535, 0.008)] {
        w.kranz(0.85, Stroh, STROH * 0.7, V(0., 0., 0.), &[(r - d, y - d), (r, y - d * 0.7), (r + d * 0.4, y), (r, y + d * 0.7), (r - d, y + d)], n);
    }
    w.brett(0.85, STROH * 0.6, V(0.03, 0.94, 0.212), V(0.05, 0.83, 0.25), 0.012);
    w.brett(0.85, STROH * 0.6, V(0.03, 0.94, 0.212), V(-0.005, 0.85, 0.248), 0.012);
    // Straw comes out wherever it can: at the hem, at the sleeves, under the pot and where the spears go in.
    let halm = |w: &mut Werk, p: V, r: V, lang: f32| {
        let (a, b) = (V(w.los.zw(-0.3, 0.3), w.los.zw(-0.3, 0.3), w.los.zw(-0.3, 0.3)), w.los.zw(0.9, 1.35));
        w.brett(0.97, STROH * b, p, p + (r + a).eins() * (lang * b), 0.0075);
    };
    for j in 0..34 {
        let k = kreis(j as f32 * 2.4);
        halm(w, k * 0.1 + Y * 0.63, k * 0.7 - Y, 0.13);
    }
    for r in [-1f32, 1.] {
        for j in 0..20 {
            let a = j as f32 * 2.4;
            halm(w, V(0.45 * r, 1.29 + 0.05 * a.sin(), 0.05 * a.cos()), V(r * 1.3, a.sin() * 0.5, a.cos() * 0.5), 0.17);
        }
        for j in 0..5 {
            halm(w, V(0.115 * r, 1.63, 0.05 - 0.02 * j as f32), V(r, -0.9, 0.1), 0.09);
        }
    }
    for j in 0..14 {
        let a = j as f32 * 2.4;
        let p = brust(0.045 + 0.05 * a.cos(), 1.19 + 0.05 * a.sin());
        halm(w, p - Z * 0.02, V(a.cos() * 0.6, a.sin() * 0.4 - 0.5, 1.), 0.085);
    }
    // What fell out lies about his foot.
    for j in 0..26 {
        let (k, r) = (kreis(j as f32 * 2.4), w.los.zw(0.12, 0.5));
        let q = kreis(w.los.zw(0., 6.));
        let hell = w.los.zw(0.8, 1.2);
        w.brett(0.99, STROH * hell, k * r + Y * 0.012, k * r + q * 0.13 + Y * 0.018, 0.0075);
    }
}
fn pfosten(w: &mut Werk, bau: &mut Bau, art: Zier) {
    let h = match art {
        Wegweiser => 2.48,
        Laterne => 2.91,
        Bildstock => 1.573,
        _ => 1.36,
    };
    let p = Y * h;
    w.pfahl(0.264, -Y * 0.23, h + 0.23, 0.137);
    if w.nah {
        w.kranz(0.111, Bruchstein, STEIN, X * 0., &[(0.197, -0.233), (0.191, 0.184), (0.136, 0.267), (0., 0.268)], 8);
        for y in [0.23, h - 0.138] {
            w.rund(0.526, Eisen, METALL, Y * y, Y * (y + 0.061), 0.112);
        }
    }
    match art {
        Wegweiser => {
            for r in [-1., 1.] {
                let q = p - Y * (0.565 + 0.201 * r) + Z * (0.107 * r);
                w.block(0.49, Brett, HOLZ, q + X * (0.24 * r), V(0.847, 0.27, 0.083));
                for j in [-1., 1.] {
                    let o = q + X * (0.663 * r) + Z * (0.041 * j);
                    w.flaeche(0.528, Brett, HOLZ, &[o - Y * (0.135 * r * j), o + X * (r * 0.163), o + Y * (0.135 * r * j)]);
                }
                if w.nah {
                    w.rund(0.833, Eisen, METALL, q - Z * 0.061, q + Z * 0.061, 0.027);
                    for j in [-1., 1.] {
                        w.brett(0.822, LEINEN, q + Z * 0.048 + X * 0.501 * r, q + Z * 0.048 + X * 0.397 * r + Y * (j * 0.07), 0.026);
                    }
                }
            }
        }
        Laterne => {
            w.block(0.41, Balken, EICHE, p - Y * 0.123 + Z * 0.19, V(0.119, 0.133, 0.913));
            if w.nah {
                w.brett(0.437, EICHE, p - Y * 0.633, p - Y * 0.114 + Z * 0.417, 0.083);
            }
            // It hangs from a hook under the arm and swings in the wind.
            let haken = p - Y * 0.19 + Z * 0.521;
            let korb = |w: &mut Werk, p: V| {
                dorf::laternenkorb(w, p);
                w.kranz(0.985, Eisen, METALL, p, &[(0.196, 0.205), (0.081, 0.31), (0., 0.312)], if w.nah { 8 } else { 4 });
            };
            if w.nah {
                w.rund(0.955, Eisen, METALL, haken + Y * 0.02, haken - Y * 0.045, 0.02);
                w.dreh(bau, haken - Y * 0.04, X, |w| {
                    for (y, quer) in [(-0.012, X), (-0.05, Z)] {
                        for r in [-1., 1.] {
                            w.brett(0.98, METALL, quer * (r * 0.024) + Y * (y - 0.026), quer * (r * 0.024) + Y * (y + 0.026), 0.011);
                            w.brett(0.98, METALL, quer * -0.024 + Y * (y + r * 0.026), quer * 0.024 + Y * (y + r * 0.026), 0.011);
                        }
                    }
                    korb(w, Y * -0.385);
                });
            } else {
                korb(w, haken - Y * 0.425);
            }
            bau.lichter.push((haken - Y * 0.425).ort());
        }
        _ => {
            w.block(0.607, Putz, KALK, p + Y * 0.456, V(0.747, 0.956, 0.453));
            for r in [-1., 1.] {
                w.balken(0.796, Schindel, SCHIEFER, p + Y * 1.371, p + V(0.514 * r, 0.854, 0.), 0.106, 0.681);
            }
            w.block(0.888, Balken, HOLZ, p + Y * 0.481 + Z * 0.264, V(0.076, 0.693, 0.085));
            w.block(0.888, Balken, HOLZ, p + Y * 0.59 + Z * 0.264, V(0.422, 0.061, 0.087));
            if w.nah {
                for j in 0..16 {
                    let a = j as f32 * PI / 8.;
                    let q = p + V(a.cos() * 0.271, 0.535 + a.sin() * 0.271, 0.244);
                    w.rund(0.803, Tuch, STROH, q, q + Z * 0.027, 0.036);
                }
            }
        }
    }
}
pub fn waesche(w: &mut Werk, farbe: V) {
    for r in [-1., 1.] {
        w.pfahl(0.246, X * (2.248 * r), 2.406, 0.117);
    }
    let leine = |x: f32| V(x, 2.069 + 0.051 * x * x, 0.);
    let n = if w.nah { 24 } else { 4 };
    for j in 0..n {
        let x = 4.5 * j as f32 / n as f32 - 2.25;
        w.brett(0.35, HOLZ, leine(x), leine(x + 4.5 / n as f32), 0.02);
    }
    for j in 0..5 {
        let x = (j as f32 - 2.) * 0.831;
        let h = w.los.zw(0.66, 1.293);
        let c = if j % 2 == 0 { LEINEN } else { farbe };
        let n = if w.nah { 12 } else { 1 };
        for i in 0..n {
            let punkt = |i: i32| {
                let a = i as f32 / n as f32;
                let p = leine(x + 0.697 * (a - 0.5));
                ([a, 0.], p, [a, h], p + V(0.087, -h, 0.155 + 0.057 * (a * 16.).cos()))
            };
            let (oa, a, ob, b) = punkt(i);
            let (od, d, oe, e) = punkt(i + 1);
            for (q, wo) in [([a, b, e], [oa, ob, oe]), ([a, e, d], [oa, oe, od]), ([a, e, b], [oa, oe, ob]), ([a, d, e], [oa, od, oe])] {
                w.haengt(j, wo, |w| w.flaeche(0.503 + j as f32 * 0.103, Tuch, c, &q));
            }
        }
        if w.nah {
            for r in [-1., 1.] {
                w.block(0.944, Balken, HOLZ, leine(x + 0.267 * r), V(0.042, 0.144, 0.056));
            }
        }
    }
}
/// The cover of a trader's wagon, in the order of `regeln::markt::Gast`: its cloth, the other one, and which of the four lengths from
/// the back to the front are of the first. The colour is that of his stall. A new trader is one line.
const PLANEN: [(V, V, [bool; 4]); 4] = [
    (markt::TUCH[5], V(0.5, 0.36, 0.2), [true, false, true, true]),
    (markt::TUCH[0], LEINEN, [true, false, false, true]),
    (markt::TUCH[4], V(1.1, 0.62, 0.14), [true, false, true, false]),
    (LEINEN, markt::TUCH[2], [true, true, false, true]),
];
pub const PLANENARTEN: u64 = PLANEN.len() as u64;
/// The linen over the hoops: it sags between them, hangs over the rails, is drawn together in front and tied back behind.
fn plane(w: &mut Werk, m: V, x: f32, t: f32, art: u64) {
    plane_aus(w, m, x, t, PLANEN[(art % PLANENARTEN) as usize]);
}
/// The same from any two kinds of cloth: which of the four bays is of the first.
pub fn plane_aus(w: &mut Werk, m: V, x: f32, t: f32, (a, b, wo): (V, V, [bool; 4])) {
    // Along one bay, and round the hoop.
    let (k, n) = if w.nah { (4, 18) } else { (1, 6) };
    const RAND: f32 = 0.717;
    // `i` runs from the hem on the right over the top to the one on the left.
    let punkt = |z: f32, i: usize| {
        let q = (z / t + 1.) * 2.;
        let sack = (q.fract() * PI).sin();
        let falte = 0.012 * (i as f32 * 2.3 + q * 5.).sin() * sack;
        if i == 0 || i == n + 2 {
            let s = if i == 0 { 1. } else { -1. };
            return m + V(s * (x * 1.15 + falte), RAND - 0.13 - 0.05 * sack, z);
        }
        let w = PI * (i - 1) as f32 / n as f32;
        let r = 1. - 0.075 * sack * w.sin() + falte;
        m + V(x * 1.12 * w.cos() * r, RAND + 0.93 * w.sin() * r, z)
    };
    let ringe = 4 * k + 1;
    let ring = |j: usize| (0..n + 3).map(|i| punkt(t * (2. * j as f32 / (ringe - 1) as f32 - 1.), i)).collect::<Vec<_>>();
    // The weave runs on without a seam: round the hoop, and along the wagon.
    let bogen = ring(0).windows(2).scan(0., |s, p| Some(std::mem::replace(s, *s + (p[1] - p[0]).lang()))).chain([3.4]).collect::<Vec<_>>();
    for j in 0..ringe - 1 {
        let (p, q) = (ring(j), ring(j + 1));
        let c = if wo[j / k] { a } else { b };
        let mitte = m + Y * RAND;
        for i in 0..n + 2 {
            let normal = |r: &[V], i: usize| {
                let v = r[i] - mitte;
                V(v.0 / x, (v.1 / 0.93).max(0.), 0.).eins()
            };
            let ecken = [p[i], p[i + 1], q[i + 1], q[i]];
            let aussen = [normal(&p, i), normal(&p, i + 1), normal(&q, i + 1), normal(&q, i)];
            w.gebogen(0.784, Tuch, c, &ecken, &aussen, 0.);
            let bild = [[bogen[i], p[0].2], [bogen[i + 1], p[0].2], [bogen[i + 1], q[0].2], [bogen[i], q[0].2]];
            w.bild(Tuch, &bild);
            // Seen from within it is darker, the light comes through the weave.
            w.gebogen(0.784, Tuch, c * 0.62, &[ecken[3], ecken[2], ecken[1], ecken[0]], &[-aussen[3], -aussen[2], -aussen[1], -aussen[0]], 0.);
            w.bild(Tuch, &[bild[3], bild[2], bild[1], bild[0]]);
        }
    }
    let vorn = ring(ringe - 1);
    let mitte = m + V(0., RAND + 0.4, t + 0.05);
    let schnur = V(0.36, 0.27, 0.16);
    if !w.nah {
        for i in 1..=n {
            w.flaeche(0.82, Tuch, a * 0.8, &[vorn[i], vorn[i + 1], mitte]);
        }
        return;
    }
    // In front a cord runs through the hem and draws it together to a hole as large as a head.
    let loch = |i: usize, r: f32, z: f32| {
        let w = PI * 2. * i as f32 / (2 * n) as f32;
        mitte + V(r * w.cos(), r * 0.9 * w.sin(), z)
    };
    for i in 0..2 * n {
        let rand = |i: usize| {
            let i = i % (2 * n);
            if i <= n { vorn[i + 1] } else { m + V(x * 1.12 * (2. * (i - n) as f32 / n as f32 - 1.), RAND, t) }
        };
        let zug = |i: usize| loch(i, if i % 2 == 0 { 0.2 } else { 0.155 }, if i % 2 == 0 { 0.035 } else { -0.02 });
        for (p, c) in [([rand(i), rand(i + 1), zug(i + 1), zug(i)], a), ([zug(i), zug(i + 1), rand(i + 1), rand(i)], a * 0.5)] {
            // The four corners of a fold do not lie in one plane.
            for p in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
                w.flaeche(0.82, Tuch, c * if i % 2 == 0 { 1. } else { 0.86 }, &p);
            }
        }
        w.rund(0.84, Tuch, schnur, loch(i, 0.2, 0.03), loch(i + 1, 0.2, 0.03), 0.018);
    }
    // Behind it is open, for he takes his goods out there. The two halves are tied to the last hoop.
    for s in [-1., 1.] {
        let saum = |h: f32, j: usize| {
            // Drawn in where it is tied, wide above and below.
            let eng = 1. - 0.66 * (-((h - 0.42) / 0.26f32).powi(2)).exp();
            let oben = (1. - (h / 0.93).powi(2)).max(0.).sqrt();
            let aussen = x * 1.12 * if h > 0. { oben } else { 1. };
            let breit = (0.34 * eng).min(aussen * 0.9);
            m + V(s * (aussen - breit * j as f32 / 4.), RAND + h, -t - 0.03 - if j % 2 == 0 { 0. } else { 0.055 * eng + 0.01 })
        };
        // The hem ends above the tailboard, so the wind can take it either way.
        w.lose(m.1 + RAND + 0.36, |w| {
            for i in 0..7 {
                let (u, o) = (0.02 + 0.11 * i as f32, 0.02 + 0.11 * (i + 1) as f32);
                for j in 0..4 {
                    let p = [saum(u, j), saum(u, j + 1), saum(o, j + 1), saum(o, j)];
                    w.flaeche(0.8, Tuch, a, &p);
                    w.flaeche(0.8, Tuch, a * 0.6, &[p[3], p[2], p[1], p[0]]);
                }
            }
        });
        let k = saum(0.42, 2);
        w.rund(0.83, Tuch, schnur, k - Y * 0.016, k + Y * 0.016, 0.062);
    }
}
/// Where the ring of the lantern hangs on a wagon behind an ox.
pub const LATERNENARM: [f32; 3] = [0.77, 1.75, 0.46];
/// `sorte` is the trader, for his cover.
pub fn wagen(w: &mut Werk, mut bau: Option<&mut Bau>, art: Zier, sorte: u64) {
    let hand = art == Handkarren;
    let r = if hand { 0.389 } else { 0.562 };
    let x = if hand { 0.411 } else { 0.689 };
    let t = if hand { 0.549 } else { 1.079 };
    let z = if hand { -0.725 } else { -0.851 };
    let m = V(0., r + 0.156, z);
    for j in if hand { &[0.][..] } else { &[-0.585, 0.585] } {
        let p = V(0., r, z + j);
        w.rund(0.18, Balken, EICHE, p - X * (x + 0.234), p + X * (x + 0.234), if hand { 0.05 } else { 0.07 });
        // Each wheel turns for itself: in a bend the outer one has further to go.
        for s in [-1., 1.] {
            let (o, rad) = (p + X * ((x + 0.162) * s), |w: &mut Werk| w.lokal(X * 0., -Z, |w| gewerbe::wagenrad(w, X * 0., r, 0.18)));
            if let Some(b) = bau.as_deref_mut() {
                w.dreh(b, o, X, rad);
            } else {
                w.lokal(o, X, rad);
            }
        }
        if w.nah {
            w.block(0.27, Balken, EICHE, p + Y * 0.082, V(2. * x, 0.117, 0.136));
        }
    }
    w.block(0.351, Brett, HOLZ, m, V(x * 2., 0.142, t * 2.));
    for s in [-1., 1.] {
        let p = m + X * (x * s);
        if !w.nah {
            for r in [-1., 1.] {
                w.tafel(0.54, Brett, HOLZ, p + Y * 0.391, Z * t, Y * (0.353 * r));
                if !hand || s > 0. {
                    w.tafel(0.58, Brett, HOLZ, m + Y * 0.391 + Z * (s * t), X * x, Y * (0.353 * r));
                }
            }
        } else {
            for j in [-1., 1.] {
                let q = p + Y * 0.563 + Z * (j * (t - 0.058));
                w.rund(0.71, Eisen, METALL, q - X * 0.058, q + X * 0.058, 0.043);
            }
            w.brett(0.374, EICHE, p - Z * t, p + Z * t, 0.092);
            for j in [-1., 1.] {
                let a = p + Z * ((t - 0.058) * j);
                w.pfahl(0.426, a, 0.823, 0.079);
            }
            // The hand cart is open in front, below the rail: tipped up it empties itself.
            let (y, h) = if hand && s < 0. { (0.647, 0.081) } else { (0.371, 0.633) };
            w.block(0.58, Brett, HOLZ, m + Y * y + Z * (s * t), V(x * 2., h, 0.082));
            let n = 4;
            for j in 0..n {
                // Laid along the cart, or their grain stands upright.
                let q = p + Y * (0.067 + 0.653 * (j as f32 + 0.5) / n as f32);
                w.balken(0.54, Brett, HOLZ * (1. - 0.067 * j as f32), q - Z * t, q + Z * t, 0.62 / n as f32, 0.074);
            }
        }
        if hand {
            // The shafts close in to the width of the hands.
            w.brett(0.431, EICHE, m + V(x * s, 0., t - 0.094), V(0.3 * s, 0.746, 0.87), 0.058);
            w.pfahl(0.418, V(x * s, 0., z + t - 0.144), r + 0.117, 0.075);
        }
    }
    if !hand {
        // The pole ends behind the hoofs of the ox, with the bar the ropes of its yoke are tied to.
        let kopf = V(0., 0.575, 0.985);
        w.brett(0.427, EICHE, m + Z * (t - 0.183), kopf + Z * 0.03, 0.118);
        w.rund(0.5, Balken, HOLZ, kopf + V(-0.45, 0.075, 0.), kopf + V(0.45, 0.075, 0.), 0.052);
        if w.nah {
            w.rund(0.3, Eisen, METALL, kopf - Y * 0.09, kopf + Y * 0.135, 0.038);
            // An arm for the lantern, see LATERNENARM.
            let arm = V(LATERNENARM[0], LATERNENARM[1], LATERNENARM[2]);
            w.brett(0.72, EICHE, V(arm.0, m.1 + 0.3, z + t - 0.058), V(arm.0, arm.1 + 0.14, z + t - 0.058), 0.06);
            w.brett(0.74, EICHE, V(arm.0, arm.1 + 0.07, z + t - 0.09), arm + Y * 0.07 + Z * 0.05, 0.045);
            w.rund(0.76, Eisen, METALL, arm + Y * 0.05, arm - Y * 0.01, 0.014);
            for s in [-1., 1.] {
                w.rund(0.55, Eisen, METALL, kopf + V(0.385 * s, 0.075, 0.), kopf + V(0.425 * s, 0.075, 0.), 0.066);
            }
        }
    }
    if art != Haendlerwagen {
        return;
    }
    if w.nah {
        let punkt = |i: i32| {
            let a = PI * i as f32 / 16.;
            m + V(x * 1.096 * a.cos(), 0.717 + 0.908 * a.sin(), 0.)
        };
        for j in -2..=2 {
            for i in 0..16 {
                let p = Z * (t * j as f32 * 0.5);
                w.brett(0.681, EICHE, punkt(i) + p, punkt(i + 1) + p, 0.05);
            }
        }
        // What one needs on the road: a keg of water in front, and a bucket for the ox below the bed.
        let fass = m + V(-0.32, 0.24, t + 0.17);
        w.rund(0.87, Brett, HOLZ * 0.9, fass - X * 0.2, fass + X * 0.2, 0.125);
        for s in [-1., 1.] {
            w.rund(0.88, Eisen, METALL, fass + X * (0.13 * s - 0.018), fass + X * (0.13 * s + 0.018), 0.132);
            w.block(0.86, Brett, EICHE, fass + V(0.13 * s, -0.13, -0.05), V(0.05, 0.05, 0.28));
        }
        let eimer = m + V(0.2, -0.42, -t + 0.16);
        w.kranz(0.89, Brett, HOLZ * 1.1, eimer, &[(0., 0.), (0.1, 0.), (0.135, 0.24), (0.115, 0.24), (0.09, 0.05), (0., 0.05)], 10);
        for s in [-1., 1.] {
            w.rund(0.89, Eisen, METALL, eimer + V(0.12 * s, 0.22, 0.), m + V(0.2, -0.07, -t + 0.16), 0.014);
        }
    }
    plane(w, m, x, t, sorte);
}
/// The village chapel: rubble foot, plaster with dressed corners, arched windows, slate, and a bell in a turret on the ridge.
fn kapelle(w: &mut Werk, bau: &mut Bau) {
    let (b, t, h, k) = (2.8, 4.05, 2.95, 1.3);
    let stein = STEIN * 1.42;
    // Deep enough to reach the ground on the side where it falls away.
    w.block(0.09, Bruchstein, STEIN * 0.92, Y * -0.6, V(b + 0.1, 2.24, t + 0.1));
    w.block(0.152, Bruchstein, STEIN * 1.25, Y * 0.55, V(b + 0.16, 0.09, t + 0.16));
    haus::ecksteine(w, b, t, h - 0.05);
    for j in 0..2 {
        let j = j as f32;
        w.block(0.16, Bruchstein, stein * (0.95 + 0.06 * j), V(0., 0.05 + 0.13 * j - 0.8, t / 2. + 0.42 - 0.2 * j), V(1.7 - 0.3 * j, 1.6 + 0.02 * j, 0.42));
    }
    for (i, u) in [X, -Z, -X, Z].into_iter().enumerate() {
        let (l, d) = if i % 2 == 0 { (b, t) } else { (t, b) };
        w.lokal(u.kreuz(Y) * (d * 0.5), u, |w| {
            // Every wall for itself, so that the plaster runs the same way on all of them.
            w.flaeche(0.3, Putz, KALK, &[V(-l / 2., 0.5, 0.), V(l / 2., 0.5, 0.), V(l / 2., h, 0.), V(-l / 2., h, 0.)]);
            if i % 2 == 1 {
                for x in [-1.05, 1.05] {
                    fachwerk::rundfenster(w, V(x, 1.2, 0.), 0.27, 0.95, stein, true);
                }
                // A buttress with a sloping cap between the windows.
                w.block(0.28, Bruchstein, STEIN * 1.15, V(0., 0.95, 0.09), V(0.42, 2.1, 0.32));
                w.balken(0.31, Bruchstein, stein, V(0., 1.94, 0.3), V(0., 2.5, 0.), 0.1, 0.5);
                return;
            }
            w.flaeche(0.395, Putz, KALK, &[V(-l / 2., h, 0.), V(l / 2., h, 0.), V(0., h + l * k / 2., 0.)]);
            // Tie, king post and struts stand in the plaster of the gable as on every house in the lane.
            w.block(0.41, Balken, EICHE, V(0., h, 0.02), V(l - 0.1, 0.17, 0.14));
            for r in [-1., 1.] {
                w.balken(0.42, Balken, EICHE, V(r * 0.95, h + 0.05, 0.02), V(r * 0.36, h + 0.95, 0.02), 0.13, 0.1);
            }
            w.block(0.425, Balken, EICHE, V(0., h + 0.95, 0.02), V(l * 0.42, 0.13, 0.12));
            if i == 0 {
                burg::bogen(w, Y * 0.17, 0.5, 1.5, true);
                fachwerk::rundfenster(w, Y * (h + 0.24), 0.17, 0.26, stein, true);
            } else {
                fachwerk::rundfenster(w, Y * 1.1, 0.36, 1.05, stein, true);
            }
        });
    }
    // Here and there the wall shows where the plaster has come off.
    if w.nah {
        for (u, x, y) in [(X, 1.02, 0.95), (X, 0.93, 1.16), (-X, -0.72, 0.9), (Z, 1.62, 0.92), (Z, 0.62, 2.55), (Z, 0.45, 2.4), (-Z, -1.6, 0.95), (-Z, -0.55, 2.6)] {
            let d = if u.0 == 0. { b } else { t };
            w.lokal(u.kreuz(Y) * (d * 0.5), u, |w| {
                for (dx, dy, br) in [(0., 0., 0.34), (0.3, 0.03, 0.24), (0.1, 0.2, 0.28)] {
                    let c = turm::steinton(w) * 0.8;
                    turm::quader(w, 0.43, c, V(x + dx, y + dy, 0.), br, 0.18, 0.02);
                }
            });
        }
    }
    let form = dach::Dach::neu(b, t, h, k).weit(0.34, 0.36);
    form.decke(w, Schindel, SCHIEFER);
    // The turret rides on the ridge over the door: a boarded box, four posts, a bell between them, a steep hood.
    let p = V(0., form.first() - 0.5, t * 0.5 - 0.75);
    let r = 0.36;
    w.block(0.9, Brett, HOLZ * 0.75, p + Y * 0.4, V(2. * r + 0.1, 0.95, 2. * r + 0.1));
    w.block(0.905, Balken, EICHE, p + Y * 0.9, V(2. * r + 0.24, 0.09, 2. * r + 0.24));
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            w.pfahl(0.91, p + V(x * r, 0.92, z * r), 0.82, 0.1);
        }
        w.block(0.915, Balken, EICHE, p + V(0., 1.7, x * r), V(2. * r + 0.14, 0.1, 0.1));
        w.block(0.915, Balken, EICHE, p + V(x * r, 1.7, 0.), V(0.1, 0.1, 2. * r + 0.14));
    }
    w.block(0.916, Balken, EICHE, p + Y * 1.66, V(2. * r, 0.08, 0.08));
    turm::bronze(w, 0.93, p + Y * 1.14, 0.21);
    turm::kegel(w, p + Y * 1.74, 0.66, 1.35, Schindel, SCHIEFER);
    let s = p + Y * 3.1;
    w.brett(0.996, turm::GOLD, s - Y * 0.1, s + Y * 0.62, 0.055);
    w.block(1., Eisen, turm::GOLD, s + Y * 0.4, V(0.34, 0.055, 0.055));
    dorf::lampe(w, bau, V(-0.86, 2.05, t / 2. + 0.16));
}

fn huette(w: &mut Werk, bau: &mut Bau, art: Zier) {
    let [b, t] = bau.mass;
    let h = if art == Huehnerstall { 1.697 } else { 0.874 };
    let y = if art == Huehnerstall { 0.581 } else { 0. };
    let (s, c) = (Brett, HOLZ);
    for r in [-1., 1.] {
        for j in [-1., 1.] {
            w.pfahl(0.248, V(r * (b / 2. - 0.077), -0.162, j * (t / 2. - 0.077)), h + 0.161, 0.115);
        }
        w.block(0.64, s, c, V(r * (b / 2. - 0.051), (h + y) / 2., 0.), V(0.097, h - y, t - 0.11));
    }
    w.block(if y > 0. { 0.289 } else { 0.19 }, if y > 0. { Brett } else { Bruchstein }, if y > 0. { EICHE } else { STEIN }, V(0., y, 0.), V(b, 0.185, t));
    w.block(0.64, s, c, V(0., (h + y) / 2., -t / 2.), V(b, h - y, 0.084));
    if w.nah {
        for r in [-1., 1.] {
            let x = (b / 2. - 0.044) * r;
            for j in 0..13 {
                let a = V(x, y + 0.036, t * (j as f32 / 13. - 0.465));
                w.balken(0.662, Brett, HOLZ * (0.77 + 0.147 * (j as f32 * 3.71).sin()), a, a + Y * (h - y - 0.063), 0.122, t / 13.4);
            }
            w.brett(0.371, EICHE, V(x, h, -t / 2.), V(x, h, t / 2.), 0.141);
            w.brett(0.379, EICHE, V(x, y, -t / 2.), V(x, y, t / 2.), 0.139);
            w.block(0.378, Balken, EICHE, V(0., h, r * t / 2.), V(b, 0.107, 0.132));
            w.brett(0.477, EICHE, V(x, h, t / 2.), V(0., h + b * 0.413, t / 2.), 0.102);
        }
        for j in 0..9 {
            w.block(0.718, Brett, HOLZ, V((j as f32 - 4.) * b / 9., y + 0.103, 0.), V(b / 9.3, 0.041, t));
        }
    }
    if !w.nah {
        for r in [-1., 1.] {
            let a = V(r * (b / 2. - 0.077), h, t / 2. - 0.077);
            let d = V(0., h + b * 0.413, t / 2. - 0.077) - a;
            w.tafel(0.477, Balken, EICHE, a + d * 0.5, d * 0.5, -Y * (r * 0.067));
        }
    }
    let br = 0.246;
    let sturz = y + 0.627;
    for r in [-1., 1.] {
        let p = V(0., 0., r * t / 2.);
        w.flaeche(0.664, s, c, &[p + V(-r * b / 2., h, 0.), p + V(r * b / 2., h, 0.), p + Y * (h + b * 0.413)]);
        w.block(0.649, s, c, V(r * (br + b / 2.) * 0.5, (h + y) / 2., t / 2.), V(b / 2. - br, h - y, 0.123));
    }
    w.block(0.664, s, c, V(0., (h + sturz) / 2., t / 2.), V(br * 2., h - sturz, 0.123));
    dach::dach(w, b, t, h, 0.826, Ziegel, ROT);
    // Behind the hole it is dark, darker the deeper one looks. Without this the walls of the inside shone like the outside.
    let (m, tief) = (V(0., (sturz + y) / 2. + 0.05, t / 2. - 0.06), 0.45);
    let (halb, nacht) = ((sturz - y) / 2. - 0.05, HOLZ * 0.045);
    w.tafel(0.65, Brett, nacht, m - Z * tief, X * br, Y * halb);
    for r in [-1., 1.] {
        w.tafel(0.65, Brett, nacht * 3., m + X * (r * br) - Z * (tief / 2.), Z * (tief / 2. * r), Y * halb);
    }
    w.tafel(0.65, Brett, nacht * 2., m + Y * halb - Z * (tief / 2.), X * br, Z * (tief / 2.));
    if w.nah {
        for r in [-1., 1.] {
            w.brett(0.67, EICHE, V(r * b / 2., y, t / 2. + 0.03), V(r * b / 2., h, t / 2. + 0.03), 0.12);
        }
    }
    if art == Huehnerstall {
        // The slide that shuts the hole against the marten, pulled up between its rails, and a hatch to the nests.
        let (vor, hoch) = (t / 2. + 0.075, sturz - y);
        w.block(0.93, Brett, HOLZ * 0.7, V(0., sturz + hoch * 0.42, vor), V(br * 2. + 0.05, hoch * 0.84, 0.035));
        if w.nah {
            for r in [-1., 1.] {
                w.block(0.92, Balken, EICHE, V(r * (br + 0.045), y + hoch * 0.96, vor + 0.005), V(0.07, hoch * 1.9, 0.07));
            }
            w.block(0.94, Balken, EICHE, V(0., sturz + hoch * 0.7, vor + 0.03), V(0.2, 0.05, 0.04));
            for r in [-1., 1.] {
                w.block(0.94, Brett, HOLZ * 0.75, V(r * (b / 2. + 0.05), y + 0.55, 0.), V(0.05, 0.42, 0.9));
                for j in [-0.3, 0.3] {
                    w.block(0.95, Eisen, METALL * 2.2, V(r * (b / 2. + 0.08), y + 0.68, j), V(0.02, 0.14, 0.05));
                }
            }
        }
        let p = V(0., y + 0.083, t / 2.);
        w.balken(0.927, Brett, HOLZ, p, V(0., 0.021, t / 2. + 1.228), 0.059, 0.508);
        if w.nah {
            for j in 1..=6 {
                w.block(0.964, Balken, EICHE, p + V(0., -0.093 * j as f32, 0.177 * j as f32), V(0.516, 0.082, 0.047));
            }
        }
    }
}

/// Oak on two trestles, a book and an inkpot, and the rim that keeps thalers from rolling off.
fn zahltisch(w: &mut Werk) {
    for r in [-1., 1.] {
        for j in [-1., 1.] {
            w.brett(0.2, EICHE, V(r * 0.52, 0., j * 0.33), V(r * 0.6, 0.72, j * 0.2), 0.075);
        }
        w.block(0.3, Balken, EICHE, V(r * 0.57, 0.38, 0.), V(0.06, 0.07, 0.56));
        w.block(0.4, Balken, EICHE, V(r * 0.6, 0.715, 0.), V(0.09, 0.07, 0.72));
    }
    if !w.nah {
        w.block(0.7, Brett, HOLZ, Y * 0.775, V(1.6, 0.05, 0.78));
        return;
    }
    w.block(0.34, Balken, EICHE, Y * 0.38, V(1.2, 0.07, 0.05));
    for i in 0..4 {
        let c = HOLZ * w.los.zw(0.85, 1.2);
        let l = 1.6 + w.los.zw(-0.03, 0.03);
        w.block(0.5 + 0.08 * i as f32, Brett, c, V(0., 0.775, (i as f32 - 1.5) * 0.193), V(l, 0.05, 0.186));
    }
    for r in [-1., 1.] {
        w.block(0.86, Balken, EICHE, V(r * 0.8, 0.805, 0.), V(0.035, 0.05, 0.78));
    }
    // The book lies open, and every guard has his line.
    for r in [-1., 1.] {
        w.block(0.94, Tuch, LEINEN * 1.5, V(-0.5 + r * 0.085, 0.812, -0.02), V(0.16, 0.022, 0.24));
        for i in 0..5 {
            w.block(0.95, Erde, METALL * 2., V(-0.5 + r * 0.085, 0.8245, -0.1 + i as f32 * 0.04), V(0.11, 0.003, 0.006));
        }
    }
    w.block(0.93, Tuch, V(0.32, 0.1, 0.06), V(-0.5, 0.804, -0.02), V(0.36, 0.012, 0.27));
    w.kranz(0.96, Eisen, METALL * 1.6, V(-0.26, 0.8, -0.16), &[(0.035, 0.), (0.04, 0.03), (0.02, 0.055), (0.022, 0.065)], 8);
    w.rund(1., Pflanze, V(2., 1.9, 1.7), V(-0.26, 0.85, -0.16), V(-0.16, 1.06, -0.2), 0.008);
}
/// Iron on oak, the lid up, and at the bottom of it what is left.
fn zahltruhe(w: &mut Werk, y: f32) {
    let (b, t, h) = (0.56, 0.36, 0.26);
    let m = |x: f32, hoch: f32, z: f32| V(x, y + hoch, z);
    let wand = 0.035;
    w.block(0.2, Brett, EICHE * 1.3, m(0., 0.02, 0.), V(b, 0.04, t));
    for r in [-1., 1.] {
        w.block(0.4, Brett, HOLZ, m(0., h / 2., r * (t - wand) / 2.), V(b, h, wand));
        w.block(0.45, Brett, HOLZ, m(r * (b - wand) / 2., h / 2., 0.), V(wand, h, t - 2. * wand));
    }
    // Lid, open towards the castle.
    w.block(0.6, Brett, HOLZ * 0.9, m(0., h + 0.16, -t / 2. - 0.05), V(b, 0.32, wand));
    w.block(0.7, Eisen, GOLD, m(0., h * 0.62, 0.), V(b - 0.09, 0.03, t - 0.09));
    if !w.nah {
        return;
    }
    for r in [-1., 1.] {
        w.block(0.8, Eisen, METALL * 1.4, m(r * 0.18, h / 2., t / 2. + 0.004), V(0.04, h, 0.012));
        w.block(0.82, Eisen, METALL * 1.4, m(r * 0.18, h + 0.16, -t / 2. - 0.03), V(0.04, 0.32, 0.012));
        w.block(0.84, Eisen, METALL * 1.4, m(r * (b / 2. + 0.004), h / 2., 0.), V(0.012, 0.045, t));
    }
    w.block(0.86, Eisen, METALL * 2., m(0., h * 0.72, t / 2. + 0.01), V(0.09, 0.1, 0.02));
    for i in 0..26 {
        let p = m(w.los.zw(-0.21, 0.21), h * 0.66 + 0.012 * (i % 3) as f32, w.los.zw(-0.11, 0.11));
        let c = GOLD * w.los.zw(0.9, 1.25);
        w.kranz(1., Eisen, c, p, &[(0.026, 0.), (0.026, 0.008), (0., 0.009)], 7);
    }
    // One pile is counted already.
    if y > 0. {
        for i in 0..3 {
            let n = 3 + 2 * i;
            w.kranz(1., Eisen, GOLD * 1.1, V(0.13 - 0.08 * i as f32, y, 0.26), &[(0.027, 0.), (0.027, 0.009 * n as f32), (0., 0.009 * n as f32 + 0.001)], 8);
        }
    }
}
/// Rockers and floor, then the sides, then the hood, and last what makes it warm.
fn wiege(w: &mut Werk) {
    let (lang, tief) = (0.78, 0.4);
    let n = if w.nah { 8 } else { 3 };
    for r in [-1., 1.] {
        let x = r * 0.27;
        // Part of a wide circle, turned up at both ends.
        let bogen = |i: usize| {
            let a = (i as f32 / n as f32 - 0.5) * 1.5;
            V(x, 0.42 - 0.4 * a.cos(), 0.4 * a.sin())
        };
        for i in 0..n {
            w.balken(0.05, Balken, EICHE * 1.1, bogen(i), bogen(i + 1), 0.05, 0.045);
        }
        w.block(0.1, Balken, EICHE, V(x, 0.085, 0.), V(0.045, 0.06, 0.34));
    }
    w.block(0.2, Brett, EICHE * 1.35, Y * 0.125, V(lang, 0.025, tief - 0.08));
    // The sides lean outwards.
    for (r, f) in [(1., 0.3), (-1., 0.4)] {
        for k in 0..2 {
            let y = 0.18 + 0.1 * k as f32;
            let z = r * (tief / 2. - 0.035 + 0.16 * (y - 0.13));
            let hoch = (Y + Z * (r * 0.16)).eins();
            w.kasten(f + 0.04 * k as f32, Brett, HOLZ * [1.25, 1.1][k], V(0., y, z), X * (lang / 2.), hoch * 0.049, hoch.kreuz(X) * 0.011);
        }
    }
    let x = lang / 2.;
    w.block(0.5, Brett, HOLZ * 1.2, V(x, 0.23, 0.), V(0.024, 0.2, tief - 0.02));
    w.block(0.55, Brett, HOLZ * 1.2, V(-x, 0.29, 0.), V(0.024, 0.32, tief));
    // Hood over the head end.
    let m = if w.nah { 6 } else { 3 };
    let dach = |i: usize| {
        let a = PI * i as f32 / m as f32;
        V(0., 0.34 + 0.21 * a.sin(), 0.215 * a.cos())
    };
    for i in 0..m {
        let (a, b) = (dach(i), dach(i + 1));
        let (mitte, quer) = ((a + b) * 0.5, b - a);
        w.kasten(0.6 + 0.02 * i as f32, Brett, HOLZ * [1.3, 1.12][i % 2], mitte + X * (0.13 - x), X * 0.14, quer * 0.52, X.kreuz(quer.eins()) * 0.01);
        w.platte(0.72, Brett, HOLZ * 1.05, [V(-x, 0.33, 0.), a + X * (-x), b + X * (-x)]);
        w.platte(0.72, Brett, HOLZ * 0.8, [V(-x + 0.002, 0.33, 0.), b + X * (0.002 - x), a + X * (0.002 - x)]);
    }
    if !w.nah {
        w.block(0.9, Tuch, OXID, V(0.1, 0.27, 0.), V(0.5, 0.08, 0.34));
        return;
    }
    // Straw sack, pillow, and a blanket made from two old skirts.
    w.block(0.85, Tuch, LEINEN * 0.9, V(0., 0.19, 0.), V(lang - 0.05, 0.09, tief - 0.13));
    w.kasten(0.9, Tuch, LEINEN * 1.1, V(-0.24, 0.255, 0.), (X + Y * 0.25) * 0.09, Y * 0.03, Z * 0.13);
    let farben = [OXID, turm::BLAUHOLZ * 1.2, LEINEN];
    for i in 0..4 {
        for j in 0..3 {
            let g = |i: usize, j: usize| {
                let (u, v) = (i as f32 / 4., j as f32 / 3. - 0.5);
                V(-0.12 + 0.48 * u, 0.29 - 0.05 * (2. * v).powi(2) + 0.012 * (7. * u).sin(), 0.33 * v)
            };
            w.platte(0.95, Tuch, farben[(i + 2 * j) % 3], [g(i, j), g(i, j + 1), g(i + 1, j + 1), g(i + 1, j)]);
        }
    }
    // He could not leave it at that.
    w.lokal(V(x + 0.014, 0.25, 0.), Z * -1., |w| {
        for r in [-1., 1.] {
            w.platte(
                1.,
                Tuch,
                OXID,
                if r > 0. {
                    [V(0., -0.05, 0.), V(0.05, 0.01, 0.), V(0.028, 0.04, 0.), V(0., 0.02, 0.)]
                } else {
                    [V(0., -0.05, 0.), V(0., 0.02, 0.), V(-0.028, 0.04, 0.), V(-0.05, 0.01, 0.)]
                },
            );
        }
    });
}
/// A small one in a cloth, seen from the middle of the chest that carries it. The face looks back the way they came.
fn wickelkind(w: &mut Werk, saat: u64) {
    let tuch = [OXID * 1.1, turm::BLAUHOLZ * 1.3, V(1.5, 0.75, 0.16), V(0.35, 0.5, 0.2)][saat as usize % 4];
    let n = if w.nah { 12 } else { 6 };
    let m = V(0., -0.08, -0.2);
    // The seat of the cloth, with folds that run together at the shoulders.
    w.kranz(1., Tuch, tuch, m, &[(0., -0.17), (0.075, -0.155), (0.12, -0.09), (0.13, -0.01), (0.115, 0.07), (0.085, 0.125), (0.05, 0.135)], n);
    // Around the one who carries: over one shoulder, under the other arm.
    let k = if w.nah { 14 } else { 7 };
    let gurt = |i: usize| {
        let a = 2. * PI * i as f32 / k as f32;
        V(0.235 * a.sin(), 0.035 + 0.15 * a.sin(), 0.175 * a.cos() - 0.015)
    };
    for i in 0..k {
        w.balken(1., Tuch, tuch * [1., 0.88][i % 2], gurt(i), gurt(i + 1), 0.06, 0.018);
    }
    let kopf = m + Y * 0.19;
    let r = 0.078;
    let kugel: Vec<_> = (0..=6).map(|i| (-PI / 2. + PI * i as f32 / 6., i)).map(|(a, i)| (if i % 6 == 0 { 0. } else { r * a.cos() }, r * a.sin())).collect();
    w.kranz(1., Tuch, V(2.35, 1.42, 0.98), kopf, &kugel, n);
    // A bonnet that is a size too large.
    w.kranz(1., Tuch, LEINEN * 1.05, kopf + V(0., 0.012, 0.014), &[(r * 1.12, -0.02), (r * 1.1, 0.025), (r * 0.8, 0.062), (r * 0.35, 0.082), (0., 0.086)], n);
    if w.nah {
        w.kranz(1., Tuch, tuch * 0.9, kopf + V(0., -0.012, 0.012), &[(r * 1.13, 0.), (r * 1.17, 0.008), (r * 1.13, 0.016)], n);
        for s in [-1., 1.] {
            w.kasten(1., Eisen, V(0.05, 0.035, 0.03), kopf + V(s * 0.028, -0.018, -0.071), X * 0.008, Y * 0.01, Z * 0.006);
            w.kasten(1., Tuch, V(2.3, 0.95, 0.65), kopf + V(s * 0.044, -0.04, -0.056), X * 0.012, Y * 0.009, Z * 0.006);
        }
        w.kasten(1., Tuch, V(2.4, 1.2, 0.8), kopf + V(0., -0.034, -0.076), X * 0.009, Y * 0.008, Z * 0.008);
        w.kasten(1., Tuch, V(1.3, 0.35, 0.28), kopf + V(0., -0.053, -0.068), X * 0.013, Y * 0.0035, Z * 0.005);
        // One fist has found its way out.
        w.kranz(1., Tuch, V(2.35, 1.42, 0.98), m + V(0.085, 0.1, -0.075), &[(0., -0.022), (0.02, -0.01), (0.02, 0.01), (0., 0.022)], 6);
    }
}
/// Neck stretched out, feet tucked in.
fn gans(w: &mut Werk) {
    let ring = |z: f32, y: f32, b: f32, h: f32| [V(b, y, z), V(0., y + h, z), V(-b, y, z), V(0., y - h, z)];
    let (grau, hell, dunkel) = (V(1.9, 1.75, 1.5), V(2.6, 2.5, 2.2), V(0.12, 0.1, 0.09));
    w.zug(1., Tuch, hell, &[ring(-0.44, 0.03, 0.05, 0.03), ring(-0.27, 0.01, 0.1, 0.1)], false);
    w.zug(1., Tuch, grau, &[ring(-0.27, 0.01, 0.1, 0.1), ring(-0.08, 0., 0.15, 0.15), ring(0.14, 0., 0.14, 0.14), ring(0.3, 0.02, 0.07, 0.08)], false);
    w.zug(
        1.,
        Tuch,
        dunkel,
        &[ring(0.29, 0.02, 0.06, 0.065), ring(0.46, 0.035, 0.04, 0.045), ring(0.68, 0.05, 0.038, 0.04), ring(0.75, 0.06, 0.052, 0.055), ring(0.83, 0.055, 0.035, 0.035)],
        false,
    );
    w.zug(1., Tuch, V(1.7, 0.7, 0.12), &[ring(0.82, 0.05, 0.026, 0.022), ring(0.92, 0.04, 0.012, 0.008)], false);
    // The tail is a fan.
    w.zug(1., Tuch, dunkel, &[ring(-0.6, 0.035, 0.12, 0.006), ring(-0.4, 0.03, 0.045, 0.012)], false);
}
fn gansfluegel(w: &mut Werk) {
    let ring = |x: f32, vorn: f32, hinten: f32, d: f32, y: f32| [V(x, y, vorn), V(x, y + d, (vorn + hinten) / 2.), V(x, y, hinten), V(x, y - d, (vorn + hinten) / 2.)];
    w.zug(1., Tuch, V(1.75, 1.62, 1.4), &[ring(0., 0.13, -0.2, 0.022, 0.), ring(0.45, 0.17, -0.17, 0.014, 0.03)], false);
    // The hand of it is black.
    w.zug(1., Tuch, V(0.13, 0.11, 0.1), &[ring(0.45, 0.17, -0.17, 0.013, 0.03), ring(0.82, 0.06, -0.17, 0.008, 0.015), ring(1.02, -0.08, -0.16, 0.003, -0.01)], false);
}
/// Tiles and a stone or two that used to be further up.
fn scherben(w: &mut Werk) {
    let n = if w.nah { 26 } else { 5 };
    for i in 0..n {
        let (a, r) = (w.los.zw(0., 6.28), w.los.zw(0., 1.).sqrt());
        let p = V(a.cos() * r * 0.88, 0., a.sin() * r * 0.58);
        let g = w.los.zw(0.09, 0.17) * if w.nah { 1. } else { 1.7 };
        let achse = kreis(w.los.zw(0., 6.28));
        let kipp = w.los.zw(-0.35, 0.35);
        let (x, z) = (achse + Y * kipp, achse.kreuz(Y));
        let hoch = 0.03 + (1. - r) * 0.1 + g * kipp.abs();
        let (c, tief) = (DACHROT * w.los.zw(0.7, 1.15), g * w.los.zw(0.5, 0.8));
        w.kasten((0.2 + 0.03 * i as f32).min(1.), Erde, c, p + Y * hoch, x * g, Y * 0.014, z * tief);
    }
    for (p, g) in [(V(-0.42, 0.1, 0.12), 0.17), (V(0.5, 0.07, -0.2), 0.12), (V(0.16, 0.06, 0.4), 0.1)] {
        let achse = kreis(w.los.zw(0., 6.28));
        w.kasten(1., Bruchstein, STEIN * 1.2, p, achse * g, Y * (g * 0.62), achse.kreuz(Y) * (g * 0.8));
    }
}
pub fn kiste(w: &mut Werk, start: f32) {
    let zeit = |f: f32| start + (1. - start) * f;
    w.block(zeit(0.274), Brett, HOLZ, Y * 0.319, V(0.834, 0.634, 0.627));
    if w.nah {
        for r in [-1., 1.] {
            for j in [-1., 1.] {
                w.pfahl(zeit(0.416), V(r * 0.418, 0., j * 0.312), 0.643, 0.087);
                w.block(zeit(0.453), Balken, EICHE, V(0., 0.317 + r * 0.264, j * 0.314), V(0.913, 0.091, 0.064));
                w.block(zeit(0.872), Eisen, METALL, V(r * 0.251, 0.331, j * 0.331), V(0.039, 0.669, 0.024));
            }
            w.block(zeit(0.863), Eisen, METALL, V(r * 0.251, 0.674, 0.), V(0.039, 0.019, 0.692));
        }
    }
    w.block(zeit(0.757), Brett, HOLZ, Y * 0.646, V(0.899, 0.041, 0.667));
}
