//! Survey narrow lanes on the real terrain. Fixtures that prefill the
//! building materials exercise density separately from the opening budget.
use auenwacht_engine::*;

type Point = [f32; 2];
fn land() -> Game {
    configured("realm", "march", None).unwrap()
}
fn line(at: Point, facing: u8, count: u8) -> Command {
    Command::Street { at, facing, count }
}
fn bid(g: &mut Game, order: Command) {
    g.command(0, order).unwrap();
}

#[test]
fn street_previews_are_atomic_and_handle_old_vacant_lots() {
    let mut g = land();
    let start = g.clone();
    for order in [
        line([-16., -2.5], 0, 0),
        line([-16., -2.5], 0, 9),
        line([-16., -2.5], 8, 1),
        line([-16., -2.5], 0, 3), // there is only enough stone for two
        line([-15.5, -11.], 0, 2),
    ] {
        assert!(g.command(0, order).is_err());
        assert_eq!(g, start);
    }
    let proposal = line([-16., -2.5], 0, 2);
    let forecast: serde_json::Value =
        serde_json::from_str(&forecast(g.clone(), 0, proposal.clone()).unwrap()).unwrap();
    assert_eq!(
        forecast["price"],
        serde_json::json!(basic([14, 10, 0, 0, 0, 0, 0]))
    );
    assert_eq!(forecast["slot"], 1);
    bid(&mut g, proposal);
    assert_eq!(g.towns[0].homes, 10);
    assert_eq!(g.towns[0].stock[WOOD], 8);
    assert_eq!(g.towns[0].stock[STONE], 0);
    bid(&mut g, Command::Demolish { site: 1 });
    bid(
        &mut g,
        Command::Build {
            at: [-16., -2.5],
            kind: Kind::Gable,
            facing: None,
        },
    );
    assert_eq!(g.towns[0].buildings.len(), 3);
    g.step(60 * HZ);
    assert_eq!(g.towns[0].homes, 22);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    bid(&mut g, Command::Demolish { site: 2 });
    assert_eq!(g.towns[0].homes, 16);
}

#[test]
fn twenty_six_houses_with_a_working_bread_route_and_a_free_lane() {
    let mut g = land();
    g.towns[0].stock = basic([200, 200, 0, 0, 0, 0, 0]);
    for (kind, at) in [
        (Kind::Farm, [-16.5, 9.]),
        (Kind::Mill, [5., -1.]),
        (Kind::Bakery, [5., 3.5]),
    ] {
        bid(
            &mut g,
            Command::Build {
                kind,
                at,
                facing: None,
            },
        );
    }
    for (at, facing, count) in [
        ([-16., -2.5], 0, 7),
        ([-1., 2.], 4, 7),
        ([-16., 4.5], 0, 7),
        ([-1., 9.], 4, 5),
    ] {
        bid(&mut g, line(at, facing, count));
    }
    assert_eq!(g.towns[0].buildings.len(), 30);
    assert!(g.towns[0].buildings.iter().flatten().all(|b| b.travel > 0));
    let lots: Vec<_> = g.towns[0]
        .buildings
        .iter()
        .flatten()
        .filter(|b| b.kind == Kind::Gable)
        .collect();
    for b in g.towns[0].buildings.iter().flatten() {
        if b.kind == Kind::Gable {
            assert_eq!(b.path.last(), Some(&b.door()));
        }
        for segment in b.path.windows(2) {
            for step in 0..=50 {
                let p = std::array::from_fn(|j| {
                    segment[0][j] + (segment[1][j] - segment[0][j]) * step as f32 / 50.
                });
                assert!(
                    !lots.iter().any(|o| o.blocks(p, 0.42)),
                    "{:?} at {:?}, path near {p:?}",
                    b.kind,
                    b.at
                );
            }
        }
    }
    bid(
        &mut g,
        Command::Road {
            a: [-15.5, 0.],
            b: [0., 0.],
        },
    );
    assert!(
        g.command(
            0,
            Command::Road {
                a: [-15., -2.5],
                b: [-12., -2.5]
            }
        )
        .is_err()
    );
    // Two gangs of masons need a while for a town.
    g.step(840 * HZ);
    assert_eq!(g.towns[0].homes, 166);
    assert!(g.towns[0].buildings.iter().flatten().all(|b| b.built()));
    let mut restored = Game::restore(&g.snapshot()).unwrap();
    for town in [&mut g, &mut restored] {
        town.step(170 * HZ);
        for resource in [GRAIN, FLOUR, BREAD] {
            assert!(
                town.towns[0].produced[resource] > 0,
                "missing resource {resource}"
            );
        }
        assert!(town.towns[0].stock[BREAD] > 0);
        assert!(
            town.towns[0]
                .buildings
                .iter()
                .flatten()
                .all(|b| b.travel > 0)
        );
    }
    assert_eq!(g, restored);
}

#[test]
fn eight_facings_keep_the_terrace_straight_and_block_shared_walls() {
    for facing in 0..8 {
        let mut g = land();
        let a = f32::from(facing) * std::f32::consts::FRAC_PI_4;
        let origin = [-8., 3.];
        bid(&mut g, line(origin, facing, 2));
        let other = g.towns[0].buildings[2].as_ref().unwrap().clone();
        let sight = (other.at[0] - origin[0]) * a.sin() + (other.at[1] - origin[1]) * a.cos();
        assert!(sight.abs() < 0.001);
        let gap = (other.at[0] - origin[0]).hypot(other.at[1] - origin[1]);
        assert!((2.499..2.83).contains(&gap));
        g.towns[0].stock[STONE] = 20;
        let center = std::array::from_fn(|i| (origin[i] + other.at[i]) * 0.5);
        assert!(g.command(0, line(center, facing, 1)).is_err());
        assert!(g.command(0, line(other.door(), facing, 1)).is_err());
    }
}
