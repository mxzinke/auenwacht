//! What the marks on the ground promise, the building order must keep.
use auenwacht_engine::*;
use serde_json::Value;

fn places(g: &Game, kind: Kind) -> Vec<([f32; 2], bool)> {
    let v: Value = serde_json::from_str(&survey(g, 0, kind, None)).unwrap();
    v["lots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let n = |i: usize| l["at"][i].as_f64().unwrap() as f32;
            ([n(0), n(1)], l["good"].as_bool().unwrap())
        })
        .collect()
}

#[test]
fn every_marked_place_takes_the_house() {
    for seed in [0, 7, 214_224, 415_397, 997_395] {
        let mut g = founded(seed, false);
        g.towns[0].stock = [500; WARES];
        g.towns[0].homes = 50;
        for kind in [
            Kind::Woodcutter,
            Kind::Quarry,
            Kind::Fisher,
            Kind::House,
            Kind::Farm,
            Kind::Barn,
        ] {
            let found = places(&g, kind);
            assert!(!found.is_empty(), "{kind:?} on {seed}");
            let mut refused = 0;
            for &(at, _) in found.iter().step_by(1 + found.len() / 40) {
                let order = Command::Build {
                    kind,
                    at,
                    facing: None,
                };
                if let Err(why) = g.clone().command(0, order) {
                    refused += 1;
                    println!("{kind:?} {at:?} on {seed}: {why}");
                }
            }
            assert_eq!(refused, 0, "{kind:?} on {seed}");
        }
        // The first choice of the steward is a good one.
        assert!(places(&g, Kind::Woodcutter)[0].1);
    }
}

#[test]
fn a_full_yard_names_what_is_in_the_way() {
    let g = founded(7, false);
    let v: Value = serde_json::from_str(&survey(&g, 0, Kind::Vineyard, None)).unwrap();
    assert!(!v["lots"].as_array().unwrap().is_empty() || !v["why"].as_str().unwrap().is_empty());
}

#[test]
fn a_hungry_founder_gets_one_basket_and_may_still_open_the_quarry() {
    let mut g = founded(415_397, false);
    g.next_wave = u32::MAX;
    g.towns[0].stock[4] = 0;
    let before = g.towns[0].stock[4];
    for _ in 0..600 {
        g.step(HZ);
        if g.realm.as_ref().unwrap().borough.pitied {
            break;
        }
    }
    let r = g.realm.as_ref().unwrap();
    assert!(r.borough.pitied && g.towns[0].stock[4] >= before + 10);
    g.towns[0].hunger = 5;
    g.towns[0].stock[0] = 40;
    let at = places(&g, Kind::Quarry)[0].0;
    let order = Command::Build {
        kind: Kind::Quarry,
        at,
        facing: None,
    };
    g.command(0, order).unwrap();
}
