//! A local opponent for practising the LAN banner rules. Its only inputs are
//! visible game state and the simulation clock. Every order costs the same
//! resources, housing, travel and construction time as it would for a human.
use crate::{
    terrain::{distance, mirror},
    *,
};

impl Game {
    pub(crate) fn captain(&mut self) {
        if self.tick.is_multiple_of(9 * HZ) {
            self.expand();
        }
        if self.tick < self.truce {
            return;
        }
        let Some(b) = &self.banners else { return };
        let alarm = self
            .squads
            .iter()
            .filter(|u| u.side == 0 && u.hp > 0 && distance(u.at, castle(1)) < 11.)
            .min_by_key(|u| (distance(u.at, castle(1)) * 100.) as u32)
            .map(|u| u.id);
        // Keep a pair on the central crossing. The other patrol starts in the
        // south. Reinforcements go to the most exposed flank.
        let mut pressure = [0i32; 3];
        for (i, p) in b.posts.iter().enumerate() {
            pressure[i] = if p.owner == Some(1) { 0 } else { 2 };
            if p.contested || p.claimant == Some(0) {
                pressure[i] += 3;
            }
            for u in self
                .squads
                .iter()
                .filter(|u| u.hp > 0 && distance(u.at, POSTS[i]) < 9.)
            {
                pressure[i] += if u.side == 0 { 1 } else { -1 };
            }
        }
        let mut orders = vec![];
        for (i, u) in self.squads.iter().filter(|u| u.side == 1).enumerate() {
            if u.hp == 0 || u.target.is_some() {
                continue;
            }
            if let Some(id) = alarm
                && (i == 1 || i >= 4)
            {
                orders.push(Command::March {
                    ids: vec![u.id],
                    at: gate(1),
                    target: Some(Target::Squad { id }),
                });
                continue;
            }
            if !u.path.is_empty() || u.post.is_some() {
                continue;
            }
            let zone = match i {
                0 | 2 => 1,
                1 | 3 => 2,
                4 => 0,
                _ => (0..3).max_by_key(|&n| pressure[n]).unwrap(),
            };
            let at = POSTS[zone];
            if distance(u.at, at) <= POST_RADIUS - 0.3 {
                continue;
            }
            let mut dest = at;
            if u.kind == Job::Bow {
                dest[0] += 2.;
            }
            if u.kind == Job::Spear && u.formation == Formation::Line {
                orders.push(Command::Form {
                    ids: vec![u.id],
                    formation: Formation::Shield,
                });
            }
            orders.push(Command::March {
                ids: vec![u.id],
                at: dest,
                target: None,
            });
            pressure[zone] -= 2;
        }
        for order in orders {
            let _ = self.command(1, order);
        }
    }

    fn expand(&mut self) {
        use Kind::*;
        let t = &self.towns[1];
        let count = |kind| {
            t.buildings
                .iter()
                .flatten()
                .filter(|b| b.kind == kind)
                .count()
        };
        let army = self.army(1).0;
        let tasks = t.queue.iter().filter(|t| t.job.recruit()).count();
        let next = if count(Smithy) == 0 {
            Some((Smithy, [4.5, 6.]))
        } else if count(Mine) == 0 {
            Some((Mine, [4., -10.]))
        } else if t.homes < t.residents + 3
            && count(House) < 8
            && !t
                .buildings
                .iter()
                .flatten()
                .any(|b| b.kind == House && !b.built())
        {
            Some((House, [-6.5, 9.]))
        } else if count(Bakery) < 2 && self.tick >= 95 * HZ {
            Some((Bakery, [-1., 8.]))
        } else if count(Tower) == 0 && self.tick >= 150 * HZ {
            Some((Tower, [5., -6.]))
        } else {
            None
        };
        if let Some((kind, center)) = next
            && t.stock[WOOD] >= kind.plan().price[WOOD]
            && t.stock[STONE] >= kind.plan().price[STONE]
            && (kind == House || t.homes > t.residents)
        {
            self.find_site(kind, center);
            return;
        }
        if !t.queue.is_empty() {
            return;
        }
        let job = if t.under_fire == 0 && t.castle + 75 <= t.max_hp() {
            Job::Repair
        } else if t.homes >= t.residents + 3 && army + tasks < 6 {
            if army == 3 || army == 5 {
                Job::Bow
            } else {
                Job::Spear
            }
        } else if self.army(1).1 < army {
            Job::Shield
        } else if !t.infirmary {
            Job::Infirmary
        } else if self.army(1).2 < army {
            Job::Mail
        } else if !t.keep {
            Job::Keep
        } else {
            return;
        };
        if t.stock[COINS] < job.order().price[COINS] && t.stock[STONE] > 8 {
            let _ = self.command(1, Command::Trade { deal: 1 });
        } else if t.stock[BREAD] < 3 && t.stock[COINS] >= 3 {
            let _ = self.command(1, Command::Trade { deal: 6 });
        } else {
            let _ = self.command(1, Command::Order { job });
        }
    }

    fn find_site(&mut self, kind: Kind, center: Point) {
        for ring in 0i32..=8 {
            for dx in -ring..=ring {
                for dz in -ring..=ring {
                    if dx.abs().max(dz.abs()) != ring {
                        continue;
                    }
                    let at = mirror([center[0] + dx as f32, center[1] + dz as f32], 1);
                    if self
                        .command(
                            1,
                            Command::Build {
                                kind,
                                at,
                                facing: None,
                            },
                        )
                        .is_ok()
                    {
                        return;
                    }
                }
            }
        }
    }
}
