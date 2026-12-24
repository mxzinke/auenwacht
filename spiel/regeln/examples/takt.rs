//! Where the time goes: takt SAVE.json [seconds]
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = Welt::laden(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let n = a.get(1).and_then(|x| x.parse::<f32>().ok()).unwrap_or(1080.) as usize * 10;
    let (mut summe, mut schlimm) = (0f32, vec![]);
    let mut wann = vec![];
    for _ in 0..n {
        let u = std::time::Instant::now();
        w.schritt();
        let t = u.elapsed().as_secs_f32() * 1000.;
        summe += t;
        schlimm.push(t);
        wann.push((t, w.stunde()));
    }
    wann.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{:.2?}", &wann[..24]);
    for g in [0.02, 0.05, 0.1, 0.3, 1., 3., 100.] {
        println!("bis {g} ms: {:.0} ms in {}", wann.iter().filter(|x| x.0 <= g).map(|x| x.0).sum::<f32>(), wann.iter().filter(|x| x.0 <= g).count());
    }
    schlimm.sort_by(|a, b| b.total_cmp(a));
    println!(
        "{} Leute, {:.3} ms im Mittel, 1 % {:.2} ms, schlimmster {:.2} ms, ein Tag {:.2} s",
        w.dorf().count(),
        summe / n as f32,
        schlimm[n / 100],
        schlimm[0],
        summe / n as f32 * 10.8
    );
}
