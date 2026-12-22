use super::*;

#[test]
fn the_next_caravan_brings_fresh_offers_and_only_paid_trades_set_a_price() {
    let mut g = village();
    // Iron fetches its plain price in spring.
    g.step(960 * HZ - g.tick);
    g.towns[0].stock[IRON] = 0;
    assert!(g.command(0, Command::Trade { deal: 3 }).is_err());
    assert_eq!(chart(&g).borough.trades, [0; TRADES.len()]);
    g.towns[0].stock[IRON] = 60;
    g.towns[0].stock[COINS] = 10;
    for price in [3, 3, 3, 2, 2, 2, 1, 1] {
        let cash = g.towns[0].stock[COINS];
        g.command(0, Command::Trade { deal: 3 }).unwrap();
        assert_eq!(g.towns[0].stock[COINS] - cash, price);
    }
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    // A glut of iron doesn't bring down the price of stone or make
    // the merchants sell iron any cheaper to the player.
    for (deal, diff) in [(1, 3), (7, -4)] {
        let cash = g.towns[0].stock[COINS];
        g.command(0, Command::Trade { deal }).unwrap();
        assert_eq!(g.towns[0].stock[COINS] as i32 - cash as i32, diff);
    }
    g.step(240 * HZ - g.tick % (240 * HZ));
    g.towns[0].stock[COINS] = 10;
    assert_eq!(chart(&g).borough.trades, [0; TRADES.len()]);
    let cash = g.towns[0].stock[COINS];
    g.command(0, Command::Trade { deal: 3 }).unwrap();
    assert_eq!(g.towns[0].stock[COINS] - cash, 4);
    let mut fraud = g.clone();
    fraud.realm.as_mut().unwrap().borough.trades[1] = 7;
    assert!(Game::restore(&fraud.snapshot()).is_err());
}

#[test]
fn the_kitchen_charges_for_winter_meals_and_preserves_a_way_out_of_the_cold() {
    let mut g = found();
    let mut town = village();
    for seat in [&mut g, &mut town] {
        seat.tick = 720 * HZ - 1;
        seat.towns[0].stock[WOOD] = 6;
        seat.squads.retain(|u| u.id == 1);
        seat.towns[0].stock[BREAD] = 20;
        seat.next_wave = 850 * HZ;
        // Beloved lords receive a basket at this very hour.
        seat.realm.as_mut().unwrap().favour.value = 50;
    }
    let spent = g.towns[0].spent;
    g.step(1);
    assert_eq!(g.towns[0].spent[WOOD] - spent[WOOD], 1);
    assert_eq!(g.towns[0].stock[WOOD], 5);
    assert!(chart(&g).borough.cold);
    assert_eq!(g.towns[0].spent[BREAD] - spent[BREAD], 3);
    // Four mouths share a portion. Frost asks for a little more, and wood.
    let people = town.towns[0].residents;
    let whole = (people + 1).div_ceil(4);
    for (option, share) in [
        (0, whole.div_ceil(2)),
        (1, whole),
        (2, whole + whole.div_ceil(2)),
    ] {
        let wanted = share + people.div_ceil(10);
        let mut branch = town.clone();
        deed(&mut branch, Deed::Fare { option });
        assert_eq!(chart(&branch).borough.serving, 1);
        let ledgers = branch.towns[0].spent;
        branch.step(1);
        assert_eq!(chart(&branch).borough.serving, option as u8);
        assert_eq!(branch.towns[0].spent[BREAD] - ledgers[BREAD], wanted);
        assert_eq!(
            branch.towns[0].spent[WOOD] - ledgers[WOOD],
            people.div_ceil(3)
        );
        assert!(!chart(&branch).borough.cold);
        assert!(!chart(&branch).borough.short);
        assert_eq!(Game::restore(&branch.snapshot()).unwrap(), branch);
    }
    town.towns[0].stock[BREAD] = 2;
    deed(&mut town, Deed::Fare { option: 2 });
    town.step(1);
    assert_eq!(town.towns[0].stock[BREAD], 0);
    assert!(chart(&town).borough.short);
    assert!(
        town.command(
            0,
            Command::Deed {
                deed: Deed::Fare { option: 3 }
            }
        )
        .is_err()
    );
}

#[test]
fn only_a_meal_already_served_changes_the_workers_pace() {
    let mut g = village();
    g.step(45 * HZ - 1 - g.tick % (45 * HZ));
    let mut deliveries = vec![];
    for option in 0..3 {
        let mut branch = g.clone();
        let initial = branch.towns[0].produced;
        deed(&mut branch, Deed::Fare { option });
        branch.step(1);
        assert_eq!(chart(&branch).borough.serving, option as u8);
        // Issuing a cheaper order doesn't take today's meal back.
        deed(&mut branch, Deed::Fare { option: 0 });
        // A final snapshot can hide earlier deliveries if some carriers
        // are already on a new return trip. Integrate the amount delivered
        // over all 44 seconds instead.
        let mut available = 0;
        for _ in 0..44 * HZ {
            branch.step(1);
            available += branch.towns[0]
                .produced
                .iter()
                .zip(initial)
                .map(|(a, b)| a - b)
                .sum::<u32>();
        }
        assert_eq!(chart(&branch).borough.serving, option as u8);
        deliveries.push(available);
    }
    assert!(
        deliveries[0] < deliveries[1] && deliveries[1] < deliveries[2],
        "{deliveries:?}"
    );
}
