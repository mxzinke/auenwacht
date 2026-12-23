//! Ore, coal, dressed stone, master builders and what a watch costs.
use super::*;

fn site(g: &Game, kind: Kind) -> usize {
    g.towns[0]
        .buildings
        .iter()
        .position(|b| b.as_ref().is_some_and(|b| b.kind == kind))
        .unwrap()
}
fn wealthy() -> Game {
    let mut g = village();
    endow(&mut g);
    for at in [[-8.5, 9.5], [2., 9.], [-18., -5.]] {
        order(&mut g, Kind::House, at);
    }
    finish(&mut g);
    g.towns[0].stock = [90; WARES];
    // New coats would please the people so much that volunteers turn up.
    g.towns[0].stock[CLOTH] = 0;
    g
}
fn bid(g: &mut Game, order: Command) {
    if let Err(e) = g.command(0, order.clone()) {
        panic!("{order:?} · {e} · {:?}", g.towns[0].stock);
    }
}
fn refuse(g: &mut Game, order: Command) -> String {
    let before = g.clone();
    let e = g
        .command(0, order.clone())
        .expect_err(&format!("{order:?}"));
    assert_eq!(*g, before);
    e
}

#[test]
fn a_vein_decides_the_ore_and_the_master_of_the_house_the_recipe() {
    let mut g = village();
    let mine = g.towns[0].buildings[site(&g, Kind::Mine)].as_ref().unwrap();
    assert_eq!(mine.vein, Some(0));
    let kiln = site(&g, Kind::Kiln);
    for (recipe, good) in [(1, PITCH), (0, COAL)] {
        bid(
            &mut g,
            Command::Craft {
                site: kiln,
                recipe: Some(recipe),
            },
        );
        g.towns[0].stock[WOOD] = 60;
        g.towns[0].stock[COAL] = 20;
        g.towns[0].stock[PITCH] = 20;
        g.step(90 * HZ);
        let made = g.towns[0].produced;
        g.step(90 * HZ);
        assert!(g.towns[0].produced[good] > made[good]);
        assert_eq!(
            g.towns[0].produced[COAL + PITCH - good],
            made[COAL + PITCH - good]
        );
    }
    // Left to himself the collier stops when both sheds are full.
    bid(
        &mut g,
        Command::Craft {
            site: kiln,
            recipe: None,
        },
    );
    g.towns[0].stock[COAL] = 100;
    g.towns[0].stock[PITCH] = 100;
    g.step(60 * HZ);
    let made = g.towns[0].produced;
    g.towns[0].stock[COAL] = 100;
    g.step(60 * HZ);
    assert_eq!(g.towns[0].produced[PITCH], made[PITCH]);
    refuse(
        &mut g,
        Command::Craft {
            site: kiln,
            recipe: Some(2),
        },
    );
    let market = site(&g, Kind::Market);
    refuse(
        &mut g,
        Command::Craft {
            site: market,
            recipe: Some(0),
        },
    );
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}

#[test]
fn two_gangs_of_masons_leave_the_third_site_waiting() {
    let mut g = found();
    endow(&mut g);
    for at in [[-6.5, 0.5], [-8.5, 9.5], [2., 9.]] {
        order(&mut g, Kind::House, at);
    }
    g.step(12 * HZ);
    let sites: Vec<_> = g.towns[0].buildings.iter().flatten().skip(1).collect();
    assert_eq!(sites.iter().filter(|b| b.waits).count(), 1);
    g.step(60 * HZ);
    assert!(
        g.towns[0]
            .buildings
            .iter()
            .flatten()
            .all(|b| b.built() && !b.waits)
    );
}

#[test]
fn a_church_needs_a_master_and_the_material_for_every_stage() {
    let mut g = wealthy();
    let at = [-14., 0.];
    let church = Command::Build {
        kind: Kind::Church,
        at,
        facing: None,
    };
    assert!(refuse(&mut g, church.clone()).contains("Baumeister"));
    assert!(
        refuse(
            &mut g,
            Command::Deed {
                deed: Deed::Raise { site: 0 }
            }
        )
        .contains("Baumeister")
    );
    refuse(
        &mut g,
        Command::Deed {
            deed: Deed::Appoint { master: 3 },
        },
    );
    let purse = g.towns[0].stock[COINS];
    deed(&mut g, Deed::Appoint { master: 0 });
    assert!(g.towns[0].stock[COINS] < purse);
    bid(&mut g, church);
    let i = site(&g, Kind::Church);
    // He leads one work at a time.
    refuse(
        &mut g,
        Command::Deed {
            deed: Deed::Raise { site: 0 },
        },
    );
    let doing = |g: &Game| g.towns[0].buildings[i].as_ref().unwrap().doing;
    for _ in 0..200 {
        g.step(HZ);
        if doing(&g) == 1 {
            break;
        }
    }
    assert_eq!(doing(&g), 1);
    g.towns[0].stock[ASHLAR] = 0;
    let quarry = site(&g, Kind::Mason);
    bid(&mut g, Command::Toggle { site: quarry });
    g.step(110 * HZ);
    // The second stage had its load already, the third has none.
    let rests = g.clone();
    assert_eq!(doing(&g), 2);
    assert!(g.towns[0].buildings[i].as_ref().unwrap().waits);
    assert_eq!(chart(&g).works.lacks, Some(ASHLAR));
    endow(&mut g);
    let mut copy = Game::restore(&g.snapshot()).unwrap();
    for t in [&mut g, &mut copy] {
        t.towns[0].stock[ASHLAR] = 90;
        t.step(200 * HZ);
        assert!(t.towns[0].buildings[i].as_ref().unwrap().built());
    }
    assert_eq!(g, copy);
    assert!(chart(&g).renown > chart(&rests).renown);
}

#[test]
fn a_watch_beyond_the_household_wants_its_wages() {
    let mut g = wealthy();
    // No raid keeps the watch at its post on pay day.
    g.next_wave = u32::MAX;
    for _ in 0..3 {
        bid(&mut g, Command::Order { job: Job::Spear });
    }
    g.step(60 * HZ);
    let own = |g: &Game| g.squads.iter().filter(|u| u.side == 0).count();
    assert_eq!(own(&g), 4);
    // Taxes would feed plain spears. Horsemen know their price.
    for u in g.squads.iter_mut().filter(|u| u.side == 0) {
        u.kind = Job::Rider;
    }
    let mut poor = g.clone();
    for (t, coins) in [(&mut g, 90), (&mut poor, 0)] {
        for _ in 0..3 {
            // The purse is looked into at the last moment before pay day.
            t.step(120 * HZ - 1 - t.tick % (120 * HZ));
            t.towns[0].stock[COINS] = coins;
            t.realm.as_mut().unwrap().feuds.next = u32::MAX;
            t.next_wave = u32::MAX;
            t.step(1);
        }
    }
    assert_eq!((g.towns[0].arrears, own(&g)), (0, 4));
    // One left over night. The taxes just feed those who stayed.
    assert_eq!(own(&poor), 3);
}

#[test]
fn a_company_learns_one_school_on_the_drill_ground() {
    let mut g = wealthy();
    let teach = |school| Command::Teach { id: 1, school };
    refuse(&mut g, teach(School::Wall));
    order(&mut g, Kind::Drill, [-13., 11.]);
    go(&mut g, [-6., -5.]);
    finish(&mut g);
    bid(&mut g, teach(School::Pace));
    refuse(&mut g, teach(School::Wall));
    let mut copy = Game::restore(&g.snapshot()).unwrap();
    for t in [&mut g, &mut copy] {
        t.step(120 * HZ);
        assert_eq!(t.squads[0].school, Some(School::Pace), "{:?}", t.squads[0]);
        refuse(t, teach(School::Wall));
    }
    assert_eq!(g, copy);
}

#[test]
fn weapons_come_before_the_men_who_carry_them() {
    let mut g = wealthy();
    order(&mut g, Kind::Drill, [-13., 11.]);
    finish(&mut g);
    g.towns[0].stock[SWORDS] = 0;
    refuse(&mut g, Command::Order { job: Job::Sword });
    // No gatehouse, no kettle.
    refuse(&mut g, Command::Order { job: Job::Cauldron });
    g.towns[0].buildings[0].as_mut().unwrap().rank = 2;
    for job in [Job::Halberd, Job::Crossbow, Job::Gun, Job::Cauldron] {
        g.towns[0].stock = [90; WARES];
        bid(&mut g, Command::Order { job });
        g.step(70 * HZ);
    }
    assert!(g.towns[0].cauldron);
    for kind in [Job::Halberd, Job::Crossbow, Job::Gun] {
        assert!(
            g.squads.iter().any(|u| u.side == 0 && u.kind == kind),
            "{kind:?}"
        );
    }
    let id = |k| {
        g.squads
            .iter()
            .find(|u| u.side == 0 && u.kind == k)
            .unwrap()
            .id
    };
    let (bows, gun) = (id(Job::Crossbow), id(Job::Gun));
    order(&mut g, Kind::Tower, [-3.5, -3.6]);
    finish(&mut g);
    let site = site(&g, Kind::Tower);
    refuse(&mut g, Command::Station { id: gun, site });
    bid(&mut g, Command::Station { id: bows, site });
    // Nothing of this belongs to the short games.
    let mut short = Game::new(Mode::Campaign, Landscape::Aue);
    short.towns[0].stock = [90; WARES];
    for order in [
        Command::Order { job: Job::Sword },
        Command::Order { job: Job::Gun },
        Command::Build {
            kind: Kind::Mason,
            at: [-14., 0.],
            facing: None,
        },
        Command::Trade { deal: 9 },
        Command::Teach {
            id: 1,
            school: School::Wall,
        },
        Command::Craft {
            site: 0,
            recipe: None,
        },
    ] {
        refuse(&mut short, order);
    }
}
