//! An alternative win condition that rewards movement and splitting the army.
//! Occupation is continuous. A contested banner scores for neither side.
use crate::{Game, HZ, Job, Mode, terrain::*};
use serde::{Deserialize, Serialize};

pub const CLAIM_TICKS: u32 = 8 * HZ;
pub const HOLD_TICKS: u32 = 120 * HZ;
pub const POST_RADIUS: f32 = 3.8;
pub const POSTS: [Point; 3] = [[16., -27.], [16., 2.5], [16., 32.]];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Post {
    pub owner: Option<usize>,
    pub claimant: Option<usize>,
    pub progress: u32,
    pub contested: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Banners {
    pub posts: [Post; 3],
    pub held: [u32; 2],
}

impl Banners {
    pub(crate) fn valid(&self) -> bool {
        self.held.iter().all(|&v| v <= HOLD_TICKS)
            && self.posts.iter().all(|p| {
                p.owner.is_none_or(|s| s <= 1)
                    && p.claimant.is_none_or(|s| s <= 1)
                    && p.progress < CLAIM_TICKS
            })
    }
}

impl Game {
    pub fn with_banners(mut self) -> Self {
        if self.mode.two_towns() {
            self.banners = Some(Banners::default());
        }
        self
    }

    pub(crate) fn banner_step(&mut self) {
        let Some(banners) = &mut self.banners else {
            return;
        };
        if self.tick <= self.truce {
            return;
        }
        let mut count = [0; 2];
        let mut captures = vec![];
        for (i, p) in banners.posts.iter_mut().enumerate() {
            let mut here = [false; 2];
            for u in &self.squads {
                if u.hp > 0
                    && u.entrance.is_none()
                    && u.kind != Job::Ram
                    && distance(u.at, POSTS[i]) <= POST_RADIUS
                {
                    here[u.side] = true;
                }
            }
            p.contested = here == [true, true];
            let alone = match here {
                [true, false] => Some(0),
                [false, true] => Some(1),
                _ => None,
            };
            if !p.contested {
                if let Some(side) = alone.filter(|s| Some(*s) != p.owner) {
                    if p.claimant != Some(side) {
                        p.claimant = Some(side);
                        p.progress = 0;
                    }
                    p.progress += 1;
                    if p.progress >= CLAIM_TICKS {
                        p.progress = 0;
                        p.claimant = None;
                        p.owner = Some(side);
                        captures.push((i, side));
                    }
                } else {
                    p.progress = 0;
                    p.claimant = None;
                }
                // Cutting a route stops the enemy's clock immediately. The
                // new side must complete its capture before it starts scoring.
                if let Some(owner) = p.owner
                    && p.claimant.is_none()
                {
                    count[owner] += 1;
                }
            }
        }
        let winner = count.iter().position(|&n| n >= 2).and_then(|side| {
            banners.held[side] += 1;
            (banners.held[side] >= HOLD_TICKS).then_some(side)
        });
        for (i, side) in captures {
            let name = ["Nordbanner", "Talbanner", "Südbanner"][i];
            let faction = if side == 0 { "Blau" } else { "Rot" };
            self.note(2, format!("{faction} hat das {name} erobert."), "ready");
        }
        if let Some(side) = winner {
            self.end(side, "banners");
        }
    }

    /// The banner grounds stay neutral. A chain of walls on the border
    /// should not be able to enclose a flag before the truce expires.
    pub(crate) fn check_post(&self, at: Point, radius: f32) -> Result<(), String> {
        if self.banners.is_some()
            && POSTS
                .iter()
                .any(|&p| distance(p, at) < radius + POST_RADIUS)
        {
            return Err("Haltet den Platz um das Banner frei.".into());
        }
        Ok(())
    }
}

impl Mode {
    pub(crate) fn two_towns(self) -> bool {
        matches!(self, Mode::Duel | Mode::Skirmish)
    }
}
