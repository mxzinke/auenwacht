//! Controlled comparisons share the same attacking wave, clock, settlement,
//! treasury and garrison. Construction and combat use ordinary orders.
use super::*;

fn resolve(g: &mut Game) {
    for _ in 0..360 {
        if !g.raid {
            return;
        }
        g.step(HZ);
    }
    panic!("siege did not end");
}
fn ring(g: &mut Game) {
    let points = [
        [-9.5, -2.2],
        [-16.5, -2.2],
        [-16.5, -17.5],
        [1.5, -17.5],
        [1.5, -2.2],
        [-5.5, -2.2],
    ];
    for w in points.windows(2) {
        g.command(
            0,
            Command::Wall {
                a: w[0],
                b: w[1],
                kind: Fort::Stone,
            },
        )
        .unwrap();
    }
    g.command(
        0,
        Command::Wall {
            a: points[0],
            b: points[5],
            kind: Fort::Gate,
        },
    )
    .unwrap();
    assert!(g.towns[0].buildings.iter().flatten().all(|b| b.travel > 0));
}

#[test]
fn the_stone_ring_and_the_watchtower_both_buy_time() {
    let mut open = village();
    open.wave = 5;
    open.next_wave = open.tick + 42 * HZ;
    open.towns[0].castle = 390;
    open.towns[0].stock[WOOD] = 120;
    open.towns[0].stock[STONE] = 120;
    open.towns[0].stock[ASHLAR] = 12;
    let mut stone = open.clone();
    let mut tower = open.clone();
    ring(&mut stone);
    let walls = stone.towns[0].walls.len();
    order(&mut tower, Kind::Tower, [-3.5, -3.6]);
    for g in [&mut open, &mut stone, &mut tower] {
        g.step(42 * HZ);
        assert!(g.raid && chart(g).attack.as_ref().unwrap().place.is_none());
        assert_eq!(chart(g).attack.as_ref().unwrap().bands, 3);
        resolve(g);
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), *g);
    }
    assert_eq!(open.towns[0].castle, 0);
    assert!(stone.towns[0].castle > 0);
    assert!(stone.towns[0].walls.len() < walls);
    assert!(tower.towns[0].castle > 0);
    assert_eq!(chart(&stone).rescued, chart(&open).rescued + 1);
    // An unrepaired gate is still a valid attack target. No instant
    // plunder on a distant village raid or while the enemy is assembling.
    open.wave = 8;
    open.next_wave = open.tick + HZ;
    open.step(40 * HZ);
    assert!(open.raid);
    let before = open.towns[0].stock[COINS];
    resolve(&mut open);
    assert_eq!(open.towns[0].castle, 0);
    assert!(open.towns[0].stock[COINS] < before);
    open.command(0, Command::Order { job: Job::Repair })
        .unwrap();
    open.step(10 * HZ);
    assert_eq!(open.towns[0].castle, 90);
}
#[test]
fn allies_can_hold_a_minor_raid_but_an_unprotected_hamlet_cannot() {
    let mut alone = village();
    deed(&mut alone, Deed::Claim { place: 0 });
    go(&mut alone, [-5., -4.25]);
    alone.wave = 1;
    let mut ally = alone.clone();
    deed(&mut ally, Deed::Alliance { house: 0 });
    for g in [&mut alone, &mut ally] {
        g.step(g.next_wave - g.tick);
        assert_eq!(chart(g).attack.as_ref().unwrap().place, Some(0));
        resolve(g);
    }
    assert!(chart(&alone).visits[0].burnt > alone.tick);
    assert_eq!(chart(&ally).visits[0].burnt, 0);
    assert_eq!(chart(&ally).rescued, chart(&alone).rescued + 1);
}
#[test]
fn a_conquered_camp_releases_its_district_and_cannot_dispatch_another_band() {
    let mut g = village();
    go(&mut g, [32., -28.2]);
    let sentry = g
        .squads
        .iter()
        .find(|u| u.side == 1 && u.garrison && u.hp > 0)
        .unwrap();
    g.command(
        0,
        Command::March {
            ids: vec![1],
            at: sentry.at,
            target: Some(Target::Squad { id: sentry.id }),
        },
    )
    .unwrap();
    for _ in 0..240 {
        g.step(HZ);
        if g.squads[0].target.is_none() && g.squads[0].hp > 0 && !chart(&g).visits[3].visited {
            go(&mut g, [32., -28.2]);
        }
        if g.command(
            0,
            Command::Deed {
                deed: Deed::Claim { place: 3 },
            },
        )
        .is_ok()
        {
            break;
        }
    }
    assert!(
        chart(&g).visits[3].claimed,
        "{:?} {:?}",
        g.squads[0],
        g.towns[0].stock
    );
    for _ in 0..4 {
        g.step(g.next_wave - g.tick);
        let inc = chart(&g).attack.as_ref().unwrap();
        assert_ne!(inc.camp, Some(3));
        assert_ne!(inc.place, Some(0));
        let copy = Game::restore(&g.snapshot()).unwrap();
        assert_eq!(copy, g);
        resolve(&mut g);
    }
}
#[test]
fn the_farthest_port_can_be_reached_by_a_column_leaving_at_the_bell() {
    let mut g = found();
    let p = 23;
    let v = &mut g.realm.as_mut().unwrap().visits[p];
    v.visited = true;
    v.known = true;
    g.wave = 1;
    g.step(g.next_wave);
    let inc = chart(&g).attack.as_ref().unwrap();
    assert_eq!(inc.place, Some(p));
    assert!(inc.arrives > g.tick + 75 * HZ);
    let goal = inc.goal;
    go(&mut g, goal);
    for _ in 0..150 {
        g.step(HZ);
        let at = g.squads[0].at;
        if (at[0] - goal[0]).hypot(at[1] - goal[1]) < 7. {
            assert_eq!(chart(&g).visits[p].burnt, 0);
            return;
        }
    }
    panic!("The watch never reached the port");
}

#[test]
fn companies_sent_to_one_place_do_not_stand_on_each_other() {
    let mut g = village();
    g.next_wave = u32::MAX;
    for _ in 0..5 {
        g.muster(0, Job::Spear);
    }
    for u in &mut g.squads {
        u.at = [-6., -3.];
        u.path.clear();
    }
    g.step(40 * HZ);
    let own: Vec<_> = g.squads.iter().filter(|u| u.side == 0).collect();
    for (k, u) in own.iter().enumerate() {
        for v in &own[..k] {
            let gap = (u.at[0] - v.at[0]).hypot(u.at[1] - v.at[1]);
            assert!(gap >= 1.2, "{} {} {gap}", u.id, v.id);
        }
        assert!((u.at[0] + 6.).hypot(u.at[1] + 3.) < 8.);
    }
}

#[test]
fn a_drill_ground_between_houses_is_entered_from_its_open_side() {
    // The spot nearest to this ground is a corner without a way out.
    let book = include_str!("../../../../tests/chroniken/Voll.auen");
    let mut g = Game::restore(book).unwrap();
    let id = g
        .squads
        .iter()
        .find(|u| u.side == 0 && u.hp > 0 && u.entrance.is_none() && u.school.is_none())
        .unwrap()
        .id;
    let school = School::Wall;
    g.command(0, Command::Teach { id, school }).unwrap();
    g.step(140 * HZ);
    let u = g.squads.iter().find(|u| u.id == id).unwrap();
    assert!(u.school.is_some(), "{:?} {:?}", u.at, u.lesson);
}
