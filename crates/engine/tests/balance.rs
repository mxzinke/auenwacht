//! A sensible player tries out the march. Not a test of rules but of temper:
//! cargo test --release --test balance -- --ignored --nocapture
use auenwacht_engine::*;

const HOME: [f32; 2] = [-7.5, -10.9];
struct Player {
    g: Game,
    spots: Vec<[f32; 2]>,
    talk: bool,
    pays: bool,
    seen: u32,
    note: Vec<String>,
    letter: u32,
    host: usize,
    /// The storm under way: its start, both strengths and the walls standing.
    storm: Option<[u32; 5]>,
    /// Seconds each trade stood without a way to the keep.
    cut: std::collections::BTreeMap<String, u32>,
    /// Kinds without a place, and when to look again.
    tried: Vec<(Kind, u32)>,
}
fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
impl Player {
    fn new(seed: u32, calm: bool, pays: bool, talk: bool) -> Self {
        let mut spots: Vec<_> = (-46..=46)
            .flat_map(|x| {
                (-46..=46).map(move |z| [HOME[0] + x as f32 * 0.75, HOME[1] + z as f32 * 0.75])
            })
            .map(|p| p.map(f32::round))
            .collect();
        spots.dedup();
        spots.sort_by(|a, b| far(*a, HOME).total_cmp(&far(*b, HOME)));
        Self {
            g: founded(seed, calm),
            spots,
            talk,
            pays,
            seen: 0,
            note: vec![],
            letter: 0,
            host: 0,
            storm: None,
            cut: Default::default(),
            tried: vec![],
        }
    }
    fn realm(&self) -> &Realm {
        self.g.realm.as_ref().unwrap()
    }
    fn count(&self, kind: Kind) -> usize {
        self.g.towns[0]
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.kind == kind)
            .count()
    }
    fn say(&self, text: String) {
        if self.talk {
            println!("{:5.1} min · {text}", self.g.tick as f32 / 10. / 60.);
        }
    }
    fn act(&mut self, deed: Deed) -> bool {
        self.g.command(0, Command::Deed { deed }).is_ok()
    }
    fn wait(&mut self, seconds: u32) {
        for _ in 0..seconds {
            self.g.step(HZ);
            let news: Vec<_> = self
                .g
                .log
                .iter()
                .filter(|n| n.tick > self.seen)
                .map(|n| n.text.clone())
                .collect();
            self.seen = self.g.tick;
            for n in news {
                self.say(format!("   {n}"));
            }
            for b in self.g.towns[0].buildings.iter().flatten() {
                if b.travel == 0 && b.kind != Kind::Castle && b.built() {
                    let key = format!("{:?}@{:?}", b.kind, b.at);
                    *self.cut.entry(key).or_default() += 1;
                }
            }
            let f = self.realm().feuds.clone();
            let marching = f.current.as_ref().filter(|f| f.stage == Advance::Marching);
            let t = &self.g.towns[0];
            let walls = t.walls.len() as u32;
            let scars = t.walls.iter().map(|w| w.max_hp() - w.hp).sum::<u32>();
            if let Some(f) = marching {
                let foes = self.g.squads.iter().filter(|u| f.attackers.contains(&u.id));
                let foes = foes.map(|u| u.hp).sum::<u32>();
                let (tick, own) = (self.g.tick, self.strength());
                let s = self.storm.get_or_insert([tick, foes, own, walls, 0]);
                s[4] = s[4].max(scars);
            } else if let Some([start, foes, own, before, scars]) = self.storm.take() {
                self.note.push(format!(
                    "[{}s Feind {foes} Eigene {own}>{} Mauern {before}>{walls} Schaden {scars}{}]",
                    (self.g.tick - start) / HZ,
                    self.strength(),
                    if self.g.girded(0) { " Ring" } else { "" }
                ));
            }
            let id = f.letter.as_ref().map_or(0, |l| l.id);
            if id > self.letter {
                self.letter = id;
                let l = f.letter.as_ref().unwrap();
                if l.tone != Tone::Declare {
                    let own = self
                        .g
                        .squads
                        .iter()
                        .filter(|u| u.side == 0 && u.hp > 0)
                        .count();
                    let text = format!(
                        "{:.0}m L{} {:?} {}gg{} Burg{} Glut{}/{}",
                        self.g.tick as f32 / 600.,
                        l.lord,
                        l.tone,
                        self.host,
                        own,
                        self.g.towns[0].castle,
                        self.realm().tide.heat,
                        self.realm().tide.skill
                    );
                    self.note.push(text);
                }
            }
            if let Some(f) = &self.realm().feuds.current {
                self.host = f.host.len();
            }
            self.lead();
            let feud = self.realm().feuds.current.as_ref().map(|f| f.defied);
            if feud == Some(false) {
                let ok = self.act(Deed::Answer {
                    pay: self.pays,
                    plan: None,
                });
                if !ok {
                    self.act(Deed::Answer {
                        pay: false,
                        plan: None,
                    });
                }
            }
        }
    }
    /// A lord who pays attention sends every man to the gate. LAZY=1 looks on.
    fn lead(&mut self) {
        let Some(f) = self.realm().feuds.current.clone() else {
            return;
        };
        let near = f.stage == Advance::Gathered && f.arrives < self.g.tick + 12 * HZ;
        if std::env::var("LAZY").is_ok()
            || !(near || f.stage == Advance::Marching)
            || !(self.g.tick / HZ).is_multiple_of(5)
        {
            return;
        }
        let gate = [-6., -3.8];
        for u in self.g.squads.clone() {
            if u.side != 0 || u.hp < 40 || u.kind.engine() || u.station.is_some() {
                continue;
            }
            if u.target.is_some() || !u.path.is_empty() || u.entrance.is_some() {
                continue;
            }
            let foes = self.g.squads.iter();
            let foe = foes
                .filter(|e| e.hp > 0 && f.attackers.contains(&e.id) && far(e.at, gate) < 11.)
                .min_by(|a, b| far(a.at, u.at).total_cmp(&far(b.at, u.at)))
                .map(|e| (e.at, e.id));
            let (at, target) = match foe {
                Some((at, id)) => (at, Some(Target::Squad { id })),
                None if far(u.at, gate) > 7. => (gate, None),
                None => continue,
            };
            let ids = vec![u.id];
            let _ = self.g.command(0, Command::March { ids, at, target });
        }
    }
    fn afford(&self, price: Goods) -> bool {
        (0..WARES).all(|i| self.g.towns[0].stock[i] >= price[i])
    }
    /// Tries the nearest places first.
    fn build(&mut self, kind: Kind) -> bool {
        if !self.afford(kind.plan_in(true).price) {
            return false;
        }
        if self.tried.iter().any(|t| t.0 == kind && t.1 > self.g.tick) {
            return false;
        }
        let metal = [0, 2, 1][self.count(Kind::Mine).min(2)];
        let mut why = std::collections::BTreeMap::new();
        for i in 0..self.spots.len() {
            let at = self.spots[i];
            if far(at, HOME) < if kind == Kind::Minster { 9. } else { 6.5 } {
                continue;
            }
            let order = Command::Build {
                kind,
                at,
                facing: None,
            };
            let before = (kind == Kind::Mine).then(|| self.g.clone());
            match self.g.command(0, order) {
                Ok(()) => {
                    let b = self.g.towns[0]
                        .buildings
                        .iter()
                        .flatten()
                        .rfind(|b| b.kind == kind && b.at == at);
                    if let Some(old) = before
                        && b.unwrap().vein != Some(metal)
                    {
                        self.g = old;
                        continue;
                    }
                    return true;
                }
                Err(e) => *why.entry(e).or_insert(0) += 1,
            }
        }
        if why.keys().any(|e| e.contains("Wohnhaus")) && kind != Kind::House {
            return self.build(Kind::House);
        }
        self.tried.retain(|t| t.0 != kind);
        self.tried.push((kind, self.g.tick + 60 * HZ));
        self.say(format!("kein Platz für {kind:?} {why:?}"));
        false
    }
    fn must(&mut self, kind: Kind) -> bool {
        for _ in 0..900 {
            if self.build(kind) {
                return true;
            }
            self.wait(1);
        }
        println!("steckt fest: {kind:?} {:?}", self.g.towns[0].stock);
        false
    }
    fn strength(&self) -> u32 {
        self.g
            .squads
            .iter()
            .filter(|u| u.side == 0)
            .map(|u| u.hp)
            .sum()
    }
}

/// The commissions one after another, then a town, a watch and a church.
fn play(eager: usize, seed: u32, calm: bool, pays: bool, years: u32, talk: bool) -> String {
    let mut p = Player::new(seed, calm, pays, talk);
    let guide: Vec<Kind> = {
        let c: serde_json::Value = serde_json::from_str(&catalog(Landscape::March, seed)).unwrap();
        serde_json::from_value(c["march"]["guide"].clone()).unwrap()
    };
    let mut marks = vec![];
    for (n, kind) in guide.iter().enumerate() {
        if *kind == Kind::Church {
            while !p.act(Deed::Appoint { master: 0 }) {
                p.wait(1);
                if p.g.tick > 9600 * 4 {
                    break;
                }
            }
        }
        // Beds before work, as the steward would say.
        while matches!(n, 5 | 8 | 10 | 11)
            && p.count(Kind::House)
                < [2, 3, 4, 5][[5, 8, 10, 11].iter().position(|&i| i == n).unwrap()]
        {
            if !p.must(Kind::House) {
                break;
            }
        }
        if !p.must(*kind) {
            return format!("Land {seed} Ruhe {calm}: hängt bei {kind:?}");
        }
        let mut idle = 0;
        while p.realm().chapter <= n && idle < 1500 {
            p.wait(1);
            idle += 1;
            // A fire may take the one workshop the great work cannot do without.
            if *kind == Kind::Church && idle % 20 == 0 && p.count(Kind::Mason) == 0 {
                p.build(Kind::Mason);
            }
        }
        if idle == 1500 {
            return format!(
                "Land {seed} Ruhe {calm}: {kind:?} nie fertig, {:?}",
                p.g.towns[0].stock
            );
        }
        marks.push(format!("{:.0}", p.g.tick as f32 / 600.));
        p.say(format!(
            "== {kind:?} steht. {:?} {} Leute {} Trupps",
            p.g.towns[0].stock,
            p.g.towns[0].residents,
            p.g.squads.iter().filter(|u| u.side == 0).count()
        ));
    }
    let (mut turn, mut hungry) = (0, 0);
    while p.g.tick < years * 9600 && p.g.winner.is_none() {
        turn += 1;
        let t = &p.g.towns[0];
        let own = p.g.squads.iter().filter(|u| u.side == 0).count();
        let beds = t.homes;
        let jobs = t
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.kind.needs_worker())
            .count() as u32;
        let want = [
            (Kind::House, beds < jobs + own as u32 + 4),
            (Kind::Farm, p.count(Kind::Farm) < 2),
            (
                Kind::Barn,
                p.count(Kind::Barn) < 1 + p.g.tick as usize / 14400,
            ),
            (Kind::Mine, p.count(Kind::Mine) < 3),
            (Kind::Smelter, p.count(Kind::Smelter) < 2 && p.g.tick > 9600),
            (Kind::Quarry, p.count(Kind::Quarry) < 2),
            (Kind::Fisher, p.count(Kind::Fisher) < 1),
            (Kind::Hunter, p.count(Kind::Hunter) < 1),
            (Kind::Armoury, p.count(Kind::Armoury) < 1),
            (Kind::Bakery, p.count(Kind::Bakery) < 2),
            (Kind::Woodcutter, p.count(Kind::Woodcutter) < 2),
            (Kind::Tower, p.count(Kind::Tower) < 2),
            (Kind::Stable, p.count(Kind::Stable) < 1),
            (Kind::Powder, p.count(Kind::Powder) < 1),
            (Kind::Sawmill, p.count(Kind::Sawmill) < 1),
            (Kind::Sheepfold, p.count(Kind::Sheepfold) < 1),
            (Kind::Weaver, p.count(Kind::Weaver) < 1),
            (Kind::Hops, p.count(Kind::Hops) < 1),
            (Kind::Brewery, p.count(Kind::Brewery) < 1),
            (Kind::Tavern, p.count(Kind::Tavern) < 1),
            (Kind::Tannery, p.count(Kind::Tannery) < 1),
            (Kind::Vineyard, p.count(Kind::Vineyard) < 1),
            (Kind::Press, p.count(Kind::Press) < 1),
            (
                Kind::Minster,
                p.count(Kind::Minster) < 1 && p.g.tick > 9600 * 2,
            ),
        ];
        if let Some((kind, _)) = want.into_iter().find(|w| w.1) {
            p.build(kind);
        }
        if p.g.towns[0].buildings[0].as_ref().unwrap().rank < 2 && turn % 6 == 0 {
            p.act(Deed::Raise { site: 0 });
        }
        let t = &p.g.towns[0];
        if turn > 40 && turn % 10 == 0 && t.survey.stakes.is_empty() && !p.g.girded(0) {
            let r = p.g.command(
                0,
                Command::Ring {
                    points: vec![],
                    kind: Fort::Timber,
                },
            );
            p.say(format!("Stadtmauer {r:?}"));
        }
        if p.realm().works.master.is_none() {
            p.act(Deed::Appoint { master: 0 });
        }
        if own < 3 + p.g.tick as usize / 9600 * eager && p.g.towns[0].queue.is_empty() {
            for job in [
                Job::Halberd,
                Job::Crossbow,
                Job::Sword,
                Job::Spear,
                Job::Bow,
            ] {
                if p.g.command(0, Command::Order { job }).is_ok() {
                    break;
                }
            }
        }
        if turn % 8 == 0 {
            let ids: Vec<_> =
                p.g.squads
                    .iter()
                    .filter(|u| u.side == 0 && u.school.is_none())
                    .map(|u| u.id)
                    .collect();
            if let Some(&id) = ids.first() {
                let _ = p.g.command(
                    0,
                    Command::Teach {
                        id,
                        school: School::Wall,
                    },
                );
            }
        }
        // Which privilege does not matter here, only its price.
        for guild in 0..6 {
            let option = (seed as usize + guild) % 2;
            if p.g.towns[0].charters.0[guild].is_none() && p.act(Deed::Bestow { guild, option }) {
                p.say(format!("Zunftbrief {guild}/{option}"));
                p.act(Deed::Entrust { guild, on: true });
            }
        }
        hungry += u32::from(p.g.towns[0].starving());
        p.wait(5);
        if turn % 48 == 0 {
            let line = format!(
                "-- {:?} Leute {} Trupps {} hp {} Burg {} Gunst {}",
                p.g.towns[0].stock,
                p.g.towns[0].residents,
                own,
                p.strength(),
                p.g.towns[0].castle,
                p.realm().favour.value
            );
            p.say(line);
        }
    }
    p.note.push(format!(
        "{:?}",
        p.realm()
            .feuds
            .foes
            .iter()
            .map(|f| (f.met, f.beaten, f.paid, f.sworn))
            .collect::<Vec<_>>()
    ));
    p.note.push(format!("Abgeschnitten {:?}", p.cut));
    if let Ok(file) = std::env::var("SAVE") {
        std::fs::write(file, p.g.snapshot()).unwrap();
    }
    format!(
        "Land {seed} Ruhe {calm} Eifer {eager}: Hunger {}s Speicher {} Truhe {} Blätter {} am {:?} Briefe {:?} Meister {} · Aufträge {} · Ende {:?} {:.1} min · Fehden {} · Stock {:?} · Burg {} · Trupps {} · Gunst {} · hergestellt {:?} · {}",
        hungry * 5,
        p.g.towns[0].space,
        p.g.towns[0].vault,
        p.realm().linden.opened.iter().filter(|t| **t > 0).count(),
        p.realm()
            .linden
            .opened
            .iter()
            .map(|t| t / 600)
            .collect::<Vec<_>>(),
        p.g.towns[0].charters.0,
        p.g.towns[0]
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.master)
            .count(),
        marks.join(" "),
        p.g.winner,
        p.g.tick as f32 / 600.,
        p.realm().feuds.count,
        p.g.towns[0].stock,
        p.g.towns[0].castle,
        p.g.squads.iter().filter(|u| u.side == 0).count(),
        p.realm().favour.value,
        p.g.towns[0].produced,
        p.note.join(" ")
    )
}
#[test]
#[ignore = "prints the course of one game"]
fn story() {
    let read = |k: &str, or: u32| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(or)
    };
    println!(
        "{}",
        play(
            read("EAGER", 2) as usize,
            read("SEED", 0),
            read("CALM", 0) == 1,
            read("PAY", 0) == 1,
            read("YEARS", 4),
            true
        )
    );
}
#[test]
#[ignore = "prints a table of many games"]
fn table() {
    let mut runs = vec![];
    for calm in [false, true] {
        for eager in [1, 3] {
            runs.extend([0, 101].map(|seed| (eager, seed, calm)));
        }
    }
    std::thread::scope(|s| {
        for r in runs {
            s.spawn(move || println!("{}\n", play(r.0, r.1, r.2, false, 6, false)));
        }
    });
}

#[test]
#[ignore = "prints the ore near the keep"]
fn ore() {
    for seed in [0, 101, 102, 103, 104, 105] {
        let c: serde_json::Value = serde_json::from_str(&catalog(Landscape::March, seed)).unwrap();
        let veins: Vec<_> = c["ground"]["veins"]
            .as_array()
            .unwrap()
            .iter()
            .take(7)
            .map(|v| {
                let at = [
                    v["at"][0].as_f64().unwrap() as f32,
                    v["at"][1].as_f64().unwrap() as f32,
                ];
                format!("{} {:.0}m {:.0?}", v["metal"], far(at, HOME), at)
            })
            .collect();
        println!("{seed}: {veins:?}");
    }
}
