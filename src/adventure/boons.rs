//! Thank-yous on an adventure island: every second goal somebody gives Nili something
//! that helps on this island until it is finished.

use serde::{Deserialize, Serialize};

use super::{Good, Island, Level, unit};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Boon {
    Backpack,
    Tools,
    Sandals,
    Bellows,
    Shelves,
    Bundle,
}

/// Goals per thank-you.
const GOALS: usize = 2;
/// Raw goods of each kind in a bundle.
const BUNDLE: u16 = 12;

impl Boon {
    pub const ALL: [Self; 6] = [
        Self::Backpack,
        Self::Tools,
        Self::Sandals,
        Self::Bellows,
        Self::Shelves,
        Self::Bundle,
    ];
    const MOST: usize = 2;

    pub fn name(self) -> &'static str {
        match self {
            Self::Backpack => "Großer Rucksack",
            Self::Tools => "Scharfes Werkzeug",
            Self::Sandals => "Leichte Sandalen",
            Self::Bellows => "Fleißige Werkstatt",
            Self::Shelves => "Neue Regale",
            Self::Bundle => "Volle Körbe",
        }
    }

    pub fn effect(self, level: Level) -> String {
        match self {
            Self::Backpack => "Nili trägt drei Waren mehr auf einmal.".to_owned(),
            Self::Tools => "Sammeln geht ein Fünftel schneller.".to_owned(),
            Self::Sandals => "Nili läuft auf dieser Insel schneller.".to_owned(),
            Self::Bellows => "Alle Werkstätten arbeiten ein Fünftel schneller.".to_owned(),
            Self::Shelves => "Das Rathaus lagert 30 Waren mehr.".to_owned(),
            Self::Bundle => format!(
                "Sofort je {BUNDLE} {} und {} ins Lager.",
                Good::Wood.name(level.region),
                Good::Stone.name(level.region)
            ),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Backpack => "wear_satchel",
            Self::Tools => "adventure_tools",
            Self::Sandals => "sandals",
            Self::Bellows => "adventure_forge",
            Self::Shelves => "storehouse",
            Self::Bundle => "adventure_food",
        }
    }
}

impl Island {
    pub fn boons(&self, kind: Boon) -> u16 {
        self.boons
            .iter()
            .chain(&self.heirlooms)
            .filter(|&&boon| boon == kind)
            .count() as u16
    }

    /// How much of the usual time work takes with so many helpful gifts.
    pub(super) fn haste(&self, kind: Boon) -> f32 {
        0.8_f32.powi(i32::from(self.boons(kind)))
    }

    /// Somebody wants to say thank you for the goals reached so far.
    pub fn boon_due(&self, level: Level) -> bool {
        let reached = super::milestone_rows(self, level)
            .filter(|(_, done)| *done)
            .count();
        !self.completed && reached / GOALS > self.boons.len()
    }

    pub fn boon_offer(&self) -> [Boon; 3] {
        let seed = self.index as u32 * 743 + self.boons.len() as u32 * 211 + 3;
        let mut choices: Vec<_> = Boon::ALL
            .into_iter()
            .filter(|&boon| usize::from(self.boons(boon)) < Boon::MOST)
            .collect();
        std::array::from_fn(|n| {
            let at = (unit(seed + n as u32 * 41) * choices.len() as f32) as usize;
            choices.remove(at.min(choices.len() - 1))
        })
    }

    /// Something useful that lay in the ground, different from island to island.
    pub(super) fn unearth(&mut self) -> Option<Boon> {
        let start = self.index;
        let found = (0..Boon::ALL.len())
            .map(|n| Boon::ALL[(start + n) % Boon::ALL.len()])
            .find(|&boon| boon != Boon::Bundle && usize::from(self.boons(boon)) < Boon::MOST)?;
        self.heirlooms.push(found);
        Some(found)
    }

    pub fn accept_boon(&mut self, level: Level, boon: Boon) -> bool {
        if !self.boon_due(level) || !self.boon_offer().contains(&boon) {
            return false;
        }
        self.boons.push(boon);
        if boon == Boon::Bundle {
            for good in [Good::Wood, Good::Stone] {
                // What does not fit waits beside the hall, like any other surplus.
                let stored = self.add(good, BUNDLE);
                self.overflow[good as usize] += BUNDLE - stored;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gifts_on_an_island_are_offered_in_threes_and_help() {
        let level = Level::at(14);
        let mut island = Island::new(level);
        assert!(!island.boon_due(level));
        let offer = island.boon_offer();
        assert!(offer[0] != offer[1] && offer[1] != offer[2] && offer[0] != offer[2]);
        assert!(!island.accept_boon(level, offer[0]));
        let (load, store) = (island.capacity(), island.storage_capacity());
        island.boons = vec![Boon::Backpack, Boon::Backpack, Boon::Shelves, Boon::Tools];
        assert_eq!(island.capacity(), load + 6);
        assert_eq!(island.storage_capacity(), store + 30);
        assert!(island.haste(Boon::Tools) < 0.81);
        assert!(!island.boon_offer().contains(&Boon::Backpack));
        let saved = serde_json::to_string(&island).unwrap();
        let loaded: Island = serde_json::from_str(&saved).unwrap();
        assert_eq!(loaded.boons, island.boons);
    }
}
