use regeln::{Art::*, Ware::*, Welt, abstand};
use zimmerei::Art as Z;

#[test]
fn arbeit_am_werkstueck() {
    let mut w = Welt::neu(1);
    let mut fehler = vec![];
    for (art, modell, name, y) in [
        (Holzfaeller, Z::Holzfaeller, "klotz", 0.641),
        (Saege, Z::Saege, "bock", 0.906),
        (Schmiede, Z::Schmiede, "eisen", 0.749),
        (Backstube, Z::Backstube, "brot", 0.993),
        (Braukeller, Z::Braukeller, "bier", 0.),
        (Salzerei, Z::Salzerei, "salz", 0.02),
        (Steinbruch, Z::Steinbruch, "stein", 0.008),
    ] {
        let bau = zimmerei::baue(modell, 1);
        let [x, h, z] = bau.plaetze.iter().find(|p| p.name == name).unwrap().ort;
        let (fuss, ziel) = art.werkplatz().unwrap();
        let d = abstand([x, z], fuss);
        if d > 1.06 || abstand(ziel, [x, z]) > 0.01 || (h - y).abs() > 0.01 {
            fehler.push(format!("{art:?} {fuss:?} → {ziel:?}, Modell [{x}, {h}, {z}], Abstand {d:.3}"));
        }
    }
    for (art, modell, ware, name) in [
        (Holzfaeller, Z::Holzfaeller, Brennholz, "stapel"),
        (Saege, Z::Saege, Bretter, "bretter"),
        (Schmiede, Z::Schmiede, Werkzeug, "werkzeug"),
        (Schmiede, Z::Schmiede, Waffen, "werkzeug"),
        (Backstube, Z::Backstube, Brot, "brot"),
        (Salzerei, Z::Salzerei, Salzfisch, "salzfisch"),
        (Braukeller, Z::Braukeller, Bier, "bier"),
        (Steinbruch, Z::Steinbruch, Stein, "stein"),
        (Muehle, Z::Muehle, Mehl, "mehl"),
        (Stollen, Z::Stollen, Eisen, "eisen"),
        (Stollen, Z::Stollen, Kohle, "kohle"),
        (Fischer, Z::Fischer, Fisch, "korb"),
        (Acker, Z::Acker, Korn, "korn"),
        (Weide, Z::Weide, Wolle, "wolle"),
    ] {
        let id = w.stelle_hin(art, [25., 22.], 1.2);
        let b = w.bau(id).unwrap();
        let bau = zimmerei::baue(modell, 1);
        let [x, _, z] = bau.plaetze.iter().find(|p| p.name == name).unwrap().ort;
        let (fuss, ziel) = b.ausgabe(ware).unwrap();
        // Long racks are reached at the end nearest the worker.
        let breite = match ware {
            Brennholz => 1.58,
            Bretter => 0.96,
            Brot => 2.257 / 2. - 0.128, // Half table width from the bread marker.
            _ => 0.,
        };
        let rack = [b.welt([x - breite, z]), b.welt([x + breite, z])];
        let laenge = abstand(rack[0], ziel) + abstand(rack[1], ziel);
        assert!(laenge <= 2. * breite + 0.01 && abstand(fuss, ziel) < 1., "{art:?} {ware:?}");
    }
    assert!(fehler.is_empty(), "{}", fehler.join("\n"));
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
