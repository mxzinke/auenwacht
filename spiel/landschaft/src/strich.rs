//! The face of each countryside in a wide land: how the ground is coloured, what flowers there and where the rock comes through.
//! The valleys of older games are of one kind each and know nothing of it, see `talton` in boden.rs.
use crate::karte::Gegend;
use godot::classes::{Image, ImageTexture, RenderingServer, image::Format};
use godot::prelude::*;
use regeln::{Land, land::rauschen, orte::Landstrich, orte::ZELLE};

/// Shares from 0 to 1, if nothing else is said.
struct Gesicht {
    /// The tint of the grass, 1 is that of the village.
    ton: [f32; 3],
    /// Peat, brown pools and dark shores.
    moor: f32,
    /// Short dry grass the colour of straw.
    karg: f32,
    heide: f32,
    /// Last year's leaves and needles.
    laub: f32,
    /// So much more or less of flowers and tall grass than around the village.
    blume: f32,
    hoch: f32,
    /// Bare rock between the grass.
    fels: f32,
}
fn gesicht(s: Landstrich) -> Gesicht {
    let g = |ton, [moor, karg, heide, laub]: [f32; 4], [blume, hoch, fels]: [f32; 3]| Gesicht { ton, moor, karg, heide, laub, blume, hoch, fels };
    match s {
        Landstrich::Auwald => g([0.80, 0.97, 0.86], [0., 0., 0., 0.45], [0.5, 1.3, 0.]),
        Landstrich::Heide => g([1.10, 0.98, 0.92], [0.12, 0.45, 1., 0.], [0.15, 0.5, 0.]),
        Landstrich::Moor => g([0.96, 0.87, 0.76], [1., 0., 0., 0.], [0.2, 1.3, 0.]),
        Landstrich::Nadelwald => g([0.80, 0.92, 0.93], [0., 0., 0.12, 0.75], [0.25, 0.5, 0.]),
        Landstrich::Wacholder => g([1.16, 1.06, 0.84], [0., 0.85, 0.12, 0.], [0.9, 0.5, 0.12]),
        Landstrich::Flussaue => g([0.96, 1.14, 0.88], [0., 0., 0., 0.], [1.35, 1.7, 0.]),
        Landstrich::Hochalm => g([1.12, 1.22, 0.92], [0., 0.12, 0., 0.], [1.7, 0.15, 0.3]),
        Landstrich::Eichenhain => g([0.98, 1., 0.86], [0., 0., 0., 0.7], [0.6, 0.7, 0.]),
        Landstrich::Karst => g([1.14, 1.12, 1.], [0., 0.6, 0., 0.], [0.7, 0.3, 1.]),
        Landstrich::Rodung => g([1.; 3], [0.; 4], [1., 1., 0.]),
    }
}
/// How flowers and tall grass fare at a place compared to the village, and how much rock lies bare.
pub(crate) fn wuchs(land: &Land, p: [f32; 2]) -> [f32; 3] {
    let g = gesicht(land.landstrich(p));
    // Slabs with grass between them, never one floor of stone.
    let platte = 0.62 * rauschen(p[0] / 7., p[1] / 7., 8807) + 0.38 * rauschen(p[0] / 2.6, p[1] / 2.6, 8808);
    [g.blume, g.hoch, g.fels * ((platte - 0.50) * 7.).clamp(0., 1.)]
}
/// What the shaders know of it, see wiese.gdshaderinc: the tint and the peat, then straw, heather and leaves. A point for each cell.
pub(crate) struct Bilder([Gd<ImageTexture>; 2]);
impl Bilder {
    pub fn neu(land: &Land) -> Option<Self> {
        if Gegend::von(land) == Gegend::TAL {
            return None;
        }
        let m = land.zellen();
        debug_assert_eq!(m * ZELLE, land.n());
        let werte: Vec<[f32; 8]> = (0..m * m)
            .map(|z| {
                let g = gesicht(land.landstrich(land.zellort(z)));
                [g.ton[0] / 2., g.ton[1] / 2., g.ton[2] / 2., g.moor, g.karg, g.heide, g.laub, 0.]
            })
            .collect();
        // One countryside turns into the next within some twenty paces.
        let quer = |v: &[[f32; 8]], je: usize| -> Vec<[f32; 8]> {
            let hier = |k: usize| if je == 1 { k % m } else { k / m };
            (0..m * m)
                .map(|k| {
                    let vor = if hier(k) > 0 { v[k - je] } else { v[k] };
                    let nach = if hier(k) + 1 < m { v[k + je] } else { v[k] };
                    std::array::from_fn(|i| 0.25 * vor[i] + 0.5 * v[k][i] + 0.25 * nach[i])
                })
                .collect()
        };
        let weich = (0..2).fold(werte, |v, _| quer(&quer(&v, 1), m));
        let bild = |ab: usize| {
            let d: Vec<u8> = weich.iter().flat_map(|w| [0, 1, 2, 3].map(|i| (w[ab + i] * 255.).round() as u8)).collect();
            let b = Image::create_from_data(m as i32, m as i32, false, Format::RGBA8, &PackedByteArray::from(d));
            b.and_then(|b| ImageTexture::create_from_image(&b)).unwrap_or_default()
        };
        let s = Self([bild(0), bild(4)]);
        for (name, b) in ["strichton", "strichart"].into_iter().zip(&s.0) {
            RenderingServer::singleton().global_shader_parameter_set(name, &b.to_variant());
        }
        Some(s)
    }
}
/// The roads from before our time as wide as they are. The rules only tread their middle: field and how bare it is.
pub(crate) fn strassen(land: &Land) -> Vec<(usize, f32)> {
    let g = Gegend::von(land);
    let mut da = std::collections::BTreeMap::<usize, f32>::new();
    for s in &land.orte.strassen {
        for w in s.punkte.windows(2) {
            let r = s.breite / 2. + 0.25;
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let ganz = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
            let [von, bis] = [f32::min, f32::max].map(|wer| g.in_feldern([wer(w[0][0], w[1][0]), wer(w[0][1], w[1][1])]));
            let bis = bis.map(|v| (v + r).max(0.) as usize);
            for j in (von[1] - r).max(0.) as usize..=bis[1].min(g.n - 1) {
                for i in (von[0] - r).max(0.) as usize..=bis[0].min(g.n - 1) {
                    let f = j * g.n + i;
                    let o = g.ort(f);
                    let t = (((o[0] - w[0][0]) * d[0] + (o[1] - w[0][1]) * d[1]) / ganz).clamp(0., 1.);
                    let weit = regeln::abstand(o, [w[0][0] + d[0] * t, w[0][1] + d[1] * t]);
                    // Towards the village it loses itself in the grass: there our own feet decide.
                    let nah = regeln::abstand(o, regeln::hof::PLATZ);
                    let k = ((r - weit) / 0.8).clamp(0., 0.85) * ((nah - 24.) / 40.).clamp(0., 1.);
                    if k > 0. {
                        let alt = da.entry(f).or_default();
                        *alt = alt.max(k);
                    }
                }
            }
        }
    }
    da.into_iter().collect()
}
