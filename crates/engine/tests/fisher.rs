//! The fishing hut lives off the water in front of it, in every landscape.
use auenwacht_engine::*;

fn hut(at: [f32; 2], facing: Option<u8>) -> Command {
    Command::Build {
        kind: Kind::Fisher,
        at,
        facing,
    }
}
fn huts(g: &Game, side: usize) -> Vec<(usize, u32, bool)> {
    let own = g.towns[side].buildings.iter().enumerate();
    own.filter_map(|(i, b)| b.as_ref().map(|b| (i, b)))
        .filter(|(_, b)| b.kind == Kind::Fisher)
        .map(|(i, b)| (i, b.catch.unwrap(), b.rich))
        .collect()
}
/// Ticks between two loads of the first hut that brings in food.
fn rhythm(g: &mut Game) -> u32 {
    let made = |g: &Game| {
        let b = g.towns[0].buildings.iter().flatten();
        b.filter(|b| b.kind == Kind::Fisher)
            .map(|b| b.made)
            .sum::<u32>()
    };
    let mut loads = vec![];
    while loads.len() < 2 {
        let before = made(g);
        g.step(1);
        assert!(g.tick < 100_000);
        if made(g) > before {
            assert_eq!(made(g) - before, 2);
            loads.push(g.tick);
        }
    }
    loads[1] - loads[0]
}

#[test]
fn a_landing_stage_needs_open_water_in_every_landscape() {
    for (mode, land, at) in [
        (Mode::Realm, Landscape::March, [-17., -1.]),
        (Mode::Free, Landscape::Aue, [11., 14.]),
        (Mode::Free, Landscape::Forst, [-20., 19.]),
    ] {
        let mut g = Game::new(mode, land);
        let before = g.clone();
        let inland = (-16..6)
            .filter_map(|x| g.command(0, hut([x as f32, -1.], None)).err())
            .find(|e| e.contains("Wasser"));
        assert!(inland.is_some_and(|e| e.contains("brauchen")), "{land:?}");
        g = before.clone();
        let away = (0..8).find_map(|f| g.clone().command(0, hut(at, Some(f))).err());
        assert!(away.unwrap().contains("Steg"));
        assert_eq!(g, before);
        let plan = forecast(g.clone(), 0, hut(at, None)).unwrap();
        let plan: serde_json::Value = serde_json::from_str(&plan).unwrap();
        g.command(0, hut(at, None)).unwrap();
        let (site, catch, rich) = huts(&g, 0)[0];
        assert_eq!(plan["building"]["catch"], catch);
        assert_eq!(rich, catch == 100);
        let b = g.towns[0].buildings[site].as_ref().unwrap();
        // The reeds begin close to the bank, in the direction of the stage.
        let (s, c) = b.bearing.unwrap().sin_cos();
        let mut wet = g.clone();
        let end = [at[0] + s * 3.6, at[1] + c * 3.6];
        let march = Command::March {
            ids: vec![1],
            at: end,
            target: None,
        };
        assert!(wet.command(0, march).unwrap_err().contains("unpassierbar"));
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
        for lie in [serde_json::json!(0), serde_json::json!(101)] {
            let mut save = serde_json::to_value(&g).unwrap();
            save["towns"][0]["buildings"][site]["catch"] = lie;
            assert!(Game::restore(&save.to_string()).is_err());
        }
    }
}

#[test]
fn two_crews_share_a_pond_and_the_last_one_has_it_to_itself_again() {
    let mut g = Game::new(Mode::Realm, Landscape::March);
    g.command(0, hut([-17., 3.], None)).unwrap();
    let alone = huts(&g, 0)[0].1;
    g.command(0, hut([-16., -2.], None)).unwrap();
    let both = huts(&g, 0);
    assert!(both.iter().all(|h| h.1 < alone && !h.2), "{both:?}");
    assert!(both.iter().map(|h| h.1).sum::<u32>() > alone);
    g.command(0, Command::Demolish { site: both[1].0 }).unwrap();
    assert_eq!(huts(&g, 0)[0].1, alone);
}

#[test]
fn both_banks_of_the_duel_find_the_same_fish() {
    let mut g = Game::duel_with(Landscape::Aue, 0, false);
    g.command(0, hut([11., 14.], None)).unwrap();
    let alone = huts(&g, 0)[0].1;
    g.command(1, hut([21., -9.], None)).unwrap();
    assert_eq!(huts(&g, 0)[0].1, huts(&g, 1)[0].1);
    assert!(huts(&g, 0)[0].1 <= alone);
}

#[test]
fn the_nets_bring_steady_food_slower_than_an_oven_and_slowest_in_the_ice() {
    let mut g = Game::new(Mode::Realm, Landscape::March);
    g.command(0, hut([-17., -1.], None)).unwrap();
    let grain = g.towns[0].spent[GRAIN] + g.towns[0].spent[FLOUR];
    let mut pace = vec![];
    for season in 0..4 {
        g.step((season * 240 * HZ).saturating_sub(g.tick));
        g.towns[0].stock = basic([60, 60, 0, 0, 100, 0, 0]);
        pace.push(rhythm(&mut g));
    }
    assert!(pace[0].abs_diff(pace[2]) < 12, "{pace:?}");
    assert!(pace[3] > pace[2] * 5 / 4, "{pace:?}");
    assert_eq!(g.towns[0].spent[GRAIN] + g.towns[0].spent[FLOUR], grain);
    // An oven at the same distance, with flour at hand.
    let oven = Kind::Bakery.plan();
    let nets = Kind::Fisher.plan();
    let trip = pace[0] - nets.work;
    assert_eq!(oven.batch, nets.batch);
    assert!(pace[0] * 10 > (oven.work + trip) * 14, "{pace:?}");
}
