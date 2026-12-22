//! Medals for what Nili does over the whole journey. Every step of a medal pays stars
//! for the wardrobe, so each day in any harbor leads somewhere.

use serde::{Deserialize, Serialize};

use crate::{model::Tally, save::Campaign};

/// Everything Nili has done so far, across all harbors.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feats {
    pub guests: u32,
    pub coins: u32,
    pub tips: u32,
    pub tours: u32,
    pub pets: u32,
    pub cleaned: u32,
    pub quests: u32,
    pub favorites: u32,
    pub best_streak: u32,
    pub games: u32,
    /// Wagers won; each one is a star for the wardrobe.
    #[serde(default)]
    pub wagers: u16,
    /// Pearls from the sea around the adventure islands.
    pub pearls: u32,
    /// Old gates opened on the islets; each one is a star for the wardrobe.
    pub gates: u16,
    /// The welcome gift after the very first day.
    #[serde(default)]
    pub welcomed: bool,
}

/// Stars of the welcome gift, enough for a first piece of clothing.
pub const WELCOME: u16 = 3;

impl Feats {
    /// Adds a finished day.
    pub fn book(&mut self, day: &Tally) {
        self.guests += day.served_total();
        self.coins += day.income;
        self.tips += day.tips;
        self.tours += day.routes.iter().sum::<u32>() + day.favors;
        self.pets += day.dogs;
        self.cleaned += day.cleaned;
        self.games += day.plays.iter().sum::<u32>();
        self.favorites += day.specialties.iter().sum::<u32>();
        self.best_streak = self.best_streak.max(day.best_streak);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medal {
    Host,
    Delight,
    Streak,
    Merchant,
    Finder,
    Runner,
    Friend,
    Broom,
    Helper,
    Sailor,
    Explorer,
    Star,
    Player,
    Collector,
    Storm,
}

/// Stars for the wardrobe that bronze, silver and gold pay.
pub const PAY: [u16; 3] = [1, 2, 3];

impl Medal {
    pub const ALL: [Self; 15] = [
        Self::Host,
        Self::Delight,
        Self::Streak,
        Self::Merchant,
        Self::Finder,
        Self::Runner,
        Self::Friend,
        Self::Broom,
        Self::Helper,
        Self::Sailor,
        Self::Explorer,
        Self::Star,
        Self::Player,
        Self::Collector,
        Self::Storm,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Host => "Gastgeberherz",
            Self::Delight => "Wunscherfüller",
            Self::Streak => "Gute Laune",
            Self::Merchant => "Goldenes Händchen",
            Self::Finder => "Münzenfänger",
            Self::Runner => "Flinke Füße",
            Self::Friend => "Tierfreund",
            Self::Broom => "Saubere Gasse",
            Self::Helper => "Gute Seele",
            Self::Sailor => "Weit gereist",
            Self::Explorer => "Abenteurer",
            Self::Star => "Sternensammler",
            Self::Player => "Spielkind",
            Self::Collector => "Fundstücke",
            Self::Storm => "Sturmfest",
        }
    }

    /// What is being counted.
    pub fn counts(self) -> &'static str {
        match self {
            Self::Host => "Gäste versorgt",
            Self::Delight => "Lieblingsangebote verkauft",
            Self::Streak => "zufriedene Gäste in Folge",
            Self::Merchant => "Münzen verdient",
            Self::Finder => "Münzen gefangen",
            Self::Runner => "Touren und Bitten",
            Self::Friend => "Tiere gestreichelt",
            Self::Broom => "Stellen aufgeräumt",
            Self::Helper => "Andenken bekommen",
            Self::Sailor => "Häfen geschafft",
            Self::Explorer => "Abenteuerinseln geschafft",
            Self::Star => "Hafensterne gesammelt",
            Self::Player => "Gassenspiele gewonnen",
            Self::Collector => "Funde im Album",
            Self::Storm => "Häfen auf rauer See geschafft",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Host => "guest_happy",
            Self::Delight => "meze",
            Self::Streak => "nili_freude",
            Self::Merchant => "savings",
            Self::Finder => "coin",
            Self::Runner => "sandals",
            Self::Friend => "cat",
            Self::Broom => "leaves",
            Self::Helper => "toolbox",
            Self::Sailor => "ferry",
            Self::Explorer => "adventure",
            Self::Star => "star",
            Self::Player => "play_race",
            Self::Collector => "album",
            Self::Storm => "storm",
        }
    }

    pub fn steps(self) -> [u32; 3] {
        match self {
            Self::Host => [100, 800, 4_000],
            Self::Delight => [25, 200, 1_000],
            Self::Streak => [10, 20, 35],
            Self::Merchant => [500, 5_000, 30_000],
            Self::Finder => [50, 400, 2_000],
            Self::Runner => [20, 150, 700],
            Self::Friend => [10, 60, 250],
            Self::Broom => [10, 60, 250],
            Self::Helper => [5, 40, 200],
            Self::Sailor => [5, 30, 120],
            Self::Explorer => [1, 12, 60],
            Self::Star => [10, 90, 360],
            Self::Player => [5, 50, 250],
            Self::Collector => [4, 20, 40],
            Self::Storm => [1, 10, 40],
        }
    }

    pub fn have(self, save: &Campaign) -> u32 {
        let feats = &save.feats;
        match self {
            Self::Host => feats.guests,
            Self::Delight => feats.favorites,
            Self::Streak => feats.best_streak,
            Self::Merchant => feats.coins,
            Self::Finder => feats.tips,
            Self::Runner => feats.tours,
            Self::Friend => feats.pets,
            Self::Broom => feats.cleaned,
            Self::Helper => feats.quests,
            Self::Sailor => save.records.iter().filter(|r| r.stars > 0).count() as u32,
            Self::Explorer => save.adventures_done() as u32,
            Self::Player => feats.games,
            Self::Collector => save.album.finds(),
            Self::Storm => save.storms() as u32,
            Self::Star => save
                .records
                .iter()
                .map(|record| u32::from(record.stars.min(3)))
                .sum(),
        }
    }

    /// 0 for none yet, then bronze, silver and gold.
    pub fn tier(self, save: &Campaign) -> usize {
        let have = self.have(save);
        self.steps().iter().filter(|&&step| have >= step).count()
    }

    pub fn metal(tier: usize) -> &'static str {
        ["Noch offen", "Bronze", "Silber", "Gold"][tier.min(3)]
    }
}

/// The tier of every medal, to notice new ones later.
pub fn tiers(save: &Campaign) -> [usize; Medal::ALL.len()] {
    Medal::ALL.map(|medal| medal.tier(save))
}

/// All stars that the medals have paid so far.
pub fn stars(save: &Campaign) -> u16 {
    tiers(save)
        .iter()
        .map(|&tier| PAY[..tier].iter().sum::<u16>())
        .sum()
}

/// The best medal step that is new since `before`, with the stars all new steps pay.
pub fn news(before: &[usize; Medal::ALL.len()], save: &Campaign) -> Option<(Medal, usize, u16)> {
    let after = tiers(save);
    let pay = before
        .iter()
        .zip(&after)
        .map(|(&old, &new)| PAY[old.min(new)..new].iter().sum::<u16>())
        .sum();
    (0..after.len())
        .filter(|&i| after[i] > before[i])
        .max_by_key(|&i| after[i])
        .map(|i| (Medal::ALL[i], after[i], pay))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn medals_climb_and_pay_stars_once() {
        let mut save = Campaign::default();
        assert_eq!(stars(&save), 0);
        let before = tiers(&save);
        let day = Tally {
            income: 600,
            dogs: 3,
            tips: 60,
            best_streak: 12,
            ..Tally::default()
        };
        save.feats.book(&day);
        let (_, tier, pay) = news(&before, &save).unwrap();
        assert_eq!((tier, pay), (1, 3));
        assert_eq!(stars(&save), 3);
        assert_eq!(save.available_stars(), 3);
        assert!(news(&tiers(&save), &save).is_none());
        // A shorter streak later never takes the medal away.
        save.feats.book(&Tally::default());
        assert_eq!(Medal::Streak.tier(&save), 1);
    }

    #[test]
    fn every_step_is_harder_and_old_saves_start_with_empty_counts() {
        for medal in Medal::ALL {
            let [bronze, silver, gold] = medal.steps();
            assert!(bronze < silver && silver < gold, "{medal:?}");
        }
        let mut old = serde_json::to_value(Campaign::default()).unwrap();
        old.as_object_mut().unwrap().remove("feats");
        let save = Campaign::decode(old.to_string().as_bytes()).unwrap();
        assert_eq!(save.feats, Feats::default());
    }
}
