//! Goodwill grows and fades at walking pace. Titles ask for deeds already
//! done and are never taken away.
use auenwacht_engine::*;

const TURN: u32 = 240 * HZ;

fn estate() -> Game {
    let mut g = configured("realm", "march", None).unwrap();
    g.next_wave = 100_000 * HZ;
    for (kind, at) in [
        (Kind::Woodcutter, [-14., -5.]),
        (Kind::House, [-6.5, 0.5]),
        (Kind::House, [-8.5, 9.5]),
    ] {
        let price = kind.plan().price;
        while (0..7).any(|i| g.towns[0].stock[i] < price[i]) {
            g.step(HZ);
        }
        let facing = None;
        g.command(0, Command::Build { kind, at, facing }).unwrap();
        g.step(20 * HZ);
    }
    g
}
fn people(g: &Game) -> &Favour {
    &g.realm.as_ref().unwrap().favour
}
fn title(g: &Game) -> &Standing {
    &g.realm.as_ref().unwrap().standing
}
fn set(g: &mut Game, value: u32) {
    g.realm.as_mut().unwrap().favour.value = value;
}
fn fill(g: &mut Game) {
    g.towns[0].stock = basic([40, 40, 0, 0, 48, 30, 40]);
}

#[test]
fn favour_follows_the_larder_slowly_and_names_its_reasons() {
    let mut fed = estate();
    let mut poor = fed.clone();
    for _ in 0..40 {
        fill(&mut fed);
        poor.towns[0].stock = EMPTY;
        let old = [people(&fed).value, people(&poor).value];
        for g in [&mut fed, &mut poor] {
            g.step(12 * HZ);
        }
        assert!(people(&fed).value.abs_diff(old[0]) <= 1);
        assert!(people(&poor).value.abs_diff(old[1]) <= 1);
    }
    assert!(people(&fed).value > 55 && people(&poor).value < 45);
    assert!(people(&poor).trend <= 0);
    let first = &people(&poor).reasons[0];
    assert_eq!((first.key.as_str(), first.delta), ("bread", -22));
    let glad = &people(&fed).reasons;
    assert!(glad.len() <= 3 && glad.iter().any(|r| r.key == "bread" && r.delta > 0));
    for g in [fed, poor] {
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    }
}

#[test]
fn goodwill_hastens_the_builders_and_a_grudge_delays_them() {
    let g = estate();
    let raise = |mood: u32| {
        let mut g = g.clone();
        fill(&mut g);
        set(&mut g, mood);
        g.step(12 * HZ);
        g.command(
            0,
            Command::Build {
                kind: Kind::Quarry,
                at: [-13., -15.],
                facing: None,
            },
        )
        .unwrap();
        let start = g.tick;
        while g.towns[0].produced[STONE] == 0 {
            g.step(1);
        }
        g.tick - start
    };
    let (sore, calm, fond) = (raise(10), raise(50), raise(90));
    assert!(fond < calm && calm < sore, "{fond} {calm} {sore}");
    // Tangible, and never a punishment that ends a game.
    assert!(sore < calm * 4 / 3 && fond > calm * 3 / 4);
}

#[test]
fn a_beloved_lord_gets_a_basket_and_a_few_volunteers() {
    let mut g = estate();
    fill(&mut g);
    set(&mut g, 90);
    let army = |g: &Game| g.squads.iter().filter(|u| u.side == 0).count();
    // Nobody but the volunteers may recruit here.
    for duty in [Duty::Guard, Duty::Court, Duty::Table] {
        let deed = Deed::Steward { duty, on: false };
        g.command(0, Command::Deed { deed }).unwrap();
    }
    let mut plain = g.clone();
    set(&mut plain, 40);
    for (game, value) in [(&mut g, 90), (&mut plain, 40)] {
        game.step(2 * TURN - HZ - game.tick);
        fill(game);
        set(game, value);
        game.step(TURN + HZ - 1);
    }
    assert_eq!((army(&g), army(&plain)), (2, 1));
    let thanked = |g: &mut Game| {
        g.step(1);
        g.log.iter().any(|n| n.text.starts_with("Erntedank"))
    };
    assert!(thanked(&mut g) && !thanked(&mut plain));
}

#[test]
fn titles_come_one_at_a_time_and_stay() {
    let mut g = estate();
    assert_eq!(title(&g).name, "Ritter");
    assert_eq!(title(&g).next.as_deref(), Some("Burgherr"));
    let r = g.realm.as_mut().unwrap();
    r.renown = 500;
    for h in &mut r.houses {
        h.ally = true;
    }
    g.step(20 * HZ);
    assert_eq!(title(&g).rank, 0);
    let open = title(&g).goals.iter().filter(|g| g.have < g.need);
    assert_eq!(open.map(|g| g.key.as_str()).collect::<Vec<_>>(), ["ring"]);
    set(&mut g, 80);
    let coins = g.towns[0].stock[COINS];
    let ring = Command::Ring {
        points: vec![],
        kind: Fort::Timber,
    };
    g.command(0, ring).unwrap();
    while !g.towns[0].survey.stakes.is_empty() {
        g.towns[0].stock[WOOD] = 60;
        g.towns[0].stock[STONE] = 60;
        g.step(1);
    }
    g.step(HZ);
    assert_eq!(title(&g).name, "Burgherr");
    assert!(g.towns[0].stock[COINS] > coins);
    g.step(30 * HZ);
    assert_eq!(title(&g).rank, 1);
    g.step(31 * HZ);
    assert_eq!(title(&g).name, "Freiherr");
    g.step(120 * HZ);
    // A count needs a second castle, however famous he may be.
    assert_eq!(title(&g).rank, 2);
    assert!(title(&g).goals.iter().any(|g| g.key == "castles"));
    let r = g.realm.as_mut().unwrap();
    r.renown = 0;
    r.favour.value = 0;
    g.step(60 * HZ);
    assert_eq!(title(&g).name, "Freiherr");
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}

#[test]
fn an_older_chronicle_opens_with_a_title_and_an_even_temper() {
    let g = estate();
    let mut save = serde_json::to_value(&g).unwrap();
    for page in ["favour", "standing"] {
        save["realm"].as_object_mut().unwrap().remove(page);
    }
    let old = Game::restore(&save.to_string()).unwrap();
    assert_eq!(title(&old), title(&g));
    assert_eq!(people(&old).value, 50);
    for (page, lie) in [
        ("favour", serde_json::json!({"value":101})),
        ("favour", serde_json::json!({"saved":4_000_000_000u32})),
        ("standing", serde_json::json!({"rank":9})),
    ] {
        let mut save = serde_json::to_value(&g).unwrap();
        save["realm"][page] = lie;
        assert!(Game::restore(&save.to_string()).is_err());
    }
}
