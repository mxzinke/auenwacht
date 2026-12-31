//! Contact with the bench is measured from the exported motions, in metres.
use regeln::{
    Art, Haltung, TAG, Welt, Wer,
    fest::{Anlass, Festding},
    sitz::{Bank, Holz, sitzend},
};
use serde_json::Value;

#[test]
fn auf_dem_holz_auch_am_hang() {
    let glb = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../godot/leute/leute.glb")).unwrap();
    let ende = 20 + u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let d: Value = serde_json::from_slice(&glb[20..ende]).unwrap();
    let mut varianten = 0;
    let mut max = f32::default();
    let mut n = 0;
    for (name, wer, polster, wade) in [("mann", Wer::Mann, 0.153, 0.217), ("frau", Wer::Frau, 0.14, 0.261), ("kind", Wer::Kind, 0.11, 0.125)] {
        varianten += koerper(&d, &glb[ende + 8..], name, wer);
        let becken = d["nodes"].as_array().unwrap().iter().position(|v| v["name"] == format!("{name}_pelvis")).unwrap();
        for clip in ["sitzen", "sitzen_reden", "sitzen_trinken", "essen", "hinsetzen", "aufstehen"] {
            if wer == Wer::Kind && clip.starts_with("sitzen_") {
                continue;
            }
            let a = d["animations"].as_array().unwrap().iter().find(|a| a["name"] == format!("{name}_{clip}")).unwrap();
            let kanal = a["channels"].as_array().unwrap().iter().find(|k| k["target"]["node"] == becken && k["target"]["path"] == "translation").unwrap();
            let spur = &a["samplers"][kanal["sampler"].as_u64().unwrap() as usize];
            let daten = &d["accessors"][spur["output"].as_u64().unwrap() as usize];
            let block = &d["bufferViews"][daten["bufferView"].as_u64().unwrap() as usize];
            let start = ende + 8 + block["byteOffset"].as_u64().unwrap_or(0) as usize + daten["byteOffset"].as_u64().unwrap_or(0) as usize;
            for (art, brett) in [
                (Holz::Hof, 0.518),
                (Holz::Markt, 0.485),
                (Holz::Tisch, 0.5135),
                (Holz::Weg, 0.518),
                (Holz::Gasthaus, 0.5135),
                (Holz::Klotz, 0.512),
                (Holz::Stamm, 0.51),
                (Holz::Garten, 0.5135),
                (Holz::Festplatz, 0.5735),
            ] {
                for (dreh, hang) in [(0., 0.), (1.37, 0.23), (-2.51, -0.28)] {
                    let bank = Bank::neu(art, [15., -7.], dreh, 3.);
                    for x in [-0.47, 0.47] {
                        let x = if art == Holz::Klotz { 0. } else { x };
                        let boden = 3. + hang * x;
                        let (p, _) = bank.sitz(x, wer, boden, 0.);
                        let [quer, vor] = bank.lokal(p);
                        assert!((quer - x).abs() < 0.001 && vor + wade > bank.halb[1], "{art:?} {wer:?}: Wade im Holz");
                        let anzahl = daten["count"].as_u64().unwrap() as usize;
                        for (i, v) in glb[start..].chunks_exact(12).take(anzahl).enumerate() {
                            let t = i as f32 / (anzahl - 1) as f32;
                            let q = match clip {
                                "hinsetzen" => 1. - t,
                                "aufstehen" => t,
                                _ => 0.,
                            };
                            let (p, y) = bank.sitz(x, wer, boden, q);
                            let [_, vor] = bank.lokal(p);
                            if q > 0.22 {
                                assert!(vor > bank.halb[1], "Der Stand muss vor der Bank sein");
                                continue;
                            }

                            let hoch = f32::from_le_bytes(v[4..8].try_into().unwrap());
                            let ruecken = vor + f32::from_le_bytes(v[8..12].try_into().unwrap());
                            let ab = y + hoch - polster - (3. + brett);
                            max = max.max(ab.abs());
                            n += 1;
                            assert!(ab.abs() <= 0.03 && (q > 0.05 || ruecken.abs() < bank.halb[1]) && y + hoch > 3. + brett, "{wer:?} {clip} {art:?} Boden {boden}: {ab}");
                        }
                    }
                }
            }
        }
    }
    assert!(varianten >= 68);
    println!("{varianten} Körper, {n} Sitzproben, größte Abweichung {:.2} cm", max * 100.);
}

#[test]
fn beide_baenke_der_taverne_lassen_die_gaeste_aufrecht_aufstehen() {
    let mut w = Welt::neu(2);
    w.stelle_hin(Art::Taverne, [-34., 26.], 1.76);
    let holz = w.feste_baenke();
    let tische: Vec<_> = holz.iter().filter(|b| b.art == Holz::Tisch).collect();
    assert_eq!(tische.len(), 4);
    for b in tische {
        for x in [-0.83, -0.47, 0.47, 0.83] {
            let p = b.stand(x);
            assert!(w.am_tisch(p));
            let q = regeln::sitz::draussen(holz, p, Haltung::Gehen, None);
            let [seite, vor] = b.lokal(q);
            assert!((seite - x).abs() < 0.001 && vor < 0.24);
            assert!(regeln::abstand(q, b.an_der_tischkante(p)) < 0.001);
        }
    }
}

/// The guest in green in the midsummer save. Before the first tick he
/// already has his supper, 1.35 m from the barrel and right beside a bench.
#[test]
fn am_fasstisch_isst_man_im_stehen() {
    let mut w = Welt::neu(2);
    w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.);
    w.zeit = (5.0 + 17.5 / 24.) * TAG as f64;
    w.feste(Anlass::Rang);
    let t = w.feier.as_mut().unwrap().dinge.iter_mut().find(|a| a.was == Festding::Tisch).unwrap();
    t.stand = 1.;
    let o = t.ort;
    let mut m = w.leute[0].clone();
    m.id = 125;
    m.haltung = Haltung::Essen;
    m.fuhre = regeln::leute::Fuhre::Hand;
    m.plan_abbrechen();
    m.drin = None;
    m.ort = [o[0] - 1.048, o[1] + 0.851];
    assert!(!w.isst_am_boden(&m, false));
    let bank = Bank::neu(Holz::Markt, [o[0] - 0.477, o[1] + 1.563], 2.5475, 0.);
    for p in [m.ort, o, [o[0], o[1] + 0.7]] {
        let q = regeln::sitz::draussen(&[bank], p, m.haltung, w.feier.as_ref());
        assert!(regeln::abstand(q, o) >= 1.03 && bank.abstand(q) > 0.18);
    }
}

#[test]
fn niemand_steht_am_fest_in_einer_bank() {
    let (mut sitzt, mut tanzt, mut fehler, mut proben) = (0, 0, 0, 0);
    let mut drueber = 0;
    let (mut am_tisch, mut im_tisch, mut ohne_sitz) = (0, 0, 0);
    for (saat, tag) in [(1, 1), (2, 5), (3, 9), (4, 3), (5, 16)] {
        let mut w = Welt::neu(saat);
        w.ohne_vorfaelle = true;
        if saat != 2 {
            w.stelle_hin(Art::Marktplatz, [-34., 26.], 0.42);
        }
        w.zeit = ((tag as f32 + 16.5 / 24.) * TAG) as f64;
        w.feste(Anlass::Rang);
        let ende = w.zeit + (TAG * 6.5 / 24.) as f64;
        while w.zeit < ende {
            w.schritt();
            let holz = w.sitzbaenke();
            let tische: Vec<_> = w.feier.iter().flat_map(|f| &f.dinge).filter(|a| a.was == Festding::Tisch && a.stand > 0.).map(|a| a.ort).collect();
            for m in w.leute.iter().filter(|m| m.drin.is_none() && m.tot().is_none() && m.hoch <= 0. && m.bahre.is_none()) {
                for &t in &tische {
                    let d = regeln::abstand(m.ort, t);
                    // The edge of the tabletop plus 27 cm for the body.
                    im_tisch += (d < 1.03) as usize;
                    if d < 1.9 {
                        am_tisch += 1;
                        if m.haltung == Haltung::Essen && !m.auf_bank() {
                            ohne_sitz += w.isst_am_boden(m, false) as usize;
                        } else if sitzend(m) {
                            if let Some((b, x)) = regeln::sitz::platz(&holz, m.ort) {
                                im_tisch += (regeln::abstand(b.sitz(x, m.wer, 0., 0.).0, t) < 1.03) as usize;
                            } else {
                                ohne_sitz += 1;
                            }
                        }
                    }
                }
                if sitzend(m) {
                    if m.haltung == Haltung::Sitzen {
                        assert!(regeln::sitz::platz(&holz, m.ort).is_some(), "{} sitzt ohne Holz", m.id);
                        assert!(
                            !w.leute.iter().any(|a| a.id != m.id && a.drin.is_none() && sitzend(a) && regeln::abstand(a.ort, m.ort) < 0.55),
                            "{} sitzt auf einem besetzten Platz",
                            m.id
                        );
                    }
                    sitzt += 1;
                    continue;
                }
                tanzt += (m.haltung == Haltung::Tanzen) as usize;
                proben += 1;
                if let Some(b) = holz.iter().find(|b| b.abstand(m.ort) < 0.) {
                    // Whoever cannot get round it steps over it.
                    if matches!(m.haltung, Haltung::Gehen | Haltung::Rennen) {
                        drueber += 1;
                        continue;
                    }
                    if fehler < 5 {
                        println!("Saat {saat}, {} {:?} {:?} in {b:?}", m.id, m.haltung, m.ort);
                    }
                    fehler += 1;
                }
            }
        }
    }
    println!("{proben} Positionen, {sitzt} sitzend, {tanzt} tanzend, {fehler} im Holz, {drueber} darüber");
    println!("{am_tisch} am Fasstisch, {im_tisch} im Tisch, {ohne_sitz} ohne Sitzmöbel");
    assert!(sitzt > 0 && tanzt > 0 && am_tisch > 0);
    assert_eq!((im_tisch, ohne_sitz), (0, 0));
    assert_eq!(fehler, 0);
    assert!(drueber * 5000 < proben, "{drueber} von {proben} steigen über eine Bank");
}

/// Probe the horizontal faces themselves, in both levels of detail. A
/// changed plank or a moved market bench must fail even if the rig is unchanged.
#[test]
fn sitzflaechen_im_modell() {
    use zimmerei::{Art as A, Zier, baue, ziere};
    let markt = baue(A::Marktplatz, 0);
    let tav = baue(A::Taverne, 0);
    let gast = baue(A::Gaestehaus, 0);
    let [garten, fest] = [A::Garten, A::Festplatz].map(|a| baue(a, 0));
    let hof = ziere(Zier::Bank, 0);
    let stamm = ziere(Zier::Sitzstamm, 0);
    let klotz = ziere(Zier::Sitzklotz, 0);
    let mut baenke = vec![
        (&hof, Bank::neu(Holz::Hof, [0., 0.], 0., 0.)),
        (&stamm, Bank::neu(Holz::Stamm, [0., 0.], 0., 0.)),
        (&klotz, Bank::neu(Holz::Klotz, [0., 0.], 0., 0.)),
        (&gast, Bank::neu(Holz::Gasthaus, [-4.425, 3.27], 0., 0.04)),
    ];
    for x in [-3.128, 3.128] {
        for z in [6.116, 7.72] {
            baenke.push((&tav, Bank::neu(Holz::Tisch, [x, z], 0., 0.)));
        }
    }
    for (x, z, a) in regeln::sitz::MARKT {
        baenke.push((&markt, Bank::neu(Holz::Markt, [x, z], a, 0.03)));
    }
    for r in [-1., 1.] {
        baenke.push((&garten, Bank::neu(Holz::Garten, [1.25 * r, -1.45], 0., 0.)));
        baenke.push((&fest, Bank::neu(Holz::Festplatz, [1.85 * r, -2.61], 0., 0.)));
    }
    for (modell, b) in baenke {
        for netze in [&modell.nah, &modell.fern] {
            for x in [-0.47, 0.47] {
                let p = b.welt(if b.art == Holz::Klotz { 0. } else { x }, 0.072);
                let mut oben = 0f32;
                for n in netze {
                    for d in n.index.chunks_exact(3) {
                        let [a, b, c] = [0, 1, 2].map(|i| n.ort[d[i] as usize]);
                        if a[1] > 0.7 || (b[1] - a[1]).abs() + (c[1] - a[1]).abs() > 0.02 {
                            continue;
                        }
                        let seite = |u: [f32; 3], v: [f32; 3]| (v[0] - u[0]) * (p[1] - u[2]) - (v[2] - u[2]) * (p[0] - u[0]);
                        let s = [seite(a, b), seite(b, c), seite(c, a)];
                        if s.iter().sum::<f32>().abs() > 1e-6 && (s.iter().all(|v| *v >= -1e-6) || s.iter().all(|v| *v <= 1e-6)) {
                            oben = oben.max(a[1]);
                        }
                    }
                }
                assert!((oben - b.oben).abs() < 0.012, "{b:?} bei {p:?}: {oben}");
            }
        }
    }
}
/// Skin the actual body meshes in the seated pose, including the distant
/// meshes. Check calves and back separately from the free hem of a skirt.
fn koerper(d: &Value, bin: &[u8], name: &str, wer: Wer) -> usize {
    type Matrix = [[f32; 4]; 4]; // column first, as in glTF
    fn mal(a: Matrix, b: Matrix) -> Matrix {
        std::array::from_fn(|i| std::array::from_fn(|j| (0..4).map(|k| a[k][j] * b[i][k]).sum()))
    }
    fn zahl(b: &[u8], i: usize) -> f32 {
        f32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap())
    }
    let id = |v: &Value| v.as_u64().unwrap() as usize;
    let bytes = |v: &Value, typ: u64| {
        let a = &d["accessors"][id(v)];
        assert_eq!(a["componentType"], typ);
        let b = &d["bufferViews"][id(&a["bufferView"])];
        assert!(b["byteStride"].is_null());
        let start = (b["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0)) as usize;
        &bin[start..]
    };
    let skin = d["skins"].as_array().unwrap().iter().find(|s| s["name"] == name).unwrap();
    let bind = bytes(&skin["inverseBindMatrices"], 5126);
    let clip = d["animations"].as_array().unwrap().iter().find(|a| a["name"] == format!("{name}_sitzen")).unwrap();
    let knochen = skin["joints"].as_array().unwrap();
    let mut welt = std::collections::HashMap::new();
    let mut matrizen = vec![];
    for (i, node) in knochen.iter().enumerate() {
        let n = &d["nodes"][id(node)];
        let mut p: [f32; 3] = std::array::from_fn(|i| n["translation"][i].as_f64().unwrap_or(0.) as f32);
        let mut r = [0., 0., 0., 1.];
        for kanal in clip["channels"].as_array().unwrap().iter().filter(|k| k["target"]["node"] == *node) {
            let v = bytes(&clip["samplers"][id(&kanal["sampler"])]["output"], 5126);
            match kanal["target"]["path"].as_str().unwrap() {
                "translation" => p = std::array::from_fn(|i| zahl(v, i)),
                "rotation" => r = std::array::from_fn(|i| zahl(v, i)),
                _ => panic!("Unerwartete Skalierung im Sitzen"),
            }
        }
        let [x, y, z, w] = r;
        let mut m = [
            [1. - 2. * (y * y + z * z), 2. * (x * y + z * w), 2. * (x * z - y * w), 0.],
            [2. * (x * y - z * w), 1. - 2. * (x * x + z * z), 2. * (y * z + x * w), 0.],
            [2. * (x * z + y * w), 2. * (y * z - x * w), 1. - 2. * (x * x + y * y), 0.],
            [p[0], p[1], p[2], 1.],
        ];
        if i != 0 {
            m = mal(welt[&id(node)], m)
        }
        for k in n["children"].as_array().into_iter().flatten() {
            welt.insert(id(k), m);
        }
        matrizen.push(mal(m, std::array::from_fn(|j| std::array::from_fn(|k| zahl(bind, 16 * i + 4 * j + k)))));
    }
    let bank = Bank::neu(Holz::Hof, [0., 0.], 0., 0.);
    let (o, y) = bank.sitz(0., wer, 0., 0.);
    let mut varianten = 0;
    for mesh in d["meshes"].as_array().unwrap() {
        let art = mesh["name"].as_str().unwrap();
        if !art.strip_prefix(name).is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit())) {
            continue;
        }
        let mut wade = false;
        let mut ruecken = false;
        for teil in mesh["primitives"].as_array().unwrap() {
            let a = &teil["attributes"];
            let orte = bytes(&a["POSITION"], 5126);
            let gelenke = bytes(&a["JOINTS_0"], 5121);
            let gewichte = bytes(&a["WEIGHTS_0"], 5121);
            for i in 0..id(&d["accessors"][id(&a["POSITION"])]["count"]) {
                let j = &gelenke[4 * i..][..4];
                let g = &gewichte[4 * i..][..4];
                let haupt = j[(0..4).max_by_key(|&k| g[k]).unwrap()] as usize;
                let knoten = d["nodes"][id(&knochen[haupt])]["name"].as_str().unwrap();
                let bein = ["calf", "foot", "toes"].iter().any(|a| knoten.contains(a));
                if !bein && !knoten.contains("spine") && !knoten.ends_with("_chest") {
                    continue;
                }
                wade |= bein;
                ruecken |= !bein;
                let p = [zahl(orte, 3 * i), zahl(orte, 3 * i + 1), zahl(orte, 3 * i + 2), 1.];
                let koordinat = |k: usize| {
                    (0..4)
                        .map(|u| {
                            let m = matrizen[j[u] as usize];
                            g[u] as f32 * (0..4).map(|v| m[v][k] * p[v]).sum::<f32>()
                        })
                        .sum::<f32>()
                        / g.iter().map(|&x| x as f32).sum::<f32>()
                };
                assert!(koordinat(1) + y > bank.oben || koordinat(2) + o[1] > bank.halb[1], "{art} {knoten} im Holz");
            }
        }
        assert!(wade && ruecken, "{art} unvollständig");
        varianten += 1;
    }
    varianten
}

#[test]
fn dauerlauf_zwischen_marktbank_und_fasstisch_bleibt_ein_gang() {
    for dreh in [-1.3348289, -1.2826444, 0., 1.57] {
        let mut w = Welt::neu(2);
        let id = w.stelle_hin(Art::Marktplatz, [-34., 26.], dreh);
        w.zeit = (5.0 + 17.5 / 24.) * TAG as f64;
        w.feste(Anlass::Rang);
        let baenke = w.marktbaenke(w.bau(id).unwrap());
        let tische: Vec<_> = w.feier.as_ref().unwrap().dinge.iter().filter(|a| a.was == Festding::Tisch).collect();
        assert_eq!(tische.len(), 2);
        for t in tische {
            assert!(baenke.iter().all(|b| b.abstand(t.ort) > 1.84), "{dreh} {:?}", t.ort);
        }
    }
}
