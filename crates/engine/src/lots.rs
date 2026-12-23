//! Every place where a house could stand, the best one first. The lord sees
//! them on the ground before he sets a stake.
use crate::navigation::{Grid, Travel};
use crate::terrain::{Point, distance, square, stage};
use crate::town::{SiteState, can_place, suits};
use crate::{Game, Kind};
use serde::Serialize;
use std::collections::BTreeMap;

/// Metres of cart track on open meadow that a rich site is worth.
const DETOUR: u32 = 14 * 15;

#[derive(Serialize, Debug)]
pub struct Lot {
    pub at: Point,
    /// The work goes faster here, or as fast as it can.
    pub good: bool,
    /// The metal under a mine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vein: Option<usize>,
    /// The walk to the store, with a surcharge for poor ground.
    pub toil: u32,
}

#[derive(Serialize, Debug, Default)]
pub struct Survey {
    pub lots: Vec<Lot>,
    /// With no place left: what stands in the way most often.
    pub why: String,
}

pub fn survey(game: &Game, side: usize, kind: Kind, facing: Option<u8>) -> Survey {
    let g = game.ground();
    let Some(own) = game.towns.get(side) else {
        return Survey::default();
    };
    let grid = Grid::new(g, &game.towns, side, Travel::Supply);
    let doors: Vec<Point> = if g.large() {
        let built = own.buildings.iter().flatten().filter(|b| b.built());
        built.filter_map(SiteState::dock).collect()
    } else {
        vec![square(side)]
    };
    let walk = grid.flood(&doors);
    let turned = facing.map(|n| f32::from(n % 8) * std::f32::consts::FRAC_PI_4);
    let homes = |at: Point, r: f32, wanted: fn(Kind) -> bool| {
        let all = game.towns[side].buildings.iter().flatten();
        all.filter(|b| wanted(b.kind) && distance(b.at, at) < r)
            .count() as u32
    };
    let piers: Vec<Point> = game
        .towns
        .iter()
        .flat_map(|t| t.buildings.iter().flatten())
        .filter(|b| b.kind == Kind::Fisher)
        .map(|b| stage(b.at, b.bearing.unwrap_or_default()))
        .collect();
    let mut lots = vec![];
    let mut reasons = BTreeMap::<String, u32>::new();
    let look = |at: Point| -> Result<Lot, String> {
        game.check_post(at, kind.radius())?;
        can_place(&game.towns, side, g, at, Some(kind), turned)?;
        let bearing = match turned {
            Some(a) => a,
            None if kind == Kind::Fisher => g.shore(at).unwrap_or_default(),
            None => 0.,
        };
        let rich = suits(kind, at, g, bearing)?;
        let vein = if g.large() && kind == Kind::Mine {
            Some(g.vein(at).ok_or("Hier liegt kein Erz.")?)
        } else {
            None
        };
        // A gabled house is served from the lane before it, all others where they stand.
        let door = if kind == Kind::Gable {
            let (s, c) = bearing.sin_cos();
            [at[0] + s * 1.9, at[1] + c * 1.9]
        } else {
            at
        };
        let toil = g
            .area(door, 0.8)
            .map(|i| walk[i])
            .min()
            .filter(|&n| n != u32::MAX)
            .ok_or("Kein Weg zur Burg. Setzt ein Tor in die Mauer.")?;
        let (good, malus) = match kind {
            Kind::Fisher => {
                let share = g.catch(stage(at, bearing), &piers);
                (share >= 100, (100 - share) * DETOUR / 25)
            }
            // Two hunters in one wood share the same deer.
            Kind::Hunter => {
                let n = homes(at, 14., |k| k == Kind::Hunter);
                (n == 0, n * DETOUR)
            }
            Kind::Tannery => {
                let n = homes(at, 10., |k| k.beds() > 0);
                (n == 0, n * DETOUR / 2)
            }
            Kind::Mine if vein.is_some() => (true, 0),
            Kind::Woodcutter
            | Kind::Quarry
            | Kind::Mine
            | Kind::Farm
            | Kind::Hops
            | Kind::Sheepfold
            | Kind::Sawmill
            | Kind::Brewery
            | Kind::Vineyard => (rich, if rich { 0 } else { DETOUR }),
            _ => (true, 0),
        };
        Ok(Lot {
            at,
            good,
            vein,
            toil: toil + malus,
        })
    };
    for z in 0..g.h * 2 {
        for x in 0..g.w * 2 {
            let corner = g.point(0);
            let at = [
                corner[0].floor() + x as f32 * 0.5,
                corner[1].floor() + z as f32 * 0.5,
            ];
            // Far fields have no say in why nothing fits at home.
            if g.large()
                && !own.buildings.iter().flatten().any(|b| {
                    b.kind == Kind::Castle
                        && b.built()
                        && distance(b.at, at) + kind.radius() <= crate::realm::radius(b.rank)
                })
            {
                continue;
            }
            match look(at) {
                Ok(lot) => lots.push(lot),
                Err(why) => *reasons.entry(why).or_default() += 1,
            }
        }
    }
    lots.sort_by_key(|l| l.toil);
    let why = if lots.is_empty() {
        reasons
            .into_iter()
            .max_by_key(|r| r.1)
            .map(|r| r.0)
            .unwrap_or_default()
    } else {
        String::new()
    };
    Survey { lots, why }
}
