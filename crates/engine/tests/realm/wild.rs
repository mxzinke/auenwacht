//! Deer, hunters and wolves.
use super::table::{raise, spot, town};
use super::*;

fn game_left(g: &Game) -> u32 {
    let mut all = g.towns[0].buildings.iter().flatten();
    all.find(|b| b.kind == Kind::Hunter).unwrap().catch.unwrap()
}
fn wild(g: &Game) -> &Wild {
    &chart(g).wild
}
/// Severe enough that even a mild winter brings them once.
fn deep_winter(g: &mut Game) {
    g.realm.as_mut().unwrap().tide = hard_times();
    let winter = 7200;
    g.tick = g.tick / 9600 * 9600 + 9600 + winter + 60 * HZ;
    g.next_wave = u32::MAX;
    let r = g.realm.as_mut().unwrap();
    r.sky.until = u32::MAX;
    r.sky.snow = 60;
}
fn until(g: &mut Game, seconds: u32, done: impl Fn(&Game) -> bool) -> bool {
    for _ in 0..seconds {
        if done(g) {
            return true;
        }
        g.step(HZ);
        g.next_wave = u32::MAX;
        g.realm.as_mut().unwrap().sky.snow = 60;
        g.towns[0].stock[BREAD] = 60;
        g.towns[0].stock[WOOD] = 60;
    }
    done(g)
}

#[test]
fn a_hunter_feeds_the_town_until_the_woods_are_empty() {
    let mut g = town(&[]);
    let field = (-20..14)
        .flat_map(|x| (-26..14).map(move |z| [x as f32, z as f32]))
        .find_map(|at| {
            let facing = None;
            let kind = Kind::Hunter;
            let e = g.clone().command(0, Command::Build { kind, at, facing });
            e.err().filter(|e| e.contains("Wald"))
        });
    assert!(field.is_some(), "a lodge needs its woods");
    let at = spot(&g, Kind::Hunter);
    raise(&mut g, Kind::Hunter, at);
    assert_eq!(game_left(&g), 100);
    let before = g.towns[0].produced;
    for _ in 0..300 {
        g.step(HZ);
        g.next_wave = u32::MAX;
        g.towns[0].stock[BREAD] = 20;
        g.towns[0].stock[HIDES] = 0;
    }
    let made = |w: usize| g.towns[0].produced[w] - before[w];
    assert!(
        made(BREAD) >= 6 && made(HIDES) >= 4,
        "{:?}",
        g.towns[0].produced
    );
    let left = game_left(&g);
    assert!((20..95).contains(&left), "{left}");
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    // A rest does the woods good.
    for b in g.towns[0].buildings.iter_mut().flatten() {
        if b.kind == Kind::Hunter {
            b.on = false;
        }
    }
    g.step(200 * HZ);
    assert!(game_left(&g) > left);
}

#[test]
fn wolves_come_with_the_snow_and_take_what_nobody_watches() {
    let mut g = town(&[Kind::Sheepfold]);
    // The company sits at the far end of the valley.
    g.squads.retain(|u| u.side != 0);
    assert!(
        !until(&mut g, 5, |g| wild(g).pack.is_some()),
        "not in spring"
    );
    deep_winter(&mut g);
    let came = until(&mut g, 60, |g| wild(g).pack.is_some());
    assert!(
        came,
        "{:?} {:?} {:?}",
        wild(&g),
        chart(&g).attack,
        chart(&g).sky
    );
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    let wool = 30;
    g.towns[0].stock[WOOL] = wool;
    assert!(until(&mut g, 150, |g| wild(g).lost == 1), "{:?}", wild(&g));
    let fold = g.towns[0].buildings.iter().flatten();
    let fold = fold.clone().find(|b| b.kind == Kind::Sheepfold).unwrap();
    assert!(fold.disruption > 0);
    assert!(until(&mut g, 60, |g| wild(g).pack.is_none()));
}

#[test]
fn a_hunter_or_a_company_keeps_the_wolves_off() {
    let mut g = town(&[Kind::Sheepfold]);
    let mut watch = g.squads.iter().find(|u| u.side == 0).unwrap().clone();
    g.squads.retain(|u| u.side != 0);
    deep_winter(&mut g);
    assert!(until(&mut g, 60, |g| wild(g).pack.is_some()));
    let goal = *wild(&g).pack.as_ref().unwrap().road.last().unwrap();

    let mut company = g.clone();
    watch.at = goal;
    watch.path.clear();
    company.squads.push(watch);
    assert!(until(&mut company, 150, |g| wild(g).driven == 1));
    assert_eq!(wild(&company).lost, 0);

    let site = wild(&g).pack.as_ref().unwrap().site;
    let mut watched = g.clone();
    let mut lodge = g.towns[0].buildings[site].clone().unwrap();
    lodge.kind = Kind::Hunter;
    lodge.catch = Some(100);
    lodge.at[0] += 5.;
    watched.towns[0].buildings.push(Some(lodge));
    let pelts = watched.towns[0].stock[HIDES];
    assert!(until(&mut watched, 150, |g| wild(g).driven == 1));
    assert!(watched.towns[0].stock[HIDES] >= pelts + 2);
    assert_eq!(wild(&watched).lost, 0);
}
