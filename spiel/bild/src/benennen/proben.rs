//! Aim through the centre of the model from above and from the side. The point on the ground behind it misses.
use super::*;

fn strahl(p: Vector3) -> Strahl {
    Strahl::neu(p + Vector3::new(0., 6., 8.), Vector3::new(0., -0.6, -0.8), 25.)
}
fn pruefe(r: Strahl, soll: &str) {
    let (zeichen, wort) = r.name.expect("Treffer");
    assert_eq!(wort, soll);
    assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../godot/tafel/{}/{}.png", zeichen.0, zeichen.1)).exists(), "{wort}: {zeichen:?}");
}

macro_rules! hof {
    ($($test:ident:$art:ident=>$soll:literal),+$(,)?)=>{$(
        #[test]
        fn $test(){
            let z=Zeug::$art;
            let t=formen::lage([7.,-4.],3.,1.24);
            let bau=zimmerei::ziere(crate::hof::zier(z),6);
            let teil=Hofteil::neu(z,t,&bau);
            let p=t*teil.kasten.center();
            let mut r=strahl(p);
            teil.benenne(&mut r,||None);
            pruefe(r,$soll);
            let mut vorbei=strahl(p+Vector3::RIGHT*8.);
            teil.benenne(&mut vorbei,||None);
            assert!(vorbei.name.is_none());
        }
    )+};
}
hof! {
    bank:Bank=>"Bank",
    holz:Holzstoss=>"Holzstapel",
    kiste:Kiste=>"Kiste",
    zaun:Flechtzaun=>"Flechtzaun",
    latten:Lattenzaun=>"Lattenzaun",
    huehner:Huehnerstall=>"Hühnerstall",
    hund:Hundehuette=>"Hundehütte",
    bienen:Bienenkorb=>"Bienenbank",
    waesche:Waescheleine=>"Wäscheleine",
    fass:Fass=>"Fass",
    heu:Heuhaufen=>"Heuhaufen",
    laterne:Laterne=>"Laterne",
    weg:Wegweiser=>"Wegweiser",
    stroh:Strohmann=>"Strohmann",
    tenne:Tenne=>"Tenne",
    mist:Misthaufen=>"Misthaufen",
    klotz:Hackklotz=>"Hackklotz",
}

macro_rules! aufbau {
    ($($test:ident:$art:ident=>$soll:literal),+$(,)?)=>{$(
        #[test]
        fn $test(){
            let z=Zier::$art;
            let t=formen::lage([-11.,8.],2.,-0.63);
            let bau=zimmerei::ziere(z,0);
            let k=Hofteil::grenzen(&bau);
            let mut r=strahl(t*k.center());
            r.kasten(t,k,||zier(z));
            pruefe(r,$soll);
        }
    )+};
}
aufbau! {
    feuer:Lagerfeuer=>"Lagerfeuer",
    zelt:Zelt=>"Zelt",
    sitz:Sitzstamm=>"Sitzstamm",
    sitzklotz:Sitzklotz=>"Sitzklotz",
    feuerholz:Feuerholz=>"Feuerholz",
    wagen:Reisewagen=>"Karren",
    handkarren:Handkarren=>"Handkarren",
    ochsenkarren:Ochsenkarren=>"Ochsenkarren",
    haendler:Haendlerwagen=>"Händlerwagen",
    boot:Ruderboot=>"Fischerboot",
    markt:Marktstand=>"Marktstand",
    maibaum:Maibaum=>"Maibaum",
    buehne:Buehne=>"Bühne",
    grab:Grabkreuz=>"Grab",
    festbude:Bude=>"Festbude",
    festfeuer:Grossfeuer=>"Festfeuer",
    wildgans:Gans=>"Wildgans",
    geruest:Geruest=>"Baugerüst",
    kran:Kran=>"Kran",
}
#[test]
fn alle_zeichen_gibt_es() {
    for z in Zier::ALLE {
        let n = zier(z);
        let mut r = strahl(Vector3::ZERO);
        r.ding(Transform3D::IDENTITY, [1.; 3], || zier(z));
        pruefe(r, &n.1);
    }
}
#[test]
fn dorfbrunnen_auch_im_winter() {
    for (eis, name) in [(false, "Dorfbrunnen · offen"), (true, "Dorfbrunnen · zugefroren")] {
        let t = formen::lage(regeln::hof::PLATZ, 1., regeln::brunnen::DREH);
        let mut r = strahl(t.origin + Vector3::UP * 0.4);
        r.brunnen(t, zimmerei::DORFBRUNNEN, eis);
        pruefe(r, name);
    }
}
#[test]
fn stapel_am_wagen() {
    let w = Welt::gegruendet(5, &regeln::gruendung::Aufbruch::vorschlag(5));
    let stapel = w.lagerstapel();
    assert!(!stapel.is_empty());
    for s in &stapel {
        let p = Vector3::new(s.ort[0], 10., s.ort[1]);
        let mut r = Strahl::neu(p, Vector3::DOWN, 20.);
        for st in &stapel {
            r.ding(formen::lage(st.ort, 0., st.dreh), [st.mass[0], 0.7, st.mass[1]], || ware(st.ware, st.menge));
        }
        let (zeichen, was) = r.name.unwrap();
        assert_eq!(zeichen, rat::warenbild(s.ware));
        assert!(was.ends_with(&format!(" · {}", s.menge)));
    }
}
#[test]
fn baeume_ueber_dem_boden() {
    for (i, s) in ["Buche", "Eiche", "Birke", "Kiefer", "Fichte", "Apfelbaum"].into_iter().enumerate() {
        for reif in [false, true] {
            let p = Vector3::new(8., if reif { 6. } else { 1. }, 5.);
            let mut r = strahl(p);
            r.pflanze(p - Vector3::UP * 0.68, landschaft::Bewuchs::Baum(i, reif), 1., 1.);
            pruefe(r, &format!("{s} · {}", if reif { "reif" } else { "jung" }));
        }
    }
}
#[test]
fn vorn_ist_vorn_und_hinterm_dach_ist_nichts() {
    let t = formen::lage([4., -7.], 1., 0.6);
    let p = t.origin + Vector3::UP;
    for umgekehrt in [false, true] {
        let mut r = strahl(p);
        let mut v = [(t, Zier::Lagerfeuer), (formen::lage([4., -3.], 4., 0.), Zier::Zelt)];
        if umgekehrt {
            v.reverse()
        }
        for (t, z) in v {
            r.ding(t, [1., 2., 1.], || zier(z))
        }
        pruefe(r, "Zelt");
    }
    let mut r = strahl(p);
    r.bis = 5.;
    r.ding(t, [1., 2., 1.], || zier(Zier::Lagerfeuer));
    assert!(r.name.is_none());
}
#[test]
fn kurze_ruhe_klick_und_weiter() {
    let mut h = Hinweis::default();
    let p = Vector2::new(55., 30.);
    let n = || Some(zier(Zier::Lagerfeuer));
    h.ruht(p, 1., n());
    assert!(h.hand(1.2).is_none());
    h.ruht(p + Vector2::ONE, 1.24, n());
    assert!(matches!(h.hand(1.26),Some(tafel::Hand::Name((_,s))) if s=="Lagerfeuer"));
    h.ruht(p, 1.27, None);
    assert!(h.hand(1.27).is_none());
    h.klick(p, n());
    assert!(matches!(h.hand(1.28),Some(tafel::Hand::Name((_,s))) if s=="Lagerfeuer"));
    h.ruht(p + Vector2::RIGHT * 10., 1.29, n());
    assert!(h.hand(1.29).is_none());
}

#[test]
fn busch_und_fels() {
    for (was, name) in
        [(landschaft::Bewuchs::Busch, "Busch"), (landschaft::Bewuchs::Fels, "Fels"), (landschaft::Bewuchs::Duerr, "Dürrer Baum"), (landschaft::Bewuchs::Stumpf, "Baumstumpf")]
    {
        let p = Vector3::new(17., 3., 5.);
        let mut r = strahl(p + Vector3::UP * 0.4);
        r.pflanze(p, was, 1.2, 1.);
        pruefe(r, name);
    }
}
#[test]
fn jede_reihe_im_beet() {
    for (i, s) in [None, Some("Kohl"), Some("Lauch"), Some("Erbsen"), Some("Lavendel"), Some("Blumen")].into_iter().enumerate() {
        let t = formen::lage([9. + i as f32 * 0.72, 7.], 4., 0.);
        let mut r = strahl(t.origin + Vector3::UP * 0.05);
        r.beet(t, s);
        pruefe(r, s.unwrap_or("Beet"));
    }
}
#[test]
fn fundorte() {
    for (art, was) in regeln::orte::Fundart::ALLE.into_iter().zip(["Ruine", "Einsiedler", "Verlassener Stollen", "Hügelgrab", "Alte Kapelle", "Alte Brücke", "Bärenhöhle"]) {
        let t = formen::lage([12., -4.], 3., 0.);
        let mut r = strahl(t.origin + Vector3::UP);
        r.ding(t, [3., 2., 3.], || wort(art.name(), "suche"));
        pruefe(r, was);
    }
}

#[test]
fn kisten_koerbe_und_andere_hofspuren() {
    for s in zimmerei::Spur::ALLE {
        let t = formen::lage([9., 5.], 3., 1.1);
        let teil = Hofteil::spur(s, t, &zimmerei::spur(s, 1));
        let p = t * teil.kasten.center();
        let mut r = strahl(p);
        teil.benenne(&mut r, || None);
        pruefe(r, &spur(s).1);
    }
}
#[test]
fn mengenwechsel_ohne_flackern() {
    let mut h = Hinweis::default();
    let p = Vector2::new(72., 300.);
    h.ruht(p, 1., Some(ware(Ware::Brennholz, 5)));
    h.ruht(p, 1.3, Some(ware(Ware::Brennholz, 4)));
    assert!(matches!(h.hand(1.3),Some(tafel::Hand::Name((_,s))) if s=="Holzstapel · 4"));
}

#[test]
fn eisloch() {
    for (offen, n) in [(true, "Eisloch"), (false, "Zugefrorenes Eisloch")] {
        let p = Vector3::new(4., 0., -13.);
        let mut r = strahl(p);
        r.eisloch(p, 1., offen);
        pruefe(r, n);
    }
}
#[test]
fn wolfsspur() {
    let mut r = strahl(Vector3::new(7., 1., 8.));
    r.faehrte([6., 7.], [8., 9.], |_| 1.);
    pruefe(r, "Wolfsspur");
}

#[test]
fn dorfplatz_und_baustelle() {
    let mut w = Welt::neu(5);
    let platz = regeln::orte::Bauplatz { ort: [-18., 23.], dreh: 0., weit: 6. };
    w.land.orte.weiler.push(regeln::orte::Weiler { platz, name: "Wiesengrund".into(), gebiet: 1, hoefe: vec![] });
    assert_eq!(Spiel::grundname(&w, [-17., 21.]).unwrap().1, "Wiesengrund");
    assert_ne!(Spiel::grundname(&w, [-8., 21.]).map(|n| n.1).as_deref(), Some("Wiesengrund"));
    let b = &mut w.bauten[0];
    b.stelle_bau(0.249, None);
    let mut r = strahl(formen::lage(b.ort, 0., b.dreh).origin);
    r.ding(formen::lage(b.ort, 0., b.dreh), [3., 1., 3.], || baustelle(b));
    pruefe(r, "Baustelle · 25 %");
    b.stelle_bau(0.999, None);
    assert_eq!(baustelle(b).1, "Baustelle · 99 %");
    assert_eq!(tafel::bauprozent(1.), 100);
}

#[test]
fn truppen_am_feldzeichen() {
    use regeln::herrschaft::rotte::Truppenart::*;
    for (art, name) in [(Wache, "Turmwache"), (Spiess, "Spießträger"), (Bogen, "Bogenschützen"), (Landsturm, "Landsturm")] {
        let t = formen::lage([7., 8.], 2., 0.);
        let mut r = strahl(t.origin + Vector3::UP * 2.8);
        r.ding(t, [0.2, 3., 0.2], || Spiel::trupp(art, 7));
        pruefe(r, &format!("{name} · 7"));
    }
}

#[test]
fn wer_im_zelt_wohnt() {
    let welt = Welt::gegruendet(5, &regeln::gruendung::Aufbruch::vorschlag(5));
    let zelte = welt.zelte();
    assert!(!zelte.is_empty());
    for z in zelte {
        let h = welt.haushalt(z.haushalt).unwrap();
        let t = formen::lage(z.ort, welt.land.y(z.ort), z.dreh);
        let mut r = strahl(t.origin + Vector3::UP);
        r.zelt(t, [2., 2., 3.], Some(h));
        assert_eq!(r.familie, Some(h.id));
        pruefe(r, &format!("Zelt der Familie {}\nVerschwindet, sobald die Familie ein Haus hat", h.name));
    }
    let (o, d) = welt.schlafplatz().unwrap();
    let t = formen::lage(o, welt.land.y(o), d);
    let mut r = strahl(t.origin + Vector3::UP);
    r.zelt(t, [2., 2., 3.], None);
    assert_eq!(r.familie, None);
    pruefe(r, "Dein Zelt\nWird abgebaut, sobald die Burg steht");
}
