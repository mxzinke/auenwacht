//! A continuing board of requests. A dispatched load really travels across
//! the map. A patrol must remain on site. A guarded wagon waits for its
//! escort, including after a player redirects the escort elsewhere.
use super::*;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Errand {
    Beams,
    Bread,
    Salt,
    Grain,
    Stone,
    Bells,
    Smith,
    Charity,
    Wool,
    Watch,
    Escort,
    Blades,
}
use Errand::*;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Petition {
    pub id: u32,
    pub place: usize,
    pub task: Errand,
    pub price: Goods,
    pub reward: Goods,
    pub fame: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Wagon {
    pub quest: Petition,
    pub at: Point,
    pub road: Vec<Point>,
    pub guard: Option<u32>,
    pub left: u32,
    pub duration: u32,
    pub wait: Option<Delay>,
    pub redraw: bool,
    pub ambush: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Delay {
    Guard,
    Danger,
    Road,
}
impl Errand {
    fn issue(self, id: u32, place: usize, level: u32) -> Petition {
        let (price, reward, fame) = match self {
            Beams => ([4, 0, 0, 0, 0, 0, 0], [0, 2, 0, 0, 3, 0, 3], 2),
            Bread => ([0, 0, 0, 0, 4, 0, 0], [4, 0, 0, 0, 0, 1, 4], 2),
            Grain => ([0, 0, 6, 0, 0, 0, 0], [0, 5, 0, 0, 0, 0, 4], 2),
            Stone => ([0, 6, 0, 0, 0, 0, 0], [4, 0, 0, 0, 2, 0, 4], 2),
            Bells => ([3, 0, 0, 0, 0, 3, 0], [0, 4, 0, 0, 4, 0, 6], 4),
            Smith => ([0, 0, 0, 0, 0, 4, 0], [8, 5, 0, 0, 0, 0, 8], 3),
            Blades => ([4, 0, 0, 0, 0, 3, 1], [0, 5, 0, 0, 5, 1, 8], 4),
            Charity => ([0, 0, 0, 2, 3, 0, 0], [2, 1, 0, 0, 0, 2, 4], 3),
            Salt => ([0, 0, 0, 0, 0, 0, 4], [0, 0, 6, 0, 5, 3, 0], 3),
            Wool => ([3, 2, 0, 0, 0, 0, 1], [0, 0, 0, 0, 6, 0, 4], 3),
            Watch => (EMPTY, [3, 2, 0, 0, 2, 1, 2], 2),
            Escort => ([2, 0, 0, 0, 1, 0, 0], [0, 4, 0, 0, 4, 2, 7], 4),
        };
        let mut price = price;
        let mut reward = reward;
        let extra = level.min(4);
        for n in &mut price {
            if *n >= 3 {
                *n += extra;
            }
        }
        reward[COINS] += extra;
        Petition {
            id,
            place,
            task: self,
            price,
            reward,
            fame,
        }
    }
}
impl Petition {
    fn valid(&self) -> bool {
        self.place < PLACES.len()
            && self.price.iter().chain(&self.reward).all(|n| *n <= LIMIT)
            && self.fame <= 8
    }
}
fn duration(path: &[Point]) -> u32 {
    (path.windows(2).map(|e| distance(e[0], e[1])).sum::<f32>() / 0.115)
        .ceil()
        .max(1.) as u32
}
impl Realm {
    pub(super) fn valid_missions(&self, g: &Ground) -> bool {
        self.petitions.len() <= 5
            && self.wagons.len() <= 3
            && self.petitions.iter().all(Petition::valid)
            && self.wagons.iter().all(|w| {
                w.quest.valid()
                    && g.index(w.at).is_some()
                    && w.road.len() <= g.cm.len()
                    && w.road.iter().all(|p| g.index(*p).is_some())
                    && w.left <= w.duration
                    && w.guard.is_none_or(|id| id < 1_000_000_000)
            })
    }
    fn post_requests(&mut self, game: &Game) {
        let candidates: Vec<_> = self
            .visits
            .iter()
            .enumerate()
            .filter(|(i, v)| v.known && (!matches!(PLACES[*i].kind, Ruin | Camp) || v.claimed))
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let first = self.serial == 0;
        let mut seed = self.serial;
        let mut mix = |n: usize| -> usize {
            seed = seed.wrapping_add(1);
            let mut k = seed.wrapping_mul(0x9e3779b9);
            k = (k ^ (k >> 16)).wrapping_mul(0x7feb352d);
            (k ^ (k >> 15)) as usize % n
        };
        let count = (candidates.len() + 2).min(5);
        for _ in 0..28 {
            if self.petitions.len() >= count {
                break;
            }
            let i = candidates[mix(candidates.len())];
            let mut options = vec![Beams, Watch, Escort, Stone, Wool];
            match PLACES[i].kind {
                Port => options.extend([Salt, Salt, Escort]),
                Abbey => options.extend([Charity, Bells, Beams]),
                Camp | Ruin => options.extend([Blades, Smith, Watch]),
                Quarry => options.extend([Bread, Beams, Escort]),
                Shrine => options.extend([Watch, Charity, Stone]),
                Hamlet => options.extend([Wool, Bread, Grain]),
            }
            if self.chapter >= 6 {
                options.extend([Grain, Bread, Charity, Smith]);
            }
            if self.chapter >= 8 {
                options.extend([Blades, Bells]);
            }
            let task = if first {
                [Beams, Watch, Escort][self.petitions.len().min(2)]
            } else {
                options[mix(options.len())]
            };
            if self
                .petitions
                .iter()
                .chain(self.wagons.iter().map(|w| &w.quest))
                .any(|q| q.place == i && q.task == task)
            {
                continue;
            }
            // A new farmstead always gets at least one request that doesn't
            // depend on mining or milling.
            if self.chapter < 4 && matches!(task, Smith | Blades | Grain | Bells | Charity) {
                continue;
            }
            self.serial += 1;
            self.petitions
                .push(task.issue(self.serial, i, self.quests / 8));
        }
        self.offers_after = game.tick + 10 * HZ;
    }
    pub(super) fn accept(&mut self, game: &mut Game, id: u32) -> Result<(), String> {
        if self.wagons.len() >= 3 {
            return Err("Erfüllt zuerst eine der drei laufenden Bitten.".into());
        }
        let k = self
            .petitions
            .iter()
            .position(|q| q.id == id)
            .ok_or("Dieses Gesuch wurde schon verlesen.")?;
        let q = &self.petitions[k];
        let place = PLACES[q.place];
        let (at, mut road, ticks) = if q.task == Watch {
            (place.door(), vec![], 25 * HZ)
        } else {
            let g = ground(game.land);
            let grid = Grid::new(g, &game.towns, 0, Travel::Supply);
            let road = town::from_depot(&grid, &game.towns[0], 0, g, place.door())
                .ok_or("Der Weg ist versperrt. Öffnet eine Zufahrt.")?;
            (road[0], road.clone(), duration(&road))
        };
        if !road.is_empty() {
            road.remove(0);
        }
        game.towns[0].pay(q.price)?;
        let quest = self.petitions.remove(k);
        let waits = matches!(quest.task, Watch | Escort);
        let name = place_name(&game.towns[0], quest.place);
        let message = match quest.task {
            Watch => format!("{name} · Haltet 25 Sekunden Wache."),
            Escort => format!("{name} · Bestimmt einen Trupp als Geleit."),
            _ => format!("Der Wagen nach {name} fährt ab."),
        };
        self.wagons.push(Wagon {
            quest,
            at,
            road,
            guard: None,
            left: ticks,
            duration: ticks,
            wait: waits.then_some(Delay::Guard),
            redraw: false,
            ambush: false,
        });
        self.offers_after = game.tick + 8 * HZ;
        game.note(0, message, "trade");
        Ok(())
    }
    pub(super) fn escort(&mut self, game: &mut Game, id: u32, squad: u32) -> Result<(), String> {
        let i = self
            .wagons
            .iter()
            .position(|w| w.quest.id == id)
            .ok_or("Die Reise ist bereits zu Ende.")?;
        let at = self.wagons[i].at;
        if !game
            .squads
            .iter()
            .any(|u| u.side == 0 && u.id == squad && u.kind != Job::Ram && u.hp > 0)
        {
            return Err("Diese Aufgabe erfordert kampfbereite Wachen.".into());
        }
        game.march(0, &[squad], at, None)?;
        for w in &mut self.wagons {
            if w.guard == Some(squad) {
                w.guard = None;
            }
        }
        self.wagons[i].guard = Some(squad);
        game.note(0, "Die Wache hat den Auftrag erhalten.", "click");
        Ok(())
    }
    pub(super) fn decline(&mut self, game: &mut Game, id: u32) -> Result<(), String> {
        let j = self
            .petitions
            .iter()
            .position(|q| q.id == id)
            .ok_or("Die Bitte wurde zurückgezogen.")?;
        self.petitions.remove(j);
        self.offers_after = game.tick + 5 * HZ;
        game.note(
            0,
            "Der Schreiber legt die nächste Bitte in Kürze vor.",
            "click",
        );
        Ok(())
    }
    pub(super) fn recall(&mut self, game: &mut Game, id: u32) -> Result<(), String> {
        let j = self
            .wagons
            .iter()
            .position(|w| w.quest.id == id)
            .ok_or("Die Reise ist bereits zu Ende.")?;
        let w = self.wagons.remove(j);
        credit(&mut game.towns[0].stock, w.quest.price.map(|n| n / 2));
        game.note(
            0,
            "Die Wache ist entbunden. Von der Fracht bleibt die Hälfte.",
            "trade",
        );
        Ok(())
    }
    fn finish(&mut self, game: &mut Game, q: Petition) {
        let place = PLACES[q.place];
        self.quests += 1;
        self.renown += q.fame;
        self.visits[q.place].done += 1;
        self.visits[q.place].burnt = 0;
        let h = &mut self.houses[place.house];
        h.trust += if q.task == Escort { 2 } else { 1 };
        h.missions += 1;
        credit(&mut game.towns[0].stock, q.reward);
        if self.parish.working(2, game) {
            credit(&mut game.towns[0].stock, [0, 0, 0, 0, 0, 0, 2]);
        }
        self.record(
            game,
            format!(
                "{} · Bitte erfüllt. Euer Ansehen steigt um {}. Das Haus dankt Euch.",
                place_name(&game.towns[0], q.place),
                q.fame
            ),
            Some(q.place),
            "trade",
        );
    }
    pub(super) fn petition_step(&mut self, game: &mut Game) {
        if game.tick >= self.offers_after && game.tick.is_multiple_of(HZ) {
            self.post_requests(game);
        }
        let wagons = std::mem::take(&mut self.wagons);
        for mut w in wagons {
            if w.redraw && w.quest.task != Watch
                || w.wait == Some(Delay::Road) && game.tick.is_multiple_of(3 * HZ)
            {
                w.redraw = false;
                let g = ground(game.land);
                if let Some(mut new) = Grid::new(g, &game.towns, 0, Travel::Supply)
                    .route(w.at, PLACES[w.quest.place].door())
                {
                    w.left = duration(&new);
                    w.duration = w.duration.max(w.left);
                    new.remove(0);
                    w.road = new;
                    w.wait = None;
                } else {
                    w.wait = Some(Delay::Road);
                }
            }
            if w.wait == Some(Delay::Road) {
                self.wagons.push(w);
                continue;
            }
            let danger = game
                .squads
                .iter()
                .any(|u| u.hp > 0 && u.side == 1 && distance(u.at, w.at) < 7.);
            let close = if w.quest.task == Watch {
                Self::here(game, w.quest.place)
            } else {
                game.squads.iter().any(|u| {
                    u.side == 0
                        && u.entrance.is_none()
                        && u.hp > 0
                        && u.kind != Job::Ram
                        && distance(u.at, w.at) < 7.
                })
            };
            if let Some(id) = w.guard
                && game.tick.is_multiple_of(HZ)
                && let Some(u) = game
                    .squads
                    .iter()
                    .find(|u| u.side == 0 && u.id == id && u.hp > 0)
                && distance(u.at, w.at) > 2.6
                && u.target.is_none()
                && u.post.is_none()
                && (u.path.is_empty() || u.path.last().is_some_and(|&p| distance(p, w.at) > 4.))
            {
                let _ = game.march(0, &[id], w.at, None);
            }
            w.wait = if danger {
                Some(Delay::Danger)
            } else if matches!(w.quest.task, Watch | Escort) && !close {
                Some(Delay::Guard)
            } else {
                None
            };
            if w.wait.is_none() {
                w.left = w.left.saturating_sub(1);
                if let Some(&next) = w.road.first() {
                    let d = distance(w.at, next);
                    if d <= 0.115 {
                        w.at = next;
                        w.road.remove(0);
                    } else {
                        w.at = lerp(w.at, next, 0.115 / d);
                    }
                }
                if !w.ambush && w.quest.task == Escort && w.left <= w.duration / 2 {
                    w.ambush = true;
                    self.ambush(game, w.at);
                }
                if w.road.is_empty() && w.left == 0 {
                    self.finish(game, w.quest);
                    continue;
                }
            }
            self.wagons.push(w);
        }
    }
}
