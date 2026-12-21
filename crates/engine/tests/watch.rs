use auenwacht_engine::*;

fn tower(game: &mut Game) -> usize {
    game.command(
        0,
        Command::Build {
            facing: None,
            kind: Kind::Tower,
            at: [4., -10.],
        },
    )
    .unwrap();
    game.step(600);
    let list = &game.towns[0].buildings;
    list.iter()
        .position(|b| {
            b.as_ref()
                .is_some_and(|b| b.kind == Kind::Tower && b.built())
        })
        .unwrap()
}

#[test]
fn the_wehrgang_needs_a_stair_and_a_living_company() {
    for land in [Landscape::Forst, Landscape::Aue] {
        let mut game = Game::new(Mode::Free, land);
        let post = Command::Station { id: 3, site: 0 };
        assert!(game.command(0, post.clone()).is_err());
        game.command(0, Command::Order { job: Job::Keep }).unwrap();
        game.step(260);
        assert!(
            game.command(0, Command::Station { id: 1, site: 0 })
                .is_err()
        );
        assert!(
            game.command(
                0,
                Command::Station {
                    id: 3,
                    site: usize::MAX
                }
            )
            .is_err()
        );
        let before = game.squads[2].at;
        game.command(0, post).unwrap();
        assert_eq!(game.squads[2].at, before);
        assert_eq!(game.squads[2].entrance, None);
        assert_eq!(game.squads[2].station, Some(0));
        assert_eq!(Game::restore(&game.snapshot()).unwrap(), game);
        game.step(300);
        let archer = &game.squads[2];
        assert_eq!(archer.at, [-3.344, -9.669]);
        let door = archer.entrance.unwrap();
        assert_eq!(Game::restore(&game.snapshot()).unwrap(), game);
        game.command(
            0,
            Command::March {
                ids: vec![3],
                at: [0., 0.],
                target: None,
            },
        )
        .unwrap();
        assert_eq!(game.squads[2].at, door);
        assert_eq!(game.squads[2].entrance, None);
        assert_eq!(game.squads[2].station, None);
        assert!(!game.squads[2].path.is_empty());
    }
}

#[test]
fn a_reservation_survives_reload_and_can_be_recalled() {
    let mut game = Game::new(Mode::Free, Landscape::Forst);
    let site = tower(&mut game);
    let request = Command::Station { id: 3, site };
    game.command(0, request.clone()).unwrap();
    game.step(16);
    let mut resumed = Game::restore(&game.snapshot()).unwrap();
    game.step(280);
    resumed.step(280);
    assert_eq!(resumed, game);
    let entrance = game.squads[2].entrance.unwrap();
    let before = game.snapshot();
    assert!(game.command(0, request).is_err());
    assert!(game.command(0, Command::Demolish { site }).is_err());
    assert_eq!(game.snapshot(), before);
    game.command(0, Command::Withdraw { id: 3 }).unwrap();
    assert_eq!(game.squads[2].at, entrance);
    game.command(0, Command::Demolish { site }).unwrap();
}

#[test]
fn the_tower_shelters_the_bowmen_but_its_fall_wounds_them() {
    let mut g = Game::duel();
    let site = tower(&mut g);
    assert!(g.command(1, Command::Station { id: 3, site }).is_err());
    g.command(0, Command::Station { id: 3, site }).unwrap();
    g.step(220);
    assert!(g.squads[2].entrance.is_some());
    let aim = g.squads[2].at;
    g.squads[3].at = [5.5, -10.];
    g.towns[0].buildings[site].as_mut().unwrap().hp = 1;
    g.command(
        1,
        Command::March {
            ids: vec![4],
            at: aim,
            target: Some(Target::Squad { id: 3 }),
        },
    )
    .unwrap();
    assert_eq!(g.squads[3].target, Some(Target::Tower { site }));
    g.step(1);
    assert!(g.towns[0].buildings[site].is_none());
    assert_eq!(g.squads[2].hp, 0);
    assert_eq!(g.squads[2].wounded, 620);
    assert!(g.squads[2].entrance.is_none());
    assert!(g.squads[2].station.is_none());
}

#[test]
fn parapet_arrows_reach_farther_than_field_bows() {
    let mut g = Game::duel();
    let site = tower(&mut g);
    g.command(0, Command::Station { id: 3, site }).unwrap();
    g.step(250);
    g.squads[3].at = [14., -10.];
    g.squads[3].holding = true;
    let mut field = g.clone();
    field.command(0, Command::Withdraw { id: 3 }).unwrap();
    field.squads[2].at = g.squads[2].at;
    field.step(48);
    g.step(48);
    assert!(g.squads[3].hp < field.squads[3].hp);
}
