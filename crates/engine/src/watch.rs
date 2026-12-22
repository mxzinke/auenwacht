//! A company must walk to the entrance before climbing the parapet. The
//! vacant place at its foot is also the starting point of the next sortie.
use crate::{Game, Job, Kind, Target, battle::Squad, terrain::*, town::Town};

fn post(town: &Town, side: usize, site: usize) -> Option<(Point, Point)> {
    let b = town.buildings.get(site)?.as_ref()?;
    match b.kind {
        // The eastern open turret of the home castle, mirrored for red.
        Kind::Castle if town.keep && b.built() && b.rank == 2 => {
            if town.march {
                Some((
                    [b.at[0] + 0.9, b.at[1] + 5.5],
                    [b.at[0] + 4.156, b.at[1] + 1.231],
                ))
            } else {
                Some((gate(side), mirror([-3.344, -9.669], side)))
            }
        }
        Kind::Tower if b.built() && b.hp > 0 => Some((b.at, b.at)),
        _ => None,
    }
}

impl Squad {
    pub(crate) fn descend(&mut self) {
        if let Some(at) = self.entrance.take() {
            self.at = at;
            self.reforming = 12;
            self.cooldown = self.cooldown.max(12);
        }
        self.station = None;
    }
    pub(crate) fn valid_station(&self, town: &Town) -> bool {
        let Some(site) = self.station else {
            return self.entrance.is_none();
        };
        if !matches!(self.kind, Job::Bow | Job::Crossbow) || self.hp == 0 || self.target.is_some() {
            return false;
        }
        let Some((door, roof)) = post(town, self.side, site) else {
            return false;
        };
        if let Some(p) = self.entrance {
            self.path.is_empty() && distance(door, p) <= 1.8 && distance(roof, self.at) < 0.02
        } else {
            self.path.last().is_some_and(|p| distance(door, *p) <= 1.8)
        }
    }
}

/// A manned parapet protects its occupants. An explicit attack against them
/// becomes a siege of the supporting structure, with its own navigation goal.
pub(crate) fn defended(target: Target, side: usize, units: &[Squad]) -> Target {
    if let Target::Squad { id } = target
        && let Some(s) = units
            .iter()
            .find(|s| s.id == id && s.side == side && s.entrance.is_some())
        && let Some(site) = s.station
    {
        if site == 0 {
            Target::Castle
        } else {
            Target::Tower { site }
        }
    } else {
        target
    }
}

impl Game {
    pub(crate) fn station(&mut self, side: usize, id: u32, site: usize) -> Result<(), String> {
        let i = self
            .squads
            .iter()
            .position(|u| {
                u.id == id
                    && u.hp > 0
                    && u.side == side
                    && matches!(u.kind, Job::Bow | Job::Crossbow)
            })
            .ok_or("Hier braucht Ihr Bogenschützen.")?;
        let (door, _) = post(&self.towns[side], side, site)
            .ok_or("Vollendet zuerst den Wehrgang oder einen Wachturm.")?;
        if self
            .squads
            .iter()
            .any(|u| u.side == side && u.station == Some(site))
        {
            return Err("Diese Zinnen sind bereits vergeben.".into());
        }
        let old = self.squads[i].clone();
        self.march(side, &[id], door, None)?;
        let u = &mut self.squads[i];
        if u.path.last().is_none_or(|p| distance(*p, door) > 1.8) {
            *u = old;
            return Err("Kein Weg führt zur Treppe.".into());
        }
        u.station = Some(site);
        self.note(side, "Die Schützen ziehen zur Treppe.", "click");
        Ok(())
    }

    pub(crate) fn withdraw(&mut self, side: usize, id: u32) -> Result<(), String> {
        let u = self
            .squads
            .iter_mut()
            .find(|u| u.side == side && u.id == id && u.station.is_some())
            .ok_or("Dieser Trupp hat hier keine Wacht.")?;
        u.descend();
        u.path.clear();
        u.holding = true;
        self.note(side, "Die Schützen sind wieder im Feld.", "click");
        Ok(())
    }

    pub(crate) fn change_watch(&mut self) {
        let mut notes = Vec::new();
        for u in &mut self.squads {
            let Some(site) = u.station else { continue };
            let town = &self.towns[u.side];
            let Some((door, roof)) = post(town, u.side, site) else {
                let on_wall = u.entrance.is_some();
                u.descend();
                u.path.clear();
                if on_wall {
                    u.hp = 0;
                    u.wounded = if town.infirmary { 320 } else { 620 };
                    notes.push((
                        u.side,
                        "Der Turm ist gefallen. Die Schützen sind verwundet.",
                        "warning",
                    ));
                } else {
                    notes.push((
                        u.side,
                        "Der Turm ist gefallen. Der Trupp hält an.",
                        "warning",
                    ));
                }
                continue;
            };
            if u.hp == 0 {
                u.descend();
            } else if u.entrance.is_none() && u.path.is_empty() {
                if distance(u.at, door) <= 1.8 {
                    u.entrance = Some(u.at);
                    u.at = roof;
                    u.holding = true;
                    u.facing = if u.side == 0 { [1., 0.] } else { [-1., 0.] };
                    u.cooldown = u.cooldown.max(12);
                    notes.push((u.side, "Die Bogenschützen stehen auf den Zinnen.", "ready"));
                } else {
                    u.station = None;
                    notes.push((u.side, "Der Weg zur Treppe ist versperrt.", "warning"));
                }
            }
        }
        for (side, text, cue) in notes {
            self.note(side, text, cue)
        }
    }
}
