//! Sentences over their heads, in small slips that go with them.
use super::*;

const BREIT: f32 = 230.;
/// More at once nobody reads.
const HOECHSTENS: usize = 3;

impl Tafel {
    /// Whose head it is, where that is in the picture, and what is said there.
    pub fn sprechen(&mut self, v: &[(u32, Vector2, String)], gross: Vector2) {
        let da = |x: &(u32, String, Gd<PanelContainer>)| v.iter().take(HOECHSTENS).any(|y| y.0 == x.0 && y.2 == x.1);
        for x in self.sprueche.iter_mut().filter(|x| !da(x)) {
            x.2.queue_free();
        }
        self.sprueche.retain(da);
        for (wer, p, t) in v.iter().take(HOECHSTENS) {
            let i = self.sprueche.iter().position(|x| x.0 == *wer).unwrap_or_else(|| {
                let mut r = self.werk.rahmen("sprechblase", 8.);
                // A sign created later for a neighbour must never be drawn across these words.
                r.set_z_index(1);
                r.set_mouse_filter(MouseFilter::IGNORE);
                let mut l = self.werk.satz(t, 15, BREIT);
                l.set_mouse_filter(MouseFilter::IGNORE);
                r.add_child(&l);
                self.schwebe.add_child(&r);
                self.sprueche.push((*wer, t.clone(), r));
                self.sprueche.len() - 1
            });
            let r = &mut self.sprueche[i].2;
            r.reset_size();
            let g = r.get_size();
            let x = (p.x - g.x / 2.).clamp(8., (gross.x - g.x - 8.).max(8.));
            r.set_position(Vector2::new(x, p.y - g.y));
        }
    }
}
