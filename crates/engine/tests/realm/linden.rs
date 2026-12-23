//! Full cellars, empty bowls, master's signs and the linden with its letters.
use super::table::{raise, spot, town, turn};
use super::*;

fn fed(g: &mut Game, seconds: u32) {
    for _ in 0..seconds {
        g.step(HZ);
        g.next_wave = u32::MAX;
        g.towns[0].stock[BREAD] = 40;
    }
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), *g);
}
macro_rules! find {
    ($g:expr, $kind:expr) => {
        $g.towns[0].buildings[stand($g, $kind)].as_ref().unwrap()
    };
}
fn stand(g: &Game, kind: Kind) -> usize {
    let all = &g.towns[0].buildings;
    all.iter()
        .position(|b| b.as_ref().is_some_and(|b| b.kind == kind))
        .unwrap()
}
fn leaves(g: &mut Game, goods: &[usize]) {
    for &i in goods {
        g.towns[0].produced[i] = 200;
    }
    fed(g, 2);
}

#[test]
fn barns_make_room_and_the_castle_guards_the_coins() {
    let mut g = town(&[Kind::Quarry]);
    fed(&mut g, 1);
    assert_eq!((g.towns[0].space, g.towns[0].vault), (50, 60));
    g.towns[0].stock[STONE] = 48;
    fed(&mut g, 90);
    let t = &g.towns[0];
    assert!(t.stock[STONE] <= 50, "a full cellar takes no more");
    let at = spot(&g, Kind::Barn);
    raise(&mut g, Kind::Barn, at);
    g.towns[0].stock[STONE] = 48;
    fed(&mut g, 90);
    assert!(g.towns[0].space == 100 && g.towns[0].stock[STONE] > 48);
    // Trade stops at the lid, booty and gifts do not.
    let at = spot(&g, Kind::Market);
    raise(&mut g, Kind::Market, at);
    g.towns[0].stock[COINS] = 60;
    g.towns[0].stock[WOOD] = 30;
    let e = g.command(0, Command::Trade { deal: 0 }).unwrap_err();
    assert!(e.contains("Schatzkammer"), "{e}");
    g.towns[0].buildings[0].as_mut().unwrap().rank = 2;
    fed(&mut g, 1);
    assert_eq!(g.towns[0].vault, 200);
    g.command(0, Command::Trade { deal: 0 }).unwrap();
}

#[test]
fn a_new_barn_spares_the_carriers_the_long_way() {
    let mut g = village();
    g.next_wave = u32::MAX;
    let far: Vec<_> = g.towns[0]
        .buildings
        .iter()
        .flatten()
        .filter(|b| b.kind.needs_worker())
        .map(|b| b.travel)
        .collect();
    let at = spot(&g, Kind::Barn);
    raise(&mut g, Kind::Barn, at);
    let near: Vec<_> = g.towns[0]
        .buildings
        .iter()
        .flatten()
        .filter(|b| b.kind.needs_worker())
        .map(|b| b.travel)
        .collect();
    assert!(far.iter().zip(&near).all(|(a, b)| b <= a && *b > 0));
    g.command(
        0,
        Command::Demolish {
            site: stand(&g, Kind::Barn),
        },
    )
    .unwrap();
    assert!(g.towns[0].buildings.iter().flatten().all(|b| b.travel > 0));
}

#[test]
fn hunger_comes_in_steps_and_there_is_a_way_back() {
    let mut g = town(&[Kind::Mason, Kind::Farm]);
    g.trial = 1;
    g.tick += 960 * HZ;
    let people = g.towns[0].residents;
    let open = spot(&g, Kind::Weaver);
    let mut seen = vec![];
    for _ in 0..7 {
        g.towns[0].stock[BREAD] = 0;
        g.towns[0].stock[FLOUR] = 0;
        for _ in 0..45 {
            g.step(HZ);
            g.next_wave = u32::MAX;
            g.towns[0].stock[BREAD] = 0;
        }
        seen.push(g.towns[0].hunger);
    }
    assert_eq!(seen, [1, 2, 3, 4, 5, 6, 7]);
    assert!(g.towns[0].starving() && g.towns[0].residents < people);
    let gone = |g: &Game| {
        g.towns[0]
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.gone)
            .count()
    };
    assert!(gone(&g) >= 1 && !find!(&g, Kind::Farm).gone);
    g.towns[0].stock[WOOD] = 60;
    let e = {
        let at = open;
        g.command(
            0,
            Command::Build {
                kind: Kind::Weaver,
                at,
                facing: None,
            },
        )
        .unwrap_err()
    };
    assert!(e.contains("hungernden"), "{e}");
    let e = g
        .command(0, Command::Order { job: Job::Spear })
        .unwrap_err();
    assert!(e.contains("Magen"), "{e}");
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    // One family comes back at a time, the last some while after the
    // hunger has gone.
    fed(&mut g, 45 * 8);
    assert_eq!((g.towns[0].hunger, gone(&g)), (0, 0));
    assert_eq!(g.towns[0].residents, people);
}

#[test]
fn work_brings_skill_and_a_sign_over_the_door() {
    let mut g = town(&[Kind::Mason]);
    let site = stand(&g, Kind::Mason);
    let refine = Command::Deed {
        deed: Deed::Refine { site },
    };
    g.towns[0].buildings[site].as_mut().unwrap().loads = 0;
    let e = g.command(0, refine.clone()).unwrap_err();
    assert!(e.contains("12 Lieferungen"), "{e}");
    g.towns[0].buildings[site].as_mut().unwrap().loads = 12;
    g.towns[0].stock[PLANKS] = 4;
    g.towns[0].stock[ASHLAR] = 2;
    let before = g.towns[0].stock[COINS];
    g.command(0, refine.clone()).unwrap();
    assert_eq!(g.towns[0].stock[COINS], before - 4);
    let made = find!(&g, Kind::Mason).made;
    fed(&mut g, 28);
    assert!(find!(&g, Kind::Mason).refit > 0 && find!(&g, Kind::Mason).made == made);
    fed(&mut g, 4);
    assert!(find!(&g, Kind::Mason).master);
    assert!(g.command(0, refine).is_err());
}

#[test]
fn three_leaves_ask_for_a_letter_and_the_title_limits_them() {
    let mut g = town(&[Kind::Mason, Kind::Sawmill]);
    let bestow = |g: &mut Game, guild, option| {
        g.command(
            0,
            Command::Deed {
                deed: Deed::Bestow { guild, option },
            },
        )
    };
    assert!(bestow(&mut g, 1, 0).is_err());
    leaves(&mut g, &[WOOD, STONE, ASHLAR, GRAIN, FLOUR, BREAD]);
    assert!(chart(&g).linden.opened[5..8].iter().all(|&t| t > 0));
    bestow(&mut g, 1, 0).unwrap();
    assert_eq!(g.towns[0].charters.0[1], Some(0));
    let e = bestow(&mut g, 0, 1).unwrap_err();
    assert!(e.contains("Titel"), "{e}");
    // Three blocks out of five stones from now on.
    g.towns[0].stock[STONE] = 45;
    g.towns[0].stock[ASHLAR] = 0;
    fed(&mut g, 70);
    assert_eq!(g.towns[0].stock[ASHLAR] % 3, 0);
    assert!(g.towns[0].stock[ASHLAR] >= 3);
    // The other privilege has to wait a year and costs a fee.
    let e = bestow(&mut g, 1, 1).unwrap_err();
    assert!(e.contains("Jahr"), "{e}");
    turn(&mut g, 1);
    turn(&mut g, 1);
    let coins = g.towns[0].stock[COINS];
    bestow(&mut g, 1, 1).unwrap();
    assert_eq!(g.towns[0].stock[COINS], coins - 10);
}

#[test]
fn a_trusted_guild_refits_its_own_houses() {
    let mut g = town(&[Kind::Mason]);
    let trust = Command::Deed {
        deed: Deed::Entrust { guild: 1, on: true },
    };
    assert!(g.command(0, trust.clone()).is_err());
    leaves(&mut g, &[WOOD, STONE, ASHLAR]);
    let seal = Command::Deed {
        deed: Deed::Bestow {
            guild: 1,
            option: 0,
        },
    };
    g.command(0, seal).unwrap();
    g.command(0, trust).unwrap();
    let site = stand(&g, Kind::Mason);
    g.towns[0].buildings[site].as_mut().unwrap().loads = 12;
    for (good, n) in [(PLANKS, 20), (ASHLAR, 20), (COINS, 50)] {
        g.towns[0].stock[good] = n;
    }
    fed(&mut g, 45);
    let proud = g.towns[0].buildings.iter().flatten().filter(|b| b.master);
    assert_eq!(proud.count(), 1, "one house after the other");
}

#[test]
fn an_older_chronicle_finds_its_deeds_in_leaf() {
    let mut g = town(&[]);
    g.towns[0].produced[WOOD] = 190;
    let mut old: serde_json::Value = serde_json::from_str(&g.snapshot()).unwrap();
    old["realm"].as_object_mut().unwrap().remove("linden");
    old["realm"]["diet"].as_object_mut().unwrap().remove("crop");
    for key in ["space", "vault", "hunger", "charters"] {
        old["towns"][0].as_object_mut().unwrap().remove(key);
    }
    let new = Game::restore(&old.to_string()).unwrap();
    assert!(chart(&new).linden.opened[5] > 0);
    assert_eq!(new.log.len(), g.log.len());
}

#[test]
fn storks_and_cocks_foretell_the_harvest() {
    let mut seen = [0; 3];
    for seed in 0..40 {
        let mut g = founded(seed, 1);
        for year in 1..3 {
            let old = chart(&g).diet.crop;
            g.tick = year * 960 * HZ + 59 * HZ;
            g.next_wave = u32::MAX;
            g.step(2 * HZ);
            let crop = chart(&g).diet.crop;
            assert!(crop >= 0 || old >= 0, "two lean years in a row");
            seen[(crop + 1) as usize] += 1;
        }
    }
    assert!(seen.iter().all(|&n| n >= 8), "{seen:?}");
    // The merchants read the same sky.
    let mut g = town(&[]);
    turn(&mut g, 1);
    for (crop, price) in [(0, 0), (-1, 2)] {
        let mut g = g.clone();
        g.realm.as_mut().unwrap().diet.crop = crop;
        g.towns[0].stock[BREAD] = 10;
        g.towns[0].stock[COINS] = 40;
        let mut plain = g.clone();
        plain.realm.as_mut().unwrap().diet.crop = 0;
        for g in [&mut g, &mut plain] {
            g.command(0, Command::Trade { deal: 6 }).unwrap();
        }
        assert_eq!(plain.towns[0].stock[COINS] - g.towns[0].stock[COINS], price);
    }
}
