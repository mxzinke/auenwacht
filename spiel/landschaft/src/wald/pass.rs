//! Beyond the last field the road disappears under the crowns of the mountain wood.
use super::{BTreeMap, Land, Transform3D, Vector3, draussen};

pub(super) fn am_pass(land: &Land, [x, z]: [f32; 2], gruppen: &mut BTreeMap<(i32, i32, usize), Vec<Transform3D>>) {
    let aussen = if x.abs() > z.abs() { [x.signum(), 0.] } else { [0., z.signum()] };
    // Move two of the nearest trees of the scenery to the shoulders. Both trunks stay
    // outside the playable land. The wood supply and the number of instances stay the same.
    for (quer, weiter) in [(-1.25, 0.65), (1.25, 0.75)] {
        let [u, v] = [x + aussen[0] * weiter + aussen[1] * quer, z + aussen[1] * weiter - aussen[0] * quer];
        let h = draussen(land, u, v);
        if h < 0.8 {
            continue;
        }
        let ziel = Vector3::new(u, h - 0.1, v);
        let baeume = gruppen.iter_mut().filter(|((_, _, form), _)| *form / 3 >= 3).flat_map(|(_, gruppe)| gruppe);
        let nah = baeume.filter(|t| (t.origin.x - x) * aussen[1] * quer - (t.origin.z - z) * aussen[0] * quer > 0.);
        if let Some(t) = nah.min_by(|a, b| a.origin.distance_squared_to(ziel).total_cmp(&b.origin.distance_squared_to(ziel))) {
            t.origin = ziel;
            t.basis = t.basis.scaled(Vector3::new(1.95, 1.1, 1.95));
        }
    }
}
