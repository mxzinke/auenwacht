use super::*;

impl Aufbauten {
    pub fn benenne(&self, r: &mut crate::benennen::Strahl, welt: &regeln::Welt) {
        for s in self.alle.values().filter(|s| s.steht > 0.01) {
            if !r.nah(s.lage.origin, s.kasten.size.length() + 1.) {
                continue;
            }
            let t = if matches!(s.was, Was::Zier(Zier::Maibaum | Zier::Festtanne | Zier::Kettenseil)) { s.knoten.get_transform() } else { s.lage };
            let name = || match s.was {
                Was::Zier(Zier::Feuerholz) if welt.lagerplatz() => {
                    let n = welt.bauten[0].lager()[regeln::Ware::Brennholz];
                    crate::benennen::wort(&format!("Feuerholz · {n}"), "brennholz")
                }
                _ => s.was.name(),
            };
            if s.was == Was::Zier(Zier::Maibaum) {
                r.ding(t, [0.34, s.kasten.size.y, 0.34], name);
                let mut k = s.kasten;
                k.position.y += k.size.y * 0.68;
                k.size.y *= 0.32;
                r.kasten(t, k, name);
            } else {
                r.kasten(t, s.kasten, name)
            }
        }
    }
}

impl Was {
    fn name(self) -> crate::benennen::Name {
        use crate::benennen::{wort, zier};
        match self {
            Was::Stand(..) => zier(Zier::Marktstand),
            Was::Bruecke(Uebergang::Furt, ..) => wort("Furt", "weg"),
            Was::Bruecke(Uebergang::Steg, ..) => wort("Holzbrücke", "weg"),
            Was::Bruecke(Uebergang::Bogen, ..) => wort("Steinbrücke", "weg"),
            Was::Grube(..) => wort("Baugrube", "bauen"),
            Was::Schutt(..) => wort("Trümmer", "abriss"),
            Was::Zier(z) => zier(z),
        }
    }
}
#[test]
fn markt_bruecken_und_baugruben() {
    for (was, name) in [
        (Was::Stand(0, Auslage::Brot), "Marktstand"),
        (Was::Bruecke(Uebergang::Furt, 60, 1), "Furt"),
        (Was::Bruecke(Uebergang::Steg, 60, 1), "Holzbrücke"),
        (Was::Bruecke(Uebergang::Bogen, 60, 1), "Steinbrücke"),
        (Was::Grube(Art::Wohnhaus, 0), "Baugrube"),
        (Was::Schutt(Art::Wohnhaus, 0), "Trümmer"),
    ] {
        let t = lage([19., -8.], 2., 1.24);
        let mut r = crate::benennen::Strahl::neu(t.origin + Vector3::UP * 8., Vector3::DOWN, 10.);
        r.ding(t, [2., 1., 6.], || was.name());
        assert_eq!(r.vor(10.).unwrap().1, name);
    }
}
