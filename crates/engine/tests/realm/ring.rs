//! A wall around the whole settlement.
use super::*;

fn ring(kind: Fort) -> Command {
    Command::Ring {
        points: vec![],
        kind,
    }
}
fn town() -> Game {
    let mut g = found();
    g.towns[0].stock = [200; WARES];
    let spots: Vec<[f32; 2]> = (-9..=9)
        .flat_map(|x| (-9..=9).map(move |z| [-7.5 + x as f32 * 1.5, -10.9 + z as f32 * 1.5]))
        .collect();
    for kind in [
        Kind::House,
        Kind::Woodcutter,
        Kind::Quarry,
        Kind::Farm,
        Kind::House,
    ] {
        let placed = spots.iter().any(|&at| {
            let order = Command::Build {
                kind,
                at,
                facing: None,
            };
            g.command(0, order).is_ok()
        });
        assert!(placed, "{kind:?}");
    }
    g.towns[0].stock = [200; WARES];
    g
}
fn build(g: &mut Game) {
    for _ in 0..600 {
        if g.towns[0].survey.stakes.is_empty() {
            return;
        }
        g.towns[0].stock[WOOD] = 100;
        g.towns[0].stock[STONE] = 100;
        g.step(HZ);
    }
    panic!("Die Maurer werden nicht fertig.");
}

#[test]
fn the_master_builder_closes_a_ring_with_gates_for_every_road() {
    let mut g = town();
    assert!(!g.girded(0));
    g.command(0, ring(Fort::Timber)).unwrap();
    let stakes = g.towns[0].survey.stakes.clone();
    let gates = stakes.iter().filter(|s| s.kind == Fort::Gate).count();
    assert!((1..=8).contains(&gates), "{gates}");
    assert_eq!(stakes[0].kind, Fort::Gate);
    // Nothing stands yet, and nothing has been paid in advance.
    assert!(g.towns[0].walls.is_empty());
    assert_eq!(g.towns[0].stock[WOOD], 200);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    build(&mut g);
    assert!(g.girded(0));
    let t = &g.towns[0];
    for b in t.buildings.iter().flatten() {
        assert!(b.travel > 0 || b.kind == Kind::Castle, "{:?}", b.kind);
        assert!(
            t.walls
                .iter()
                .all(|w| !b.blocks(w.a, 0.) && !b.blocks(w.b, 0.))
        );
    }
}

#[test]
fn masons_pay_as_they_go_and_wait_for_wood() {
    let mut g = town();
    g.towns[0].stock[WOOD] = 5;
    g.command(0, ring(Fort::Timber)).unwrap();
    let all = g.towns[0].survey.stakes.len();
    for b in g.towns[0].buildings.iter_mut().flatten() {
        b.on = false;
    }
    g.step(20 * HZ);
    let t = &g.towns[0];
    assert!(!t.walls.is_empty() && t.survey.stakes.len() < all);
    assert_eq!(t.survey.lacks, Some(WOOD));
    g.command(0, Command::Halt).unwrap();
    assert!(g.towns[0].survey.stakes.is_empty());
    let built = g.towns[0].walls.len();
    g.towns[0].stock[WOOD] = 100;
    g.step(20 * HZ);
    assert_eq!(g.towns[0].walls.len(), built);
}

#[test]
fn a_palisade_turns_to_stone_and_can_be_taken_down() {
    let mut g = town();
    g.command(0, ring(Fort::Timber)).unwrap();
    build(&mut g);
    g.command(0, Command::Petrify).unwrap();
    build(&mut g);
    let walls = &g.towns[0].walls;
    assert!(walls.iter().all(|w| w.kind != Fort::Timber));
    let id = walls[3].id;
    assert!(g.girded(0) && g.command(0, Command::Petrify).is_err());
    g.command(0, Command::Raze { id }).unwrap();
    assert!(!g.girded(0));
}

#[test]
fn the_lord_may_draw_his_own_line() {
    let mut g = town();
    let bad = [vec![[0., 0.], [1., 0.]], vec![[f32::NAN, 0.]; 4]];
    for points in bad {
        let kind = Fort::Stone;
        assert!(g.command(0, Command::Ring { points, kind }).is_err());
    }
    // Straight through the keep is not a good idea.
    let points = vec![[-7.5, -10.9], [-2., -10.9], [-2., -4.]];
    let kind = Fort::Timber;
    assert!(g.command(0, Command::Ring { points, kind }).is_err());
    let plan: serde_json::Value =
        serde_json::from_str(&forecast(g.clone(), 0, ring(Fort::Stone)).unwrap()).unwrap();
    assert!(plan["price"][STONE].as_u64().unwrap() > 40);
    assert!(plan["stakes"].as_array().unwrap().len() > 20);
}

#[test]
fn a_growing_town_gets_a_wider_ring_and_clears_the_old_one() {
    let mut g = town();
    g.command(0, ring(Fort::Timber)).unwrap();
    // Nobody builds a house where the wall will stand.
    let s = g.towns[0].survey.stakes[6];
    let at = [(s.a[0] + s.b[0]) / 2., (s.a[1] + s.b[1]) / 2.];
    let kind = Kind::House;
    let facing = None;
    assert!(g.command(0, Command::Build { kind, at, facing }).is_err());
    build(&mut g);
    // Everything still fits inside, so there is nothing to do.
    assert!(g.command(0, ring(Fort::Timber)).is_err());
    let before: Vec<u32> = g.towns[0].walls.iter().map(|w| w.id).collect();
    // A greater keep brings more land.
    g.towns[0].buildings[0].as_mut().unwrap().rank = 1;
    let ends: Vec<_> = g.towns[0].walls.iter().map(|w| w.a).collect();
    let outside = (0..64 * 8).map(|k| {
        let (s, c) = (k as f32 * 0.0982).sin_cos();
        let r = 16. + (k / 64) as f32;
        [(-7.5 + s * r).round(), (-10.9 + c * r).round()]
    });
    let outside = outside.filter(|p| {
        let near = |a: &&[f32; 2]| (a[0] - p[0]).hypot(a[1] - p[1]);
        let wall = ends
            .iter()
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .unwrap();
        let out = |q: [f32; 2]| (q[0] + 7.5).hypot(q[1] + 10.9);
        out(*p) > out(*wall)
    });
    g.towns[0].stock = [200; WARES];
    let built = outside
        .filter(|&at| g.command(0, Command::Build { kind, at, facing }).is_ok())
        .take(3)
        .count();
    assert!(built > 0);
    g.command(0, ring(Fort::Stone)).unwrap();
    assert!(!g.towns[0].survey.old.is_empty());
    build(&mut g);
    assert!(g.girded(0));
    let kept = |id: &u32| g.towns[0].walls.iter().any(|w| w.id == *id);
    let left = before.iter().filter(|id| kept(id)).count();
    assert!(0 < left && left < before.len(), "{left} / {}", before.len());
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}

#[test]
fn nobody_is_walled_out_for_good() {
    let mut g = town();
    let mut plan = g.clone();
    plan.command(0, ring(Fort::Timber)).unwrap();
    // This master has forgotten every gate.
    let mut stakes = plan.towns[0].survey.stakes.clone();
    for s in &mut stakes {
        s.kind = Fort::Timber;
    }
    g.towns[0].buildings[0].as_mut().unwrap().rank = 1;
    let outside = (0..64).map(|k| {
        let (s, c) = (k as f32 * 0.0982).sin_cos();
        [(-7.5 + s * 22.).round(), (-10.9 + c * 22.).round()]
    });
    let (kind, facing) = (Kind::House, None);
    let built = outside
        .filter(|&at| g.command(0, Command::Build { kind, at, facing }).is_ok())
        .take(2)
        .count();
    assert_eq!(built, 2);
    g.towns[0].survey.stakes = stakes;
    build(&mut g);
    let t = &g.towns[0];
    let gates = t.walls.iter().filter(|w| w.kind == Fort::Gate).count();
    assert!((1..=2).contains(&gates), "{gates}");
    for b in t.buildings.iter().flatten() {
        assert!(b.travel > 0 || b.kind == Kind::Castle, "{:?}", b.kind);
    }
    assert!(g.girded(0));
}
