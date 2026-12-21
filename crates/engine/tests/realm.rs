//! Play a full first chapter with actual orders. No bonus stock, teleporting,
//! scripted victories or grants of reputation in the founding sequence.
use auenwacht_engine::*;

fn found() -> Game {
    let g = configured("realm", "march", None).unwrap();
    assert_eq!(g.towns[0].buildings.len(), 1);
    assert_eq!(g.towns[0].buildings[0].as_ref().unwrap().kind, Kind::Castle);
    assert!(g.towns[1].buildings.is_empty());
    assert_eq!(g.squads.len(), 1);
    assert_eq!(g.land, Landscape::March);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    g
}
fn chart(g: &Game) -> &Realm {
    g.realm.as_ref().unwrap()
}
fn go(g: &mut Game, to: [f32; 2]) {
    g.command(
        0,
        Command::March {
            ids: vec![1],
            at: to,
            target: None,
        },
    )
    .unwrap()
}
fn deed(g: &mut Game, deed: Deed) {
    g.command(0, Command::Deed { deed }).unwrap()
}
fn order(g: &mut Game, kind: Kind, at: [f32; 2]) {
    if let Err(e) = g.command(
        0,
        Command::Build {
            kind,
            at,
            facing: None,
        },
    ) {
        panic!(
            "{kind:?} at {at:?} — {e} · {:?} at {}s",
            g.towns[0].stock,
            g.tick / HZ
        );
    }
}
const VILLAGE: [f32; 2] = [22., 5.8];

#[test]
fn the_first_lean_winter_is_recoverable() {
    let mut g = found();
    g.step(54 * HZ);
    assert!(!g.raid);
    g.step(HZ);
    assert!(g.raid && chart(&g).visits[0].known);
    assert_eq!(chart(&g).petitions.len(), 3);
    g.step(90 * HZ);
    assert!(chart(&g).visits[0].burnt > g.tick);
    assert!(!g.raid);
    assert!(g.winner.is_none());
    deed(&mut g, Deed::Accept { id: 1 });
    g.step(45 * HZ);
    assert_eq!(chart(&g).quests, 1);
    assert_eq!(chart(&g).visits[0].burnt, 0);
    assert_eq!(chart(&g).houses[0].trust, 1);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}
#[test]
fn erlenheim_keeps_its_fields_and_pays_a_seasonal_share() {
    let mut g = found();
    for cmd in [
        Command::Road {
            a: [15., -3.],
            b: [16.5, -2.5],
        },
        Command::Build {
            kind: Kind::House,
            at: [15., -3.],
            facing: None,
        },
        Command::Wall {
            a: [15., -3.],
            b: [16.5, -2.5],
            kind: Fort::Gate,
        },
    ] {
        let err = g.command(0, cmd).unwrap_err();
        assert!(err.contains("Erlenheim"), "{err}");
    }
    g.step(55 * HZ);
    go(&mut g, VILLAGE);
    g.step(85 * HZ);
    deed(&mut g, Deed::Claim { place: 0 });
    assert!(chart(&g).visits[0].claimed);
    // At every boundary of the year the tithe still belongs to the season
    // that just ended. Compare against identical towns without this grant.
    for (i, due) in [3, 4, 5, 1].into_iter().enumerate() {
        let mut a = g.clone();
        a.tick = (i as u32 + 1) * 240 * HZ - 1;
        let mut b = a.clone();
        b.realm.as_mut().unwrap().visits[0].claimed = false;
        let mut burnt = a.clone();
        burnt.realm.as_mut().unwrap().visits[0].burnt = a.tick + 2;
        for game in [&mut a, &mut b, &mut burnt] {
            game.step(1);
        }
        assert_eq!(a.towns[0].stock[GRAIN], b.towns[0].stock[GRAIN] + due);
        assert_eq!(a.towns[0].stock[BREAD], b.towns[0].stock[BREAD] + 2);
        assert_eq!(burnt.towns[0].stock, b.towns[0].stock);
    }
}

#[test]
fn first_rescue_and_alliance() {
    let mut g = found();
    g.step(55 * HZ);
    go(&mut g, VILLAGE);
    g.step(85 * HZ);
    assert!(chart(&g).visits[0].visited);
    assert_eq!(chart(&g).rescued, 1);
    assert_eq!(chart(&g).houses[0].trust, 2);
    deed(&mut g, Deed::Alliance { house: 0 });
    assert!(chart(&g).houses[0].ally);
    assert!(
        g.command(
            0,
            Command::Deed {
                deed: Deed::Alliance { house: 0 }
            }
        )
        .is_err()
    );
    let mut copy = Game::restore(&g.snapshot()).unwrap();
    copy.step(10 * HZ);
    g.step(10 * HZ);
    assert_eq!(copy, g);
}

#[test]
fn no_free_trade_building_or_empty_oaths() {
    let mut g = found();
    for cmd in [
        Command::Trade { deal: 0 },
        Command::Horn,
        Command::Surrender,
        Command::Build {
            kind: Kind::Castle,
            at: [-9., 5.],
            facing: None,
        },
        Command::Build {
            kind: Kind::House,
            at: [-40., 28.],
            facing: None,
        },
        Command::Deed {
            deed: Deed::Alliance { house: 0 },
        },
        Command::Deed {
            deed: Deed::Claim { place: 1 },
        },
        Command::Deed {
            deed: Deed::Claim { place: 1000 },
        },
        Command::Deed {
            deed: Deed::Raise { site: 0 },
        },
        Command::Deed {
            deed: Deed::Charter { option: 10 },
        },
        Command::Deed {
            deed: Deed::Marry {
                house: 0,
                gift: Gift::Trade,
            },
        },
    ] {
        let before = g.clone();
        assert!(g.command(0, cmd).is_err());
        assert_eq!(before, g);
    }
    let mut duel = Game::duel();
    assert!(
        duel.command(
            0,
            Command::Deed {
                deed: Deed::Tourney
            }
        )
        .is_err()
    );
}
fn village() -> Game {
    let mut g = found();
    order(&mut g, Kind::Woodcutter, [-14., -5.]);
    g.step(15 * HZ);
    order(&mut g, Kind::Quarry, [-13., -15.]);
    g.step(18 * HZ);
    order(&mut g, Kind::House, [-6.5, 0.5]);
    g.step(20 * HZ);
    order(&mut g, Kind::Farm, [-11., 5.]);
    g.step(2 * HZ);
    go(&mut g, VILLAGE);
    g.step(20 * HZ);
    order(&mut g, Kind::Mill, [-1., 4.]);
    g.step(25 * HZ);
    order(&mut g, Kind::Bakery, [-1., -8.]);
    g.step(35 * HZ);
    order(&mut g, Kind::Market, [-6., 6.]);
    g.step(25 * HZ);
    order(&mut g, Kind::Mine, [4., -10.]);
    g.step(28 * HZ);
    order(&mut g, Kind::Smithy, [5., 5.]);
    g.step(32 * HZ);
    assert_eq!(chart(&g).chapter, 9);
    assert_eq!(chart(&g).rescued, 1);
    for good in [WOOD, STONE, GRAIN, FLOUR, BREAD, IRON] {
        assert!(g.towns[0].produced[good] > 0, "{good}");
    }
    assert!(g.towns[0].buildings.iter().flatten().all(|b| b.travel > 0));
    g
}
#[test]
fn from_empty_hill_to_wedding() {
    let mut g = village();
    deed(&mut g, Deed::Claim { place: 0 });
    deed(&mut g, Deed::Accept { id: 1 });
    deed(&mut g, Deed::Accept { id: 2 });
    deed(&mut g, Deed::Alliance { house: 0 });
    deed(&mut g, Deed::Raise { site: 0 });
    g.step(50 * HZ);
    assert_eq!(chart(&g).quests, 2);
    assert!(chart(&g).houses[0].trust >= 5);
    assert_eq!(g.towns[0].buildings[0].as_ref().unwrap().rank, 1);
    assert_eq!(g.towns[0].homes, 16);
    assert!(g.towns[0].stock[BREAD] >= 9, "stock {:?}", g.towns[0].stock);
    deed(
        &mut g,
        Deed::Marry {
            house: 0,
            gift: Gift::Fields,
        },
    );
    assert_eq!(chart(&g).houses[0].gift, Some(Gift::Fields));
    assert!(chart(&g).feast.is_some());
    let mut copy = Game::restore(&g.snapshot()).unwrap();
    g.step(90 * HZ);
    copy.step(90 * HZ);
    assert_eq!(copy, g);
    assert!(chart(&g).feast.is_none());
    assert!(g.winner.is_none());
}
#[test]
fn entourage_and_wagon_share_the_road() {
    let mut g = found();
    g.step(55 * HZ);
    deed(&mut g, Deed::Accept { id: 3 });
    deed(&mut g, Deed::Escort { id: 3, squad: 1 });
    g.step(10 * HZ);
    let at = chart(&g).wagons[0].at;
    go(&mut g, [-11., -2.]);
    assert!(chart(&g).wagons[0].guard.is_none());
    g.step(15 * HZ);
    let waiting = chart(&g).wagons[0].at;
    assert_ne!(at, waiting);
    assert!(chart(&g).wagons[0].wait.is_some());
    g.step(4 * HZ);
    assert_eq!(chart(&g).wagons[0].at, waiting);
    deed(&mut g, Deed::Escort { id: 3, squad: 1 });
    g = Game::restore(&g.snapshot()).unwrap();
    g.step(135 * HZ);
    assert_eq!(chart(&g).quests, 1, "{:?} {:?}", chart(&g).wagons, g.squads);
    assert!(chart(&g).wagons.is_empty());
}

#[test]
fn another_castle_opens_its_own_hinterland() {
    let mut g = village();
    let changes = chart(&g).changes;
    go(&mut g, [-39., -30.5]);
    g.step(85 * HZ);
    assert!(chart(&g).visits[1].visited, "{:?}", g.squads);
    assert!(chart(&g).changes > changes);
    let at = [-39., -26.];
    assert!(
        g.command(
            0,
            Command::Build {
                kind: Kind::House,
                at,
                facing: None
            }
        )
        .is_err()
    );
    deed(&mut g, Deed::Claim { place: 1 });
    let i = g.towns[0].buildings.len() - 1;
    assert!(!g.towns[0].buildings[i].as_ref().unwrap().built());
    g = Game::restore(&g.snapshot()).unwrap();
    g.step(95 * HZ);
    assert!(g.towns[0].buildings[i].as_ref().unwrap().built());
    order(&mut g, Kind::House, at);
    let home = g.towns[0].buildings.last().unwrap().as_ref().unwrap();
    assert_eq!(home.path[0], [-39., -30.5]);
    assert!(home.travel < 60);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}
#[test]
fn years_keep_turning_without_a_forced_ending() {
    let mut g = village();
    for year in 0..4 {
        for season in 0..4 {
            let at = (year * 4 + season) * 240 * HZ + 225 * HZ;
            g.step(at - g.tick);
            let decision = Deed::Charter { option: 0 };
            let _ = g.command(0, Command::Deed { deed: decision });
            if chart(&g).decree.is_some() {
                assert!(g.command(0, Command::Deed { deed: decision }).is_err());
            }
            let q = chart(&g)
                .petitions
                .iter()
                .find(|q| q.task != Errand::Watch && q.task != Errand::Escort)
                .unwrap()
                .clone();
            let _ = g.command(
                0,
                Command::Deed {
                    deed: Deed::Accept { id: q.id },
                },
            );
            assert!(g.winner.is_none());
            g = Game::restore(&g.snapshot()).unwrap();
        }
    }
    assert!(chart(&g).quests > 8);
    assert!(g.wave > 10);
    assert!(chart(&g).chartered >= 4);
    assert!(chart(&g).annals.len() <= 80);
    assert!(g.snapshot().len() < 200_000);
}
#[test]
fn old_castles_still_take_the_watch() {
    let mut save = serde_json::to_value(Game::new(Mode::Campaign, Landscape::Aue)).unwrap();
    save["towns"][0]["buildings"][0]
        .as_object_mut()
        .unwrap()
        .remove("rank");
    let g = Game::restore(&save.to_string()).unwrap();
    assert_eq!(g.towns[0].buildings[0].as_ref().unwrap().rank, 2);
}

#[test]
fn the_scribes_preserve_castle_names_and_check_the_seal() {
    let mut g = found();
    let name = |site, s: &str| Command::Name {
        site,
        name: s.into(),
    };
    assert_eq!(g.towns[0].home_name(), "Hirschfels");
    g.command(0, name(0, "Bärenfels am See")).unwrap();
    let before = g.snapshot();
    for invalid in [
        "",
        " Erlen",
        "Erlenheim",
        "HOHENRAIN",
        "Hoch--Burg",
        "<i>Tor</i>",
        "Blau\nRot",
        "Eins zwei drei vier fünf",
        "Von ",
    ] {
        assert!(g.command(0, name(0, invalid)).is_err(), "{invalid}");
    }
    assert!(g.command(1, name(0, "Wald")).is_err());
    assert!(g.command(0, name(300, "Wald")).is_err());
    assert_eq!(g.snapshot(), before);
    let restored = Game::restore(&before).unwrap();
    assert_eq!(restored.towns[0].home_name(), "Bärenfels am See");
    let mut old = serde_json::to_value(&g).unwrap();
    old["towns"][0]["buildings"][0]
        .as_object_mut()
        .unwrap()
        .remove("name");
    assert_eq!(
        Game::restore(&old.to_string()).unwrap().towns[0].home_name(),
        "Hirschfels"
    );
    old["towns"][0]["buildings"][0]["name"] = "Bad\u{202e}die".into();
    assert!(Game::restore(&old.to_string()).is_err());
    let mut duel = configured("duel", "aue", None).unwrap();
    duel.command(1, name(0, "Neu-Rabenstein")).unwrap();
    assert!(duel.command(0, name(0, "neu-rabenstein")).is_err());
    assert!(duel.command(1, name(1, "Wald")).is_err());
    assert_eq!(duel.towns[0].home_name(), "Hirschfels");
    assert_eq!(duel.towns[1].home_name(), "Neu-Rabenstein");
}

#[test]
fn the_first_families_can_gather_wood_even_if_the_liege_spent_every_log() {
    let mut g = found();
    order(&mut g, Kind::Quarry, [-13., -15.]);
    order(&mut g, Kind::Farm, [-11., 5.]);
    order(&mut g, Kind::Market, [-6., 6.]);
    order(&mut g, Kind::Smithy, [5., 5.]);
    assert_eq!(g.towns[0].stock[WOOD], 0);
    // Goods were spent on construction. The merchants need not intervene.
    g.step(60 * HZ);
    assert_eq!(g.towns[0].stock[WOOD], 4);
    order(&mut g, Kind::Woodcutter, [-14., -5.]);
    g.step(45 * HZ);
    assert!(g.towns[0].produced[WOOD] >= 4);
}

#[test]
fn the_harvest_follows_the_year_only_in_the_march() {
    let mut g = found();
    order(&mut g, Kind::Farm, [-11., 5.]);
    let season = 240 * HZ;
    for (i, batch) in [3, 4, 5, 1, 3].into_iter().enumerate() {
        g.step(i as u32 * season - g.tick);
        g.towns[0].stock[GRAIN] = 0;
        let before = g.towns[0].produced[GRAIN];
        for _ in 0..90 * HZ {
            g.step(1);
            if g.towns[0].produced[GRAIN] != before {
                break;
            }
        }
        assert_eq!(g.towns[0].produced[GRAIN] - before, batch);
    }
}

#[test]
fn three_horses_need_homes_a_stable_a_forge_and_oats() {
    let cmd = Command::Order { job: Job::Rider };
    assert!(
        found()
            .command(0, cmd.clone())
            .unwrap_err()
            .contains("Schmiede")
    );
    let mut g = village();
    let before = g.clone();
    assert!(g.command(0, cmd.clone()).unwrap_err().contains("Marstall"));
    assert_eq!(g, before);
    order(&mut g, Kind::Stable, [-14., 0.]);
    g.step(30 * HZ);
    assert!(g.command(0, cmd.clone()).unwrap_err().contains("Wohnhaus"));
    order(&mut g, Kind::House, [-16., 4.]);
    g.step(28 * HZ);
    let spent = g.towns[0].spent;
    g.command(0, cmd).unwrap();
    assert_eq!(g.towns[0].spent[GRAIN] - spent[GRAIN], 5);
    assert!(g.command(0, Command::Demolish { site: 10 }).is_err());
    let mut restored = Game::restore(&g.snapshot()).unwrap();
    g.step(19 * HZ);
    restored.step(19 * HZ);
    assert_eq!(g, restored);
    let id = g.squads.iter().find(|u| u.kind == Job::Rider).unwrap().id;
    g.command(
        0,
        Command::Form {
            ids: vec![id],
            formation: Formation::Wedge,
        },
    )
    .unwrap();
    g.march(0, &[id], [22., 5.8], None).unwrap();
    g.step(60);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}

#[test]
fn the_parishs_alms_and_the_pilgrim_road_to_sankt_anselm() {
    let mut g = village();
    let alms = Command::Deed {
        deed: Deed::Found { option: 0 },
    };
    let trip = Command::Deed {
        deed: Deed::Pilgrimage { place: 2 },
    };
    assert!(g.command(0, alms.clone()).is_err());
    order(&mut g, Kind::Church, [-14., 0.]);
    g.step(32 * HZ);
    let old = chart(&g).houses[0].trust;
    g.command(0, alms.clone()).unwrap();
    assert_eq!(chart(&g).houses[0].trust, old + 2);
    assert!(g.command(0, alms).is_err());
    assert!(g.command(0, trip.clone()).is_err());
    go(&mut g, [-43., 18.8]);
    g.step(86 * HZ);
    assert!(chart(&g).visits[2].known);
    g.command(0, trip.clone()).unwrap();
    let home = chart(&g).parish.people.as_ref().unwrap().at;
    g.step(4 * HZ);
    assert_ne!(home, chart(&g).parish.people.as_ref().unwrap().at);
    let mut restored = Game::restore(&g.snapshot()).unwrap();
    restored.step(90 * HZ);
    g.step(90 * HZ);
    assert_eq!(g, restored);
    assert!(chart(&g).parish.people.is_none());
    assert_eq!(chart(&g).parish.walks, 1);
    assert_eq!(chart(&g).parish.badges[2], 1);
    assert!(g.command(0, trip.clone()).is_err());
    g.step(70 * HZ);
    deed(&mut g, Deed::Found { option: 2 });
    assert_eq!(chart(&g).parish.work, Some(2));
    g.step(480 * HZ);
    assert!(chart(&g).parish.work.is_none());
    g.command(0, trip).unwrap();
    deed(&mut g, Deed::Return);
    assert!(chart(&g).parish.people.is_none());
    assert_eq!(chart(&g).parish.walks, 1);
}
#[test]
fn an_unreadable_pilgrimage_does_not_replace_a_playable_chronicle() {
    let mut g = village();
    for deed in [
        Deed::Found { option: 99 },
        Deed::Pilgrimage { place: 0 },
        Deed::Pilgrimage { place: usize::MAX },
        Deed::Return,
    ] {
        let before = g.clone();
        assert!(g.command(0, Command::Deed { deed }).is_err());
        assert_eq!(g, before);
    }
    let mut save: serde_json::Value = serde_json::from_str(&g.snapshot()).unwrap();
    save["realm"]["parish"]["badges"][0] = serde_json::json!(1);
    assert!(Game::restore(&save.to_string()).is_err());
    save["realm"].as_object_mut().unwrap().remove("parish");
    assert_eq!(Game::restore(&save.to_string()).unwrap(), g);
}
