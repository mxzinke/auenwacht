//! One row for a village, no matter how many saves it has. The list never opens a world.
use super::*;
use std::sync::atomic::Ordering::Relaxed;

#[derive(Debug)]
pub struct Dorf {
    pub platz: u32,
    pub kopf: Option<Kopf>,
    pub frueher: Vec<u32>,
}
impl Kopf {
    pub fn dorf(&self) -> (u64, u64) {
        (self.saat, self.kennung)
    }
}
impl Ablage {
    /// Missing notes from old versions or interrupted writes are repaired off the main thread.
    /// A torn save has a cache entry too, so no second attempt on each redraw.
    pub fn doerfer(&self) -> Vec<Dorf> {
        let mut liste: Vec<Dorf> = Vec::new();
        let mut reihen = HashMap::new();
        let mut fehlt = Vec::new();
        for i in self.zuletzt_gespielt() {
            let kopf = self.kurzzettel(i).unwrap_or_else(|| {
                fehlt.push(i);
                None
            });
            if let Some(k) = &kopf {
                let zeile: &mut usize = reihen.entry(k.dorf()).or_insert(liste.len());
                if *zeile < liste.len() {
                    liste[*zeile].frueher.push(i);
                    continue;
                }
            }
            liste.push(Dorf { platz: i, kopf, frueher: vec![] });
        }
        if !fehlt.is_empty() && !self.prueft.swap(true, Relaxed) {
            let regal = self.clone();
            std::thread::spawn(move || {
                for i in fehlt {
                    regal.kopf(i);
                }
                regal.prueft.store(false, Relaxed);
            });
        }
        // The first click on Continue should still find a playable village.
        liste.sort_by_key(|d| d.kopf.is_none());
        liste
    }
    /// The outer option distinguishes a missing note from a save already known to be unreadable.
    pub fn kurzzettel(&self, i: u32) -> Option<Option<Kopf>> {
        let st = stempel(&self.pfad(i))?;
        if let Some((_, k)) = self.gemerkt().get(&i).filter(|g| g.0 == st) {
            return Some(k.clone());
        }
        let k = Kopf::lies(&fs::read_to_string(self.zettel(i)).ok()?, st)?;
        self.gemerkt().insert(i, (st, Some(k.clone())));
        Some(Some(k))
    }
    /// Only the family named in the question. A torn page is never part of a family.
    pub fn loesche(&self, dorf: (u64, u64)) -> Result<(), Fehler> {
        let _recht = self.schreibrecht()?;
        let mut plaetze = vec![];
        for i in self.zuletzt_gespielt() {
            // A note is enough to draw a row. Before erasing it, check the actual file too.
            if self.kopf(i).is_some_and(|k| k.dorf() == dorf) && self.lies(i).is_ok_and(|w| (w.saat, w.kennung) == dorf) {
                plaetze.push(i);
            }
        }
        // In case of an interruption keep the newest one until the end.
        for i in plaetze.into_iter().rev() {
            self.schritt(|| fs::remove_file(self.pfad(i)))?;
            self.gemerkt().remove(&i);
            let _ = self.schritt(|| fs::remove_file(self.zettel(i)));
        }
        let _ = self.schritt(|| fs::remove_file(self.foto(dorf)));
        self.ordner_sichern();
        Ok(())
    }
    pub fn lege_foto_ab(&self, dorf: (u64, u64), rgb: &[u8]) {
        if let Ok(_recht) = self.schreibrecht()
            && self.zuletzt_gespielt().into_iter().any(|i| self.kurzzettel(i).flatten().is_some_and(|k| k.dorf() == dorf))
        {
            let _ = self.schreibe(&self.foto(dorf), rgb);
        }
    }
    pub fn foto(&self, (saat, kennung): (u64, u64)) -> PathBuf {
        self.ordner.join(format!("dorf-{saat}-{kennung}.rgb"))
    }
}
