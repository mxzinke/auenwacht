//! The orders of a trace about other lords and troops: they put into the picture what would take long to play for.
use crate::*;
use zimmerei::heraldik::{Rottenzeichen, Wappen};

thread_local!(static PROBE: std::cell::RefCell<Vec<Gd<Node3D>>> = const { std::cell::RefCell::new(vec![]) });

impl Spiel {
    /// wappen FIGURE DIVISION CLOTH CLOTH [the next lord …]: these arms are on the cloths of lord 0, 1 …
    /// mast LORD X Z TURN [HEIGHT]: his flag on a mast, his long cloth on a board below. rottenfahne WHO X Z [LORD]: WHO is wache, spiess, bogen, landsturm or herr.
    /// roecke CLOTH|aus: everybody wears this colour, 0 red to 5 white. musterbogen [N]: all shields and signs. ablegen: all of it goes away.
    pub(crate) fn heerbefehl(&mut self, l: &[String]) -> bool {
        let z = |i: usize| l.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let zahl = |i: usize| z(i).max(0.) as u8;
        if !matches!(l[0].as_str(), "wappen" | "mast" | "rottenfahne" | "roecke" | "musterbogen" | "ablegen") {
            return false;
        }
        let ort = [z(2), z(3)];
        let boden = self.welt.boden_hoehe(ort);
        let mut wurzel = self.base_mut().clone();
        let Some(t) = &mut self.teile else { return true };
        let stelle = |k: &Gd<Node3D>| PROBE.with_borrow_mut(|p| p.push(k.clone()));
        match l[0].as_str() {
            "wappen" => {
                let herren: Vec<_> = (1..l.len()).step_by(4).map(|i| Wappen { figur: zahl(i), teilung: zahl(i + 1), tuch: [zahl(i + 2), zahl(i + 3)] }).collect();
                wappen::aufziehen(&herren, &t.haeuser.stoffe);
                godot_print!("SPUR Wappen {herren:?}");
            }
            "mast" => {
                wappen::aufziehen_wenn_leer(&t.haeuser.stoffe);
                let bau = zimmerei::fahnenmast(if l.len() > 5 { z(5) } else { 6. }, wappen::fahne(zahl(1)), wappen::behang(zahl(1)));
                let mut k = Node3D::new_alloc();
                let mut m = MeshInstance3D::new_alloc();
                m.set_mesh(&formen::netz(&bau.nah, &t.haeuser.stoffe));
                k.add_child(&m);
                k.set_transform(formen::lage(ort, boden, z(4).to_radians()));
                wurzel.add_child(&k);
                stelle(&k);
            }
            "rottenfahne" => {
                let art = Rottenzeichen::ALLE.iter().find(|a| a.0 == l.get(1).map_or("", |w| w)).map(|a| a.1);
                let mut k = wappen::rottenfahne(art.map_or(wappen::fahne(zahl(4)), wappen::eigene));
                k.set_position(Vector3::new(ort[0], boden, ort[1]));
                wurzel.add_child(&k);
                stelle(&k);
            }
            "roecke" => {
                t.leute.probe_rock = l.get(1).and_then(|w| w.parse().ok());
                t.leute.neu_ankleiden();
            }
            "musterbogen" => {
                let b = tafel::musterbogen(&t.tafel.werk, zahl(1));
                t.tafel.wurzel.add_child(&b);
                BOGEN.with_borrow_mut(|a| a.replace(b)).into_iter().filter(|b| b.is_instance_valid()).for_each(|mut b| b.queue_free());
            }
            _ => {
                PROBE.take().into_iter().filter(|k| k.is_instance_valid()).for_each(|mut k| k.queue_free());
                BOGEN.take().into_iter().filter(|b| b.is_instance_valid()).for_each(|mut b| b.queue_free());
                if t.leute.probe_rock.take().is_some() {
                    t.leute.neu_ankleiden();
                }
            }
        }
        true
    }
}
thread_local!(static BOGEN: std::cell::RefCell<Option<Gd<PanelContainer>>> = const { std::cell::RefCell::new(None) });
