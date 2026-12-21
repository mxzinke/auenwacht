//! Playable openings without privileged setup. The only tools here are the
//! orders a human can issue and the public simulation clock. The peaceful
//! ending is covered separately in session.rs.
use auenwacht_engine::*;

fn founding(mode: Mode, land: Landscape) -> Game {
    let mut game = Game::new(mode, land);
    for (kind, at) in [
        (Kind::Smithy, [4.5, 6.]),
        (Kind::Mine, [4., -10.]),
        (Kind::House, [-8.5, 8.]),
    ] {
        game.command(
            0,
            Command::Build {
                kind,
                at,
                facing: None,
            },
        )
        .unwrap();
    }
    game
}

fn living(game: &Game) -> Vec<u32> {
    game.squads
        .iter()
        .filter(|u| u.side == 0 && u.hp > 0)
        .map(|u| u.id)
        .collect()
}

fn commission(game: &mut Game, orders: &mut &[Job]) {
    if let Some((&job, rest)) = orders.split_first()
        && game.command(0, Command::Order { job }).is_ok()
    {
        *orders = rest;
    }
}

#[test]
fn the_three_attacks_can_be_survived_with_local_weapons_and_a_keep() {
    for land in [Landscape::Forst, Landscape::Aue] {
        let mut game = founding(Mode::Campaign, land);
        let mut orders: &[Job] = &[
            Job::Bow,
            Job::Shield,
            Job::Mail,
            Job::Keep,
            Job::Spear,
            Job::Infirmary,
            Job::Shield,
            Job::Shield,
        ];
        for _ in 0..48 {
            commission(&mut game, &mut orders);
            game.step(5 * HZ);
        }
        assert!(game.towns[0].keep);
        assert!(game.towns[0].infirmary);
        game.step(700 * HZ);
        assert_eq!(game.winner, Some(0));
        assert_eq!(game.ending, "defense");
        assert_eq!(game.wave, 3);
    }
}

#[test]
fn a_prepared_siege_can_take_the_guarded_castle() {
    for land in [Landscape::Forst, Landscape::Aue] {
        let mut game = founding(Mode::Campaign, land);
        let mut orders: &[Job] = &[
            Job::Ram,
            Job::Spear,
            Job::Shield,
            Job::Mail,
            Job::Shield,
            Job::Mail,
        ];
        for _ in 0..33 {
            commission(&mut game, &mut orders);
            game.step(5 * HZ);
        }
        assert!(
            game.squads
                .iter()
                .any(|u| u.side == 0 && u.kind == Job::Ram)
        );
        assert_eq!(game.army(0).0, 5);
        game.command(
            0,
            Command::March {
                ids: living(&game),
                at: [0., 0.],
                target: Some(Target::Castle),
            },
        )
        .unwrap();
        game.step(120 * HZ);
        assert_eq!(game.winner, Some(0));
        assert_eq!(game.ending, "castle");
    }
}

#[test]
fn taking_both_flanks_can_defeat_the_captain() {
    for land in [Landscape::Forst, Landscape::Aue] {
        let mut g = founding(Mode::Skirmish, land);
        let mut orders: &[Job] = &[
            Job::Bow,
            Job::Shield,
            Job::Mail,
            Job::Spear,
            Job::Shield,
            Job::Spear,
            Job::Mail,
            Job::Shield,
            Job::Shield,
        ];
        for sec in (0..600).step_by(5) {
            if g.winner.is_some() {
                break;
            }
            commission(&mut g, &mut orders);
            if sec == 120 {
                g.command(
                    0,
                    Command::Build {
                        facing: None,
                        kind: Kind::House,
                        at: [-14., 9.],
                    },
                )
                .unwrap();
            }
            if sec >= 60 && sec % 15 == 0 {
                for (i, id) in living(&g).into_iter().enumerate() {
                    let at = POSTS[if i % 2 == 0 { 2 } else { 0 }];
                    let u = g.squads.iter().find(|u| u.id == id).unwrap();
                    if !u.path.is_empty() || (u.at[1] - at[1]).abs() < 3. {
                        continue;
                    }
                    g.command(
                        0,
                        Command::March {
                            ids: vec![id],
                            at,
                            target: None,
                        },
                    )
                    .unwrap();
                }
            }
            g.step(5 * HZ);
        }
        assert_eq!(g.winner, Some(0), "{land:?}");
        assert_eq!(g.ending, "banners");
    }
}
