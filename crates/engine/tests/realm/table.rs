//! Beer, wine, leather, cloth and boards: who makes them and who is glad.
use super::*;

/// Finishes the houses at once and leaves the rest of the town in peace.
pub fn raise(g: &mut Game, kind: Kind, at: [f32; 2]) -> usize {
    g.towns[0].stock = [120; WARES];
    order(g, kind, at);
    let i = g.towns[0]
        .buildings
        .iter()
        .position(|b| b.as_ref().is_some_and(|b| b.kind == kind && b.at == at))
        .unwrap();
    for _ in 0..200 {
        if g.towns[0].buildings[i].as_ref().unwrap().built() {
            break;
        }
        g.step(HZ);
        g.next_wave = u32::MAX;
    }
    i
}
/// The free spot nearest to the keep.
pub fn spot(g: &Game, kind: Kind) -> [f32; 2] {
    let mut all: Vec<_> = (-34..20)
        .flat_map(|x| (-36..16).map(move |z| [x as f32, z as f32]))
        .collect();
    all.sort_by(|a, b| {
        let d = |p: &[f32; 2]| (p[0] + 7.5).hypot(p[1] + 10.9);
        d(a).total_cmp(&d(b))
    });
    let mut rich = g.clone();
    rich.towns[0].stock = [120; WARES];
    all.into_iter()
        .find(|&at| {
            let facing = None;
            rich.clone()
                .command(0, Command::Build { kind, at, facing })
                .is_ok()
        })
        .unwrap_or_else(|| panic!("no place for {kind:?}"))
}
pub fn town(kinds: &[Kind]) -> Game {
    let mut g = village();
    g.next_wave = u32::MAX;
    for _ in 0..3 {
        let at = spot(&g, Kind::House);
        raise(&mut g, Kind::House, at);
    }
    for &kind in kinds {
        let at = spot(&g, kind);
        raise(&mut g, kind, at);
    }
    g.towns[0].stock = [0; WARES];
    for i in [WOOD, GRAIN, BREAD, STONE, COINS] {
        g.towns[0].stock[i] = 100;
    }
    g.towns[0].stock[COINS] = 40;
    g
}
fn wait(g: &mut Game, seconds: u32) {
    for _ in 0..seconds {
        g.step(HZ);
        g.next_wave = u32::MAX;
        g.towns[0].stock[BREAD] = g.towns[0].stock[BREAD].max(40);
    }
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), *g);
}
/// Move to the beginning of a season without playing the days between.
pub fn turn(g: &mut Game, season: u32) {
    let year = 960 * HZ;
    g.tick = g.tick / year * year + year + season * year / 4 + 1;
}

#[test]
fn hops_become_beer_and_beer_becomes_good_company() {
    let mut g = town(&[Kind::Hops, Kind::Brewery, Kind::Tavern]);
    turn(&mut g, 2);
    wait(&mut g, 200);
    let t = &g.towns[0];
    assert!(
        t.produced[HOPS] >= 8 && t.produced[BEER] >= 8,
        "{:?}",
        t.produced
    );
    assert!(t.spent[BEER] > 0 && chart(&g).borough.round == 1);
    let says = |g: &Game, key: &str| chart(g).favour.reasons.iter().any(|r| r.key == key);
    assert!(says(&g, "tavern") || chart(&g).favour.value > 50);
    // Nothing grows on a bare pole, and dry taps are noticed.
    turn(&mut g, 3);
    g.towns[0].stock[HOPS] = 0;
    wait(&mut g, 60);
    let hops = g.towns[0].produced[HOPS];
    wait(&mut g, 60);
    assert_eq!(g.towns[0].produced[HOPS], hops);
    g.towns[0].stock[BEER] = 0;
    wait(&mut g, 46);
    assert_eq!(chart(&g).borough.round, 0);
}

#[test]
fn a_vineyard_ripens_in_autumn_and_a_rich_table_drinks_it() {
    let mut g = town(&[Kind::Vineyard, Kind::Press, Kind::Tavern]);
    turn(&mut g, 0);
    let before = g.towns[0].produced[GRAPES];
    wait(&mut g, 90);
    assert!(g.towns[0].produced[GRAPES] <= before + 5);
    turn(&mut g, 2);
    wait(&mut g, 200);
    assert!(g.towns[0].produced[WINE] >= 4, "{:?}", g.towns[0].produced);
    g.towns[0].stock[WINE] = 30;
    g.towns[0].stock[BEER] = 30;
    deed(&mut g, Deed::Fare { option: 2 });
    wait(&mut g, 91);
    assert_eq!(chart(&g).borough.round, 2);
}

#[test]
fn sheep_clothe_the_town_and_saddle_the_horses() {
    let mut g = town(&[
        Kind::Sheepfold,
        Kind::Weaver,
        Kind::Tannery,
        Kind::Sawmill,
        Kind::Stable,
    ]);
    wait(&mut g, 240);
    let made = g.towns[0].produced;
    for good in [WOOL, HIDES, CLOTH, LEATHER, PLANKS] {
        assert!(made[good] > 0, "{} {made:?}", GOODS[good]);
    }
    g.towns[0].stock[IRON] = 20;
    g.towns[0].stock[LEATHER] = 1;
    let rider = Command::Order { job: Job::Rider };
    let e = g.command(0, rider.clone()).unwrap_err();
    assert!(e.contains("Leder"), "{e}");
    g.towns[0].stock[LEATHER] = 2;
    g.command(0, rider).unwrap();
    // A warm coat saves half the firewood.
    let burn = |cloth: u32| {
        let mut g = g.clone();
        turn(&mut g, 3);
        for b in g.towns[0].buildings.iter_mut().flatten() {
            b.on = false;
        }
        g.towns[0].stock[CLOTH] = cloth;
        let spent = g.towns[0].spent[WOOD];
        wait(&mut g, 46);
        (g.towns[0].spent[WOOD] - spent, chart(&g).borough.coats)
    };
    let (bare, warm) = (burn(0), burn(30));
    assert!(warm.1 && !bare.1 && warm.0 < bare.0, "{warm:?} {bare:?}");
}

#[test]
fn a_tanner_needs_water_and_the_enemy_a_drink() {
    let mut g = village();
    g.towns[0].stock = [90; WARES];
    let at = spot(&g, Kind::Tannery);
    let nearer = |p: [f32; 2]| (p[0] + 7.5).hypot(p[1] + 10.9) < (at[0] + 7.5).hypot(at[1] + 10.9);
    let dry = (-30..15)
        .flat_map(|x| (-30..12).map(move |z| [x as f32, z as f32]))
        .filter(|&p| nearer(p))
        .filter_map(|at| {
            let (kind, facing) = (Kind::Tannery, None);
            g.clone()
                .command(0, Command::Build { kind, at, facing })
                .err()
        })
        .any(|e| e.contains("Gerber brauchen Wasser"));
    assert!(dry);
    let toast = |g: &mut Game| {
        g.command(
            0,
            Command::Deed {
                deed: Deed::Toast { wine: true },
            },
        )
    };
    assert!(toast(&mut g).is_err());
    g.next_wave = u32::MAX;
    g.realm.as_mut().unwrap().feuds.next = g.tick + 1;
    wait(&mut g, 2);
    let mut sober = g.clone();
    toast(&mut g).unwrap();
    assert!(toast(&mut g).unwrap_err().contains("singen"));
    let strength = |g: &mut Game| {
        for _ in 0..300 {
            let f = chart(g).feuds.current.clone().unwrap();
            if f.stage == Advance::Gathered {
                return g
                    .squads
                    .iter()
                    .filter(|u| f.attackers.contains(&u.id))
                    .map(|u| u.hp)
                    .sum::<u32>();
            }
            wait(g, 1);
        }
        panic!("nobody came");
    };
    assert!(strength(&mut g) < strength(&mut sober));
}

#[test]
fn a_chronicle_with_fewer_wares_still_opens() {
    let g = village();
    let mut old: serde_json::Value = serde_json::from_str(&g.snapshot()).unwrap();
    for t in 0..2 {
        for list in ["stock", "produced", "spent"] {
            let v = old["towns"][t][list].as_array_mut().unwrap();
            v.truncate(18);
        }
    }
    let trades = old["realm"]["borough"]["trades"].as_array_mut().unwrap();
    trades.truncate(14);
    let g = Game::restore(&old.to_string()).unwrap();
    assert_eq!(g.towns[0].stock.len(), WARES);
}
