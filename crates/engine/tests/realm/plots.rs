//! Thieves, torches, talking barrels and an insufferable prisoner.
use super::*;

/// Mischief number `turn` is about to begin.
fn trouble(turn: u32, night: bool) -> Game {
    let mut g = village();
    endow(&mut g);
    g.next_wave = u32::MAX;
    while (1650..3300).contains(&(g.tick % 6000)) != night {
        g.step(HZ);
        g.next_wave = u32::MAX;
    }
    brew(&mut g, turn);
    g
}
fn brew(g: &mut Game, turn: u32) {
    let p = &mut g.realm.as_mut().unwrap().plots;
    p.count = turn;
    p.next = g.tick + 1;
    g.step(HZ + 1);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), *g);
}
fn plot(g: &Game) -> Option<&Plot> {
    chart(g).plots.current.as_ref()
}
fn until(g: &mut Game, seconds: u32, done: impl Fn(&Game) -> bool) {
    for _ in 0..seconds {
        if done(g) {
            assert_eq!(Game::restore(&g.snapshot()).unwrap(), *g);
            return;
        }
        g.step(HZ);
        g.next_wave = u32::MAX;
    }
    panic!("{:?} {:?}", chart(g).plots, g.squads);
}
/// A company of our own, wherever the story needs it.
fn post(g: &mut Game, at: [f32; 2]) {
    let u = &mut g.squads[0];
    (u.at, u.hp) = (at, 120);
    u.path.clear();
    u.post = None;
    u.target = None;
}
fn parley(g: &mut Game, choice: usize) -> Result<(), String> {
    g.command(
        0,
        Command::Deed {
            deed: Deed::Parley { choice },
        },
    )
}

#[test]
fn thieves_get_away_with_the_goods_unless_somebody_cuts_them_off() {
    let mut g = trouble(0, false);
    let p = plot(&g).unwrap().clone();
    assert_eq!((p.kind, p.step), (Ruse::Thieves, Move::Creeping));
    assert!(!g.raid && p.band >= 2);
    post(&mut g, VILLAGE);
    let before = g.towns[0].stock;
    until(&mut g, 150, |g| plot(g).unwrap().step == Move::Fleeing);
    let sack = plot(&g).unwrap().sack;
    let good = sack.iter().position(|&n| n > 0).unwrap();
    assert!(sack[good] >= 3 && before[good] > 0);
    let mut lucky = g.clone();
    until(&mut lucky, 100, |g| plot(g).is_none());
    assert_eq!(chart(&lucky).plots.foiled, 0);
    assert!(lucky.squads.iter().all(|u| !p.men.contains(&u.id)));
    // The other way round: somebody waits on their road.
    let renown = chart(&g).renown;
    for u in g.squads.iter_mut().filter(|u| p.men.contains(&u.id)) {
        u.hp = 10;
    }
    let at = g.squads.iter().find(|u| p.men.contains(&u.id)).unwrap().at;
    post(&mut g, at);
    let left = g.towns[0].stock[good];
    until(&mut g, 60, |g| plot(g).is_none());
    assert_eq!(chart(&g).plots.foiled, 1);
    assert!(chart(&g).renown > renown);
    assert!(g.towns[0].stock[good] > left);
}

#[test]
fn a_fire_is_fought_by_whoever_is_near_and_costs_a_roof_otherwise() {
    let mut g = trouble(3, true);
    let p = plot(&g).unwrap().clone();
    assert_eq!(p.kind, Ruse::Torches);
    post(&mut g, VILLAGE);
    until(&mut g, 150, |g| !chart(g).plots.blazes.is_empty());
    let site = p.site.unwrap();
    assert!(g.towns[0].buildings[site].as_ref().unwrap().disruption > 0);
    let mut saved = g.clone();
    post(&mut saved, p.at);
    until(&mut saved, 30, |g| chart(g).plots.blazes.is_empty());
    assert!(saved.towns[0].buildings[site].is_some());
    let mut gentle = g.clone();
    gentle.calm = true;
    gentle.towns[0].residents = 0;
    until(&mut gentle, 120, |g| chart(g).plots.blazes.is_empty());
    let b = gentle.towns[0].buildings[site].as_ref().unwrap();
    assert!(b.disruption > 60 * HZ);
    g.realm.as_mut().unwrap().tide = hard_times();
    until(&mut g, 120, |g| chart(g).plots.blazes.is_empty());
    assert!(g.towns[0].buildings[site].is_none());
}

#[test]
fn a_barrel_that_sneezes_is_worth_a_second_look() {
    // Count by five and the land decide the story. Odd ones are honest.
    let tale = |odd: usize| {
        (0..8)
            .map(|k| trouble(1 + 7 * k, false))
            .find(|g| plot(g).unwrap().clue % 2 == odd)
            .unwrap()
    };
    let mut honest = tale(1);
    // The wagon needs room for itself, its ox and a merchant with a belly.
    let stand = plot(&honest).unwrap().at;
    for b in honest.towns[0].buildings.iter().flatten() {
        let gap = (b.at[0] - stand[0]).hypot(b.at[1] - stand[1]);
        assert!(gap > b.kind.radius() + 1.8);
    }
    let bread = honest.towns[0].stock[BREAD];
    parley(&mut honest, 0).unwrap();
    assert_eq!(honest.towns[0].stock[BREAD], bread + 10);
    assert!(plot(&honest).is_none() && parley(&mut honest, 0).is_err());

    let sly = tale(0);
    assert!(parley(&mut sly.clone(), 7).is_err());
    let mut wary = sly.clone();
    parley(&mut wary, 2).unwrap();
    assert!(plot(&wary).is_none());
    let mut unguarded = sly.clone();
    post(&mut unguarded, VILLAGE);
    assert!(parley(&mut unguarded, 1).is_err());
    let mut caught = sly.clone();
    post(&mut caught, [-6., -5.]);
    parley(&mut caught, 1).unwrap();
    until(&mut caught, 90, |g| plot(g).is_none());
    assert_eq!(chart(&caught).plots.foiled, 1);
    let mut fooled = sly;
    post(&mut fooled, VILLAGE);
    fooled.towns[0].castle = 0;
    parley(&mut fooled, 0).unwrap();
    assert_eq!(plot(&fooled).unwrap().men.len(), 3);
    until(&mut fooled, 180, |g| plot(g).is_none());
    assert_eq!(Game::restore(&fooled.snapshot()).unwrap(), fooled);
}

#[test]
fn the_kidnappers_soon_regret_their_choice() {
    let mut g = village();
    endow(&mut g);
    deed(&mut g, Deed::Appoint { master: 0 });
    g.next_wave = u32::MAX;
    brew(&mut g, 2);
    let p = plot(&g).unwrap().clone();
    assert_eq!((p.kind, p.step), (Ruse::Hostage, Move::Asking));
    let church = Command::Build {
        kind: Kind::Church,
        at: [-8.5, 9.5],
        facing: None,
    };
    assert!(g.command(0, church).unwrap_err().contains("Räuberlager"));
    assert!(
        g.command(
            0,
            Command::Deed {
                deed: Deed::Dismiss
            }
        )
        .is_err()
    );
    let mut paid = g.clone();
    let coins = paid.towns[0].stock[COINS];
    parley(&mut paid, 0).unwrap();
    assert_eq!(paid.towns[0].stock[COINS] + p.ransom as u32, coins);
    assert!(plot(&paid).is_none());
    // Those who can wait are paid for taking him back.
    let mut patient = g.clone();
    until(&mut patient, 200, |g| {
        plot(g).is_none_or(|q| q.ransom < p.ransom)
    });
    assert!(plot(&patient).is_some());
    until(&mut patient, 200, |g| plot(g).is_none());
    assert!(
        chart(&patient)
            .annals
            .iter()
            .any(|e| e.text.contains("bitten nur um Ruhe"))
    );
    // Or fetched, if the guards of the den are no match.
    let den = p.place.unwrap();
    g.squads.retain(|u| u.side == 0);
    let renown = chart(&g).renown;
    post(&mut g, p.at);
    g.step(2 * HZ);
    assert!(plot(&g).is_none() && chart(&g).renown > renown);
    assert!(chart(&g).visits[den].known);
}

#[test]
fn a_foe_without_breakfast_brings_fewer_men() {
    let mut g = village();
    endow(&mut g);
    g.next_wave = u32::MAX;
    g.realm.as_mut().unwrap().feuds.next = g.tick + 1;
    until(&mut g, 60, |g| chart(g).plots.convoy.is_some());
    let host = chart(&g).feuds.current.as_ref().unwrap().host.len();
    // Left alone it reaches the host well before the march.
    let mut idle = g.clone();
    post(&mut idle, [-6., -5.]);
    until(&mut idle, 160, |g| chart(g).plots.convoy.is_none());
    let f = chart(&idle).feuds.current.as_ref().unwrap();
    assert_eq!((f.stage, f.host.len()), (Advance::Declared, host));
    // Beyond the reach of the den it set out from.
    g.step(25 * HZ);
    let c = chart(&g).plots.convoy.clone().unwrap();
    for u in g.squads.iter_mut().filter(|u| c.guards.contains(&u.id)) {
        u.hp = 8;
    }
    let bread = g.towns[0].stock[BREAD];
    post(&mut g, c.at);
    until(&mut g, 40, |g| chart(g).plots.convoy.is_none());
    assert!(chart(&g).feuds.current.as_ref().unwrap().host.len() < host);
    assert!(g.towns[0].stock[BREAD] > bread);
    assert!(g.squads.iter().all(|u| !c.guards.contains(&u.id)));
}

#[test]
fn a_sworn_robber_keeps_his_word() {
    let mut g = village();
    endow(&mut g);
    deed(&mut g, Deed::Appoint { master: 0 });
    g.next_wave = u32::MAX;
    let mut later = g.clone();
    brew(&mut g, 2);
    assert_eq!(plot(&g).unwrap().kind, Ruse::Hostage);
    // Whoever is held when Kunz swears comes home without a ransom.
    let coins = g.towns[0].stock[COINS];
    let ransom = plot(&g).unwrap().ransom as u32;
    g.realm.as_mut().unwrap().feuds.foes[0].sworn = true;
    until(&mut g, 3, |g| plot(g).is_none());
    // Wages may fall due meanwhile; the ransom is not paid.
    assert!(plot(&g).is_none() && g.towns[0].stock[COINS] + ransom > coins);
    // And nobody is taken afterwards.
    later.realm.as_mut().unwrap().feuds.foes[0].sworn = true;
    brew(&mut later, 2);
    assert!(plot(&later).is_none_or(|p| p.kind != Ruse::Hostage));
}
