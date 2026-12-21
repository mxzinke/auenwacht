use auenwacht_engine::*;

fn run(game: &mut Game, input: &str) {
    apply(game, 0, input).unwrap_or_else(|e| panic!("{input}: {e}"));
}

#[test]
fn the_host_owns_the_clock_and_the_players_own_their_commands() {
    let mut g = Game::duel();
    let stock = g.towns[1].stock;
    assert_eq!(stock, g.towns[0].stock);
    run(&mut g, r#"{"type":"trade","deal":0}"#);
    assert_eq!(g.towns[1].stock, stock);
    assert_eq!(g.towns[0].stock[WOOD], stock[WOOD] - 6);
    let unchanged = g.snapshot();
    for cmd in [
        r#"{"type":"trade","deal":99999}"#,
        r#"{"type":"trade","deal":1,"side":1}"#,
        r#"{"type":"march","ids":[4],"at":[1,2]}"#,
        r#"{"type":"march","ids":[1],"at":[25,3]}"#,
        r#"{"type":"envoy"}"#,
        r#"{"type":"horn"}"#,
        r#"{"type":"build","at":[999,0],"kind":"tower"}"#,
        r#"{"type":"build","at":[32,4],"kind":"house"}"#,
        r#"{"type":"demolish","site":0}"#,
        r#"{"type":"toggle","site":1}"#,
    ] {
        assert!(apply(&mut g, 0, cmd).is_err(), "{cmd}");
        assert_eq!(unchanged, g.snapshot());
    }
    assert!(Game::restore(&unchanged).is_err());
    g.step(g.truce);
    run(&mut g, r#"{"type":"march","ids":[1],"at":[23,3]}"#);
    g.step(50);
    assert!(g.squads[0].at[0] > 11.);
    g.command(1, Command::Surrender).unwrap();
    let after = g.snapshot();
    g.step(300);
    assert_eq!(g.snapshot(), after);
    assert_eq!(g.winner, Some(0));
}

#[test]
fn repeatable_save_in_the_middle_of_a_raid() {
    let mut a = Game::new(Mode::Campaign, Landscape::Aue);
    run(&mut a, r#"{"type":"horn"}"#);
    a.step(99);
    assert!(a.raid);
    let mut b = Game::restore(&a.snapshot()).unwrap();
    a.step(800);
    for _ in 0..400 {
        b.step(2);
    }
    assert_eq!(a, b);
    assert_eq!(a.wave, 1);
    assert!(!a.raid, "{:?}", a.squads);
    assert!(a.winner.is_none());
}

#[test]
fn economy_delivers_to_market_and_paving_improves_overlapping_routes() {
    let mut game = Game::new(Mode::Campaign, Landscape::Forst);
    let wood = game.towns[0].stock[WOOD];
    game.step(2);
    assert_eq!(wood, game.towns[0].stock[WOOD]);
    game.step(900);
    let before = game.towns[0].clone();
    assert!(before.produced[WOOD] >= 4);
    assert!(before.produced[GRAIN] >= 3);
    assert!(before.produced[FLOUR] >= 2);
    assert!(before.produced[BREAD] >= 4);
    assert_eq!(game.next_wave, 240 * HZ);
    run(&mut game, r#"{"type":"pave","site":4}"#);
    for i in [3, 4] {
        assert!(
            game.towns[0].buildings[i].as_ref().unwrap().travel
                < before.buildings[i].as_ref().unwrap().travel
        );
    }
    assert!(game.command(0, Command::Pave { site: 4 }).is_err());
    assert!(game.next_wave > game.tick);
}

#[test]
fn smith_spears_archers_mail_and_walls() {
    for map in [Landscape::Forst, Landscape::Aue] {
        let mut game = Game::new(Mode::Free, map);
        run(
            &mut game,
            r#"{"type":"build","kind":"smithy","at":[4.5,6.0]}"#,
        );
        assert!(game.command(0, Command::Order { job: Job::Bow }).is_err());
        game.step(180);
        assert!(game.towns[0].has(Kind::Smithy));
        for job in [Job::Shield, Job::Mail, Job::Bow] {
            game.command(0, Command::Order { job }).unwrap();
        }
        game.step(400);
        assert_eq!(game.army(0), (4, 1, 1));
        assert_eq!(game.towns[0].residents, 21);
        run(
            &mut game,
            r#"{"type":"wall","kind":"stone","a":[-12,16],"b":[-7,16]}"#,
        );
        run(
            &mut game,
            r#"{"type":"wall","kind":"gate","a":[-7,16],"b":[-4,16]}"#,
        );
        let id = game.towns[0].walls.last().unwrap().id;
        game.command(0, Command::Open { id }).unwrap();
        assert!(game.towns[0].walls.last().unwrap().open);
        run(
            &mut game,
            r#"{"type":"form","formation":"shield","ids":[1,2]}"#,
        );
        run(&mut game, r#"{"type":"march","ids":[1,2],"at":[-4,14]}"#);
        game.step(350);
        assert!(game.squads[0].at[1] > 13.);
        assert_eq!(game.squads[0].formation, Formation::Shield);
        assert_eq!(game.next_wave, 0);
    }
}
#[test]
fn a_treaty_needs_real_production_but_can_win_without_a_battle() {
    for map in [Landscape::Aue, Landscape::Forst] {
        let mut g = Game::new(Mode::Campaign, map);
        g.command(0, Command::Envoy).unwrap();
        assert!(g.command(0, Command::Envoy).is_err());
        g.step(ENVOY_TICKS);
        assert!(g.command(0, Command::Envoy).unwrap_err().contains("Mine"));
        g.command(
            0,
            Command::Build {
                facing: None,
                kind: Kind::Mine,
                at: [4., -10.],
            },
        )
        .unwrap();
        g.command(
            0,
            Command::Build {
                facing: None,
                kind: Kind::Bakery,
                at: [4.5, 6.],
            },
        )
        .unwrap();
        g.step(760);
        assert!(g.towns[0].produced[IRON] >= 4);
        g.command(0, Command::Envoy).unwrap();
        g.step(ENVOY_TICKS);
        for _ in 0..2 {
            g.command(0, Command::Trade { deal: 1 }).unwrap();
        }
        let t = &g.towns[0];
        assert_eq!(t.seals, 2);
        assert!(t.stock[IRON] >= 5, "{:?}", t.stock);
        g.command(0, Command::Envoy).unwrap();
        g.step(ENVOY_TICKS);
        assert_eq!(g.winner, Some(0));
        assert_eq!(g.ending, "pact");
        assert_eq!(g.wave, 0);
        g.command(0, Command::Continue).unwrap();
        assert_eq!(g.mode, Mode::Free);
        assert_eq!(g.winner, None);
    }
}

#[test]
fn a_field_army_can_siege_an_opposing_castle() {
    for map in [Landscape::Aue, Landscape::Forst] {
        let mut g = Game::new(Mode::Duel, map);
        g.step(g.truce);
        // Keep the rival companies away while we test whether movement and
        // automatic targeting at the gate work on either landscape.
        g.squads.retain(|u| u.side == 0);
        g.muster(0, Job::Ram);
        let ids = g.squads.iter().map(|u| u.id).collect();
        g.command(
            0,
            Command::March {
                ids,
                at: [0., 0.],
                target: Some(Target::Castle),
            },
        )
        .unwrap();
        g.step(1250);
        assert_eq!(g.winner, Some(0), "{:?} {:?}", g.squads, g.towns[1].castle);
    }
}
