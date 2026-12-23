//! A house that only builds. The steward leads the watch, answers the plain
//! letters and keeps the larder, on exactly the terms a player would have.
use auenwacht_engine::*;

fn bid(g: &mut Game, order: Command) {
    if let Err(e) = g.command(0, order.clone()) {
        let t = g.tick / HZ;
        panic!("{order:?} at {t}s · {e} · {:?}", g.towns[0].stock);
    }
}
fn build(g: &mut Game, kind: Kind, at: [f32; 2]) {
    bid(
        g,
        Command::Build {
            kind,
            at,
            facing: None,
        },
    );
}
fn duty(g: &mut Game, duty: Duty, on: bool) {
    bid(
        g,
        Command::Deed {
            deed: Deed::Steward { duty, on },
        },
    );
}
fn house(g: &Game) -> &Realm {
    g.realm.as_ref().unwrap()
}
/// The first year of a player who never leads a company in person.
fn founded() -> Game {
    let mut g = configured("realm", "march", None).unwrap();
    // Feuds have their own chronicle. Here the bandits are trouble enough.
    g.realm.as_mut().unwrap().feuds.next = u32::MAX;
    g.realm.as_mut().unwrap().plots.next = u32::MAX;
    for (kind, at) in [
        (Kind::Woodcutter, [-14., -5.]),
        (Kind::Quarry, [-13., -15.]),
        (Kind::House, [-6.5, 0.5]),
        (Kind::Farm, [-11., 5.]),
        (Kind::Mill, [-1., 4.]),
        (Kind::Bakery, [-1., -8.]),
        (Kind::Market, [-6., 6.]),
        (Kind::House, [-17., 6.]),
        (Kind::Mason, [-21., -19.]),
        (Kind::Mine, [4., -10.]),
        (Kind::Kiln, [-21., -8.]),
        (Kind::House, [-13., 11.]),
        (Kind::Smelter, [-22., -15.]),
        (Kind::Smithy, [5., 5.]),
    ] {
        afford(&mut g, kind);
        build(&mut g, kind, at);
        g.step(18 * HZ);
    }
    g
}
fn afford(g: &mut Game, kind: Kind) {
    let price = kind.plan_in(true).price;
    while (0..WARES).any(|i| g.towns[0].stock[i] < price[i]) {
        g.step(HZ);
        assert!(g.tick < 960 * HZ, "{kind:?} {:?}", g.towns[0].stock);
    }
}
/// Homes, a fisher and a second field, as the timber allows.
fn grown() -> Game {
    let mut g = founded();
    for (kind, at) in [
        (Kind::House, [-8.5, 9.5]),
        (Kind::Fisher, [-17., -1.]),
        (Kind::House, [-16.5, -8.]),
        (Kind::Farm, [-12., -22.]),
        (Kind::House, [2., 9.]),
    ] {
        afford(&mut g, kind);
        build(&mut g, kind, at);
        g.step(12 * HZ);
    }
    g
}

#[test]
fn a_house_that_only_builds_prospers_for_five_years() {
    let mut g = grown();
    let (mut meals, mut poor, mut lines) = (0, 0, 0);
    let mut seen = g.tick;
    while g.tick < 5 * 960 * HZ {
        g.step(5 * HZ);
        assert!(g.towns[0].castle > 0);
        let kitchen = &house(&g).borough;
        meals += 1;
        poor += u32::from(kitchen.short || kitchen.cold);
        lines += g.log.iter().filter(|n| n.tick > seen).count();
        seen = g.tick;
        if g.tick.is_multiple_of(240 * HZ) {
            assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
        }
    }
    let r = house(&g);
    assert!(poor * 50 < meals, "{poor} of {meals}");
    assert!(g.wave >= 15 && r.rescued * 10 >= g.wave * 7);
    assert!((12..60).contains(&r.quests), "{}", r.quests);
    assert!(g.towns[0].stock[BREAD] > 20);
    // The great questions still wait for their lord.
    assert!(r.chartered == 0 && r.houses.iter().all(|h| !h.ally));
    // The chronicle stays readable, about one line in twenty seconds.
    assert!(lines < 240, "{lines}");
}

#[test]
fn a_company_under_personal_orders_answers_to_nobody_else() {
    let mut g = founded();
    while !g.raid {
        g.step(1);
    }
    let post = [-11., -2.];
    let march = Command::March {
        ids: vec![1],
        at: post,
        target: None,
    };
    bid(&mut g, march);
    let near = |g: &Game| {
        let p = g.squads.iter().find(|u| u.id == 1).unwrap().at;
        (p[0] - post[0]).hypot(p[1] - post[1]) < 3.
    };
    let sent = |g: &Game| house(g).steward.sorties.iter().any(|s| s.squad == 1);
    g.step(35 * HZ);
    for _ in 0..30 {
        g.step(HZ);
        assert!(near(&g) && !sent(&g));
    }
    // Early bands are small enough for one company.
    g.wave = 1;
    // Two minutes later the steward may ask again, and he brings them back.
    g.step(55 * HZ);
    while !g.raid {
        g.step(1);
    }
    // Recruits of his own would spare the company the walk.
    g.squads[0].hp = 120;
    g.squads.retain(|u| u.side != 0 || u.id == 1);
    g.step(20 * HZ);
    assert!(sent(&g));
    while g.raid || sent(&g) {
        g.step(1);
        assert!(g.tick < 1500 * HZ);
    }
    assert!(near(&g), "{:?}", g.squads);
    // A fresh order takes a company out of his hands on the spot.
    let hold = Command::Hold { ids: vec![1] };
    while !g.raid {
        g.step(1);
    }
    // Recruits of his own would spare the company the walk.
    g.squads[0].hp = 120;
    g.squads.retain(|u| u.side != 0 || u.id == 1);
    g.step(20 * HZ);
    bid(&mut g, hold);
    assert!(!sent(&g));
    let at = g.squads[0].at;
    g.step(60 * HZ);
    assert_eq!(g.squads.iter().find(|u| u.id == 1).unwrap().at, at);
}

#[test]
fn the_masons_close_the_breach_and_report_once() {
    let mut g = grown();
    g.step(20 * HZ);
    let kind = Fort::Timber;
    bid(
        &mut g,
        Command::Wall {
            a: [-20., -12.],
            b: [-14., -12.],
            kind,
        },
    );
    let sections = g.towns[0].walls.len();
    let mut alone = g.clone();
    duty(&mut alone, Duty::Guard, false);
    for (game, left) in [(&mut g, sections), (&mut alone, sections - 2)] {
        game.towns[0].walls[0].hp = 0;
        game.towns[0].walls[1].hp = 0;
        game.towns[0].stock[WOOD] = 60;
        let start = game.tick;
        game.step(12 * HZ);
        assert_eq!(game.towns[0].walls.len(), left);
        let told = |n: &&Notice| n.tick > start && n.text.contains("der Mauer");
        assert_eq!(
            game.log.iter().filter(told).count(),
            usize::from(left == sections)
        );
        assert_eq!(Game::restore(&game.snapshot()).unwrap(), *game);
    }
}

#[test]
fn the_larder_is_filled_before_the_frost_and_the_choice_of_fare_respected() {
    let mut g = grown();
    // Autumn, or a few seconds into it when the masons took longer.
    let autumn = 2 * 240 * HZ + HZ;
    g.step(autumn.saturating_sub(g.tick).max(1));
    g.towns[0].stock[BREAD] = 12;
    g.towns[0].stock[COINS] = 60;
    let mut alone = g.clone();
    duty(&mut alone, Duty::Table, false);
    g.step(40 * HZ);
    alone.step(40 * HZ);
    assert!(g.towns[0].stock[BREAD] > alone.towns[0].stock[BREAD] + 8);
    assert!(g.towns[0].stock[COINS] >= 5);
    let fare = |option| Command::Deed {
        deed: Deed::Fare { option },
    };
    bid(&mut g, fare(0));
    g.towns[0].stock[BREAD] = 200;
    g.step(200 * HZ);
    assert_eq!(house(&g).borough.next, 0);
    g.step(120 * HZ);
    assert!(house(&g).borough.next > 0);
}

#[test]
fn an_older_chronicle_receives_a_steward_and_a_forged_roll_does_not() {
    let g = grown();
    let mut save = serde_json::to_value(&g).unwrap();
    save["realm"].as_object_mut().unwrap().remove("steward");
    let old = Game::restore(&save.to_string()).unwrap();
    let s = &house(&old).steward;
    assert!(s.guard && s.court && s.table && s.sorties.is_empty());
    for lie in [
        serde_json::json!({"sorties":[{"squad":1,"post":[9000.,0.],"cause":"raid"}]}),
        serde_json::json!({"reserved":[[1,4_000_000_000u32]]}),
        serde_json::json!({"since":4_000_000_000u32}),
    ] {
        save["realm"]["steward"] = lie;
        assert!(Game::restore(&save.to_string()).is_err());
    }
}

#[test]
fn the_chronicles_from_the_book_go_on_under_a_steward() {
    let shelf = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/chroniken");
    let mut read = 0;
    for file in std::fs::read_dir(shelf).unwrap() {
        let file = file.unwrap().path();
        if file.extension().is_none_or(|e| e != "auen") {
            continue;
        }
        let mut g = Game::restore(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert!(house(&g).steward.guard);
        read += 1;
        let (end, saved, raids) = (g.tick + 2 * 960 * HZ, house(&g).rescued, g.wave);
        while g.tick < end {
            g.step(60 * HZ);
            assert!(!house(&g).borough.short, "{file:?} at {}", g.tick);
            assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
        }
        let raids = g.wave - raids;
        assert!((house(&g).rescued - saved) * 10 >= raids * 6, "{file:?}");
    }
    assert!(read >= 2);
}
