//! Rough sea: the hard way through a harbor. Every evening a lease falls due, one age
//! group saves its money while another spends freely, and nobody foretells the takings.
//! What a harbor gives in return are storm stars for the wardrobe.

use crate::{
    adventure::unit,
    campaign::{Chapter, harbor_stage},
    model::{Age, Building, Phase, Price, Town, Visit},
};

/// How the purses of the guests sit today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mood {
    pub thrifty: Age,
    pub generous: Age,
}

impl Mood {
    pub fn label(self) -> String {
        format!(
            "{} sparen · {} zahlen gern mehr",
            self.thrifty.group(),
            self.generous.group()
        )
    }
}

/// What the rough sea changes, for the welcome and the campaign map.
pub const RULES: &str = "Weniger Startgeld, und jeden Abend ist Pacht fällig, die mit den Tagen steigt. Täglich spart eine andere Altersgruppe, und niemand sagt voraus, was ein Preis einbringt.";

/// All that was put into a building.
fn worth(building: Building) -> u32 {
    building.kind.cost()
        + (1..building.level)
            .map(|level| Building { level, ..building }.upgrade_cost())
            .sum::<u32>()
}

/// The share of its worth that a building costs every evening, in percent.
const GROUND: u32 = 10;

/// Takings up to here are never touched, so a poor harbor can still get on its feet.
pub const FREE: u32 = 50;

/// By how many percent the share rises every day, by how many altogether, and where it
/// stops. Much more, and slow harbors never get out of debt.
const TIDE: u32 = 4;
const RISE: u32 = 16;
const FLOOD: u32 = 80;

impl Town {
    /// A harbor on rough sea starts with a lighter purse.
    pub fn rough(chapter: usize, rule: &Chapter) -> Self {
        let mut town = Self::new(chapter, rule);
        town.rough = true;
        town.coins = rule.coins * 3 / 4;
        town
    }

    /// The lease of tonight. The first evening is free.
    pub fn lease(&self) -> u32 {
        self.lease_parts()
            .map_or(0, |(ground, share)| ground + share)
    }

    /// Something for every building, and a share of what came in yesterday above
    /// [`FREE`], so the lease grows with the harbor.
    pub fn lease_parts(&self) -> Option<(u32, u32)> {
        let yesterday = self.last_day.as_ref().filter(|_| self.rough)?;
        // After closing time the last day is today; its lease is already paid.
        if matches!(self.phase, Phase::Report(_)) {
            return None;
        }
        let ground = self
            .lots
            .iter()
            .flatten()
            .map(|&b| Self::ground_rent(b))
            .sum();
        let above = yesterday.income.saturating_sub(FREE);
        Some((ground, above * self.share() / 100))
    }

    /// The share of yesterday's takings, in percent. Later harbors ask for more, and so
    /// does every day from the fourth to the seventh.
    pub fn share(&self) -> u32 {
        let start = 40 + harbor_stage(self.chapter) as u32 * 5 / 4;
        let rise = (self.day.saturating_sub(3) * TIDE).min(RISE);
        (start + rise).min(FLOOD)
    }

    /// The part of the lease that comes with a building.
    pub fn ground_rent(building: Building) -> u32 {
        (worth(building) * GROUND).div_ceil(100)
    }

    /// The lease with what is still open from earlier evenings.
    pub fn due(&self) -> u32 {
        self.lease() + self.owed
    }

    /// Whether what is in the purse now covers tonight's lease, even after a lost wager.
    pub fn covers_lease(&self) -> bool {
        let stake = if self.betting() {
            self.wager_stake()
        } else {
            0
        };
        !self.rough || self.purse() >= self.due() + stake
    }

    /// Pays the lease as far as the purse allows and returns what was paid.
    pub(crate) fn pay_lease(&mut self, lease: u32) -> u32 {
        let due = lease + self.owed;
        let paid = due.min(self.coins);
        self.coins -= paid;
        self.owed = due - paid;
        paid
    }

    /// Nili gives up the rough sea; the harbor goes on as an ordinary one.
    pub fn calm(&mut self) -> bool {
        let was = self.rough;
        self.rough = false;
        self.owed = 0;
        was
    }

    pub fn mood(&self) -> Option<Mood> {
        if !self.rough {
            return None;
        }
        let ages: Vec<_> = Age::ALL
            .into_iter()
            .filter(|age| age.available(self.chapter))
            .collect();
        let n = ages.len();
        if n < 2 {
            return None;
        }
        // The day moves on by one group, so nobody saves two days in a row.
        let start = (unit(self.chapter as u32 * 61 + 5) * n as f32) as usize;
        let thrifty = start + self.day as usize;
        let step = 1 + (unit(self.chapter as u32 * 61 + self.day * 17) * (n - 1) as f32) as usize;
        Some(Mood {
            thrifty: ages[thrifty % n],
            generous: ages[(thrifty + step.min(n - 1)) % n],
        })
    }

    /// Guests bring the purse of their age group.
    pub(crate) fn fill_purses(&self, visits: &mut [Visit]) {
        let Some(mood) = self.mood() else {
            return;
        };
        for (index, visit) in visits.iter_mut().enumerate() {
            let age = visit.age(index);
            if age == mood.thrifty {
                visit.budget = Price::Fair;
            } else if age == mood.generous {
                visit.budget = Price::Fine;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{campaign::CHAPTERS, model::Tally};

    #[test]
    fn the_lease_is_free_at_first_and_unpaid_rest_waits_and_stops_building() {
        let chapter = &CHAPTERS[9];
        let mut town = Town::rough(9, chapter);
        assert!(town.coins < Town::new(9, chapter).coins);
        assert_eq!(town.lease(), 0, "the first evening is free");
        town.day = 2;
        let yesterday = |income| {
            Some(Tally {
                income,
                ..Tally::default()
            })
        };
        town.last_day = yesterday(0);
        let ground = town.lease();
        assert!(ground > 0);
        town.last_day = yesterday(100);
        let lease = town.lease();
        assert!(lease > ground + 10, "good days raise the lease");
        town.coins = lease - 1;
        assert!(!town.covers_lease());
        assert_eq!(town.pay_lease(lease), lease - 1);
        assert_eq!((town.coins, town.owed), (0, 1));
        // Nothing can be built until the rest is paid.
        town.coins = 900;
        let (free, kind) = (
            chapter
                .layout
                .lots()
                .find(|&lot| town.lots[lot].is_none())
                .unwrap(),
            chapter.allowed()[0],
        );
        assert!(!town.build(chapter, free, kind));
        assert_eq!(town.pay_lease(lease), lease + 1);
        assert!(town.build(chapter, free, kind));
        assert!(town.lease() > lease, "more houses, more lease");
        // The tide rises from the fourth day on, but not forever.
        let shares: Vec<_> = (3..=12)
            .map(|day| {
                town.day = day;
                town.share()
            })
            .collect();
        assert!(shares[1] > shares[0] && shares[4] > shares[1]);
        assert_eq!(shares[4], *shares.last().unwrap());
        town.owed = 40;
        assert!(town.calm());
        assert_eq!((town.due(), town.mood()), (0, None));
        assert!(Town::new(9, chapter).lease() == 0);
    }

    #[test]
    fn every_day_another_group_saves_and_the_plan_follows() {
        for index in [1, 9, 30, 53, 77, 110] {
            let chapter = &CHAPTERS[index];
            let mut town = Town::rough(index, chapter);
            for day in 1..9 {
                town.day = day;
                let Some(mood) = town.mood() else {
                    assert!(Age::ALL.iter().filter(|a| a.available(index)).count() < 2);
                    continue;
                };
                assert_ne!(mood.thrifty, mood.generous);
                for (n, visit) in town.visit_plan(chapter).iter().enumerate() {
                    if visit.age(n) == mood.thrifty {
                        assert_eq!(visit.budget, Price::Fair);
                    }
                }
                town.day += 1;
                assert_ne!(town.mood().unwrap().thrifty, mood.thrifty);
            }
        }
    }
}
