//! Nobody chooses how hard the valley is. It watches how its lord copes and
//! breathes on its own: lean seasons follow easy ones, good fortune draws
//! envy, and whoever has just lost his gate is left alone for a while.
//! Every number that depends on it is asked for here.
use super::*;

/// One breath of the valley, from quiet to quiet.
const BREATH: u32 = YEAR + YEAR / 2;
const SWELL: i32 = 16;
/// A grave loss is remembered for half a year, a little less every day.
const MOURNING: u32 = YEAR / 2;
const PITY: i32 = 26;
const FULL: i32 = 120;

/// What the valley takes note of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Turn {
    /// A host beaten at the gate, and how many of ten companies fell for it.
    Repelled(u32),
    /// A lord broke the gate.
    Broken,
    /// Paid to go away.
    Ransomed,
    Rescued,
    Plundered,
    /// Robbers in the keep.
    Sacked,
    Foiled,
    Robbed,
    Burnt,
    /// A family left the table for good.
    Deserted,
    /// A season has passed.
    Quiet,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tide {
    /// How well the lord copes, 0 to 100. Only events move it.
    pub skill: i32,
    /// Feuds won in a row.
    pub streak: u32,
    /// Tick of the last grave loss.
    pub loss: Option<u32>,
    /// What the rules go by just now, 0 to 120.
    pub heat: i32,
}
impl Default for Tide {
    fn default() -> Self {
        Self {
            skill: 42,
            streak: 0,
            loss: None,
            heat: 28,
        }
    }
}

impl Tide {
    pub(super) fn valid(&self, tick: u32) -> bool {
        (0..=100).contains(&self.skill)
            && (0..=FULL).contains(&self.heat)
            && self.streak < 1_000
            && self.loss.is_none_or(|t| t <= tick)
    }
    /// An older chronicle still names one of three severities. The gentle
    /// one has become the quiet march and is dealt with by the caller.
    pub(crate) fn from_trial(trial: u64) -> Self {
        Self {
            skill: if trial >= 2 { 72 } else { 45 },
            ..Self::default()
        }
    }
    /// The three given numbers belong to a quiet, a usual and a hard time.
    /// In between, and a little beyond, the way is straight.
    pub(super) fn of(&self, table: [u32; 3]) -> u32 {
        let [low, mid, high] = table.map(|n| n as i32);
        let n = if self.heat <= 50 {
            low * 50 + (mid - low) * self.heat
        } else {
            mid * 50 + (high - mid) * (self.heat - 50)
        };
        (n.max(0) as u32 + 25) / 50
    }
    /// A quiet march teaches nothing about war.
    pub(super) fn afresh(&mut self) {
        self.streak = 0;
        self.skill = self.skill.min(Self::default().skill);
    }
    pub(super) fn hard(&self, from: i32) -> bool {
        self.heat >= from
    }
    pub(super) fn note(&mut self, tick: u32, turn: Turn) {
        let step = match turn {
            Turn::Repelled(fallen) => {
                self.streak += 1;
                match fallen {
                    0 => 8,
                    1..=3 => 5,
                    4..=6 => 0,
                    _ => -6,
                }
            }
            Turn::Broken | Turn::Sacked => {
                self.streak = 0;
                self.loss = Some(tick);
                if turn == Turn::Broken { -15 } else { -10 }
            }
            Turn::Ransomed => {
                self.streak = 0;
                -3
            }
            Turn::Rescued | Turn::Foiled => 1,
            Turn::Plundered | Turn::Robbed => -2,
            Turn::Burnt | Turn::Deserted => -4,
            // What happened long ago counts for less and less.
            Turn::Quiet => 2 * (50 - self.skill).signum(),
        };
        self.skill = (self.skill + step).clamp(0, 100);
    }
    /// Once a second.
    pub(super) fn turn(&mut self, tick: u32, calm: bool) {
        if tick.is_multiple_of(YEAR / 4) {
            self.note(tick, Turn::Quiet);
        }
        if calm {
            self.heat = 0;
            return;
        }
        let at = (tick % BREATH) as i32;
        let half = (BREATH / 2) as i32;
        let swell = if at < half { at } else { 2 * half - at } * 2 * SWELL / half - SWELL;
        let pity = self.loss.map_or(0, |t| {
            PITY * MOURNING.saturating_sub(tick - t) as i32 / MOURNING as i32
        });
        let envy = 3 * self.streak.min(6) as i32;
        // The first year teaches. It does not punish.
        let most = if tick < YEAR { 50 } else { FULL };
        self.heat = (self.skill + swell + envy - pity).clamp(0, most);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(heat: i32) -> Tide {
        Tide {
            heat,
            ..Tide::default()
        }
    }
    #[test]
    fn numbers_between_the_three_marks_follow_a_straight_line() {
        let table = [430, 310, 220];
        assert_eq!([0, 50, 100].map(|h| at(h).of(table)), table);
        assert_eq!(at(25).of(table), 370);
        assert_eq!(at(120).of(table), 184);
        assert_eq!(at(120).of([90, 45, 0]), 0);
    }
    #[test]
    fn success_draws_envy_and_a_lost_gate_buys_time() {
        let mut t = Tide::default();
        let noon = 3 * BREATH + BREATH / 4;
        t.turn(noon, false);
        let before = t.heat;
        for _ in 0..4 {
            t.note(noon, Turn::Repelled(0));
        }
        t.turn(noon, false);
        let proud = t.heat;
        assert!(proud > before + 34);
        t.note(noon, Turn::Broken);
        t.turn(noon, false);
        assert!(t.heat < proud - 35);
        let low = t.heat;
        t.turn(noon + MOURNING, false);
        assert!(t.heat > low + 15);
    }
    #[test]
    fn it_breathes_without_any_event_and_rests_in_a_quiet_march() {
        let mut t = Tide::default();
        let heats: Vec<_> = (0..12)
            .map(|k| {
                t.turn(2 * YEAR + k * BREATH / 12 + 1, false);
                t.heat
            })
            .collect();
        let (low, high) = (heats.iter().min().unwrap(), heats.iter().max().unwrap());
        assert!(high - low > 20);
        t.turn(2 * YEAR, true);
        assert_eq!(t.heat, 0);
    }
}
