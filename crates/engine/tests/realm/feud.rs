//! Letters, camps, sieges and oaths.
use super::*;

fn challenged() -> Game {
    let mut g = village();
    endow(&mut g);
    go(&mut g, [-6., -5.]);
    // The bandits keep out of a quarrel between lords.
    g.next_wave = u32::MAX;
    g.realm.as_mut().unwrap().feuds.next = g.tick + 1;
    for _ in 0..200 {
        if chart(&g).feuds.current.is_some() {
            break;
        }
        g.step(HZ);
        g.next_wave = u32::MAX;
    }
    let f = chart(&g).feuds.current.as_ref().unwrap();
    assert_eq!((f.lord, f.stage, f.defied), (0, Advance::Declared, false));
    assert_eq!(chart(&g).feuds.letter.as_ref().unwrap().tone, Tone::Declare);
    g
}
fn until(g: &mut Game, stage: Advance) {
    for _ in 0..400 {
        if chart(g).feuds.current.as_ref().unwrap().stage == stage {
            assert_eq!(Game::restore(&g.snapshot()).unwrap(), *g);
            return;
        }
        g.step(HZ);
    }
    panic!("no {stage:?}");
}
fn letter(g: &Game) -> Tone {
    chart(g).feuds.letter.as_ref().unwrap().tone
}

#[test]
fn a_paid_lord_stays_at_home_and_asks_for_more_the_next_time() {
    let mut g = challenged();
    let demand = chart(&g).feuds.current.as_ref().unwrap().demand;
    let before = g.towns[0].stock;
    deed(
        &mut g,
        Deed::Answer {
            pay: true,
            plan: None,
        },
    );
    assert_eq!(before[COINS] - g.towns[0].stock[COINS], demand[COINS]);
    assert_eq!(letter(&g), Tone::Paid);
    assert!(chart(&g).feuds.current.is_none());
    let pay = Command::Deed {
        deed: Deed::Answer {
            pay: true,
            plan: None,
        },
    };
    assert!(g.command(0, pay).is_err());
    endow(&mut g);
    let wait = chart(&g).feuds.next - g.tick;
    assert!(wait > 300 * HZ);
    g.step(wait + 60 * HZ);
    g.towns[0].stock[COINS] = 0;
    let f = chart(&g).feuds.current.as_ref().unwrap();
    assert!(f.demand[COINS] > 14);
    let broke = Command::Deed {
        deed: Deed::Answer {
            pay: true,
            plan: None,
        },
    };
    assert!(g.command(0, broke).is_err());
}

#[test]
fn a_host_can_be_surprised_in_its_own_camp() {
    let mut g = challenged();
    deed(
        &mut g,
        Deed::Answer {
            pay: false,
            plan: None,
        },
    );
    // Somebody waits exactly where the tents are meant to stand.
    let mut twin = g.clone();
    until(&mut twin, Advance::Gathered);
    let spot = chart(&twin).feuds.current.as_ref().unwrap().camp.unwrap();
    twin = g.clone();
    while chart(&twin).feuds.current.as_ref().unwrap().stage == Advance::Declared {
        let u = twin.squads.iter_mut().find(|u| u.side == 0).unwrap();
        (u.at, u.path, u.holding) = (spot, vec![], true);
        twin.step(1);
    }
    let moved = chart(&twin).feuds.current.as_ref().unwrap().camp.unwrap();
    assert!((moved[0] - spot[0]).hypot(moved[1] - spot[1]) > 5.);

    until(&mut g, Advance::Gathered);
    assert!(!g.raid);
    let f = chart(&g).feuds.current.clone().unwrap();
    assert_eq!(f.attackers.len(), f.host.len());
    let camp = f.camp.unwrap();
    for id in &f.attackers {
        let u = g.squads.iter_mut().find(|u| u.id == *id).unwrap();
        assert!((u.at[0] - camp[0]).hypot(u.at[1] - camp[1]) < 10.);
        // Half asleep, for the sake of a short test.
        u.hp = 12;
    }
    let renown = chart(&g).renown;
    go(&mut g, camp);
    for _ in 0..90 {
        g.step(HZ);
        if chart(&g).feuds.current.is_none() {
            break;
        }
    }
    assert_eq!(letter(&g), Tone::Beaten);
    let toll = &chart(&g).feuds.letter.as_ref().unwrap().toll;
    assert!(!toll.stood.is_empty() && toll.foes as usize == f.host.len());
    assert_eq!(chart(&g).feuds.foes[0].beaten, 1);
    assert!(chart(&g).renown > renown);
    assert!(g.squads.iter().any(|u| u.routed) && !g.raid);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    g.step(20 * HZ);
    assert!(
        g.squads
            .iter()
            .all(|u| !u.routed && !f.attackers.contains(&u.id))
    );
}

#[test]
fn an_open_gate_costs_the_treasury_and_a_kettle_of_pitch_costs_the_enemy() {
    let mut g = challenged();
    until(&mut g, Advance::Marching);
    assert!(g.raid);
    g.squads.retain(|u| u.side == 1);
    for u in g.squads.iter_mut().filter(|u| !u.garrison) {
        u.hp = 120;
    }
    g.towns[0].castle = 90;
    let mut armed = g.clone();
    armed.towns[0].cauldron = true;
    armed.towns[0].castle = 480;
    armed.towns[0].stock[PITCH] = 40;
    for t in [&mut g, &mut armed] {
        for _ in 0..230 {
            t.step(HZ);
            if chart(t).feuds.current.is_none() {
                break;
            }
        }
        assert!(chart(t).feuds.current.is_none() && !t.raid);
    }
    assert_eq!(letter(&g), Tone::Triumph);
    assert!(g.towns[0].stock[COINS] < 90 && chart(&g).feuds.foes[0].smug);
    // One roof burns, but nobody else comes while the yard is swept.
    assert_eq!(chart(&g).plots.blazes.len(), 1);
    assert!(chart(&g).plots.next >= g.tick + 100 * HZ);
    assert_eq!(letter(&armed), Tone::Beaten);
    assert!(armed.towns[0].spent[PITCH] > 0);
}

#[test]
fn two_defeats_make_a_neighbour_of_a_robber() {
    let mut g = challenged();
    for tone in [Tone::Beaten, Tone::Oath] {
        until(&mut g, Advance::Marching);
        let men = chart(&g).feuds.current.clone().unwrap().attackers;
        for u in g.squads.iter_mut().filter(|u| men.contains(&u.id)) {
            u.hp = 1;
        }
        g.step(HZ);
        assert_eq!(letter(&g), tone);
        g.realm.as_mut().unwrap().feuds.next = g.tick + 30 * HZ;
        g.step(31 * HZ);
    }
    assert!(chart(&g).feuds.foes[0].sworn);
    assert_eq!(chart(&g).feuds.current.as_ref().unwrap().lord, 1);
}

#[test]
fn the_steward_shows_once_how_a_siege_is_met() {
    let led = |calm: bool, seasoned: bool| {
        let mut g = challenged();
        g.calm = calm;
        g.realm.as_mut().unwrap().feuds.foes[1].beaten = seasoned.into();
        until(&mut g, Advance::Marching);
        let r = g.realm.as_mut().unwrap();
        r.steward.guard = true;
        g.step(2 * HZ);
        let sorties = &chart(&g).steward.sorties;
        sorties.iter().any(|s| s.cause == Errantry::Raid)
    };
    assert!(led(false, false) && led(true, true));
    assert!(!led(false, true));
}

#[test]
fn the_letter_after_a_lost_siege_tells_where_the_wall_gave_way() {
    let mut g = challenged();
    g.realm.as_mut().unwrap().steward.guard = false;
    until(&mut g, Advance::Marching);
    for u in g.squads.iter_mut().filter(|u| u.side == 1) {
        u.hp = 120;
    }
    let own = chart(&g).feuds.current.as_ref().unwrap().toll.stood.clone();
    assert!(!own.is_empty());
    // One company dies early, the ring gives way, the keep follows.
    g.squads.iter_mut().find(|u| u.id == own[0]).unwrap().hp = 0;
    g.step(1);
    g.realm
        .as_mut()
        .unwrap()
        .feuds
        .current
        .as_mut()
        .unwrap()
        .toll
        .breach = Some((Fort::Timber, [-3., 2.], 70));
    g.towns[0].castle = 1;
    for _ in 0..200 {
        g.step(HZ);
        if chart(&g).feuds.current.is_none() {
            break;
        }
    }
    let l = chart(&g).feuds.letter.clone().unwrap();
    assert_eq!(l.tone, Tone::Triumph);
    assert!(l.toll.fallen.contains(&own[0]) && l.toll.stood == own);
    assert_eq!(l.toll.breach, Some((Fort::Timber, [-3., 2.], 70)));
    assert!(l.toll.lost[COINS] > 0 && l.toll.foes >= l.toll.slain);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}

#[test]
fn the_steward_takes_the_supply_train_when_told_to_and_then_holds_the_gate() {
    let mut g = challenged();
    // Whoever has fought a feud before takes the train himself.
    let mut old = g.clone();
    old.realm.as_mut().unwrap().feuds.foes[1].beaten = 1;
    for (plan, kept) in [(Tactic::Train, None), (Tactic::Gate, Some(Tactic::Gate))] {
        let mut t = old.clone();
        let plan = Some(plan);
        deed(&mut t, Deed::Answer { pay: false, plan });
        assert_eq!(chart(&t).feuds.current.as_ref().unwrap().plan, kept);
    }
    deed(
        &mut g,
        Deed::Answer {
            pay: false,
            plan: Some(Tactic::Train),
        },
    );
    for _ in 0..3 {
        g.muster(0, Job::Sword);
    }
    let foiled = chart(&g).plots.foiled;
    let mut out = false;
    for _ in 0..200 {
        g.step(HZ);
        out |= chart(&g)
            .steward
            .sorties
            .iter()
            .any(|s| s.cause == Errantry::Train);
        if chart(&g).feuds.current.as_ref().unwrap().stage != Advance::Declared {
            break;
        }
    }
    assert!(out && chart(&g).plots.foiled == foiled + 1);
    until(&mut g, Advance::Marching);
    g.step(3 * HZ);
    let sorties = &chart(&g).steward.sorties;
    assert!(sorties.iter().any(|s| s.cause == Errantry::Raid));
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}

#[test]
fn an_order_to_hold_the_gate_fetches_those_on_the_road_and_on_watch_elsewhere() {
    let mut g = challenged();
    let own: Vec<u32> = (0..3)
        .map(|_| {
            g.muster(0, Job::Sword);
            g.squads.last().unwrap().id
        })
        .collect();
    deed(
        &mut g,
        Deed::Answer {
            pay: false,
            plan: Some(Tactic::Gate),
        },
    );
    until(&mut g, Advance::Marching);
    // One was told to stay put, one is on his way to somewhere else.
    g.realm.as_mut().unwrap().steward.sorties.clear();
    let at = g.squads.iter().find(|u| u.id == own[1]).unwrap().at;
    g.march(0, &[own[1]], [at[0] - 6., at[1] - 2.], None)
        .unwrap();
    let posted = g.squads.iter_mut().find(|u| u.id == own[0]).unwrap();
    posted.holding = true;
    g.step(HZ);
    let sorties = &chart(&g).steward.sorties;
    for id in own {
        assert!(
            sorties
                .iter()
                .any(|s| s.squad == id && s.cause == Errantry::Raid)
        );
    }
}

#[test]
fn a_quiet_march_forgets_the_letter_and_older_severities_find_their_place() {
    let mut g = challenged();
    let ease = |on| Deed::Ease { on };
    deed(&mut g, ease(true));
    assert!(g.calm && chart(&g).feuds.current.is_none());
    assert!(chart(&g).feuds.next > g.tick + 600 * HZ && chart(&g).tide.heat == 0);
    // The next one comes all the same, only later and with a handful of men.
    g.realm.as_mut().unwrap().feuds.next = g.tick + 1;
    g.step(2 * HZ);
    let f = chart(&g).feuds.current.clone().unwrap();
    assert!(f.host.len() <= 5 && f.host.iter().all(|j| !j.engine()));
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    deed(&mut g, ease(false));
    g.step(HZ);
    assert!(!g.calm && chart(&g).tide.heat > 0);

    let aged = |trial: u8| {
        let mut old: serde_json::Value = serde_json::from_str(&g.snapshot()).unwrap();
        old["trial"] = trial.into();
        old["realm"].as_object_mut().unwrap().remove("tide");
        Game::restore(&old.to_string()).unwrap()
    };
    assert!(aged(0).calm && !aged(1).calm && !aged(2).calm);
    assert!(chart(&aged(2)).tide.skill > chart(&aged(1)).tide.skill);
}
