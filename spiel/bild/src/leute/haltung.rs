//! Which movement belongs to what somebody does, and what is in the hands with it.
use super::*;
use regeln::werk::saegt;

/// What one does on a bench.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Bank {
    Still,
    /// To the neighbour on the left, or to the one on the right.
    Redet(bool),
    Trinkt,
}
/// By turns with the nearest neighbour: while one talks the other listens.
fn auf_der_bank(m: &Mensch, welt: &Welt, sitzen: &[(u32, Ort)]) -> Bank {
    if m.haltung != Haltung::Sitzen || m.wer == Wer::Kind {
        return Bank::Still;
    }
    let nachbar = sitzen.iter().filter(|s| s.0 != m.id).map(|s| (regeln::abstand(s.1, m.ort), s)).filter(|s| s.0 < 1.5).min_by(|a, b| a.0.total_cmp(&b.0));
    match nachbar {
        Some((_, &(id, o))) if ((welt.stunde() / 0.2) as u32).is_multiple_of(2) == (m.id < id) => {
            Bank::Redet((o[0] - m.ort[0]) * m.blick.cos() - (o[1] - m.ort[1]) * m.blick.sin() > 0.)
        }
        _ if abends_bier(m, welt) => Bank::Trinkt,
        _ => Bank::Still,
    }
}
/// Two in three have a mug along when the day is done.
fn abends_bier(m: &Mensch, welt: &Welt) -> bool {
    welt.stunde() > 17. && !m.id.is_multiple_of(3)
}
/// The mug comes along on the way to the drinking, and is in the hand as long as one stays there.
pub(super) fn hat_krug(hatte: bool, m: &Mensch, u: &Umstand) -> bool {
    use Haltung::*;
    let trinkt = |h: &Haltung| matches!(h, Trinken | Anstossen);
    let frei =
        u.art != "kind" && u.wacht == Wacht::Keine && !u.licht && m.gegner.is_none() && m.tot().is_none() && m.traegt().is_none() && m.fuhre == Fuhre::Hand && u.last.is_none();
    let bald = || m.plan().iter().take(4).any(|t| matches!(t, Tun::Tu(h, ..) if trinkt(h)));
    frei && match m.haltung {
        h if trinkt(&h) => true,
        Sitzen => hatte || abends_bier(m, u.welt),
        Stehen | Reden | Lachen | Zeigen | Winken | Staunen | Singen => hatte || bald(),
        // Out of the tavern with a full one.
        Gehen => bald() && (hatte || u.welt.bauten.iter().any(|b| b.art == Art::Taverne && regeln::abstand(b.tuer(), m.ort) < 1.5)),
        _ => false,
    }
}
/// Who stands guard, and with what.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Wacht {
    Keine,
    Spiess,
    Bogen,
    /// An archer with the bow on his back and both hands free.
    Locker,
}
/// Everything about the moment that decides which movement it is, besides the posture.
pub(super) struct Umstand<'a> {
    pub(super) welt: &'a Welt,
    pub(super) art: &'static str,
    pub(super) wacht: Wacht,
    /// Has his arms with him, whatever the hands do.
    pub(super) dienst: bool,
    /// Without a spear from the rack one takes what stands in the barn, and the lid of a barrel.
    pub(super) bauernwehr: bool,
    pub(super) bank: Bank,
    pub(super) oben: Oben,
    pub(super) licht: bool,
    pub(super) paar: bool,
    pub(super) werk: Option<Art>,
    pub(super) laeuft: bool,
    /// Under the feet of whoever treads the wheel.
    pub(super) tritt: Option<f32>,
    pub(super) halt: bool,
    pub(super) blut: bool,
    pub(super) nass: bool,
    /// Sweeps in the open while snow lies.
    pub(super) schippt: bool,
    pub(super) paarplatz: Option<&'a Tanz>,
    /// Under the ram or the ladder.
    pub(super) laedt: bool,
    /// Has the torch of the band.
    pub(super) fackel: bool,
    pub(super) last: Option<&'a (Zutat, Trage)>,
    pub(super) beladen: bool,
}
impl<'a> Umstand<'a> {
    pub(super) fn neu(m: &Mensch, welt: &'a Welt, oben: Oben, nacht: f32, sitzen: &[(u32, Ort)], (stockt, laterne): (&mut f32, &mut Option<bool>), dt: f32) -> Self {
        let art = sorte(m);
        // Whoever lends a hand on the land or feeds the hens has left spear and bow at the tower.
        let feld = |t: &Tun| matches!(t, Tun::Tu(_, _, Wirkung::Feld(_) | Wirkung::Hofwerk(..)) | Tun::Tu(Haltung::Sicheln | Haltung::Binden, ..));
        let auf_dem_feld = m.gegner.is_none() && !welt.alarm() && (m.plan().iter().any(feld) || welt.bauten.iter().any(|b| b.art == Art::Acker && b.fertig() && b.drin(m.ort, 1.)));
        // Hurt and running home, a guard still clutches what he fought with.
        let heim = m.wund() > 0 && m.haltung == Haltung::Rennen && (m.gekaempft || m.arbeit.and_then(|a| welt.bau(a)).is_some_and(|b| b.art == Art::Wachturm));
        let dienst = (welt.ist_wache(m) || heim || uebt(m)) && !auf_dem_feld;
        let ernst = || heim || m.gegner.is_some() || welt.alarm() || m.haltung == Haltung::Schuss || uebt(m);
        let wacht = match dienst && m.fuhre == Fuhre::Hand && m.traegt().is_none() {
            false => Wacht::Keine,
            true if !welt.schuetze(m) => Wacht::Spiess,
            true if ernst() => Wacht::Bogen,
            true => Wacht::Locker,
        };
        let bank = auf_der_bank(m, welt, sitzen);
        // By day the watch leaves the lantern at home. Whoever searches at night takes one.
        let sucht = welt.vorfall.as_ref().is_some_and(|v| {
            v.was == regeln::vorfall::Sache::Nachtsuche && (v.mensch == m.id || matches!(m.plan().iter().last(), Some(Tun::Tu(_, _, Wirkung::Tat(i))) if *i == v.id))
        });
        let sucht = sucht || welt.szene.as_ref().is_some_and(|s| s.nr == regeln::szene::LATERNE && s.mensch == m.id);
        let dunkel = nacht > 0.02;
        // Nor does a stranger find his way in the dark. Beside a wagon the lantern hangs on that.
        let sucht = sucht || kleidung::reist(m) && welt.herr_von(m).is_none() && nacht > 0.35 && m.fuhre == Fuhre::Hand && m.traegt().is_none();
        // Nobody takes up the lantern while walking: the watch does so at the next halt, or when it is really dark.
        let laeuft = matches!(m.haltung, Haltung::Gehen | Haltung::Rennen);
        if wacht == Wacht::Keine || !laeuft || laterne.is_some_and(|l| if l { nacht <= 0. } else { nacht > 0.5 }) {
            *laterne = None;
        }
        let licht = if wacht == Wacht::Keine { dunkel && sucht } else { *laterne.get_or_insert(dunkel) };
        let paar = m.haltung == Haltung::Umarmen
            && m.wer != Wer::Kind
            && !welt.leute.iter().any(|x| x.wer == Wer::Kind && x.haltung == Haltung::Umarmen && regeln::abstand(x.ort, m.ort) < 0.8)
            || m.gefasst
            || m.hand.and_then(|k| welt.wer(k)).is_some_and(|k| k.gefasst);
        let werk = match m.plan().front() {
            Some(Tun::Tu(_, _, Wirkung::Rezept(id) | Wirkung::Bauen(id) | Wirkung::Werkt(id))) => welt.bau(*id).map(|b| b.art),
            _ => None,
        };
        // Held up on the way or turning on the spot one stands, and does not march.
        // In the wheel he walks and stays where he is.
        let tritt = im_rad(m, welt);
        *stockt = if tritt.is_some_and(|t| t > 0.) {
            0.
        } else if laeuft && m.fuhre == Fuhre::Hand && m.tempo < 0.05 && !m.gefasst {
            *stockt + dt
        } else {
            0.
        };
        let halt = *stockt > 0.12 || tritt == Some(0.);
        let bauernwehr = wacht == Wacht::Spiess && !welt.bewaffnet(m);
        Self {
            welt,
            art,
            wacht,
            dienst,
            bauernwehr,
            bank,
            oben,
            licht,
            paar,
            werk,
            laeuft,
            tritt,
            halt,
            blut: false,
            nass: false,
            schippt: false,
            paarplatz: None,
            laedt: false,
            fackel: false,
            last: None,
            beladen: false,
        }
    }
}
/// Among the sheep or on the way to them, with nothing else to do there than to look after them.
fn huetet(m: &Mensch, welt: &Welt) -> bool {
    let weide = |id: u32| welt.bau(id).is_some_and(|b| b.art == Art::Weide && b.fertig());
    m.rolle == Rolle::Dorf && m.arbeit.is_some_and(weide) && m.plan().iter().any(|t| matches!(t, Tun::Tu(h, _, Wirkung::Feld(id)) if *h != Haltung::Scheren && weide(*id)))
}
/// The movement for this picture, and what the right hand holds in it.
pub(super) fn waehle<'a>(f: &Figur, m: &Mensch, u: &Umstand, buch: &'a Buch, zuletzt: &'a str) -> (String, &'a str) {
    let &Umstand { welt, art, wacht, bauernwehr, bank, oben, licht, paar, werk, halt, blut, paarplatz, laedt, fackel, last, beladen, .. } = u;
    let haltung = match m.haltung {
        Haltung::Stehen | Haltung::Gehen | Haltung::Rennen if f.gruss > 0. && wacht == Wacht::Spiess && m.gegner.is_none() => Haltung::Jubeln,
        _ if halt => Haltung::Stehen,
        Haltung::Hinsetzen if welt.am_tisch(m.ort) => Haltung::Sitzen,
        Haltung::Aufstehen if welt.am_tisch(m.ort) => Haltung::Stehen,
        h => h,
    };
    let (mut clip, mut haelt) = bewegung(
        m,
        haltung,
        art,
        buch,
        f.folge.1,
        wacht,
        paar,
        welt.ist_dieb(m),
        welt.schultert(m).map(|(w, _, n)| (w, n)),
        oben,
        bank,
        licht,
        werk,
        welt.not_daheim(m) >= 1.,
        f.krempe,
        welt.am_strick(m.id),
    );
    if matches!(m.plan().front(), Some(Tun::Gang(_))) && m.arbeit.and_then(|id| welt.bau(id)).is_some_and(|b| b.schiebt(m).is_some()) {
        (clip, haelt) = (format!("{art}_schieben"), "");
    }
    if haelt == "kohle" && beladen {
        haelt = if bewirtet(m) { "tablett" } else { "erzkorb" };
    }
    if haelt == "hopfen" && beladen {
        haelt = "trauben";
    }
    if bauernwehr && haelt == "spiess" {
        haelt = "mistgabel";
    }
    // What a guard has in hand stays there while he talks, waves and points.
    if matches!(wacht, Wacht::Spiess | Wacht::Bogen) && m.gegner.is_none() && clip.starts_with(art) {
        let mit = format!("{art}_{}{}", if wacht == Wacht::Spiess { "spiess" } else { "bogen" }, &clip[art.len()..]);
        if let Some(c) = buch.clips.get(&mit) {
            haelt = if c.geraet != "spiess" {
                ""
            } else if bauernwehr {
                "mistgabel"
            } else {
                "spiess"
            };
            clip = mit;
        }
    }
    // From one hole to the next the spade stays in the hand, its blade up.
    if zuletzt == "spaten" && last.is_none() && matches!(m.plan().iter().find(|t| !matches!(t, Tun::Geh(_) | Tun::Schau(_))), Some(Tun::Tu(Haltung::Graben, ..))) {
        let mit = [("_gehen", "gehen_stab"), ("_stehen", "wache_stehen_tag"), ("_stehen_2", "wache_stehen_tag")];
        if let Some((_, mit)) = mit.iter().find(|x| clip.strip_prefix(art) == Some(x.0)) {
            (clip, haelt) = (format!("{art}_{mit}"), "spaten");
        }
    }
    if u.schippt && clip.ends_with("_fegen") {
        (clip, haelt) = (format!("{art}_schippen"), "schneeschippe");
    }
    if f.krug
        && let Some((x, k)) = Some(format!("{art}_krug{}", &clip[art.len()..])).and_then(|x| buch.clips.get(&x).map(|c| (x, c)))
    {
        (clip, haelt) = (x, &k.geraet);
    }
    // Under the ridge of a tent there is no walking upright.
    if art == "mann" && matches!(m.haltung, Haltung::Gehen | Haltung::Stehen) && m.traegt().is_none() && crate::raubzeug::im_zelt(welt, m) {
        // Nor turning round: that he does on his haunches.
        (clip, haelt) = (if m.haltung == Haltung::Gehen { "mann_schleichen" } else { "mann_kauern" }.into(), "");
    }
    // The staff of a pilgrim comes along wherever a spear would, and that of a shepherd to the flock and home.
    let stab = if f.tracht.kleid == "pilger" {
        "pilgerstab"
    } else if art != "kind" && huetet(m, welt) {
        "hirtenstab"
    } else {
        ""
    };
    if !stab.is_empty() && m.gegner.is_none() && m.traegt().is_none() && m.fuhre == Fuhre::Hand && last.is_none() && !laedt {
        let geht = match &clip[art.len() + 1..] {
            "gehen" | "gehen_matt" => "gehen_stab",
            "gehen_laterne" => "wachgang",
            "stehen" | "stehen_2" | "stehen_matt" => "wache_stehen_tag",
            "leuchten" => "wache_stehen",
            _ => "",
        };
        let mit = if geht.is_empty() { format!("{art}_spiess{}", &clip[art.len()..]) } else { format!("{art}_{geht}") };
        if buch.clips.get(&mit).is_some_and(|c| matches!(c.geraet.as_str(), "spiess" | "pilgerstab")) {
            (clip, haelt) = (mit, stab);
        }
    }
    // The lute on his back is for the ladies, in the square he plays the fiddle.
    if f.tracht.kleid == "spielmann" && m.haltung == Haltung::Musizieren {
        (clip, haelt) = (format!("{art}_fiedeln"), "fiedelbogen");
    }
    // Out to rob, nobody walks about with empty hands.
    if m.gegner.is_none() && m.traegt().is_none() && m.fuhre == Fuhre::Hand && !laedt && art != "kind" && crate::raubzeug::unterwegs(welt, m) {
        let waffe = crate::raubzeug::traegt_waffe(m);
        let spiess = waffe == "spiess";
        let stamm = match clip[art.len() + 1..].trim_end_matches("_2") {
            "gehen" | "gehen_matt" => "gehen",
            "rennen" => "rennen",
            "stehen" | "stehen_matt" => "stehen",
            x @ ("rufen" | "lachen" | "zeigen" | "reden" | "suchen") => x,
            _ => "",
        };
        let name = match (stamm, spiess, fackel) {
            ("", ..) => None,
            ("suchen", _, true) => Some("fackel_suchen".to_string()),
            ("suchen", ..) => None,
            (x @ ("gehen" | "rennen" | "stehen"), true, true) => Some(format!("fackelspiess_{x}")),
            (x @ ("gehen" | "rennen" | "stehen"), false, true) => Some(format!("fackel_{x}")),
            // At home in the camp nobody stands at the ready.
            ("stehen", true, _) if m.gegner.is_none() && crate::raubzeug::wacht_im_lager(welt, m) => Some("wache_stehen_tag".into()),
            ("stehen", ..) if crate::raubzeug::wacht_im_lager(welt, m) => Some("raub_stehen".into()),
            ("stehen", ..) => Some("kampf_stehen".into()),
            (x @ ("gehen" | "rennen"), true, _) => Some(format!("raubspiess_{x}")),
            (x, true, _) => Some(format!("spiess_{x}")),
            (x, ..) => Some(format!("raub_{x}")),
        };
        if let Some(x) = name.map(|n| format!("{art}_{n}")).filter(|x| buch.clips.contains_key(x)) {
            clip = x;
            haelt = waffe;
        }
    }
    if fackel && regeln::johanni::traegt_feuer(m) {
        let tut = match m.haltung {
            Haltung::Gehen | Haltung::Rennen => "gehen",
            Haltung::Zeigen => "zeigen",
            _ => "stehen",
        };
        (clip, haelt) = (format!("{art}_festfackel_{tut}"), "");
    }
    if m.gegner.is_none() && (setzling::traegt(m) || crate::lagerplatz::traegt(m)) {
        clip = format!("{art}_{}", if m.tempo > 0. && !halt { "gehen_arme" } else { "halten" });
        haelt = "";
    }
    if let Some((was, art_)) = last {
        let stamm = match (art_, m.haltung) {
            (Trage::Hand, _) => None,
            (Trage::Arme, Haltung::Gehen | Haltung::Rennen) => Some("gehen_arme"),
            (_, Haltung::Gehen | Haltung::Rennen) => Some("gehen_bretter"),
            (Trage::Arme, Haltung::Stehen | Haltung::Reden | Haltung::Zeigen | Haltung::Staunen | Haltung::Suchen | Haltung::Jubeln | Haltung::Winken | Haltung::Lachen) => {
                Some("halten")
            }
            (_, Haltung::Stehen | Haltung::Reden | Haltung::Zeigen | Haltung::Staunen | Haltung::Suchen | Haltung::Jubeln | Haltung::Winken | Haltung::Lachen) => {
                Some("halten_bretter")
            }
            _ => None,
        };
        if let Some(x) = stamm.map(|n| format!("{art}_{n}")).filter(|x| buch.clips.contains_key(x)) {
            clip = x;
        }
        // It is in the hand already, or is what gets eaten.
        let selbst = matches!((was, haelt), (Zutat::Axt, "axt") | (Zutat::Hammer, "hammer"));
        if !selbst
            && matches!(
                m.haltung,
                Haltung::Gehen
                    | Haltung::Rennen
                    | Haltung::Stehen
                    | Haltung::Reden
                    | Haltung::Zeigen
                    | Haltung::Staunen
                    | Haltung::Suchen
                    | Haltung::Heben
                    | Haltung::Ablegen
                    | Haltung::Essen
            )
        {
            haelt = "";
        }
    } else if matches!(m.haltung, Haltung::Heben | Haltung::Ablegen) && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Requisit(..)))) {
        haelt = "";
    }
    if laedt {
        clip = format!("{art}_{}", if m.tempo > 0. { "gehen_schulter" } else { "halten_schulter" });
        haelt = "stamm";
    }
    // For the feast there are poles and garlands, and the tree comes up over the shoulders.
    if let Some(l) = m.festlast().or_else(|| crate::festplatz::gehoben(welt, m))
        && m.gegner.is_none()
    {
        let tut = match m.haltung {
            Haltung::Gehen | Haltung::Rennen => "gehen",
            Haltung::Stehen => "halten",
            Haltung::Heben => "heben",
            Haltung::Ablegen => "ablegen",
            _ => "",
        };
        if !tut.is_empty() {
            let wie = crate::festplatz::trageweise(l);
            clip = if wie == "arme" { format!("{art}_{}", if tut == "gehen" { "gehen_arme" } else { tut }) } else { format!("{art}_{tut}_{wie}") };
            haelt = if l == regeln::festbau::Festlast::Banner { crate::festplatz::banner(welt, m) } else { crate::festplatz::lastbild(welt, l) };
        }
    }
    // Up to the last pull no bucket comes into it.
    if m.haltung == Haltung::Schoepfen && (zuletzt == "seilzug" || crate::festplatz::zur_hand(welt, m).is_some()) {
        haelt = "seilzug";
    }
    if let Some(h) = welt.stammhoehe(m) {
        // Where the hands go, greifen.rs knows.
        clip = format!(
            "{art}_{}",
            if m.tempo <= 0.05 {
                "stehen"
            } else if h < 1.2 {
                "gehen"
            } else {
                "schieben"
            }
        );
        haelt = "";
    }
    if m.am_band().is_some() {
        clip = format!("{art}_{}", if m.tempo > 0.05 { "reigen" } else { "reigen_steht" });
    }
    // Only a find on the ground makes anybody bend down; the castle or a passer-by is looked up at.
    let fund = |v: &regeln::vorfall::Vorfall| matches!(v.was, regeln::vorfall::Sache::Fund | regeln::vorfall::Sache::Nachtsuche) && regeln::abstand(v.ort, m.ort) < 4.;
    if m.haltung == Haltung::Staunen && (m.wer == Wer::Kind || clip.ends_with("_staunen")) && !welt.vorfall.as_ref().is_some_and(fund) {
        // With the spear or the bow that is in hand.
        clip = format!("{}bestaunen", clip.strip_suffix("staunen").unwrap_or(&format!("{art}_")));
    }
    // It comes from the wagon behind: visible once the arms are up, not on the way there.
    if m.fuhre == Fuhre::Ochse && m.haltung == Haltung::Ablegen && m.seit < 0.3 {
        haelt = "";
    }
    // Lifted, carried and swung: the trunk hangs at the right hand of two of them and at the left of the others.
    if regeln::rammzug::an_der_ramme(m) {
        let was = match m.haltung {
            Haltung::Ramme => "rammen",
            Haltung::Gehen => "ramme_tragen",
            _ => "ramme_heben",
        };
        clip = format!("{art}_{was}{}", if welt.rammseite(m) { "_2" } else { "" });
        haelt = "";
    }
    if m.haltung == Haltung::Heben && matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Leiter(_)))) {
        clip = format!("{art}_leiter_stellen");
        haelt = "";
    }
    if welt.ueber_die_krone(m).is_some() {
        clip = format!("{art}_mauersprung");
        haelt = "";
    }
    if let Some(t) = paarplatz {
        clip = format!("{art}_{}", t.clip);
    }
    // Out of doors there is no bench at hand: into the grass, or on one's feet where it is cold or the cart waits.
    if m.haltung == Haltung::Essen && m.drin.is_none() && !m.auf_bank() {
        let sitzt = welt.isst_am_boden(m, u.nass);
        clip = format!("{art}_essen_{}", if sitzt { "boden" } else { "stehen" });
    }
    if m.haltung == Haltung::Stehen && ["stehen", "stehen_2"].iter().any(|n| clip == format!("{art}_{n}")) && welt.fragt_am_tor(m) {
        clip = format!("{art}_warten");
    }
    if let Some(name) = gefecht::clip(m, blut, buch, welt) {
        clip = name;
        if m.haltung != Haltung::Abwehr {
            haelt = &buch.clips[&clip].geraet;
        }
    }
    if m.haltung == Haltung::Abwehr && f.versatz.weise == duell::Weise::Weicht {
        let name = format!("{art}_ausweichen");
        if buch.clips.contains_key(&name) {
            clip = name;
        }
    }
    // The plan is one tick ahead of the hands: until the next action they finish this one.
    if matches!(m.haltung, Haltung::Ablegen | Haltung::Heben)
        && m.traegt().is_none()
        && !matches!(m.plan().front(), Some(Tun::Tu(h, ..)) if *h == m.haltung)
        && !matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Bahre(_))))
        && ["_ablegen", "_heben", "_eimer_ab", "_eimer_auf"].iter().any(|x| f.clip.contains(x))
    {
        clip.clone_from(&f.clip);
        haelt = zuletzt;
    }
    (clip, haelt)
}
/// How long the ways down to the ground and up again take, bewegung/dieb.py.
const LAGERZEIT: [f32; 2] = [2.4, 2.2];
/// A robber's sleep under the open sky: how long already, and how long still.
fn rast(m: &Mensch) -> Option<(f32, f32)> {
    match m.plan().front() {
        Some(Tun::Tu(Haltung::Liegen, dauer, _)) if matches!(m.rolle, Rolle::Raeuber(_)) => Some((m.seit, dauer - m.seit)),
        _ => None,
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn bewegung<'a>(
    m: &Mensch,
    haltung: Haltung,
    art: &str,
    buch: &'a Buch,
    folge: u32,
    wacht: Wacht,
    paar: bool,
    dieb: bool,
    hort: Option<(Ware, u16)>,
    oben: Oben,
    bank: Bank,
    licht: bool,
    werk: Option<Art>,
    matt: bool,
    krempe: bool,
    fuehrt: bool,
) -> (String, &'a str) {
    use Haltung::*;
    // The goods change owner at the end of the lift.
    let fahrt = m.traegt().or_else(|| match m.plan().front() {
        Some(Tun::Tu(Heben, _, Wirkung::Nimm(_, w, n))) if haltung == Heben => Some((*w, *n)),
        _ => hort.filter(|_| haltung == Heben),
    });
    // Casks, sacks and sheaves go on the shoulder like a log. In front of the belly nobody could see his feet.
    let stamm = matches!(fahrt, Some((Ware::Stamm, _))) || m.wer != Wer::Kind && matches!(fahrt, Some((Ware::Bier | Ware::Mehl | Ware::Korn, _)));
    let zufuss = m.fuhre == Fuhre::Hand || m.fuhre == Fuhre::Ochse && matches!(haltung, Heben | Ablegen);
    let lang = (stamm || matches!(fahrt, Some((Ware::Bretter, _)))) && zufuss;
    // An angler with an empty basket, or with his catch on the way into it.
    let korb = m.plan().iter().take(4).find_map(|t| match t {
        Tun::Tu(h, _, Wirkung::Korb(_, k)) if *k != Korb::Holen || m.haltung == *h => Some(*k),
        Tun::Tu(_, _, Wirkung::Korb(..)) => None,
        _ => None,
    });
    let holt = m.haltung != Heben && m.plan().iter().any(|t| matches!(t, Tun::Tu(_, _, Wirkung::Korb(_, Korb::Holen))));
    let korb = korb.filter(|_| !holt && fahrt.is_none());
    let last = match fahrt {
        None if korb == Some(Korb::Fisch) => "fisch",
        None if korb.is_some() => "korb",
        Some((Ware::Bretter, 1)) => "tragbrett",
        Some((Ware::Bretter, _)) => "tragbretter",
        Some((w, _)) => warenbild(w),
        None => "",
    };
    let kaempft = m.gegner.is_some() || uebt(m);
    // From the last stroke to the first bough, even while the crown is still falling.
    let mit_axt = || {
        zufuss
            && fahrt.is_none()
            && m.plan()
                .iter()
                .find(|t| !matches!(t, Tun::Geh(_) | Tun::Schau(_) | Tun::Tu(Stehen, _, Wirkung::Nichts)))
                .is_some_and(|t| matches!(t, Tun::Tu(Hacken, _, Wirkung::Entasten(..))))
    };
    // Two who do the same do it differently.
    let zwei = m.id % 2 == 1;
    let name = match haltung {
        Gehen | Rennen if m.fuhre == Fuhre::Karre => "schieben",
        // Standing, both hands stay on the shafts: the first picture of the clip, held.
        Stehen | Heben | Ablegen if m.fuhre == Fuhre::Karre && !m.schlaf => "kippen",
        Gehen | Rennen if m.fuhre == Fuhre::Ochse && !m.wagen_steht() => "fuehren",
        Gehen | Rennen if fuehrt => "fuehren",
        // In earnest the spear and the bow come along.
        Rennen if wacht == Wacht::Spiess => "spiesslauf",
        Rennen if wacht == Wacht::Bogen => "bogenlauf",
        Gehen if wacht == Wacht::Bogen => "bogengang",
        Gehen if wacht == Wacht::Spiess => ["wachgang_tag", "wachgang"][licht as usize],
        Stehen if m.schlaf => "schlafhalt",
        // Between two thrusts the spear stays levelled.
        Stehen if uebt(m) => "uebung",
        Stehen if wacht == Wacht::Bogen && !kaempft => "bogen_stehen",
        Stehen if wacht == Wacht::Locker && !kaempft => ["bogen_wacht_tag", "bogen_wacht"][licht as usize],
        Stehen if wacht == Wacht::Spiess && !kaempft => ["wache_stehen_tag", "wache_stehen"][licht as usize],
        Schuss => "schuss",
        Gehen if paar => "kind_an_hand",
        Gehen if dieb && m.traegt().is_some() => "schleichen_last",
        Gehen if dieb => "schleichen",
        // Whatever it is, it goes into the sack, and in it stays until he lets go.
        Heben if dieb => "einsacken",
        Rennen if dieb && m.traegt().is_some() => "rennen_last",
        // Even when he only stops for a moment.
        Stehen if dieb && m.traegt().is_some() => "erschrecken_last",
        Erwischt | Aufschrecken if (dieb || haltung == Erwischt) && m.traegt().is_some() && !matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Fallen))) => "erschrecken_last",
        Erwischt => "erwischt",
        Jaeten if dieb => "kauern",
        // Over his own feet, and so on his face.
        Hinfallen if dieb => "sturz",
        Aufrappeln if dieb => "hochstemmen",
        Steigen if matches!(m.plan().front(), Some(Tun::Steig(..))) => "steigen",
        Steigen if matches!(oben, Oben::Mauert) => "stehen",
        Steigen if matches!(oben, Oben::Leiter) => "steigen",
        Steigen => "steigen_last",
        Absteigen => "absteigen",
        Decken if matches!(oben, Oben::Klettert | Oben::Leiter) => "steigen",
        Decken if oben == Oben::Mauert => "haemmern",
        Decken => ["decken", "decken_2"][(folge / 2) as usize % 2],
        Heben if matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Eimer(_)))) => "eimer_auf",
        Ablegen if matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Eimer(_)))) => "eimer_ab",
        Giessen => "giessen",
        Gehen | Rennen if m.guss() && m.eimer() => "gehen_eimer",
        Gehen | Rennen if m.eimer() => "gehen_eimer2",
        // The buckets wait in the hands.
        Stehen if m.guss() && m.eimer() => "giessen",
        Stehen if m.eimer() => "eimer_ab",
        Stehen if mit_axt() => "axt_warten",
        Gehen if mit_axt() => "gehen_axt",
        Gehen if licht => "gehen_laterne",
        // The lantern stays in the hand from the door to the find.
        Suchen | Staunen | Stehen | Winken if licht && !kaempft && !m.schlaf => "leuchten",
        Hinsetzen => "hinsetzen",
        Aufstehen => "aufstehen",
        Strecken if wacht == Wacht::Keine => ["strecken", "strecken_2", "strecken_3"][m.id as usize / 2 % 3],
        Strecken => "strecken",
        Verkaufen => "verkaufen",
        Anstossen => "anstossen",
        Musizieren => "musizieren",
        Jonglieren => "jonglieren",
        Gehen | Rennen if lang => {
            if stamm {
                "gehen_schulter"
            } else {
                "gehen_bretter"
            }
        }
        Stehen if lang => {
            if stamm {
                "halten_schulter"
            } else {
                "halten_bretter"
            }
        }
        Heben if lang => {
            if stamm {
                "heben_schulter"
            } else {
                "heben_bretter"
            }
        }
        Ablegen if lang => {
            if stamm {
                "ablegen_schulter"
            } else {
                "ablegen_bretter"
            }
        }
        Gehen if am_schieber(m).is_some() => "gehen_schieber",
        Stehen if am_schieber(m).is_some() => "halten_schieber",
        Stehen if am_eisen(m) => "halten_zange",
        Gehen if m.krank() && fahrt.is_none() => "krank",
        Gehen | Rennen if SCHWER.contains(&last) => "gehen_schwer",
        Gehen | Rennen if m.traegt().is_some() || korb.is_some() => "gehen_arme",
        Gehen if m.saet() && fahrt.is_none() => "gehen_saat",
        Gehen if matt && fahrt.is_none() => "gehen_matt",
        Stehen if matt && !kaempft && m.traegt().is_none() => "stehen_matt",
        Gehen => "gehen",
        Rennen if m.plan().iter().any(|t| matches!(t, Tun::Tu(Abschlagen, ..))) => "fangen",
        Rennen => "rennen",
        Stehen if kaempft => "kampf_stehen",
        Stehen if SCHWER.contains(&last) && m.fuhre == Fuhre::Hand => "halten_schwer",
        Stehen if (m.traegt().is_some() || korb.is_some()) && m.fuhre == Fuhre::Hand => "halten",
        Stehen => ["stehen", "stehen_2"][zwei as usize],
        Lachen if m.guss() && m.eimer() => "lachen_eimer",
        // Whoever cannot stop has to get his breath back between two fits.
        Lachen if m.seit % 2.9 > 1.95 => ["stehen", "stehen_2"][zwei as usize],
        Lachen => "lachen",
        Zeigen => "zeigen",
        // Only a hat with a brim is lifted.
        Verbeugen if art == "frau" => "knicks",
        Verbeugen if !krempe => "neigen",
        Verbeugen => "verbeugen",
        Suchen => "suchen",
        Weinen => "weinen",
        Schlafwandeln => "schlafwandeln",
        Umarmen if paar => "umarmen_paar",
        Umarmen => "umarmen",
        Nickerchen => "nickerchen",
        Aufschrecken => "aufschrecken",
        Staunen => "staunen",
        Reden => ["reden", "reden_2"][zwei as usize],
        Winken => "winken",
        Tanzen => ["tanzen", "tanzen_2"][zwei as usize],
        Faellen => "faellen",
        Hacken if matches!(m.plan().front(), Some(Tun::Tu(_, _, Wirkung::Entasten(..)))) => "entasten",
        Hacken => "hacken",
        Ramme => "rammen",
        Saegen if saegt(m).is_some_and(|s| s.1 < 0.) => "saegen_zurueck",
        Saegen => "saegen",
        Haemmern => "haemmern",
        Pflastern => "pflastern",
        Schmieden => "schmieden",
        Graben => "graben",
        Angeln => "angeln",
        Fang => "fang",
        Scheren => "scheren",
        // A child bends down for a coin or a snowball, not for a crate.
        Heben | Ablegen if m.wer == Wer::Kind => "aufheben",
        Heben => "heben",
        Ablegen => "ablegen",
        Jaeten => "jaeten",
        Setzen => "setzen",
        Kneten if matches!(werk, Some(Art::Braukeller | Art::Stadtkirche)) => "ruehren",
        Kneten if werk == Some(Art::Salzerei) => "salzen",
        Kneten if werk == Some(Art::Backstube) && formt(m).is_some() => "formen",
        // Whoever has the pot stirs it.
        Kneten if matches!(m.rolle, Rolle::Raeuber(_)) => "ruehren",
        Kneten => "kneten",
        // On the bench one looks, drinks at the end of the day, or tells the neighbour.
        Sitzen if bank == Bank::Redet(true) => "sitzen_reden",
        Sitzen if bank == Bank::Redet(false) => "sitzen_reden_2",
        Sitzen if bank == Bank::Trinkt => "sitzen_trinken",
        Sitzen => "sitzen",
        Essen => "essen",
        Liegen if rast(m).is_some_and(|(seit, _)| seit < LAGERZEIT[0]) => "hinlegen",
        Liegen if rast(m).is_some_and(|(_, rest)| rest < LAGERZEIT[1]) => "hochkommen",
        Liegen => "liegen",
        Frieren => "frieren",
        Spielen => ["spielen", "huepfen"][zwei as usize],
        Abschlagen => "abschlagen",
        Schlag if m.stich || uebt(m) => "stoss",
        Schlag => ["schlag", "schlag_2"][(folge / 2) as usize % 2],
        Abwehr => "abwehr",
        Getroffen => ["getroffen", "getroffen_2"][(folge / 2) as usize % 2],
        Schoepfen => "schoepfen",
        Trinken => "trinken",
        Saeen => "saeen",
        Sicheln => "sicheln",
        Binden => "binden",
        Fegen => "fegen",
        Trauern => "trauern",
        Jubeln => "jubeln",
        Klopfen => "klopfen",
        Rufen => "rufen",
        Singen => "singen",
        OhrenZu => "ohren_zu",
        Kaufen => "kaufen",
        Tot => "sturz_2",
        Schlittern => "schlittern",
        // A child sits down hard and cries about it, a grown-up measures his length.
        Hinfallen if m.wer == Wer::Kind => "weinen",
        Hinfallen => "sturz_2",
        Aufrappeln if m.wer == Wer::Kind => "aufstehen",
        Aufrappeln => "aufrappeln",
        Eishacken => "eishacken",
        Einschiessen => "einschiessen",
        Abschieben => "abschieben",
        Ausbacken | Aufnehmen => "ausbacken",
        Gluehen => "gluehen",
        Abschrecken => "abschrecken",
        Einmaischen => "ausschlagen",
        Abfuellen if m.plan().iter().any(|t| matches!(t, Tun::Tu(Abfuellen, d, _) if *d > 12.)) => "abfuellen",
        Abfuellen => "absacken",
        Brechen if werk == Some(Art::Stollen) => "brechen_halde",
        Brechen => "brechen",
        Haspeln => "haspeln",
        Kurbeln => "kurbeln",
        Laeuten => "laeuten",
        Dreschen => "dreschen",
        Gabeln => "gabeln",
        Weben => "weben",
        Naehen => "naehen",
        Schustern => "schustern",
        Schirren => "schirren",
        Schmieren => "schmieren",
    };
    let ersatz = match name {
        "tanzen_2" => "tanzen",
        "strecken_2" | "strecken_3" => "strecken",
        "schlag_2" | "stoss" => "schlag",
        "getroffen_2" => "getroffen",
        "fang" => "angeln",
        "neigen" | "knicks" => "verbeugen",
        "saeen" | "sicheln" | "scheren" => "jaeten",
        "jubeln" => "winken",
        "rufen" | "kaufen" | "verkaufen" => "reden",
        "sturz_2" => "sturz",
        "fangen" | "schlittern" => "rennen",
        "verbeugen" => "neigen",
        "huepfen" | "abschlagen" | "tanzen" => "spielen",
        "spiesslauf" | "bogenlauf" => "rennen",
        "bogengang" | "schieben" | "fuehren" | "krank" | "gehen_matt" | "gehen_schulter" | "wachgang" | "wachgang_tag" | "gehen_eimer" | "gehen_eimer2" | "gehen_laterne" => {
            "gehen"
        }
        "schmieden" => "haemmern",
        "eishacken" => "brechen",
        "gehen_schwer" => "gehen_arme",
        "gehen_arme" | "gehen_bretter" => "gehen",
        "halten_schwer" => "halten",
        "kippen" => "heben",
        "rammen" => "halten",
        "kneten" | "pflastern" => "jaeten",
        _ => "stehen",
    };
    let clip = [name, ersatz, "stehen"].into_iter().map(|n| format!("{art}_{n}")).find(|c| buch.clips.contains_key(c)).unwrap_or_default();
    let eigen = buch.clips.get(&clip).map(|c| c.geraet.as_str()).unwrap_or_default();
    // On a cart the load rides, it does not hang in the hands.
    let haelt = if m.fuhre != Fuhre::Hand && matches!(haltung, Gehen | Rennen | Stehen | Heben | Ablegen) {
        // From the wagon each piece goes through the hands.
        match haltung {
            Heben | Ablegen if m.fuhre == Fuhre::Ochse => last,
            _ if m.fuhre == Fuhre::Ochse && name == "fuehren" => eigen,
            _ => "",
        }
    } else if dieb && matches!(haltung, Gehen | Rennen | Heben | Erwischt | Aufschrecken | Stehen | Jaeten) {
        // Caught before he had anything, he lifts empty hands.
        if fahrt.is_some() { eigen } else { "" }
    } else if !last.is_empty() && matches!(haltung, Gehen | Rennen | Stehen | Heben | Ablegen) {
        last
    } else if matches!(name, "heben" | "ablegen") {
        // Nothing we know of, so the hands are empty and do not pull firewood out of the air.
        ""
    } else if wacht == Wacht::Spiess && (eigen == "schwert" || name == "jubeln") {
        "spiess"
    } else if wacht == Wacht::Bogen && name == "jubeln" {
        "bogen"
    } else if matches!(m.rolle, Rolle::Raeuber(_)) && eigen == "schwert" {
        ["keule", "axt", "spiess"][m.id as usize % 3]
    } else {
        eigen
    };
    (clip, haelt)
}
