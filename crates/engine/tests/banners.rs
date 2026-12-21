use auenwacht_engine::*;

fn flags() -> Game {
    let mut g = Game::duel().with_banners();
    g.truce = 0;
    g.squads.retain(|u| u.kind == Job::Spear);
    for u in &mut g.squads {
        u.holding = true
    }
    g
}

#[test]
fn banner_occupation_requires_infantry_after_the_truce() {
    let mut g = flags();
    g.truce = 60 * HZ;
    g.squads[0].at = POSTS[0];
    g.squads[1].at = POSTS[2];
    g.squads[1].kind = Job::Ram;
    g.step(g.truce);
    assert_eq!(g.banners, Some(Banners::default()));
    g.step(CLAIM_TICKS - 1);
    let b = g.banners.as_ref().unwrap();
    assert_eq!(b.posts[0].owner, None);
    assert_eq!(b.posts[0].progress, CLAIM_TICKS - 1);
    assert_eq!(b.posts[2].progress, 0);
    g.squads[0].at = [0., 0.];
    g.step(1);
    assert_eq!(g.banners, Some(Banners::default()));
    g.squads[0].at = POSTS[0];
    g.step(CLAIM_TICKS);
    let b = g.banners.as_ref().unwrap();
    assert_eq!(b.posts[0].owner, Some(0));
    assert_eq!(b.held, [0, 0]);
}

#[test]
fn an_incursion_stops_scoring_and_a_tie_does_not_change_ownership() {
    let mut g = flags();
    g.squads[0].at = POSTS[0];
    g.squads[1].at = POSTS[2];
    g.step(CLAIM_TICKS + 98);
    let progress = g.banners.as_ref().unwrap().held;
    assert!(progress[0] > 0 && progress[1] == 0);
    g.squads[2].at = [19., 32.];
    g.step(2 * HZ);
    let b = g.banners.as_ref().unwrap();
    assert!(b.posts[2].contested);
    assert_eq!(b.held, progress);
    assert_eq!(b.posts[2].owner, Some(0));
    g.squads[1].at = [0., 0.];
    g.step(CLAIM_TICKS);
    let b = g.banners.as_ref().unwrap();
    assert_eq!(b.held, progress);
    assert_eq!(b.posts[2].owner, Some(1));
}

#[test]
fn either_side_can_win_in_the_same_time_on_both_maps() {
    for land in [Landscape::Forst, Landscape::Aue] {
        let mut times = vec![];
        for side in 0..2 {
            let mut g = Game::new(Mode::Duel, land).with_banners();
            g.truce = 0;
            let ids: Vec<u32> = g
                .squads
                .iter()
                .filter(|u| u.side == side)
                .map(|u| u.id)
                .collect();
            for (id, at) in ids.into_iter().zip(if side == 0 {
                POSTS
            } else {
                [POSTS[2], POSTS[1], POSTS[0]]
            }) {
                g.command(
                    side,
                    Command::March {
                        ids: vec![id],
                        at,
                        target: None,
                    },
                )
                .unwrap();
            }
            g.step(300 * HZ);
            assert_eq!(g.winner, Some(side), "{land:?} {side} {:?}", g.banners);
            assert_eq!(g.ending, "banners");
            times.push(g.tick);
            let final_state = g.snapshot();
            g.step(600);
            assert_eq!(final_state, g.snapshot());
        }
        assert_eq!(times[0], times[1], "{land:?}");
    }
}

#[test]
fn a_practice_opponent_builds_recruits_and_wins_if_unopposed() {
    for land in [Landscape::Forst, Landscape::Aue] {
        let mut g = Game::new(Mode::Skirmish, land);
        assert_eq!(g.towns[0].stock, g.towns[1].stock);
        g.step(105 * HZ);
        assert!(g.towns[1].spent[WOOD] > 0);
        assert!(g.towns[1].has(Kind::Smithy));
        assert!(g.towns[1].has(Kind::Mine));
        assert!(g.army(1).0 > 3);
        let mut resumed = Game::restore(&g.snapshot()).unwrap();
        g.step(240 * HZ);
        for _ in 0..240 {
            resumed.step(HZ);
        }
        assert_eq!(g, resumed);
        assert_eq!(g.winner, Some(1), "{land:?} {:?}", g.banners);
        assert_eq!(g.ending, "banners");
        g.command(0, Command::Continue).unwrap();
        assert_eq!(g.mode, Mode::Free);
        assert!(g.banners.is_none());
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    }
}
