//! New trades arrive one after another. The menu follows the commissions,
//! and an order never fails because nobody was introduced.
use auenwacht_engine::*;

fn known(g: &Game) -> &[Kind] {
    &g.realm.as_ref().unwrap().known
}
fn build(g: &mut Game, kind: Kind, at: [f32; 2]) {
    let facing = None;
    let order = Command::Build { kind, at, facing };
    g.command(0, order).unwrap_or_else(|e| {
        panic!(
            "{kind:?} at {}s · {e} · {} of {}",
            g.tick / HZ,
            g.towns[0].residents,
            g.towns[0].homes
        )
    });
}

#[test]
fn every_commission_introduces_what_the_next_one_needs() {
    let catalog: serde_json::Value = serde_json::from_str(&catalog(Landscape::March, 0)).unwrap();
    let march = &catalog["march"];
    let kind = |v: &serde_json::Value| serde_json::from_value::<Kind>(v.clone()).unwrap();
    let guide: Vec<_> = march["guide"]
        .as_array()
        .unwrap()
        .iter()
        .map(kind)
        .collect();
    let mut g = configured("realm", "march", None).unwrap();
    assert_eq!(known(&g), [Kind::Woodcutter, Kind::Quarry, Kind::House]);
    let (mut told, mut seen) = (vec![], 0);
    for (n, (kind, at, wait)) in [
        (Kind::Woodcutter, [-14., -5.], 30),
        (Kind::Quarry, [-13., -15.], 35),
        (Kind::House, [-6.5, 0.5], 40),
        (Kind::Farm, [-11., 5.], 45),
        (Kind::Mill, [-1., 4.], 60),
        (Kind::Bakery, [-1., -8.], 50),
        (Kind::Market, [-6., 6.], 50),
        (Kind::Mason, [-21., -19.], 60),
        (Kind::Mine, [4., -10.], 80),
        (Kind::Kiln, [-21., -8.], 60),
        (Kind::Smelter, [-22., -15.], 80),
        (Kind::Smithy, [5., 5.], 80),
        (Kind::Drill, [-13., 11.], 80),
        (Kind::Church, [-2., -16.], 300),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(guide[n], kind);
        assert!(known(&g).contains(&kind), "{kind:?}");
        if kind == Kind::Market {
            build(&mut g, Kind::House, [-17., 6.]);
            build(&mut g, Kind::House, [-8.5, 9.5]);
            build(&mut g, Kind::House, [2., 9.]);
        }
        if kind == Kind::Church {
            g.towns[0].stock[STONE] = 90;
            g.towns[0].stock[ASHLAR] = 90;
            let deed = Deed::Appoint { master: 1 };
            g.command(0, Command::Deed { deed }).unwrap();
        }
        build(&mut g, kind, at);
        // The masons take their time: wait as long as planned, and on until
        // the last site is done.
        let busy = |g: &Game| g.towns[0].buildings.iter().flatten().any(|b| !b.built());
        for k in 0..wait + 240 {
            if k >= wait && !busy(&g) {
                break;
            }
            g.step(HZ);
            let news = g.log.iter().filter(|n| n.tick > seen);
            told.extend(news.map(|n| n.text.clone()));
            seen = g.tick;
        }
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    }
    let stages = march["unlocks"].as_array().unwrap();
    assert_eq!(known(&g).len(), stages.len());
    for s in stages {
        let text = s["text"].as_str().unwrap();
        let lines = told.iter().filter(|t| !text.is_empty() && t.contains(text));
        assert_eq!(lines.count(), usize::from(!text.is_empty()), "{text}");
    }
}

#[test]
fn an_early_mason_needs_no_introduction_and_old_pages_are_filled_in() {
    let mut g = configured("realm", "march", None).unwrap();
    build(&mut g, Kind::Fisher, [-17., -1.]);
    let lines = g.log.len();
    g.step(HZ);
    assert!(known(&g).contains(&Kind::Fisher));
    assert_eq!(g.log.len(), lines);
    let mut save = serde_json::to_value(&g).unwrap();
    save["realm"].as_object_mut().unwrap().remove("known");
    let mut old = Game::restore(&save.to_string()).unwrap();
    assert_eq!(old, g);
    old.step(HZ);
    assert_eq!(old.log.len(), lines);
    save["realm"]["chapter"] = 9.into();
    let old = Game::restore(&save.to_string()).unwrap();
    assert_eq!(known(&old).len(), 16);
    for lie in [
        serde_json::json!(["castle"]),
        serde_json::json!(["mill", "mill"]),
    ] {
        save["realm"]["known"] = lie;
        assert!(Game::restore(&save.to_string()).is_err());
    }
}
