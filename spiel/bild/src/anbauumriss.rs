//! Plots beside a house. Only one search in flight, even when the mouse crosses the whole village.
use crate::*;
use regeln::bauen::anbauten::Abstecken;
use regeln::bauen::anbauten::{Platz, daneben};
use std::hash::Hash;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

type Hand = Option<(Art, Ort, f32)>;
type Fund = (u64, Hand, Vec<Platz>, bool);
#[derive(Default)]
pub(crate) struct Umrisse {
    suche: Option<Suche>,
    kein_platz: Vec<(Art, Vector2)>,
    fund: Option<Fund>,
    sichtbar: Vec<Marke>,
    vorschau: bool,
    fels: bool,
}
struct Suche {
    hin: Sender<(u64, Hand, Option<Box<Abstecken>>)>,
    her: Receiver<Fund>,
    faden: JoinHandle<()>,
    stand: Option<u64>,
    offen: bool,
}
impl Suche {
    fn neu() -> Self {
        let (hin, auftrag) = channel::<(u64, Hand, Option<Box<Abstecken>>)>();
        let (fund, her) = channel();
        let faden = std::thread::spawn(move || {
            let mut kopie = None;
            for (stand, hand, neu) in auftrag {
                if neu.is_some() {
                    kopie = neu;
                }
                let Some(w) = kopie.as_mut() else { continue };
                let (plaetze, fels) = w.vorschau(hand);
                if fund.send((stand, hand, plaetze, fels)).is_err() {
                    break;
                }
            }
        });
        Self { hin, her, faden, stand: None, offen: false }
    }
}
struct Marke {
    platz: Platz,
    fuss: Vector2,
    px: f32,
}

impl Marke {
    fn kreuz(&self) -> Vector2 {
        self.fuss + Vector2::new(self.px * 0.58, -self.px * 0.84)
    }
    fn trifft(&self, maus: Vector2) -> Option<bool> {
        let d = maus - self.fuss;
        if maus.distance_to(self.kreuz()) < 13. {
            Some(true)
        } else if d.x.abs() < self.px * 0.6 && (-self.px * 1.1..4.).contains(&d.y) {
            Some(false)
        } else {
            None
        }
    }
}

pub(crate) fn fehlt(w: &Welt, b: &regeln::Bau) -> Option<Art> {
    let a = *daneben(b.art).first()?;
    (a != Art::Hopfengarten && b.fertig() && b.brand() == 0. && !w.gefecht() && !w.bauten.iter().any(|x| x.an == Some(b.id) && !x.abriss())).then_some(a)
}

impl Umrisse {
    pub fn ruhe(&mut self) {
        if let Some(s) = self.suche.take() {
            drop(s.hin);
            let _ = s.faden.join();
        }
    }
    fn suche(&mut self, w: &Welt, hand: Hand) -> Option<&[Platz]> {
        let stand = tafel::stempel(|h| {
            platzsuche::baustand(w).hash(h);
            w.land.gestalt.hash(h);
            for b in &w.bauten {
                b.ausgeblendet.hash(h);
                for &(a, o, d) in &b.vorgemerkt {
                    (a, o.map(f32::to_bits), d.to_bits()).hash(h);
                }
            }
        });
        let s = self.suche.get_or_insert_with(Suche::neu);
        if s.offen
            && let Ok(f) = s.her.try_recv()
        {
            self.fund = Some(f);
            s.offen = false;
        }
        if self.fund.as_ref().is_some_and(|f| (f.0, f.1) == (stand, hand)) {
            return self.fund.as_ref().map(|f| f.2.as_slice());
        }
        if !s.offen {
            let kopie = (s.stand != Some(stand)).then(|| Box::new(Abstecken::neu(w)));
            s.stand = Some(stand);
            s.offen = s.hin.send((stand, hand, kopie)).is_ok();
        }
        None
    }
    pub fn fels(&self, hand: Hand) -> bool {
        self.fels && self.fund.as_ref().is_some_and(|f| f.1 == hand)
    }
    pub fn zeichne(&mut self, w: &Welt, t: &mut Teile, modus: Modus, hand: Hand, maus: Vector2) {
        self.fels = false;
        self.sichtbar.clear();
        self.kein_platz.clear();
        self.vorschau = hand.is_some();
        if w.gefecht() {
            return;
        }
        match (modus, hand) {
            (Modus::Bau(a), Some(_)) if !daneben(a).is_empty() || w.bauten.iter().any(|b| b.art == Art::Berghuette) => (),
            (Modus::Schau, None) if w.bauten.iter().any(|b| !daneben(b.art).is_empty()) => (),
            _ => return,
        }
        let Some(plaetze) = self.suche(w, hand).map(<[Platz]>::to_vec) else { return };
        self.fels = self.fund.as_ref().is_some_and(|f| f.3);
        let k = &t.kamera.knoten;
        if let Some((a, o, _)) = hand {
            let mitte = Vector3::new(o[0], w.boden_hoehe(o) + 4., o[1]);
            if !k.is_position_behind(mitte) {
                for (i, &art) in daneben(a).iter().enumerate() {
                    if !plaetze.iter().any(|p| p.art == art) {
                        self.kein_platz.push((art, k.unproject_position(mitte) + Vector2::RIGHT * (i as f32 - 0.5) * 42.));
                    }
                }
            }
        }
        for platz in plaetze {
            let Platz { art, ort, dreh, .. } = platz;
            let p = Vector3::new(ort[0], w.boden_hoehe(ort).max(0.) + 0.45, ort[1]);
            let weit = p.distance_to(k.get_position());
            if weit > 130. || !k.is_position_in_frustum(p) {
                continue;
            }
            let m = Marke { platz, fuss: k.unproject_position(p), px: (40. * 42. / weit).clamp(28., 48.) };
            if self.vorschau {
                t.zeichen.viereck(w, ort, dreh, art.plan().mass, zeichen::ton::SEIL);
            } else {
                t.zeichen.pfloecke(w, platz, m.trifft(maus).is_some());
            }
            self.sichtbar.push(m);
        }
    }
    pub fn zeichen(&self, w: &Welt, maus: Vector2, aus: &mut Vec<(Vector2, Option<Gd<Texture2D>>, f32)>) {
        for &(art, fuss) in &self.kein_platz {
            aus.push((fuss, tafel::baubild(art), 36.));
            aus.push((fuss, tafel::bild("grund", "anbau_fehlt"), 36.));
        }
        for m in &self.sichtbar {
            let p = m.platz;
            aus.push((m.fuss, tafel::baubild(p.art), m.px));
            if self.vorschau {
                continue;
            }
            let fest = w.bau(p.haus).is_some_and(|b| b.vorgemerkt.iter().any(|v| v.0 == p.art));
            if fest || !w.erlaubt(p.art) {
                let (o, n) = if fest { ("knopf", "ja") } else { ("grund", "fehlt") };
                aus.push((m.fuss - Vector2::new(m.px * 0.4, 0.), tafel::bild(o, n), 22.));
            }
            if m.trifft(maus).is_some() || maus.distance_to(m.kreuz()) < 32. {
                aus.push((m.kreuz() + Vector2::DOWN * 13., tafel::bild("knopf", "nein"), 26.));
            }
        }
    }
}

impl Spiel {
    pub(crate) fn anbau_unter_maus(&self) -> Option<(Platz, bool)> {
        if self.modus != Modus::Schau || self.anbauten.vorschau || self.welt.gefecht() {
            return None;
        }
        let marken = &self.anbauten.sichtbar;
        if let Some(t) = marken.iter().rev().find_map(|m| m.trifft(self.maus).map(|weg| (m.platz, weg))) {
            return Some(t);
        }
        let u = self.unter?;
        if self.ueber.is_some() {
            return None;
        }
        marken.iter().find(|m| m.platz.trifft([u.x, u.z])).map(|m| (m.platz, false))
    }
    pub(crate) fn anbau_preis(&self, (p, weg): (Platz, bool)) -> tafel::Hand {
        let b = self.welt.bau(p.haus);
        let hinweis = if weg {
            Some((("knopf", "nein".into()), "Ausblenden".into()))
        } else if !self.welt.erlaubt(p.art) {
            Some((("grund", "fehlt".into()), "Noch gesperrt".into()))
        } else if b.is_some_and(|b| b.vorgemerkt.iter().any(|v| v.0 == p.art)) {
            Some((("knopf", "ja".into()), "Vorgemerkt".into()))
        } else if b.is_some_and(|b| !b.fertig()) {
            Some((("lage", "bau".into()), "Vormerken".into()))
        } else {
            None
        };
        tafel::Hand::Preis(p.art.name(), self.preis(p.art, 1), hinweis, None)
    }
}
