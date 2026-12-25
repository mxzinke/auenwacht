//! Where the time goes: takt SAVE.json [seconds] [runs]. Every run does the same work, so of each step the fastest counts: that holds on a busy machine too.
use regeln::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let stand = std::fs::read_to_string(&a[0]).unwrap();
    let mut w = Welt::laden(&stand).unwrap();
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
    for _ in 1..a.get(2).and_then(|x| x.parse::<usize>().ok()).unwrap_or(1) {
        w = Welt::laden(&stand).unwrap();
        for i in 0..n {
            let u = std::time::Instant::now();
            w.schritt();
            wann[i].0 = wann[i].0.min(u.elapsed().as_secs_f32() * 1000.);
        }
    }
    schlimm = wann.iter().map(|x| x.0).collect();
    summe = schlimm.iter().sum();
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
