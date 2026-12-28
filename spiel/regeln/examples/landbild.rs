//! Paints the sheet of a wide land without the game: landbild SAAT|STAND.json AUS.ppm [KENNT] [JAHRESZEIT]
//! KENNT is how many metres around the village somebody has been, 0 is a new game.
#[path = "../../bild/src/tafel/landbild.rs"]
mod landbild;
use regeln::{Welt, abstand, orte::Kenntnis};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = match a[0].parse() {
        Ok(saat) => Welt::gross_gegruendet(saat, &regeln::gruendung::Aufbruch::vorschlag(saat)),
        Err(_) => Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap(),
    };
    let zahl = |i: usize| a.get(i).and_then(|x| x.parse::<f32>().ok());
    if let Some(r) = zahl(2).filter(|r| *r > 0.) {
        let v: Vec<usize> = (0..w.land.gebiete.len()).filter(|&g| abstand(w.land.gebiete[g].mitte, [0.; 2]) < r).collect();
        let rand: Vec<usize> = v.iter().flat_map(|&g| w.land.angrenzend(g)).collect();
        for g in rand {
            w.land.gebiete[g].kenntnis = w.land.gebiete[g].kenntnis.max(Kenntnis::Gesehen);
        }
        v.into_iter().for_each(|g| w.land.gebiete[g].kenntnis = Kenntnis::Erkundet);
    }
    let haeuser: Vec<landbild::Dach> = w.bauten.iter().filter(|b| !b.zeltlager).map(|b| (b.ort, if b.art == regeln::Art::Burg { 21. } else { 7.5 }, [190., 88., 56.])).collect();
    let tuch = [[0; 3], [38, 92, 150], [178, 40, 28], [44, 116, 48], [232, 176, 48], [118, 58, 148], [44, 38, 38]];
    let ab = std::time::Instant::now();
    let d = landbild::male(&w.land, &haeuser, &tuch, zahl(3).unwrap_or(1.) as u32);
    println!("{} ms", ab.elapsed().as_millis());
    let mut aus = format!("P6 {0} {0} 255\n", w.land.n()).into_bytes();
    aus.extend(d);
    std::fs::write(&a[1], aus).unwrap();
}
