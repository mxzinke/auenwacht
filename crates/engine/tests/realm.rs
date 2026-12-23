//! Play a full first chapter with actual orders. No bonus stock, teleporting,
//! scripted victories or grants of reputation in the founding sequence.
use auenwacht_engine::*;

fn found() -> Game {
    let mut g = configured("realm", "march", None).unwrap();
    // These chronicles are written by the player alone.
    for duty in [Duty::Guard, Duty::Court, Duty::Table] {
        deed(&mut g, Deed::Steward { duty, on: false });
    }
    assert_eq!(g.towns[0].buildings.len(), 1);
    assert_eq!(g.towns[0].buildings[0].as_ref().unwrap().kind, Kind::Castle);
    assert!(g.towns[1].buildings.is_empty());
    assert_eq!(g.squads.len(), 1);
    assert_eq!(g.land, Landscape::March);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    // The proud neighbours have a chronicle of their own, in feud.rs.
    g.realm.as_mut().unwrap().feuds.next = u32::MAX;
    g.realm.as_mut().unwrap().plots.next = u32::MAX;
    // So does the weather, in sky.rs.
    g.realm.as_mut().unwrap().sky.until = u32::MAX;
    // A proven lord meets the usual measure from the first day on.
    g.realm.as_mut().unwrap().tide = hard_times();
    g
}
/// The first four commissions are done, so the robbers may come.
fn settled() -> Game {
    let mut g = found();
    g.realm.as_mut().unwrap().chapter = 4;
    g
}
fn chart(g: &Game) -> &Realm {
    g.realm.as_ref().unwrap()
}
/// A lord who has won everything lately. Even a mild winter bites him.
fn hard_times() -> Tide {
    Tide {
        skill: 100,
        streak: 6,
        ..Tide::default()
    }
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
    if let Err(e) = g.command(0, Command::Deed { deed }) {
        panic!(
            "{deed:?} at {}s · {e} · {:?}",
            g.tick / HZ,
            g.towns[0].stock
        );
    }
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
        let free: Vec<_> = (-24..14)
            .flat_map(|x| (-26..14).map(move |z| [x as f32, z as f32]))
            .filter(|&at| {
                let facing = None;
                g.clone()
                    .command(0, Command::Build { kind, at, facing })
                    .is_ok()
            })
            .collect();
        panic!(
            "{kind:?} at {at:?} — {e} · {:?} at {}s · free {free:?}",
            g.towns[0].stock,
            g.tick / HZ
        );
    }
}
const VILLAGE: [f32; 2] = [22., 5.8];

#[test]
fn robbers_wait_until_the_first_family_has_eaten() {
    let mut g = found();
    g.step(235 * HZ);
    assert!(!g.raid);
    g.step(10 * HZ);
    assert!(g.raid, "a player who dawdles is not spared for ever");
    let mut g = found();
    g.step(100 * HZ);
    g.realm.as_mut().unwrap().chapter = 4;
    g.step(5 * HZ);
    assert!(g.raid);
}

#[test]
fn the_first_lean_winter_is_recoverable() {
    let mut g = settled();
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
    let mut g = settled();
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
/// Orders a house as soon as the stores allow it.
fn save_for(g: &mut Game, kind: Kind, at: [f32; 2]) {
    let price = kind.plan_in(true).price;
    for _ in 0..240 {
        if (0..WARES).all(|i| g.towns[0].stock[i] >= price[i]) {
            break;
        }
        g.step(HZ);
    }
    order(g, kind, at);
}
/// Ore, coal and a smith, by way of a mason and his dressed stone.
fn village() -> Game {
    let mut g = found();
    order(&mut g, Kind::Woodcutter, [-14., -5.]);
    g.step(12 * HZ);
    order(&mut g, Kind::Quarry, [-13., -15.]);
    g.step(18 * HZ);
    save_for(&mut g, Kind::House, [-6.5, 0.5]);
    g.step(20 * HZ);
    save_for(&mut g, Kind::Farm, [-11., 5.]);
    g.step(2 * HZ);
    go(&mut g, VILLAGE);
    for (kind, at) in [
        (Kind::Mill, [-1., 4.]),
        (Kind::Bakery, [-1., -8.]),
        (Kind::Market, [-6., 6.]),
        (Kind::House, [-17., 6.]),
        (Kind::Mason, [-21., -19.]),
        (Kind::Mine, [4., -10.]),
        (Kind::Kiln, [-21., -8.]),
        (Kind::Smelter, [-22., -15.]),
        (Kind::Smithy, [5., 5.]),
    ] {
        save_for(&mut g, kind, at);
        g.step(22 * HZ);
    }
    for _ in 0..120 {
        if g.towns[0].produced[IRON] > 0 && chart(&g).chapter == 12 {
            break;
        }
        g.step(HZ);
    }
    assert_eq!(chart(&g).chapter, 12);
    assert!(chart(&g).rescued > 0);
    // The rescuers have had their scratches seen to in Erlenheim.
    g.squads[0].hp = 120;
    for good in [
        WOOD, STONE, GRAIN, FLOUR, BREAD, ORES[0], COAL, ASHLAR, IRON,
    ] {
        assert!(g.towns[0].produced[good] > 0, "{good}");
    }
    let works = |k: Kind| k != Kind::House;
    assert!(
        g.towns[0]
            .buildings
            .iter()
            .flatten()
            .all(|b| !works(b.kind) || b.travel > 0)
    );
    g
}
/// Waits until every site is finished.
fn finish(g: &mut Game) {
    for _ in 0..400 {
        if g.towns[0]
            .buildings
            .iter()
            .flatten()
            .all(|b| b.built() && b.masons == 0)
        {
            return;
        }
        g.step(HZ);
    }
    panic!("the masons never finished, {:?}", g.towns[0].stock);
}
/// Gifts of the treasury, for tests about something else.
fn endow(g: &mut Game) {
    for i in [WOOD, STONE, ASHLAR, COINS, BREAD, PLANKS] {
        g.towns[0].stock[i] = g.towns[0].stock[i].max(90);
    }
}
fn parish(g: &mut Game, at: [f32; 2]) {
    endow(g);
    deed(g, Deed::Appoint { master: 0 });
    order(g, Kind::Church, at);
    finish(g);
}
#[test]
fn from_empty_hill_to_wedding() {
    let mut g = village();
    deed(&mut g, Deed::Claim { place: 0 });
    deed(&mut g, Deed::Accept { id: 1 });
    deed(&mut g, Deed::Accept { id: 2 });
    deed(&mut g, Deed::Alliance { house: 0 });
    endow(&mut g);
    deed(&mut g, Deed::Appoint { master: 0 });
    deed(&mut g, Deed::Raise { site: 0 });
    g.step(90 * HZ);
    assert_eq!(chart(&g).quests, 2);
    assert!(chart(&g).houses[0].trust >= 5);
    assert_eq!(g.towns[0].buildings[0].as_ref().unwrap().rank, 1);
    assert_eq!(g.towns[0].homes, 20);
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
    let mut g = settled();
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
            g.step(at.saturating_sub(g.tick));
            let decision = Deed::Charter { option: 0 };
            let _ = g.command(0, Command::Deed { deed: decision });
            if chart(&g).decree.is_some() {
                assert!(g.command(0, Command::Deed { deed: decision }).is_err());
            }
            // Some seasons only the watch and the escorts ask for help.
            if let Some(q) = chart(&g)
                .petitions
                .iter()
                .find(|q| q.task != Errand::Watch && q.task != Errand::Escort)
                .cloned()
            {
                let _ = g.command(
                    0,
                    Command::Deed {
                        deed: Deed::Accept { id: q.id },
                    },
                );
            }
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
    order(&mut g, Kind::Mill, [-1., 4.]);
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
    endow(&mut g);
    order(&mut g, Kind::Stable, [-14., 0.]);
    finish(&mut g);
    assert!(g.command(0, cmd.clone()).unwrap_err().contains("Wohnhaus"));
    order(&mut g, Kind::House, [-13., 11.]);
    finish(&mut g);
    assert!(g.command(0, cmd.clone()).unwrap_err().contains("Leder"));
    g.towns[0].stock[LEATHER] = 2;
    let spent = g.towns[0].spent;
    g.command(0, cmd).unwrap();
    assert_eq!(g.towns[0].spent[GRAIN] - spent[GRAIN], 5);
    let site = g.towns[0]
        .buildings
        .iter()
        .position(|b| b.as_ref().is_some_and(|b| b.kind == Kind::Stable))
        .unwrap();
    assert!(g.command(0, Command::Demolish { site }).is_err());
    let mut restored = Game::restore(&g.snapshot()).unwrap();
    g.step(28 * HZ);
    restored.step(28 * HZ);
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
    parish(&mut g, [-14., 0.]);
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

/// Regenerate the two public, playable examples from ordinary orders. Keep
/// their camera directed toward the player's estate, without a local file
/// identity or any browser-dependent annotations.
fn example(game: &Game, name: &str) {
    let Some(directory) = std::env::var_os("AUENWACHT_STORIES") else {
        return;
    };
    let folder = std::path::Path::new(&directory);
    std::fs::create_dir_all(folder).unwrap();
    let mut state = serde_json::to_value(game).unwrap();
    state["view"] = serde_json::json!({"x":-6.0,"z":-3.8,"yaw":0.64,"tilt":0.57,"distance":32.0});
    let raw = state.to_string();
    assert_eq!(Game::restore(&raw).unwrap(), *game);
    std::fs::write(folder.join(format!("{name}.auen")), raw).unwrap();
}

#[test]
fn jutta_waits_for_the_load_before_sealing_the_letter() {
    let mut g = village();
    let seal = |option| Deed::Seal { house: 0, option };
    let invalid = |g: &mut Game, d| {
        let old = g.clone();
        assert!(g.command(0, Command::Deed { deed: d }).is_err());
        assert_eq!(*g, old);
    };
    invalid(&mut g, seal(0));
    invalid(&mut g, Deed::Pledge { option: 0 });
    deed(&mut g, Deed::Alliance { house: 0 });
    invalid(&mut g, seal(1));
    deed(&mut g, Deed::Claim { place: 0 });
    invalid(&mut g, seal(0));
    deed(&mut g, Deed::Accept { id: 1 });
    g.step(45 * HZ);
    assert_eq!(chart(&g).houses[0].missions, 1);
    example(&g, "Die-letzte-Saat");
    let mut other = g.clone();
    for (state, k) in [(&mut g, 0), (&mut other, 1)] {
        invalid(state, seal(2));
        deed(state, seal(k));
        let q = &chart(state).wagons[0].quest;
        let id = q.id;
        let refund = q.price.map(|n| n / 2);
        let stock = state.towns[0].stock;
        assert_eq!(q.seal, Some(k));
        assert_eq!(chart(state).diet.seals[0], None);
        invalid(state, seal(1 - k));
        let mut recalled = Game::restore(&state.snapshot()).unwrap();
        deed(&mut recalled, Deed::Recall { id });
        for i in 0..stock.len() {
            assert_eq!(recalled.towns[0].stock[i], stock[i] + refund[i]);
        }
        assert!(chart(&recalled).wagons.is_empty());
        assert_eq!(chart(&recalled).diet.seals[0], None);
        state.step(9 * HZ);
        assert!(chart(state).wagons[0].left > 0);
        let mut restored = Game::restore(&state.snapshot()).unwrap();
        for t in [&mut *state, &mut restored] {
            t.step(40 * HZ);
            assert!(chart(t).wagons.is_empty());
            assert_eq!(chart(t).diet.seals[0], Some(k));
            invalid(t, seal(1 - k));
            assert_eq!(Game::restore(&t.snapshot()).unwrap(), *t);
        }
        assert_eq!(*state, restored);
    }
    let mut harvests = vec![];
    for game in [&mut g, &mut other] {
        game.step(12 * 60 * HZ - game.tick);
        let before = game.towns[0].produced[GRAIN];
        for _ in 0..90 * HZ {
            game.step(1);
            if game.towns[0].produced[GRAIN] != before {
                break;
            }
        }
        harvests.push(game.towns[0].produced[GRAIN] - before);
    }
    assert_eq!(harvests, [3, 1]);
}

// A complete journey using the ordinary household, roads and markets. No
// grants, clock jumps, revealed terrain or changes to the rules for this test.
fn voyage(g: &mut Game, place: usize, at: [f32; 2]) {
    go(g, at);
    for _ in 0..360 {
        g.step(HZ);
        let unit = g.squads.iter().find(|u| u.id == 1).unwrap();
        if unit.hp > 0
            && (at[0] - unit.at[0]).hypot(at[1] - unit.at[1]) < 2.
            && chart(g).visits[place].visited
        {
            return;
        }
    }
    panic!(
        "failed to reach {place} after {}s, at {:?}, {} hp, attack {:?}",
        g.tick / HZ,
        g.squads[0].at,
        g.squads[0].hp,
        chart(g).attack
    );
}

fn protect(g: &mut Game, place: usize) {
    for _ in 0..200 {
        match g.command(
            0,
            Command::Deed {
                deed: Deed::Claim { place },
            },
        ) {
            Ok(()) => return,
            Err(e) if e.contains("Räuber") => g.step(HZ),
            Err(e) => panic!("claim {place}: {e}, {:?}", g.towns[0].stock),
        }
    }
    panic!("a siege never ended at {place}");
}
fn join(g: &mut Game, house: usize, place: usize, at: [f32; 2]) {
    voyage(g, place, at);
    protect(g, place);
    if chart(g).houses[house].trust < 2 {
        deed(g, Deed::Reconcile { house });
    }
    deed(g, Deed::Alliance { house });
}
fn commission(g: &mut Game, house: usize, option: usize) {
    // At every fork actually send the other cargo, too. Restore both roads
    // from a file in transit, then continue the primary branch to the diet.
    let mut alternative = g.clone();
    dispatch(&mut alternative, house, 1 - option);
    dispatch(g, house, option);
    assert_ne!(
        chart(g).diet.seals[house],
        chart(&alternative).diet.seals[house]
    );
}
fn dispatch(g: &mut Game, house: usize, option: usize) {
    let before = chart(g).quests;
    deed(g, Deed::Seal { house, option });
    let start = chart(g).wagons.last().unwrap();
    assert!(start.left > HZ * 10);
    g.step(9 * HZ);
    *g = Game::restore(&g.snapshot()).unwrap();
    for _ in 0..360 {
        g.step(HZ);
        if chart(g).diet.seals[house] == Some(option) {
            assert_eq!(chart(g).quests, before + 1);
            return;
        }
    }
    panic!("house {house} stalled: {:?}", chart(g).wagons);
}
fn five_seals() -> Game {
    let mut g = village();
    // Two years on the road. Hard times would tell another story.
    g.realm.as_mut().unwrap().tide = Tide::default();
    protect(&mut g, 0);
    deed(&mut g, Deed::Accept { id: 1 });
    deed(&mut g, Deed::Alliance { house: 0 });
    endow(&mut g);
    order(&mut g, Kind::Stable, [-14., 0.]);
    order(&mut g, Kind::House, [-13., 11.]);
    finish(&mut g);
    commission(&mut g, 0, 0);
    parish(&mut g, [-2., -16.]);
    deed(&mut g, Deed::Raise { site: 0 });
    join(&mut g, 1, 6, [-70., -51.2]);
    assert!(chart(&g).visits[7].known);
    voyage(&mut g, 7, [-97., -22.5]);
    protect(&mut g, 7);
    g.step(140 * HZ);
    commission(&mut g, 1, 1);
    join(&mut g, 2, 11, [-61., 72.8]);
    assert!(chart(&g).visits[14].known);
    deed(&mut g, Deed::Pilgrimage { place: 14 });
    // The pilgrims are home with their badge in about two and a half minutes.
    for _ in 0..240 {
        if chart(&g).parish.badges[14] > 0 {
            break;
        }
        g.step(HZ);
    }
    assert!(chart(&g).parish.badges[14] > 0);
    g.towns[0].stock[COINS] = 40;
    for _ in 0..15 {
        g.command(0, Command::Trade { deal: 3 }).unwrap();
    }
    commission(&mut g, 2, 1);
    join(&mut g, 3, 16, [17., -84.2]);
    voyage(&mut g, 17, [59., -73.2]);
    protect(&mut g, 17);
    commission(&mut g, 3, 0);
    join(&mut g, 4, 21, [92., 25.8]);
    voyage(&mut g, 23, [113., 81.8]);
    protect(&mut g, 23);
    commission(&mut g, 4, 0);
    g
}

#[test]
fn the_five_estates_convene_and_keep_their_word_in_a_second_year() {
    let mut g = five_seals();
    assert_eq!(
        chart(&g).diet.seals,
        [Some(0), Some(1), Some(1), Some(0), Some(0)]
    );
    let mut council = g.clone();
    go(&mut council, [-6.0, -5.0]);
    for job in [Job::Bow, Job::Spear] {
        council.command(0, Command::Order { job }).unwrap();
    }
    council.step(120 * HZ);
    for _ in 0..120 {
        council.step(HZ * u32::from(council.raid));
    }
    assert!(!council.raid);
    // A gate left in ruins takes six visits from the carpenters.
    for _ in 0..council.towns[0].max_hp().div_ceil(90) {
        if council.towns[0].castle == council.towns[0].max_hp() {
            break;
        }
        council
            .command(0, Command::Order { job: Job::Repair })
            .unwrap();
        council.step(9 * HZ);
    }
    assert_eq!(council.towns[0].castle, council.towns[0].max_hp());
    example(&council, "Die-fuenf-Siegel");
    let pledge = Deed::Pledge { option: 2 };
    let now = g.tick;
    deed(&mut g, pledge);
    assert!(g.command(0, Command::Deed { deed: pledge }).is_err());
    let due = chart(&g).diet.charge.as_ref().unwrap().until;
    assert_eq!(due - now, 16 * 60 * HZ);
    deed(&mut g, Deed::Found { option: 0 });
    for place in [2, 14] {
        if chart(&g).parish.badges[place] == g.tick / (16 * 60 * HZ) + 1 {
            g.step(16 * 60 * HZ - g.tick % (16 * 60 * HZ));
        }
        deed(&mut g, Deed::Pilgrimage { place });
        g = Game::restore(&g.snapshot()).unwrap();
        g.step(165 * HZ);
    }
    assert!(chart(&g).diet.charge.as_ref().unwrap().done);
    assert_eq!(chart(&g).diet.honours, [0, 0, 1, 0]);
    g.step(due - g.tick);
    assert!(chart(&g).diet.charge.is_none());
    deed(&mut g, Deed::Pledge { option: 0 });
    g.step(16 * 60 * HZ);
    assert_eq!(chart(&g).diet.honours, [0, 0, 1, 0]);
    deed(&mut g, Deed::Pledge { option: 1 });
    assert_eq!(chart(&g).diet.rounds, 3);
    assert!(g.winner.is_none());
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}

#[test]
fn three_households_and_the_games_pay_once_per_term() {
    let mut g = five_seals();
    let mut tournament = g.clone();
    deed(&mut g, Deed::Pledge { option: 0 });
    // Asking for work keeps the previous offers, and the same petitioner
    // can't be asked for a second favour while their load is in transit.
    let old: Vec<_> = chart(&g).petitions.iter().map(|q| q.id).collect();
    for id in old {
        deed(&mut g, Deed::Decline { id });
    }
    for house in [0, 2, 3, 4, 1] {
        deed(&mut g, Deed::Hear { house });
        let id = chart(&g).serial;
        deed(&mut g, Deed::Accept { id });
        let before = g.clone();
        assert!(
            g.command(
                0,
                Command::Deed {
                    deed: Deed::Hear { house }
                }
            )
            .is_err()
        );
        assert_eq!(g, before);
    }
    assert_eq!(chart(&g).wagons.len(), 5);
    let mut twin = Game::restore(&g.snapshot()).unwrap();
    twin.step(250 * HZ);
    g.step(250 * HZ);
    assert_eq!(g, twin);
    let c = chart(&g).diet.charge.as_ref().unwrap();
    assert!(c.done, "{:?}", c);
    assert_eq!(chart(&g).diet.honours, [1, 0, 0, 0]);
    assert!(
        g.command(
            0,
            Command::Deed {
                deed: Deed::Pledge { option: 1 }
            }
        )
        .is_err()
    );

    let g = &mut tournament;
    deed(g, Deed::Pledge { option: 3 });
    go(g, [-6., -5.]);
    for _ in 0..2 {
        g.command(0, Command::Order { job: Job::Bow }).unwrap();
    }
    g.step(40 * HZ);
    for _ in 0..120 {
        if !g.raid && g.towns[0].under_fire == 0 {
            break;
        }
        g.step(HZ);
    }
    assert_eq!(g.towns[0].under_fire, 0);
    // Let wounded competitors leave the infirmary before calling the lists.
    let home = g.towns[0].buildings[0].as_ref().unwrap().at;
    for _ in 0..65 {
        if g.squads
            .iter()
            .filter(|u| {
                u.side == 0 && u.hp > 0 && (u.at[0] - home[0]).hypot(u.at[1] - home[1]) < 14.
            })
            .count()
            >= 2
        {
            break;
        }
        g.step(HZ);
    }
    deed(g, Deed::Tourney);
    for _ in 0..3 {
        // What the kitchen has left depends on two years of robbers.
        g.towns[0].stock[BREAD] = g.towns[0].stock[BREAD].max(20);
        deed(g, Deed::Charter { option: 0 });
        g.step(240 * HZ);
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), *g);
    }
    assert_eq!(chart(g).diet.honours, [0, 0, 0, 1]);
}

#[test]
fn a_forged_seal_cannot_crash_the_court_and_older_letters_still_open() {
    let g = village();
    let mut before: serde_json::Value = serde_json::from_str(&g.snapshot()).unwrap();
    before["realm"].as_object_mut().unwrap().remove("diet");
    assert_eq!(Game::restore(&before.to_string()).unwrap(), g);
    for key in ["seals", "honours", "charge"] {
        let mut v: serde_json::Value = serde_json::from_str(&g.snapshot()).unwrap();
        v["realm"]["diet"][key] = match key {
            "seals" => serde_json::json!([8, null, null, 1, null]),
            "honours" => serde_json::json!([1, u32::MAX, 0, 0]),
            _ => {
                serde_json::json!({"kind":100,"until":3000,"houses":0,"defended":0,"holy":0,"alms":false,"judgments":0,"tourney":true,"done":false})
            }
        };
        assert!(Game::restore(&v.to_string()).is_err());
    }
    let mut v: serde_json::Value = serde_json::from_str(&g.snapshot()).unwrap();
    v["realm"]["petitions"][0]["seal"] = serde_json::json!(0);
    assert!(Game::restore(&v.to_string()).is_err());
    let mut moving = g.clone();
    deed(&mut moving, Deed::Accept { id: 1 });
    let mut v: serde_json::Value = serde_json::from_str(&moving.snapshot()).unwrap();
    v["realm"]["wagons"][0]["quest"]["seal"] = serde_json::json!(usize::MAX);
    assert!(Game::restore(&v.to_string()).is_err());
    v["realm"]["wagons"][0]["quest"]["seal"] = serde_json::json!(1);
    assert!(Game::restore(&v.to_string()).is_err());
    v["realm"]["wagons"][0]["quest"]["place"] = serde_json::json!(usize::MAX);
    assert!(Game::restore(&v.to_string()).is_err());
}

#[test]
fn the_choices_change_actual_work_road_life_and_safety() {
    // All ten legal trips have their own integration coverage above. For
    // measurements, switch a single grant at a time in two otherwise identical
    // towns. Stop just before a boundary to avoid measuring unrelated income.
    let mut winter = found();
    let mut relief = winter.clone();
    winter.realm.as_mut().unwrap().diet.seals[0] = Some(0);
    relief.realm.as_mut().unwrap().diet.seals[0] = Some(1);
    for state in [&mut winter, &mut relief] {
        while state.wave < 1 || state.raid {
            state.step(1);
        }
    }
    assert_eq!(chart(&winter).visits[0].burnt - winter.tick, 180 * HZ);
    assert_eq!(chart(&relief).visits[0].burnt - relief.tick, 45 * HZ);

    let mut base = village();
    let mut riders = base.clone();
    riders.realm.as_mut().unwrap().diet.seals[1] = Some(0);
    let mut spare = base.clone();
    spare.realm.as_mut().unwrap().diet.seals[1] = Some(1);
    for state in [&mut riders, &mut spare] {
        state.step(state.next_wave - state.tick);
        deed(state, Deed::Accept { id: 1 });
    }
    let a = chart(&riders);
    let b = chart(&spare);
    assert_eq!(
        a.attack.as_ref().unwrap().arrives - b.attack.as_ref().unwrap().arrives,
        24 * HZ
    );
    let ratio = a.wagons[0].duration as f32 / b.wagons[0].duration as f32;
    assert!((1.28..1.37).contains(&ratio));

    endow(&mut base);
    deed(&mut base, Deed::Alliance { house: 0 });
    let mut doctor = base.clone();
    let mut scout = base.clone();
    for (state, k) in [(&mut doctor, 0), (&mut scout, 1)] {
        state.realm.as_mut().unwrap().diet.seals[2] = Some(k);
        state.squads[0].hp = 50;
        state.step(2 * HZ);
    }
    assert_eq!(doctor.squads[0].hp, 55);
    assert_eq!(scout.squads[0].hp, 50);
    let count = |g: &Game| chart(g).tracks.iter().map(|n| n.count_ones()).sum::<u32>();
    assert!(count(&scout) > count(&doctor));

    let mut forge = base.clone();
    let mut masons = base.clone();
    for (state, k) in [(&mut forge, 0), (&mut masons, 1)] {
        state.realm.as_mut().unwrap().diet.seals[3] = Some(k);
        state.towns[0].stock[LEATHER] = 1;
        state.command(0, Command::Order { job: Job::Mail }).unwrap();
        deed(state, Deed::Appoint { master: 2 });
        deed(state, Deed::Raise { site: 0 });
        state.step(7 * HZ);
    }
    assert!(forge.squads[0].mail);
    assert!(!masons.squads[0].mail);
    assert_eq!(masons.towns[0].buildings[0].as_ref().unwrap().masons, 735);
    assert_eq!(forge.towns[0].buildings[0].as_ref().unwrap().masons, 805);

    let mut guild = base.clone();
    let mut toll = base;
    for (state, k) in [(&mut guild, 0), (&mut toll, 1)] {
        let realm = state.realm.as_mut().unwrap();
        realm.diet.seals[4] = Some(k);
        realm.visits[23].claimed = true;
        state.towns[0].stock[COINS] = 20;
        state.step(240 * HZ - state.tick % (240 * HZ));
    }
    assert_eq!(toll.towns[0].stock[COINS] - guild.towns[0].stock[COINS], 3);
}

#[test]
fn the_early_gate_cannot_lock_the_last_worker_out_of_the_quarry() {
    let mut g = found();
    for (kind, at) in [
        (Kind::Woodcutter, [-14., -5.]),
        (Kind::Farm, [-11., 5.]),
        (Kind::Mill, [-1., 4.]),
        (Kind::Bakery, [-1., -8.]),
    ] {
        order(&mut g, kind, at);
        g.step(30 * HZ);
    }
    g.command(
        0,
        Command::Wall {
            a: [-9., -1.],
            b: [-6., -1.],
            kind: Fort::Gate,
        },
    )
    .unwrap();
    let t = &g.towns[0];
    assert_eq!((t.residents, t.homes, t.stock[STONE]), (10, 10, 1));
    let err = g
        .command(
            0,
            Command::Build {
                kind: Kind::Quarry,
                at: [-13., -15.],
                facing: None,
            },
        )
        .unwrap_err();
    assert!(err.contains("Wohnhaus") && err.contains("Stein"), "{err}");
    g.step(45 * HZ);
    // No passive income beyond the two fieldstones for a cottage.
    assert_eq!(g.towns[0].stock[STONE], 2);
    order(&mut g, Kind::House, [-6.5, 2.5]);
    g.step(48 * HZ);
    assert_eq!(g.towns[0].homes, 14);
    order(&mut g, Kind::Quarry, [-13., -15.]);
    g.step(65 * HZ);
    assert!(g.towns[0].stock[STONE] >= 4);
    assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
}

#[test]
fn without_a_free_bed_the_families_also_gather_the_fifth_log() {
    let mut g = found();
    for (kind, at) in [
        (Kind::Quarry, [-13., -15.]),
        (Kind::Farm, [-11., 5.]),
        (Kind::Mill, [-1., 4.]),
        (Kind::Bakery, [-1., -8.]),
    ] {
        order(&mut g, kind, at);
    }
    assert_eq!(g.towns[0].residents, 10);
    g.step(110 * HZ);
    assert_eq!(g.towns[0].stock[WOOD], 5);
    order(&mut g, Kind::House, [-6.5, 0.5]);
    g.step(60 * HZ);
    assert_eq!(g.towns[0].stock[WOOD], 4);
    order(&mut g, Kind::Woodcutter, [-14., -5.]);
}

#[path = "realm/defence.rs"]
mod defence;

#[path = "realm/borough.rs"]
mod borough;

#[path = "realm/guilds.rs"]
mod guilds;

#[path = "realm/works.rs"]
mod works;

#[path = "realm/feud.rs"]
mod feud;

#[path = "realm/plots.rs"]
mod plots;

#[path = "realm/table.rs"]
mod table;

#[path = "realm/linden.rs"]
mod linden;
#[path = "realm/ring.rs"]
mod ring;
#[path = "realm/sky.rs"]
mod sky;

#[path = "realm/wild.rs"]
mod wild;
