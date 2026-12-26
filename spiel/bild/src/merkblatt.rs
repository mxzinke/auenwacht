//! The settings as they lie on the disk: read once, changed in memory, written together. Godot has no part in it.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// So long nobody has touched anything any more: a slider that is being pulled is one change.
const RUHE: Duration = Duration::from_millis(400);

#[derive(Default)]
pub struct Merkblatt {
    werte: BTreeMap<(String, String), f32>,
    geaendert: Option<Instant>,
}
impl Merkblatt {
    /// Sections and numbers, as Godot's ConfigFile has always written them.
    pub fn lies(text: &str) -> Self {
        let (mut teil, mut werte) = (String::new(), BTreeMap::new());
        for z in text.lines().map(str::trim) {
            if let Some(t) = z.strip_prefix('[').and_then(|z| z.strip_suffix(']')) {
                teil = t.into();
            } else if let Some((name, wert)) = z.split_once('=')
                && let Ok(wert) = wert.trim().parse()
            {
                werte.insert((teil.clone(), name.trim().into()), wert);
            }
        }
        Self { werte, geaendert: None }
    }
    pub fn text(&self) -> String {
        let (mut aus, mut teil) = (String::new(), "");
        for ((t, name), wert) in &self.werte {
            if t != teil {
                aus += &format!("{}[{t}]\n\n", if aus.is_empty() { "" } else { "\n" });
                teil = t;
            }
            aus += &format!("{name}={wert:?}\n");
        }
        aus
    }
    pub fn wert(&self, teil: &str, name: &str) -> Option<f32> {
        self.werte.get(&(teil.into(), name.into())).copied()
    }
    pub fn setze(&mut self, teil: &str, name: &str, wert: f32, jetzt: Instant) {
        if self.werte.insert((teil.into(), name.into()), wert) != Some(wert) {
            self.geaendert = Some(jetzt);
        }
    }
    /// What has to be written now, if anything.
    pub fn faellig(&mut self, jetzt: Instant, eilt: bool) -> Option<String> {
        self.geaendert.take_if(|g| eilt || jetzt.duration_since(*g) >= RUHE)?;
        Some(self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 21: every tug at a slider wrote the file three times and read it again.
    #[test]
    fn ein_gezogener_regler_wird_einmal_geschrieben() {
        let (mut m, ab, mut wie_oft) = (Merkblatt::default(), Instant::now(), 0);
        for bild in 0..200 {
            let jetzt = ab + Duration::from_millis(bild * 16);
            if bild < 100 {
                ["klang", "musik", "stimmen"].iter().for_each(|n| m.setze("ton", n, bild as f32 / 100., jetzt));
            }
            wie_oft += m.faellig(jetzt, false).is_some() as u32;
        }
        assert_eq!((wie_oft, m.wert("ton", "musik")), (1, Some(0.99)));
        m.setze("ton", "musik", 0.99, ab);
        assert!(m.faellig(ab, true).is_none(), "nichts Neues");
        m.setze("ton", "musik", 0.5, ab);
        assert!(m.faellig(ab, true).is_some(), "beim Beenden sofort");
    }
    #[test]
    fn das_alte_blatt_bleibt_lesbar() {
        let alt = "[spiel]\n\nstarts=12.0\nvogt=0.0\n\n[bild]\n\nschrift=2.0\n\n[ton]\n\nklang=0.62\n";
        let m = Merkblatt::lies(alt);
        assert_eq!([m.wert("spiel", "starts"), m.wert("bild", "schrift"), m.wert("ton", "klang"), m.wert("ton", "musik")], [Some(12.), Some(2.), Some(0.62), None]);
        assert_eq!(Merkblatt::lies(&m.text()).werte, m.werte);
    }
}
