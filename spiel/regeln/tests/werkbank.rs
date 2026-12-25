//! A bench never locks itself out, and an empty mine says so.
use regeln::bauen::{Betrieb, Lage};
use regeln::{Art, Ware, Welt};

#[test]
fn zutaten_sperren_keine_werkbank() {
    let mut w = Welt::neu(3);
    for (art, zutaten) in [(Art::Salzerei, [(Ware::Fisch, 9), (Ware::Salz, 3)]), (Art::Schmiede, [(Ware::Eisen, 6), (Ware::Brennholz, 6)])] {
        let id = w.stelle_hin(art, [40., 10.], 0.);
        let m = w.leute.iter().find(|m| m.tauglich()).unwrap().id;
        w.leute.iter_mut().find(|x| x.id == m).unwrap().arbeit = Some(id);
        let b = w.bau_mut(id).unwrap();
        zutaten.iter().for_each(|&(x, n)| b.lager[x] = n);
        (b.betrieb, b.ruhe) = (Betrieb::Immer, 100.);
        assert_ne!(w.lage(id), Lage::Voll, "{art:?} ist voll von dem, was sie verarbeiten soll");
    }
}
#[test]
fn leerer_stollen_heisst_leer() {
    let mut w = Welt::neu(3);
    let ort = w.adern[0].ort;
    let id = w.stelle_hin(Art::Stollen, ort, 0.);
    w.bau_mut(id).unwrap().betrieb = Betrieb::Steht;
    assert_eq!(w.lage(id), Lage::Steht);
    w.adern.iter_mut().for_each(|a| a.menge = 0);
    assert_eq!(w.lage(id), Lage::Leer);
    // Told to dig all the same, nobody goes in for nothing.
    let m = w.leute.iter().find(|m| m.tauglich()).unwrap().id;
    w.leute.iter_mut().find(|x| x.id == m).unwrap().arbeit = Some(id);
    w.bau_mut(id).unwrap().betrieb = Betrieb::Immer;
    assert_eq!(w.lage(id), Lage::Leer);
}
