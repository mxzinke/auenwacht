//! How the brooks lie in the narrow valley: bachbett SEEDS…
use regeln::{Land, abstand};
fn main() {
    for s in std::env::args().skip(1) {
        let l = Land::neu(s.parse().unwrap());
        for (n, b) in l.laeufe.iter().enumerate() {
            let lang: f32 = b.windows(2).map(|w| abstand([w[0][0], w[0][1]], [w[1][0], w[1][1]])).sum();
            let tief = b.iter().map(|q| q[2] - l.y([q[0], q[1]])).fold((9f32, -9f32), |a, t| (a.0.min(t), a.1.max(t)));
            // How far the banks rise three metres beside the water.
            let schlucht = b
                .iter()
                .map(|q| (0..8).map(|i| l.y([q[0] + 4. * (i as f32 * 0.785).cos(), q[1] + 4. * (i as f32 * 0.785).sin()])).fold(f32::MAX, f32::min) - q[2])
                .fold(-9f32, f32::max);
            let (a, e) = (b[0], b[b.len() - 1]);
            println!(
                "{s} Bach {n}: {lang:.0} m von {:.0?} (Höhe {:.1}) nach {:.0?} (Höhe {:.2}), Wassertiefe {:.2} bis {:.2}, tiefste Schlucht {schlucht:.1}",
                [a[0], a[1]],
                a[2],
                [e[0], e[1]],
                e[2],
                tief.0,
                tief.1
            );
        }
    }
}
