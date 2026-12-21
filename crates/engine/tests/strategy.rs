use auenwacht_engine::*;

fn mirrored([x, z]: [f32; 2]) -> [f32; 2] {
    [32. - x, 5. - z]
}
fn idle_duel() -> Game {
    let mut g = Game::duel();
    g.truce = 0;
    g.squads.clear();
    g
}
fn storm(g: &mut Game, side: usize) {
    let ids = g
        .squads
        .iter()
        .filter(|u| u.side == side && u.hp > 0)
        .map(|u| u.id)
        .collect();
    g.command(
        side,
        Command::March {
            ids,
            at: [0., 0.],
            target: Some(Target::Castle),
        },
    )
    .unwrap();
}

#[test]
fn the_countercastle_resists_an_immediate_rush() {
    for land in [Landscape::Forst, Landscape::Aue] {
        let mut g = Game::new(Mode::Campaign, land);
        g.command(
            0,
            Command::Form {
                ids: vec![1, 2, 3],
                formation: Formation::Wedge,
            },
        )
        .unwrap();
        storm(&mut g, 0);
        g.step(850);
        assert!(g.winner.is_none());
        assert!(g.towns[1].castle > 0);
        assert!(g.squads.iter().any(|u| u.side == 0 && u.hp < 120));
    }
}

#[test]
fn simultaneous_castle_loss_is_a_draw() {
    let mut g = idle_duel();
    for side in 0..2 {
        g.muster(side, Job::Spear);
        let u = g.squads.last_mut().unwrap();
        u.at = if side == 0 {
            [38.6, 10.4]
        } else {
            [-6.6, -5.4]
        };
        u.path.clear();
        g.towns[side].castle = 1;
        storm(&mut g, side);
    }
    g.step(1);
    assert_eq!(g.winner, Some(DRAW));
    assert_eq!(g.ending, "draw");
}

#[test]
fn an_order_to_hold_disables_the_watch_radius() {
    let mut g = idle_duel();
    g.muster(0, Job::Spear);
    g.muster(1, Job::Spear);
    for (i, u) in g.squads.iter_mut().enumerate() {
        u.at = [[0., 10.], [4.5, 10.]][i];
        u.path.clear();
    }
    for side in 0..2 {
        g.command(
            side,
            Command::Hold {
                ids: vec![g.squads[side].id],
            },
        )
        .unwrap();
    }
    g.step(60);
    assert_eq!(g.squads[1].hp, 120);
    let id = g.squads[0].id;
    g.command(0, Command::Guard { ids: vec![id] }).unwrap();
    g.step(70);
    assert!(g.squads[1].hp < 120);
    g.squads[1].at = [15., 15.];
    g.step(100);
    assert!(g.squads[0].at[0].abs() < 1.0);
}

#[test]
fn a_raid_interrupts_deliveries_without_destroying_the_workshop() {
    let mut g = idle_duel();
    let at = g.towns[1].buildings[4].as_ref().unwrap().at;
    g.muster(0, Job::Ram);
    let id = g.squads[0].id;
    g.squads[0].at = [at[0] - 2., at[1]];
    let old = g.towns[0].stock[WOOD];
    g.command(
        0,
        Command::March {
            ids: vec![id],
            at,
            target: Some(Target::Workshop { site: 4 }),
        },
    )
    .unwrap();
    g.step(80);
    let t = &g.towns[1];
    let b = t.buildings[4].as_ref().unwrap();
    let cargo = b.made;
    assert!(b.disruption > 0);
    assert_eq!(g.towns[0].stock[WOOD], old + 6);
    g.step(400);
    assert_eq!(g.towns[1].buildings[4].as_ref().unwrap().made, cargo);
    g.step(500);
    assert!(g.towns[1].buildings[4].as_ref().unwrap().made > cargo);
}

#[test]
fn repair_waits_until_the_attack_stops_and_a_lazaret_needs_bread() {
    let mut g = idle_duel();
    g.towns[0].castle = 200;
    g.towns[0].under_fire = 45;
    assert!(g.command(0, Command::Order { job: Job::Repair }).is_err());
    g.step(45);
    g.command(0, Command::Order { job: Job::Repair }).unwrap();
    g.towns[0].under_fire = 45;
    g.step(80);
    assert_eq!(g.towns[0].castle, 200);
    g.step(45);
    assert_eq!(g.towns[0].castle, 290);
    g.muster(0, Job::Spear);
    g.towns[0].infirmary = true;
    for (bread, hp) in [(0, 40), (3, 120)] {
        g.squads[0].hp = 0;
        g.squads[0].wounded = 1;
        g.towns[0].stock[BREAD] = bread;
        g.step(1);
        assert_eq!(g.squads[0].hp, hp);
        assert_eq!(g.towns[0].stock[BREAD], bread.saturating_sub(2));
    }
}

#[test]
fn the_trader_does_not_cancel_an_incoming_attack() {
    let mut g = Game::new(Mode::Campaign, Landscape::Aue);
    g.next_wave = 5;
    g.command(0, Command::Envoy).unwrap();
    g.step(8);
    assert!(g.raid);
    let left = g.towns[0].envoy;
    g.step(80);
    assert_eq!(left, g.towns[0].envoy);
}

fn check_sites(step: usize) {
    for map in [Landscape::Forst, Landscape::Aue] {
        let g = Game::new(Mode::Duel, map);
        for kind in [
            Kind::Mine,
            Kind::Tower,
            Kind::Farm,
            Kind::Quarry,
            Kind::Woodcutter,
        ] {
            for x in (-80..32).step_by(step) {
                for z in (-80..=90).step_by(step) {
                    let p = [x as f32 * 0.5, z as f32 * 0.5];
                    let outcomes = [p, mirrored(p)]
                        .into_iter()
                        .enumerate()
                        .map(|(side, at)| {
                            let mut copy = g.clone();
                            copy.command(
                                side,
                                Command::Build {
                                    kind,
                                    at,
                                    facing: None,
                                },
                            )
                            .ok()?;
                            let b = copy.towns[side].buildings.last()?.as_ref()?;
                            Some((b.travel, b.rich))
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(outcomes[0], outcomes[1], "{map:?} {kind:?} at {p:?}");
                }
            }
        }
    }
}

#[test]
fn symmetric_building_sites_and_route_times() {
    check_sites(19)
}

#[test]
#[ignore = "cargo test -p auenwacht-engine --release --test strategy -- --ignored"]
fn full_half_metre_sweep_of_both_build_areas() {
    check_sites(1)
}

#[test]
fn the_placement_preview_predicts_the_actual_haul_and_cost() {
    for land in [Landscape::Aue, Landscape::Forst] {
        let mut game = Game::new(Mode::Duel, land);
        for side in 0..2 {
            let at = if side == 0 {
                [4., -10.]
            } else {
                mirrored([4., -10.])
            };
            let order = Command::Build {
                facing: None,
                kind: Kind::Smithy,
                at,
            };
            let estimate: serde_json::Value =
                serde_json::from_str(&forecast(game.clone(), side, order.clone()).unwrap())
                    .unwrap();
            let slot = estimate["slot"].as_u64().unwrap() as usize;
            assert_eq!(
                estimate["price"],
                serde_json::json!(Kind::Smithy.plan().price)
            );
            assert!(
                game.towns[side]
                    .buildings
                    .get(slot)
                    .is_none_or(Option::is_none)
            );
            game.command(side, order.clone()).unwrap();
            assert_eq!(
                estimate["building"],
                serde_json::json!(game.towns[side].buildings[slot])
            );
            assert_eq!(
                forecast(game.clone(), side, order.clone()).unwrap_err(),
                game.command(side, order).unwrap_err()
            );
        }
    }
}
