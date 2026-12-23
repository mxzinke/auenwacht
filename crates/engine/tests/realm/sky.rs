//! Rain, gales, thunder and snow.
use super::*;

fn sky(g: &Game) -> &Sky {
    &g.realm.as_ref().unwrap().sky
}
fn under(g: &Game, kind: Air) -> Game {
    let mut g = g.clone();
    let s = &mut g.realm.as_mut().unwrap().sky;
    s.kind = kind;
    s.until = g.tick + 600 * HZ;
    s.next_bolt = u32::MAX;
    g
}
fn town() -> Game {
    let mut g = found();
    g.towns[0].stock = [40; WARES];
    g
}

#[test]
fn storms_announce_themselves_and_every_season_has_its_own() {
    let mut seen = [[0u32; 8]; 4];
    let kinds = [
        Air::Clear,
        Air::Clouds,
        Air::Rain,
        Air::Thunder,
        Air::Gale,
        Air::Fog,
        Air::Snow,
        Air::Blizzard,
    ];
    for seed in 0..6 {
        let mut g = founded(seed, false);
        g.realm.as_mut().unwrap().feuds.next = u32::MAX;
        g.realm.as_mut().unwrap().plots.next = u32::MAX;
        let mut before = sky(&g).clone();
        for _ in 0..2 * 960 {
            for _ in 0..HZ {
                g.step(1);
            }
            let now = sky(&g).clone();
            if g.tick < 300 * HZ {
                assert_eq!(now.kind, Air::Clear, "a friendly welcome");
            }
            if now.since != before.since
                && matches!(now.kind, Air::Thunder | Air::Gale | Air::Blizzard)
            {
                assert_eq!(before.ahead, Some(now.kind), "nobody is surprised");
                assert!(now.since - before.since >= 30 * HZ);
            }
            let k = kinds.iter().position(|&k| k == now.kind).unwrap();
            seen[(g.tick * 4 / 9600 % 4) as usize][k] += 1;
            before = now;
        }
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    }
    // Snow belongs to winter, rain and thunder to the rest of the year.
    for (season, row) in seen.iter().enumerate() {
        let winter = season == 3;
        assert!(row[0] > row.iter().sum::<u32>() / 5, "{season} {row:?}");
        assert_eq!(row[6] > 0, winter, "{season} {row:?}");
        assert!(
            if winter {
                row[2] + row[3] < 12
            } else {
                row[2] > 0
            },
            "{season} {row:?}"
        );
    }
    assert!(seen[1][3] > 0 && seen[2][4] > 0);
}

#[test]
fn a_gale_drives_the_mill_and_keeps_the_masons_at_home() {
    let g = town();
    let raise = |air| {
        let mut g = under(&g, air);
        g.command(
            0,
            Command::Build {
                kind: Kind::Woodcutter,
                at: [-4., -1.],
                facing: None,
            },
        )
        .unwrap();
        for _ in 0..45 * HZ {
            g.step(1);
        }
        g.towns[0].buildings[1].as_ref().unwrap().built()
    };
    assert!(raise(Air::Clear));
    assert!(!raise(Air::Gale));
}

#[test]
fn lightning_prefers_a_tower_of_stone() {
    let mut g = town();
    for (kind, at) in [(Kind::Woodcutter, [-4., -1.]), (Kind::Tower, [-8., -2.])] {
        g.command(
            0,
            Command::Build {
                kind,
                at,
                facing: None,
            },
        )
        .unwrap();
    }
    for _ in 0..200 * HZ {
        g.step(1);
    }
    let strike = |mut g: Game| {
        g.realm.as_mut().unwrap().tide = hard_times();
        g.realm.as_mut().unwrap().chapter = 14;
        for k in 0..200 {
            let mut h = under(&g, Air::Thunder);
            let r = h.realm.as_mut().unwrap();
            r.sky.next_bolt = 0;
            r.sky.spells = k;
            h.step(1);
            while !h.tick.is_multiple_of(HZ) {
                h.step(1);
            }
            if sky(&h).bolts.iter().any(|b| b.hit.is_some()) {
                return h;
            }
        }
        panic!("no bolt found a roof");
    };
    let safe = strike(g.clone());
    assert!(safe.realm.as_ref().unwrap().plots.blazes.is_empty());
    g.towns[0].buildings[2] = None;
    let ablaze = strike(g);
    let r = ablaze.realm.as_ref().unwrap();
    assert_eq!(r.plots.blazes.len(), 1);
    assert_eq!(Some(r.plots.blazes[0].site), r.sky.bolts[0].hit);
}

#[test]
fn puddles_come_quickly_and_dry_slowly() {
    let mut g = under(&town(), Air::Rain);
    g.step(20 * HZ);
    let wet = sky(&g).wet;
    assert!((40..=80).contains(&wet), "{wet}");
    let mut dry = under(&g, Air::Clear);
    dry.step(20 * HZ);
    assert!(sky(&dry).wet > wet / 2);
    dry.step(200 * HZ);
    assert_eq!(sky(&dry).wet, 0);
}

#[test]
fn no_two_winters_are_alike_and_snow_outlasts_the_storm() {
    let depth = |seed: u32, kind: Air| {
        let mut g = town();
        g.seed = seed;
        // The second winter, half a minute after it began.
        g.tick = 960 * HZ + 720 * HZ;
        let mut g = under(&g, kind);
        g.step(30 * HZ);
        sky(&g).snow
    };
    let mut lying: Vec<u8> = (0..40).map(|s| depth(s, Air::Clear)).collect();
    lying.sort_unstable();
    lying.dedup();
    assert!(lying.len() == 3, "mild, usual and hard: {lying:?}");
    assert!(depth(1, Air::Blizzard) > depth(1, Air::Clear));
    // A storm lasts, then the snow settles slowly and melts in spring.
    let mut g = town();
    g.tick = 720 * HZ;
    let mut g = under(&g, Air::Blizzard);
    g.step(80 * HZ);
    let deep = sky(&g).snow;
    assert!(deep >= 70, "{deep}");
    let calm = under(&g, Air::Clear);
    let mut g = calm;
    g.step(20 * HZ);
    assert!((60..=deep).contains(&sky(&g).snow));
    g.tick = 960 * HZ;
    let mut g = under(&g, Air::Clear);
    g.step(60 * HZ);
    assert_eq!(sky(&g).snow, 0);
}
