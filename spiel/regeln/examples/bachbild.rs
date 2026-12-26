//! The brooks of the narrow valley as a map: bachbild SEED OUT.pgm [alt]
use regeln::Land;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut l = Land::neu(a[1].parse().unwrap());
    if a.len() > 3 {
        l.bachlauf = 0;
        l.baeche();
    }
    let n = 256;
    let mut v = format!("P5 {n} {n} 255\n").into_bytes();
    v.extend((0..n * n).map(|i| {
        let h = l.y(Land::ort(i));
        if h < 0. {
            0
        } else if l.bach[i] > 40 {
            255 - l.bach[i] / 4
        } else {
            60 + (h * 4.).min(100.) as u8
        }
    }));
    std::fs::write(&a[2], v).unwrap();
}
