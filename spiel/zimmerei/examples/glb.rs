use std::{fmt::Write as _, fs, io};
use zimmerei::{Art::*, *};

#[derive(Default)]
struct Datei {
    daten: Vec<u8>,
    bereiche: Vec<String>,
    zugriffe: Vec<String>,
    teile: Vec<String>,
    stoffe: Vec<String>,
}
impl Datei {
    fn feld(&mut self, bytes: impl Iterator<Item = u8>, typ: &str, n: usize, grenzen: &str) -> usize {
        let id = self.zugriffe.len();
        let anfang = self.daten.len();
        self.daten.extend(bytes);
        let format = if typ == "SCALAR" { 5125 } else { 5126 };
        let laenge = self.daten.len() - anfang;
        let ziel = if typ == "SCALAR" { 34963 } else { 34962 };
        self.bereiche.push(format!(r#"{{"buffer":0,"byteOffset":{anfang},"byteLength":{laenge},"target":{ziel}}}"#));
        self.zugriffe.push(format!(r#"{{"bufferView":{id},"componentType":{format},"count":{n},"type":"{typ}"{grenzen}}}"#));
        id
    }
    fn netz(&mut self, n: &Netz) {
        let mut min = [f32::MAX; 3];
        let mut max = [f32::MIN; 3];
        for p in &n.ort {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        let a = n.ort.len();
        let ort = self.feld(n.ort.iter().flatten().flat_map(|x| x.to_le_bytes()), "VEC3", a, &format!(r#","min":{min:?},"max":{max:?}"#));
        let normal = self.feld(n.normale.iter().flatten().flat_map(|x| x.to_le_bytes()), "VEC3", a, "");
        let uv = self.feld(n.uv.iter().flat_map(|&[u, v]| [u, -v]).flat_map(f32::to_le_bytes), "VEC2", a, "");
        let farbe = self.feld(n.farbe.iter().flat_map(|&[r, g, b, a]| [r / 3., g / 3., b / 3., a]).flat_map(f32::to_le_bytes), "VEC4", a, "");
        let folge = self.feld(n.folge.iter().flat_map(|&f| [f, 0.]).flat_map(f32::to_le_bytes), "VEC2", a, "");
        let index = self.feld(n.index.iter().flat_map(|x| x.to_le_bytes()), "SCALAR", n.index.len(), "");
        let id = self.stoffe.len();
        self.stoffe.push(format!(r#"{{"name":"{:?}"}}"#, n.stoff));
        self.teile
            .push(format!(r#"{{"attributes":{{"POSITION":{ort},"NORMAL":{normal},"TEXCOORD_0":{uv},"TEXCOORD_1":{folge},"COLOR_0":{farbe}}},"indices":{index},"material":{id}}}"#));
    }
    fn schreibe(self, name: &str) -> io::Result<()> {
        let mut json = String::new();
        let n = self.daten.len();
        write!(json,r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{}]}}],"materials":[{}],"accessors":[{}],"bufferViews":[{}],"buffers":[{{"byteLength":{n}}}]}}"#,self.teile.join(","),self.stoffe.join(","),self.zugriffe.join(","),self.bereiche.join(",")).unwrap();
        while !json.len().is_multiple_of(4) {
            json.push(' ');
        }
        let mut aus = Vec::new();
        for x in [0x46546c67u32, 2, (28 + json.len() + n) as u32, json.len() as u32, 0x4e4f534a] {
            aus.extend(x.to_le_bytes());
        }
        aus.extend(json.as_bytes());
        aus.extend((n as u32).to_le_bytes());
        aus.extend(0x004e4942u32.to_le_bytes());
        aus.extend(self.daten);
        fs::write(format!("schau/aus/{name}.glb"), aus)
    }
}
fn main() -> io::Result<()> {
    std::env::set_current_dir(env!("CARGO_MANIFEST_DIR"))?;
    fs::create_dir_all("schau/aus")?;
    if std::env::args().nth(1).as_deref() == Some("kirche") {
        for stufe in 0..=6 {
            ausgabe(&format!("Kirche{stufe}"), kirche(Kirche { stufe, gesicht: 1, ..Default::default() }))?;
            ausgabe(&format!("Kircheh{stufe}"), kirche(Kirche { stufe, krumm: true, hoch: true, gesicht: 2 }))?;
        }
        for (i, (_, spitze, _)) in (1..6).filter_map(|i| Some((i, Kirche { stufe: i, ..Default::default() }.ausleger(0.5)?))) {
            println!("{i} {spitze:?}");
        }
        ausgabe("Notwand", kirche_notwand(Kirche { stufe: 2, ..Default::default() }).unwrap())?;
        ausgabe("Tretrad", tretrad())?;
        ausgabe("Ausleger", ausleger(2.4, 2.2))?;
        for i in 0..4 {
            ausgabe(&format!("Last{i}"), kranlast(i))?;
        }
        return ausgabe("Burg4", burg_stufe(4, 0));
    }
    if std::env::args().nth(1).as_deref() == Some("schmuck") {
        let haeuser = (0..8).map(|i| baue(Wohnhaus, i)).chain([Handwerkerhaus, Taverne, Gaestehaus, Bauernhof].map(|a| baue(a, 1)));
        for (i, mut b) in haeuser.enumerate() {
            let [nah, fern] = schmuck::schmuck(&b, (i % 3) as u8).unwrap();
            b.nah.extend(nah);
            b.fern.extend(fern);
            ausgabe(&format!("Schmuck{i}"), b)?;
        }
        // For the signs: only what he brings.
        for i in 0..schmuck::ARTEN {
            // The heart comes from a roof without dormers.
            let mut b = baue(if i == 1 { Taverne } else { Wohnhaus }, 0);
            [b.nah, b.fern] = schmuck::schmuck(&b, i).unwrap();
            b.dachdecker = None;
            b.plaetze.clear();
            if i == 1 {
                // One heart alone, upright before the one who looks.
                for n in &mut b.nah {
                    n.index = n
                        .index
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .filter(|d| d.iter().all(|&k| n.ort[k as usize][0] > 0. && n.ort[k as usize][2] < 0. && n.farbe[k as usize][0] > n.farbe[k as usize][2] * 4.))
                        .flatten()
                        .copied()
                        .collect();
                    n.ort.iter_mut().for_each(|p| *p = [-p[2], p[1] * 1.5, p[0] * 0.1]);
                    n.normale.iter_mut().for_each(|p| *p = [0., 0.2, 0.98]);
                }
                b.fern = b.nah.clone();
            }
            ausgabe(&format!("Zierde{i}"), b)?;
        }
        return Ok(());
    }
    let saat = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(42);
    for art in Art::ALLE {
        ausgabe(&format!("{art:?}"), baue(art, saat))?;
    }
    for i in 0..5 {
        ausgabe(&format!("Burg{i}"), burg_stufe(i, saat))?;
    }
    for i in 0..6 {
        ausgabe(&format!("Stand{i}"), stand(i, saat))?;
    }
    for i in 0..3 {
        ausgabe(&format!("Zelt{i}"), ziere(Zier::Zelt, i))?;
    }
    for art in Zier::ALLE {
        ausgabe(&format!("{art:?}"), ziere(art, saat))?;
    }
    for i in 1..=2 {
        ausgabe(&format!("Marktstand{i}"), ziere(Zier::Marktstand, i))?;
    }
    for (art, lang, breit) in [(Uebergang::Furt, 4., 2.), (Uebergang::Steg, 5.5, 2.5), (Uebergang::Bogen, 8., 3.3)] {
        let bahn = |t: f32, _: f32| match art {
            Uebergang::Furt => 0.,
            Uebergang::Steg => 0.42 * (t.min(1. - t) * lang / 1.3).min(1.),
            Uebergang::Bogen => 0.95 * (1. - (2. * t - 1.).powi(2)),
        };
        ausgabe(&format!("{art:?}"), uebergang(art, lang, breit, saat, bahn))?;
    }
    // All traces of the residents on one board.
    use Spur::*;
    let mut tafel = spur(Besen, 1);
    tafel.nah.clear();
    tafel.fern.clear();
    for (i, s) in [
        Kranz(0),
        Kranz(1),
        Kranz(2),
        Trauerflor,
        Apfelernte,
        Kraeuter,
        Vernagelt,
        Kuebel(0),
        Kuebel(1),
        Kuebel(2),
        Kuerbisse,
        Besen,
        Schneeschippe,
        Spielzeug,
        Scherben,
        Holz(0),
        Holz(3),
        Holz(6),
        Loeschtrog,
        Schleifstein,
        Hackklotz,
        Saegemehl,
        Reisig,
        Dauben,
        Muehlstein,
        Pflug,
        Salzkorb,
        Klotz,
    ]
    .into_iter()
    .enumerate()
    {
        let b = spur(s, 1);
        let hoch = if i < 6 { 1.4 } else { 0. };
        let schieben = |mut n: Netz| {
            for p in &mut n.ort {
                p[0] += (i % 6) as f32 * 2.3 - 5.75;
                p[1] += hoch;
                p[2] += (i / 6) as f32 * 2. - 4.;
            }
            n
        };
        tafel.nah.extend(b.nah.into_iter().map(schieben));
        tafel.fern.extend(b.fern.into_iter().map(schieben));
    }
    ausgabe("Spuren", tafel)?;
    for i in 0..8 {
        ausgabe(&format!("Saat{i}"), baue(Wohnhaus, i))?;
    }
    Ok(())
}
fn ausgabe(art: &str, mut bau: Bau) -> io::Result<()> {
    let flaechen = [bau.nah.len(), bau.fern.len()];
    let bewegt = bau.dreht.iter().flat_map(|d| &d.netz).map(|n| n.index.len() / 3).sum::<usize>();
    for d in bau.dreht {
        for mut n in d.netz {
            for p in &mut n.ort {
                for (x, v) in p.iter_mut().zip(d.ort) {
                    *x += v;
                }
            }
            bau.fern.push(n.clone());
            bau.nah.push(n);
        }
    }
    let plaetze = bau.plaetze.iter().map(|p| format!(r#"["{}",{:?},{}]"#, p.name, p.ort, p.blick)).collect::<Vec<_>>().join(",");
    let decker = if let Some(d) = bau.dachdecker {
        let l = d.leiter_kopf.into_iter().zip(d.leiter_fuss).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
        let mut datei = Datei::default();
        for n in leiter(l).nah {
            datei.netz(&n);
        }
        datei.schreibe(&format!("{art}-leiter"))?;
        let pl = d.plaetze.iter().map(|p| format!("[{:?},{},{}]", p.ort, p.blick, p.neigung)).collect::<Vec<_>>().join(",");
        format!(r#"{{"fuss":{:?},"kopf":{:?},"plaetze":[{pl}],"von":{},"bis":{}}}"#, d.leiter_fuss, d.leiter_kopf, d.von, d.bis)
    } else {
        "null".to_owned()
    };
    fs::write(format!("schau/aus/{art}.json"), format!(r#"{{"mass":{:?},"plaetze":[{plaetze}],"lichter":{:?},"dachdecker":{decker}}}"#, bau.mass, bau.lichter))?;
    let mut werte = vec![];
    for (anhang, netze) in [("", bau.nah), ("-fern", bau.fern)] {
        let mut datei = Datei::default();
        let mut zahl = 0;
        for n in netze {
            zahl += n.index.len() / 3;
            datei.netz(&n);
        }
        werte.push(zahl - bewegt);
        datei.schreibe(&format!("{art}{anhang}"))?;
    }
    println!("{art} {werte:?} + {bewegt} beweglich, {:.2} m, Netze {flaechen:?}", bau.hoehe);
    Ok(())
}
