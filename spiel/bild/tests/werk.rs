use regeln::werk::{AMBOSS, BACKGANG, BOCK, BRUCHPLATZ, HALDE, HASPEL, LAKE, SACKPLATZ, TROG};
use regeln::{Art::*, Ort, Ware::*, Welt, abstand};
use zimmerei::{Art as Z, Bau};

/// Where goods lie on their mark: the first four stand in two rows behind it.
fn haufen(bau: &Bau, name: &str) -> Vec<Ort> {
    let mitte = |p: &zimmerei::Platz| [p.ort[0] + 0.225 * p.blick.sin(), p.ort[2] + 0.225 * p.blick.cos()];
    bau.plaetze.iter().filter(|p| p.name == name).map(mitte).collect()
}
fn marke(bau: &Bau, name: &str) -> Ort {
    let p = bau.plaetze.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("keine Marke {name}"));
    [p.ort[0], p.ort[2]]
}
/// How high the model is at this spot, up to the head of a man.
fn hoch(bau: &Bau, [x, z]: Ort) -> f32 {
    let mut aus = 0f32;
    for d in bau.nah.iter().flat_map(|n| n.index.chunks(3).map(|d| [0, 1, 2].map(|i| n.ort[d[i] as usize]))) {
        let [a, b, c] = d;
        let flaeche = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
        if flaeche.abs() < 1e-6 {
            continue;
        }
        let u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / flaeche;
        let v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / flaeche;
        let y = a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]);
        if u >= 0. && v >= 0. && u + v <= 1. && y < 1.6 {
            aus = aus.max(y);
        }
    }
    aus
}

/// The rules know where hands reach, the models what stands there. Every place that does not fit is listed.
#[test]
fn arbeit_am_werkstueck() {
    let mut fehler = vec![];
    let modell = |a: regeln::Art| {
        let z = match a {
            Holzfaeller => Z::Holzfaeller,
            Saege => Z::Saege,
            Schmiede => Z::Schmiede,
            Backstube => Z::Backstube,
            Braukeller => Z::Braukeller,
            Salzerei => Z::Salzerei,
            Steinbruch => Z::Steinbruch,
            Stollen => Z::Stollen,
            Muehle => Z::Muehle,
            Fischer => Z::Fischer,
            Acker => Z::Acker,
            Weide => Z::Weide,
            _ => unreachable!(),
        };
        zimmerei::baue(z, 1)
    };
    // Work at something with a mark of its own.
    let [_, _, laibe, korb] = BACKGANG;
    for (art, (fuss, ziel), name, nah) in [
        (Holzfaeller, Holzfaeller.werkplatz().unwrap(), "klotz", 0.01),
        // The trunk is laid down before its middle, and the saw is set at its end.
        (Saege, ([BOCK[0], 0.2], BOCK), "bock", 0.01),
        (Schmiede, Schmiede.werkplatz().unwrap(), "esse", 0.25),
        (Schmiede, (Schmiede.werkplatz().unwrap().0, AMBOSS), "amboss", 0.45),
        (Schmiede, (Schmiede.werkplatz().unwrap().0, TROG), "trog", 0.05),
        (Braukeller, Braukeller.werkplatz().unwrap(), "bottich", 0.01),
        (Salzerei, LAKE, "lake", 0.01),
        (Muehle, SACKPLATZ, "sack", 0.01),
        (Steinbruch, HASPEL, "rad", 0.01),
        (Backstube, ([0., 2.9], korb), "brot", 0.45),
    ] {
        let m = marke(&modell(art), name);
        let (d, weit) = (abstand(ziel, m), abstand(fuss, ziel));
        if d > nah || !(0.4..1.75).contains(&weit) {
            fehler.push(format!("{art:?} {name}: Hand bei {ziel:?}, Marke {m:?}, {d:.2} m daneben, Füße {weit:.2} m davor"));
        }
    }
    // Work on something the model has there anyway: tables, the heap of ore, the wall of rock behind the block that falls.
    let bruch = BRUCHPLATZ.map(|(f, z)| [z[0] + 1.2 * (z[0] - f[0]).signum(), z[1]]);
    for (art, ziel, von, bis) in [
        (Backstube, Backstube.werkplatz().unwrap().1, 0.8, 1.1),
        (Backstube, laibe, 0.8, 1.1),
        (Salzerei, Salzerei.werkplatz().unwrap().1, 0.7, 1.1),
        (Stollen, HALDE[0].1, 0.1, 0.8),
        (Stollen, HALDE[1].1, 0.1, 0.8),
        (Steinbruch, bruch[0], 0.6, 1.6),
        (Steinbruch, bruch[1], 0.6, 1.6),
    ] {
        let h = hoch(&modell(art), ziel);
        if !(von..bis).contains(&h) {
            fehler.push(format!("{art:?}: bei {ziel:?} ist das Modell {h:.2} m hoch statt {von} bis {bis}"));
        }
    }
    // Where goods are taken from and put down there they are drawn, too. `breit`: half of a long rack, reached at any place.
    let mut w = Welt::neu(1);
    for (art, ware, name, breit, raus) in [
        (Holzfaeller, Brennholz, "stapel", 1.58, true),
        (Schmiede, Werkzeug, "werkzeug", 0., true),
        (Schmiede, Waffen, "werkzeug", 0., true),
        (Backstube, Brot, "brot", 0., true),
        (Salzerei, Salzfisch, "salzfisch", 0., true),
        (Braukeller, Bier, "bier", 0., true),
        (Steinbruch, Stein, "stein", 0., true),
        (Muehle, Mehl, "mehl", 0., true),
        (Stollen, Eisen, "eisen", 0., true),
        (Stollen, Kohle, "kohle", 0., true),
        (Fischer, Fisch, "korb", 0., true),
        (Acker, Korn, "korn", 0., true),
        (Weide, Wolle, "wolle", 0., true),
        (Backstube, Mehl, "mehl", 0., false),
        (Schmiede, Eisen, "eisen", 0., false),
        (Braukeller, Korn, "korn", 0., false),
        (Muehle, Korn, "korn", 0., false),
        (Salzerei, Fisch, "fisch", 0., false),
        (Salzerei, Salz, "salz", 0., false),
    ] {
        let id = w.stelle_hin(art, [25., 22.], 1.2);
        let b = w.bau(id).unwrap();
        let (fuss, ziel) = if raus { b.ausgabe(ware) } else { b.eingabe(ware) }.unwrap();
        let orte = haufen(&modell(art), name);
        let daneben = |[x, z]: Ort| (-10..=10).map(|k| abstand(b.welt([x + breit * k as f32 / 10., z]), ziel)).fold(f32::MAX, f32::min);
        let d = orte.iter().map(|&o| daneben(o)).fold(f32::MAX, f32::min);
        let weit = abstand(fuss, ziel);
        if d > 0.3 || !(0.5..1.).contains(&weit) {
            fehler.push(format!("{art:?} {ware:?}: Hand {d:.2} m neben dem Vorrat {orte:?}, Füße {weit:.2} m davor"));
        }
    }
    // Long timber comes off the shoulder sideways: beside the pile, looking along it.
    let id = w.stelle_hin(Saege, [25., 22.], 1.2);
    let b = w.bau(id).unwrap();
    let bau = modell(Saege);
    for (ware, (fuss, ziel), laengs) in [(Bretter, b.ausgabe(Bretter).unwrap(), [0., 1.]), (Stamm, b.eingabe(Stamm).unwrap(), [1., 0.])] {
        let m = marke(&bau, if ware == Stamm { "stamm" } else { "bretter" });
        let (stapel, achse) = (b.welt(m), [b.welt(laengs), b.ort]);
        let achse = [0, 1].map(|i| achse[0][i] - achse[1][i]);
        let blick = [0, 1].map(|i| (ziel[i] - fuss[i]) / abstand(fuss, ziel));
        let (d, schief) = (abstand(fuss, stapel), (achse[0] * blick[1] - achse[1] * blick[0]).abs());
        if !(0.25..0.8).contains(&d) || schief > 0.02 {
            fehler.push(format!("Saege {ware:?}: Füße {d:.2} m neben dem Stapel, {schief:.2} schief zu ihm"));
        }
    }
    assert!(fehler.is_empty(), "{} Plätze passen nicht:\n{}", fehler.len(), fehler.join("\n"));
}

#[test]
fn angelplatz_auf_dem_steg() {
    let bau = zimmerei::baue(Z::Fischer, 1);
    let [x, _, z] = bau.plaetze.iter().find(|p| p.name == "angeln").unwrap().ort;
    let mut w = Welt::neu(1);
    w.leute.truncate(1);
    let id = w.stelle_hin(Fischer, [25., 22.], 0.42);
    w.bau_mut(id).unwrap().betrieb = regeln::bauen::Betrieb::Immer;
    w.leute[0].arbeit = Some(id);
    w.leute[0].ort = w.bau(id).unwrap().tuer();
    let o = w.bau(id).unwrap().welt([x, z]);
    for _ in 0..900 {
        w.schritt();
        let m = &w.leute[0];
        if m.haltung == regeln::Haltung::Angeln {
            assert!(abstand(m.ort, o) < 0.01);
            assert!((m.blick - 0.42).cos() > 0.999);
            return;
        }
    }
    panic!("Niemand am Steg");
}

/// Hands, crank and bucket are told apart in the rules, the model and the clip: they have to mean the same well.
#[test]
fn an_der_kurbel() {
    use regeln::brunnen::{DORF, GAENGE, MARKT, UMLAUF, VOR, tief};
    for (steht, m) in [(DORF, zimmerei::DORFBRUNNEN), (MARKT, zimmerei::MARKTBRUNNEN)] {
        assert!((steht[0] - m.kurbel).abs() < 0.01 && steht[1] == -VOR, "{m:?}: die Hände greifen bei {steht:?}");
        // The bucket hangs in the shaft, not in the rim, and gets under water.
        assert!(m.innen() - zimmerei::TROMMEL > 0.17);
        // Between the posts and the hands there is room for an arm.
        assert!(m.kurbel - m.pfosten > 0.4);
    }
    assert!(tief(0.) == 0. && tief(UMLAUF) == 0. && (tief(2.6) - GAENGE).abs() < 1e-3);
    let clips = include_str!("../../godot/leute/clips.json");
    let clip = clips.split("\"mann_kurbeln\"").nth(1).expect("no clip kurbeln");
    let dauer: f32 = clip.split("\"dauer\":").nth(1).unwrap().split(',').next().unwrap().trim().parse().unwrap();
    assert_eq!(dauer, UMLAUF);
    let py = include_str!("../../bewegung/arbeit.py");
    assert!(py.contains(&format!("KURBEL = {:?}, {:?}, {VOR:?}\n", zimmerei::ACHSE, zimmerei::ARM)), "KURBEL in arbeit.py");
}
