use auenwacht_engine::*;

fn founding() -> Game {
    let mut g = Game::new(Mode::Free, Landscape::Forst);
    g.command(
        0,
        Command::Build {
            facing: None,
            kind: Kind::Smithy,
            at: [4.5, 6.],
        },
    )
    .unwrap();
    g.step(240);
    g
}

#[test]
fn reserve_the_work_on_the_anvil_and_charge_only_once() {
    let mut g = founding();
    g.command(0, Command::Order { job: Job::Shield }).unwrap();
    g.step(30);
    let spent = g.towns[0].spent;
    let left = g.towns[0].queue[0].left;
    g.command(
        0,
        Command::Equip {
            id: 3,
            job: Job::Shield,
        },
    )
    .unwrap();
    assert_eq!(g.towns[0].spent, spent);
    assert_eq!(g.towns[0].queue[0].left, left);
    assert_eq!(g.towns[0].queue.len(), 1);
    let before = g.snapshot();
    for (id, job) in [(3, Job::Shield), (3, Job::Ram), (999, Job::Mail)] {
        assert!(g.command(0, Command::Equip { id, job }).is_err());
    }
    assert_eq!(g.snapshot(), before);
    g.command(
        0,
        Command::Equip {
            id: 2,
            job: Job::Mail,
        },
    )
    .unwrap();
    g.command(0, Command::Order { job: Job::Shield }).unwrap();
    let mut restored = Game::restore(&g.snapshot()).unwrap();
    g.step(320);
    restored.step(320);
    assert_eq!(g, restored);
    assert!(g.squads[2].shield && g.squads[1].mail && g.squads[0].shield);
    assert!(!g.squads[1].shield);
    assert!(
        g.command(
            0,
            Command::Equip {
                id: 3,
                job: Job::Shield
            }
        )
        .is_err()
    );
}

#[test]
fn equipment_can_be_cancelled_and_never_issued_to_the_other_side() {
    let mut g = Game::duel();
    let before = g.snapshot();
    assert!(
        g.command(
            0,
            Command::Equip {
                id: 5,
                job: Job::Mail
            }
        )
        .is_err()
    );
    assert_eq!(g.snapshot(), before);
    let mut g = founding();
    let stock = g.towns[0].stock;
    g.command(
        0,
        Command::Equip {
            id: 3,
            job: Job::Mail,
        },
    )
    .unwrap();
    g.command(0, Command::Cancel { slot: 0 }).unwrap();
    assert_eq!(g.towns[0].stock, stock);
    g.step(180);
    assert!(!g.squads[2].mail);
}

fn palisade(g: &mut Game) -> u32 {
    g.command(
        0,
        Command::Wall {
            kind: Fort::Timber,
            a: [-12., 16.],
            b: [-7., 16.],
        },
    )
    .unwrap();
    g.towns[0].walls[1].id
}

#[test]
fn a_new_gate_fits_without_a_gap_or_changes_to_neighbours() {
    let mut g = founding();
    let id = palisade(&mut g);
    let old = g.towns[0].walls.clone();
    let mut hp = 70;
    for (work, next) in [(Work::Stone, 170), (Work::Gate, 110), (Work::Iron, 210)] {
        assert_eq!(g.towns[0].walls[1].hp, hp);
        g.command(0, Command::Rework { id, work }).unwrap();
        let walls = &g.towns[0].walls;
        assert_eq!(walls[0], old[0]);
        assert_eq!(walls[2], old[2]);
        assert_eq!(walls[0].b, walls[1].a);
        assert_eq!(walls[1].b, walls[2].a);
        hp = next;
        assert_eq!(walls[1].hp, hp);
        assert_eq!(walls[1].max_hp(), hp);
        assert_eq!(Game::restore(&g.snapshot()).unwrap(), g);
    }
    let stock = g.towns[0].stock;
    assert!(
        g.command(
            0,
            Command::Rework {
                id,
                work: Work::Iron
            }
        )
        .is_err()
    );
    assert_eq!(g.towns[0].stock, stock);
    g.command(0, Command::Open { id }).unwrap();
    assert!(g.towns[0].walls[1].open);
}

#[test]
fn no_repairs_during_an_assault_and_no_portcullis_without_a_smith() {
    let mut g = Game::duel();
    let id = palisade(&mut g);
    g.command(
        0,
        Command::Rework {
            id,
            work: Work::Gate,
        },
    )
    .unwrap();
    assert!(
        g.command(
            0,
            Command::Rework {
                id,
                work: Work::Iron
            }
        )
        .is_err()
    );
    assert!(
        g.command(
            1,
            Command::Rework {
                id,
                work: Work::Mend
            }
        )
        .is_err()
    );
    g.truce = 0;
    g.squads[3].at = [-9.5, 17.5];
    g.command(
        1,
        Command::March {
            ids: vec![4],
            at: [-9.5, 16.],
            target: Some(Target::Wall { id }),
        },
    )
    .unwrap();
    g.step(1);
    assert!(g.towns[0].walls[1].hp < 110);
    g.command(1, Command::Hold { ids: vec![4] }).unwrap();
    g.squads[3].at = [40., 14.];
    g.step(99);
    assert!(
        g.command(
            0,
            Command::Rework {
                id,
                work: Work::Mend
            }
        )
        .is_err()
    );
    g.step(1);
    g.command(
        0,
        Command::Rework {
            id,
            work: Work::Mend,
        },
    )
    .unwrap();
    assert_eq!(g.towns[0].walls[1].hp, 110);
}

#[test]
fn the_foundation_keeps_its_bearing_across_preview_build_and_reload() {
    let mut game = Game::new(Mode::Free, Landscape::Aue);
    let at = [4., -10.];
    let house = |facing| Command::Build {
        kind: Kind::House,
        at,
        facing,
    };
    let original = game.clone();
    assert!(game.command(0, house(Some(8))).is_err());
    assert_eq!(game, original);
    let quote: serde_json::Value =
        serde_json::from_str(&forecast(game.clone(), 0, house(Some(2))).unwrap()).unwrap();
    game.command(0, house(Some(2))).unwrap();
    let expected = std::f32::consts::FRAC_PI_2;
    assert_eq!(
        quote["building"]["bearing"].as_f64().unwrap() as f32,
        expected
    );
    let pos = quote["slot"].as_u64().unwrap() as usize;
    game.step(400);
    let restored = Game::restore(&game.snapshot()).unwrap();
    let site = restored.towns[0].buildings[pos].as_ref().unwrap();
    assert!(site.built());
    assert_eq!(site.bearing, Some(expected));
    // The pre-rotation wire format remains a normal road-facing order.
    let old: Command =
        serde_json::from_str(r#"{"type":"build","at":[4,-10],"kind":"house"}"#).unwrap();
    assert_eq!(old, house(None));
}
