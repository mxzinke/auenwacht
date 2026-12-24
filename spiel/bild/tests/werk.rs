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
        assert!(abstand(ziel, b.welt([x, z])) < 0.01 && abstand(fuss, ziel) < 1., "{art:?}");
    }
    assert!(fehler.is_empty(), "{}", fehler.join("\n"));
}
