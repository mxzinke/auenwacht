//! Which material the triangles of a building are of, near, and what is left of them once nobody sees them from outside.
use std::collections::BTreeMap;
use zimmerei::{Art, baue};

fn main() {
    for art in Art::ALLE {
        let b = baue(art, 3);
        let gesehen = zimmerei::vorrat::gesehen(&b.nah);
        let mut je: BTreeMap<String, [usize; 3]> = Default::default();
        for (n, g) in b.nah.iter().zip(&gesehen) {
            let e = je.entry(format!("{:?}", n.stoff)).or_default();
            for s in g {
                e[0] += 1;
                e[1] += (*s > 0) as usize;
                e[2] += (*s > 1) as usize;
            }
        }
        let alle = je.values().fold([0; 3], |a, e| [a[0] + e[0], a[1] + e[1], a[2] + e[2]]);
        println!("{art:?} {alle:?} {je:?}");
    }
}
