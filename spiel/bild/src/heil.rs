//! A mistake in one picture must not cost the game. Whatever breaks off is told in the log, the rest of the picture goes on,
//! and what was lent out always comes back.
use godot::global::godot_error;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, TryRecvError};

thread_local! {
    static WIE_OFT: RefCell<HashMap<&'static str, u32>> = RefCell::default();
    /// Which part is to stumble, and in how many pictures. Only a trace asks for that.
    static STOLPERT: RefCell<Option<(String, u32)>> = const { RefCell::new(None) };
}
/// The same mistake in every picture would fill the disk: told are the first ones, then every doubling.
fn erzaehlen(n: u32) -> bool {
    n < 3 || n.is_power_of_two()
}
/// One part of the picture. If it breaks off there is no result, but everything after it still has its turn.
pub fn teil<R>(name: &'static str, tu: impl FnOnce() -> R) -> Option<R> {
    let _p = landschaft::profil::teil(name);
    let gut = catch_unwind(AssertUnwindSafe(|| {
        stolpere(name);
        tu()
    }));
    if gut.is_err() {
        abgebrochen(name);
    }
    gut.ok()
}
/// Tells that this part broke off.
pub fn abgebrochen(name: &'static str) {
    let n = WIE_OFT.with_borrow_mut(|w| {
        let n = w.entry(name).or_default();
        *n += 1;
        *n
    });
    if erzaehlen(n) {
        godot_error!("Auenwacht: {name} ist abgebrochen, zum {n}. Mal. Das Spiel läuft weiter.");
    }
}
/// What somebody works out beside the game. Nothing while they are still at it, and `Err` if they broke off: nobody waits for those for ever.
/// Either way the post is free again.
pub fn bote<T>(her: &mut Option<Receiver<T>>, warten: bool) -> Option<Result<T, ()>> {
    let h = her.as_ref()?;
    let da = if warten {
        h.recv().map_err(|_| ())
    } else {
        match h.try_recv() {
            Err(TryRecvError::Empty) => return None,
            da => da.map_err(|_| ()),
        }
    };
    *her = None;
    Some(da)
}
/// The same for whoever holds still in most pictures while `ruht`.
pub fn regt<R>(ruht: bool, name: &'static str, tu: impl FnOnce() -> R) -> Option<R> {
    if ruht { None } else { teil(name, tu) }
}
/// Works on something that was taken out, and puts it back even if the work breaks off.
pub fn mit<T: Default, R, B: ?Sized>(bei: &mut B, wo: impl Fn(&mut B) -> &mut T, tu: impl FnOnce(&mut B, &mut T) -> R) -> R {
    let mut t = std::mem::take(wo(bei));
    let gut = catch_unwind(AssertUnwindSafe(|| tu(bei, &mut t)));
    *wo(bei) = t;
    gut.unwrap_or_else(|e| resume_unwind(e))
}
/// Where something lent out lands if nobody brings it back.
pub struct Fundbuero<T>(Rc<Cell<Option<T>>>);
impl<T> Default for Fundbuero<T> {
    fn default() -> Self {
        Self(Rc::default())
    }
}
impl<T> Fundbuero<T> {
    pub fn leihe(&self, aus: &mut Option<T>) -> Option<Leihe<T>> {
        self.heim(aus);
        aus.take().map(|t| Leihe(Some(t), self.0.clone()))
    }
    /// Back to its place, if it got lost.
    pub fn heim(&self, wo: &mut Option<T>) {
        if wo.is_none() {
            *wo = self.0.take();
        }
    }
    /// For good, wherever it is right now: nobody brings this one back. Only for what is torn down.
    pub fn abschied(&self, von: &mut Option<T>) -> Option<T> {
        self.heim(von);
        von.take()
    }
}
pub struct Leihe<T>(Option<T>, Rc<Cell<Option<T>>>);
impl<T> Leihe<T> {
    pub fn zurueck(mut self) -> Option<T> {
        self.0.take()
    }
}
impl<T> Drop for Leihe<T> {
    fn drop(&mut self) {
        if let Some(t) = self.0.take() {
            self.1.set(Some(t));
        }
    }
}
impl<T> Deref for Leihe<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0.as_ref().expect("lent out until it is given back")
    }
}
impl<T> DerefMut for Leihe<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0.as_mut().expect("lent out until it is given back")
    }
}
pub fn stolpern(name: &str, bilder: u32) {
    STOLPERT.set(Some((name.into(), bilder)));
}
pub fn faellt(name: &str) -> bool {
    STOLPERT.with_borrow_mut(|s| s.as_mut().filter(|s| s.0 == name && s.1 > 0).map(|s| s.1 -= 1).is_some())
}
pub fn stolpere(name: &str) {
    assert!(!faellt(name), "{name} stolpert, weil eine Spur es so will");
}
/// Godot writes down every place that breaks off. The same place in every picture is told less and less often.
pub fn melder() {
    static EINMAL: std::sync::Once = std::sync::Once::new();
    EINMAL.call_once(|| {
        let alt = std::panic::take_hook();
        let orte = std::sync::Mutex::new(HashMap::<String, u32>::new());
        std::panic::set_hook(Box::new(move |was| {
            let ort = was.location().map(|l| l.to_string()).unwrap_or_default();
            let n = {
                let mut o = orte.lock().unwrap_or_else(|e| e.into_inner());
                let n = o.entry(ort).or_default();
                *n += 1;
                *n
            };
            if erzaehlen(n) {
                alt(was);
            }
        }));
    });
}

#[cfg(test)]
mod proben {
    use super::*;

    #[test]
    fn die_teile_kommen_zurueck_auch_wenn_das_bild_abbricht() {
        let buero = Fundbuero::default();
        let mut teile = Some(vec![1]);
        for bild in 0..3 {
            let abbruch = catch_unwind(AssertUnwindSafe(|| {
                let mut leihe = buero.leihe(&mut teile).expect("die Teile sind da");
                leihe.push(bild);
                assert!(bild == 1, "mitten im Bild");
                teile = leihe.zurueck();
            }));
            assert_eq!(abbruch.is_err(), bild != 1);
        }
        buero.heim(&mut teile);
        assert_eq!(teile, Some(vec![1, 0, 1, 2]), "nichts ging verloren, auch nichts von dem, was schon getan war");
        buero.heim(&mut teile);
        assert!(teile.is_some(), "wer schon daheim ist, bleibt es");
        drop(buero.leihe(&mut teile));
        assert_eq!(buero.abschied(&mut teile), Some(vec![1, 0, 1, 2]), "auch wer noch im Fundbüro liegt, geht mit");
        buero.heim(&mut teile);
        assert_eq!(teile, None, "und kommt nicht wieder");
    }
    #[test]
    fn ein_teil_bricht_ab_und_die_anderen_kommen_dran() {
        let mut dran = vec![];
        for _ in 0..2 {
            teil("Leute", || dran.push("Leute"));
            assert_eq!(teil("Tiere", || [0u8; 0].iter().max().copied().unwrap()), None);
            teil("Tafel", || dran.push("Tafel"));
        }
        assert_eq!(dran, ["Leute", "Tafel", "Leute", "Tafel"]);
        assert_eq!(WIE_OFT.with_borrow(|w| w.clone()), HashMap::from([("Tiere", 2)]));
    }
    #[test]
    fn auf_wen_abbricht_wartet_niemand() {
        let (hin, her) = std::sync::mpsc::channel();
        let mut her = Some(her);
        assert_eq!(bote(&mut her, false), None);
        assert!(her.is_some(), "still at work");
        hin.send(7).unwrap();
        assert_eq!(bote(&mut her, false), Some(Ok(7)));
        assert!(her.is_none() && bote(&mut her, true).is_none());
        for warten in [false, true] {
            let (hin, her) = std::sync::mpsc::channel::<u8>();
            let mut her = Some(her);
            drop(hin);
            assert_eq!(bote(&mut her, warten), Some(Err(())));
            assert!(her.is_none(), "the next one may come");
        }
    }
    #[test]
    fn die_herde_bleibt_auf_der_weide() {
        let mut weide = (vec!["Schaf"], 0);
        let ab = catch_unwind(AssertUnwindSafe(|| {
            mit(
                &mut weide,
                |w| &mut w.0,
                |w, herde| {
                    w.1 += 1;
                    herde.push("Lamm");
                    panic!("der Wolf");
                },
            )
        }));
        assert!(ab.is_err(), "wer außen steht, erfährt davon");
        assert_eq!(weide, (vec!["Schaf", "Lamm"], 1));
    }
    #[test]
    fn dasselbe_steht_nicht_in_jedem_bild_im_protokoll() {
        assert_eq!((1..=10_000).filter(|n| erzaehlen(*n)).count(), 14);
    }
    /// These of Godot break off at nothing at all: a zero, or something drawn very small. In formen.rs is what to take instead.
    #[test]
    fn niemand_rechnet_mit_dem_was_abbricht() {
        let ordner = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut reihe = vec![ordner];
        let mut schlecht = vec![];
        while let Some(o) = reihe.pop() {
            for f in std::fs::read_dir(o).unwrap().map(|f| f.unwrap().path()) {
                if f.is_dir() {
                    reihe.push(f);
                } else if !f.ends_with("heil.rs") {
                    for (i, z) in std::fs::read_to_string(&f).unwrap().lines().enumerate().filter(|(_, z)| !z.trim_start().starts_with("//")) {
                        let weg = [".normalized()", ".orthonormalized()", ".interpolate_with(", ".looking_at(", "teile.take()", ".lock().unwrap()"];
                        if weg.iter().any(|w| z.contains(w)) {
                            schlecht.push(format!("{}:{}: {}", f.display(), i + 1, z.trim()));
                        }
                    }
                }
            }
        }
        assert!(schlecht.is_empty(), "{}", schlecht.join("\n"));
    }
}
