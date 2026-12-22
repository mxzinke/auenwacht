use super::*;

fn avenue() -> Game {
    let mut g = found();
    g.towns[0].stock = basic([100, 100, 100, 0, 100, 50, 5]);
    g.realm.as_mut().unwrap().renown = 24;
    g.command(
        0,
        Command::Street {
            at: [-16., -2.5],
            facing: 0,
            count: 3,
        },
    )
    .unwrap();
    finish(&mut g);
    for option in 0..3 {
        deed(
            &mut g,
            Deed::Settle {
                site: option + 1,
                option,
            },
        );
    }
    assert_eq!(g.towns[0].residents, 15);
    g
}

#[test]
fn three_trades_pay_duty_in_one_lane_and_do_not_work_through_a_closed_door() {
    let mut g = avenue();
    let before = g.towns[0].stock;
    assert!(g.command(0, Command::Demolish { site: 1 }).is_err());
    assert!(
        g.command(
            0,
            Command::Deed {
                deed: Deed::Settle { site: 2, option: 0 }
            }
        )
        .is_err()
    );
    assert!(
        g.command(
            0,
            Command::Deed {
                deed: Deed::Grant { option: 0 }
            }
        )
        .is_err()
    );
    g.step(60 * HZ - 1);
    assert_eq!(chart(&g).guilds.wares, [0; 3]);
    let mut restored = Game::restore(&g.snapshot()).unwrap();
    for state in [&mut g, &mut restored] {
        state.step(1);
        assert_eq!(chart(state).guilds.wares, [1, 1, 1]);
        assert_eq!(chart(state).guilds.taxes, 6);
        for (i, cost) in [(WOOD, 5), (STONE, 4), (IRON, 2), (GRAIN, 3)] {
            assert_eq!(before[i] - state.towns[0].stock[i], cost);
        }
        state.command(0, Command::Toggle { site: 2 }).unwrap();
        state.step(60 * HZ);
        assert_eq!(chart(state).guilds.wares, [2, 1, 2]);
        assert_eq!(chart(state).guilds.taxes, 8);
        deed(state, Deed::Leave { site: 2 });
        assert_eq!(state.towns[0].residents, 12);
        state.command(0, Command::Demolish { site: 2 }).unwrap();
        state.step(60 * HZ);
        assert_eq!(chart(state).guilds.wares, [3, 1, 3]);
        assert_eq!(chart(state).guilds.taxes, 10);
        deed(state, Deed::Grant { option: 0 });
        assert_eq!(chart(state).guilds.wares, [0, 1, 3]);
        assert_eq!(chart(state).guilds.until[0], state.tick + 240 * HZ);
        assert!(
            state
                .command(
                    0,
                    Command::Deed {
                        deed: Deed::Grant { option: 0 }
                    }
                )
                .is_err()
        );
        let food = state.towns[0].spent[BREAD];
        // Exactly one meal lies ahead.
        state.step(45 * HZ - state.tick % (45 * HZ));
        assert_eq!(state.towns[0].spent[BREAD] - food, 3);
    }
    assert_eq!(g, restored);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}
#[test]
fn a_new_family_needs_a_home_and_three_places_and_can_earn_its_first_coin_without_a_grant() {
    let mut g = village();
    let offer = Deed::Settle { site: 3, option: 1 };
    assert!(g.command(0, Command::Deed { deed: offer }).is_err());
    endow(&mut g);
    order(&mut g, Kind::House, [-13., 11.]);
    finish(&mut g);
    let people = g.towns[0].residents;
    deed(&mut g, offer);
    assert_eq!(g.towns[0].residents, people + 3);
    g.towns[0].stock[COINS] = 20;
    g.step(60 * HZ);
    assert_eq!(chart(&g).guilds.wares, [0, 1, 0]);
    assert_eq!(chart(&g).guilds.taxes, 1);
    let mut broken = g.clone();
    broken.towns[0].buildings[3]
        .as_mut()
        .unwrap()
        .guild
        .as_mut()
        .unwrap()
        .trade = 3;
    assert!(Game::restore(&broken.snapshot()).is_err());
    g.towns[0].buildings[0].as_mut().unwrap().guild =
        g.towns[0].buildings[3].as_ref().unwrap().guild.clone();
    assert!(Game::restore(&g.snapshot()).is_err());
}

#[test]
fn better_wheels_increase_throughput_and_the_stone_cladding_holds_the_gate() {
    let mut bare = village();
    bare.wave = 5;
    bare.next_wave = bare.tick + 42 * HZ;
    bare.towns[0].castle = 480;
    bare.realm.as_mut().unwrap().guilds.wares = [0, 3, 3];
    let mut clad = bare.clone();
    deed(&mut clad, Deed::Grant { option: 2 });
    deed(&mut clad, Deed::Grant { option: 1 });
    for g in [&mut bare, &mut clad] {
        g.step(42 * HZ);
        assert!(g.raid);
        let end = g.tick + 300 * HZ;
        while g.raid && g.tick < end {
            g.step(HZ)
        }
        assert!(!g.raid);
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), *g);
    }
    assert!(
        clad.towns[0].castle > bare.towns[0].castle,
        "{:?}",
        [clad.towns[0].castle, bare.towns[0].castle]
    );
    assert!(
        clad.towns[0].produced.iter().sum::<u32>() > bare.towns[0].produced.iter().sum::<u32>()
    );
}
