use super::*;

/// The town wall runs right past the front door: nobody has to stand in it for the baskets there, what does not fit goes inside.
#[test]
fn vor_dem_haus_an_der_mauer_steht_niemand_in_ihr() {
    let mut w = crate::Welt::neu(1);
    (w.ohne_vorfaelle, w.offen) = (true, 10);
    let o = (0..6000).map(|i| (22. + (i as f32).sqrt(), i as f32 * 2.399)).map(|(r, v)| [r * v.sin(), r * v.cos()]);
    let o = o.into_iter().find(|&[x, y]| (-9..=9).all(|k| (-9..=9).all(|q| w.karte_frei([x + q as f32, y + k as f32])))).unwrap();
    let haus = w.stelle_hin(Wohnhaus, o, 0.);
    let vorn = w.bau(haus).unwrap().mass()[1] / 2.;
    let waren = [Kohl, Fisch, Brot, Salzfisch, Bier, Korn];
    let drinnen = |w: &crate::Welt| waren.into_iter().filter(|&g| w.stapel(w.bau(haus).unwrap(), g).is_none()).count();
    assert_eq!(drinnen(&w), 0);
    w.stelle_hin(Mauer, [o[0], o[1] + vorn + 2.9], 0.);
    w.nach_dem_laden();
    for g in waren {
        let hier = w.griff(w.bau(haus).unwrap(), g).0;
        assert!(w.karte.frei(hier), "{g:?} bei {hier:?}");
    }
    assert!((1..6).contains(&drinnen(&w)), "{}", drinnen(&w));
}
