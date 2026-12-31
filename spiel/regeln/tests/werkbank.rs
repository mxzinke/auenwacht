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
        zutaten.iter().for_each(|&(x, n)| b.stelle_lager(x, n));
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
/// Called away from deep in the mountain he comes out at its mouth, past car and heap, and not through post and shaft.
#[test]
fn aus_dem_berg_nur_durchs_mundloch() {
    use regeln::leute::Tun;
    let mut w = Welt::neu(3);
    let id = w.stelle_hin(Art::Stollen, w.adern[0].ort, 0.);
    let (b, ziel) = (w.bau(id).unwrap().clone(), w.bauten[0].tuer());
    let m = w.leute.iter_mut().find(|m| m.tauglich()).unwrap();
    let wer = m.id;
    (m.arbeit, m.drin, m.ort) = (Some(id), Some(id), b.welt([0., -3.9]));
    m.pfad_verwerfen();
    m.neuer_plan([Tun::Renn(ziel)].into());
    let mut z = -4.;
    while z < 4. {
        w.schritt();
        let [x, jetzt] = b.lokal(w.wer(wer).unwrap().ort);
        assert!(x.abs() < 1.1 && jetzt > z - 0.01, "bei {x:.2} {jetzt:.2}, zuletzt {z:.2}");
        z = jetzt;
    }
}
