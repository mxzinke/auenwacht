use auenwacht_engine::{Command, Formation, Game, Landscape, Mode, Target};

fn via(g: &mut Game, ids: &[u32], at: [f32; 2], target: Option<Target>) -> Result<(), String> {
    g.command(
        0,
        Command::Waypoint {
            ids: ids.to_vec(),
            at,
            target,
        },
    )
}

#[test]
fn the_pass_is_taken_before_the_siege_and_survives_a_save() {
    let mut g = Game::new(Mode::Free, Landscape::Forst);
    g.march(0, &[1], [8., -10.], None).unwrap();
    via(&mut g, &[1], [16., -27.], None).unwrap();
    via(&mut g, &[1], [33., -19.], Some(Target::Castle)).unwrap();
    let trail = g.squads[0].trail.clone();
    assert_eq!(trail.len(), 2);
    assert!(via(&mut g, &[1], [8., 2.], None).is_err());
    g.command(
        0,
        Command::Form {
            ids: vec![1],
            formation: Formation::Wedge,
        },
    )
    .unwrap();
    assert_eq!(g.squads[0].trail, trail);
    let mut g = Game::restore(&g.snapshot()).unwrap();
    let mut visited = 0;
    for _ in 0..900 {
        let u = &g.squads[0];
        if u.trail.len() == 1 {
            visited |= 1;
        }
        if u.target == Some(Target::Castle) {
            assert!((u.at[1] + 27.).abs() < 1.6);
            visited |= 2;
            break;
        }
        g.step(1);
    }
    assert_eq!(visited, 3);
}

#[test]
fn holding_and_new_orders_cancel_the_whole_itinerary() {
    let mut g = Game::duel_with(Landscape::Forst, 0, true);
    via(&mut g, &[1, 2], [9., -10.], None).unwrap();
    via(&mut g, &[1, 2], [16., -27.], None).unwrap();
    g.command(0, Command::Hold { ids: vec![1] }).unwrap();
    assert!(g.squads[0].trail.is_empty());
    assert_eq!(g.squads[1].trail.len(), 1);
    let at = g.squads[0].at;
    g.march(0, &[2], [8., 4.], None).unwrap();
    assert!(g.squads[1].trail.is_empty());
    g.step(90);
    assert_eq!(at, g.squads[0].at);
}

#[test]
fn a_group_order_is_atomic_and_obeys_the_truce_and_limit() {
    let mut g = Game::duel_with(Landscape::Forst, 60, true);
    g.march(0, &[1, 2], [8., -9.], None).unwrap();
    let ready = g.clone();
    assert!(via(&mut g, &[1, 2], [16., -27.], None).is_err());
    assert!(via(&mut g, &[1, 4], [8., 4.], None).is_err());
    assert_eq!(g, ready);
    for x in 0..6 {
        via(&mut g, &[2], [6. + x as f32, -6.], None).unwrap();
    }
    let before = g.clone();
    assert!(via(&mut g, &[1, 2], [8., -11.], None).is_err());
    assert_eq!(g, before);
}

#[test]
fn the_last_order_follows_a_moving_enemy_only_after_the_detour() {
    let mut g = Game::duel_with(Landscape::Forst, 0, false);
    g.march(0, &[1], [8., -11.], None).unwrap();
    via(&mut g, &[1], [0., 0.], Some(Target::Squad { id: 4 })).unwrap();
    assert_eq!(g.squads[0].target, None);
    g.march(1, &[4], [21., 24.], None).unwrap();
    g.step(130);
    assert_eq!(g.squads[0].target, Some(Target::Squad { id: 4 }));
    assert!(g.squads[0].path.last().unwrap()[1] > 8.);
}
