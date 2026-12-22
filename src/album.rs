//! Nili's album: a find for every street game in every region. Two stars bring the
//! find, three stars its golden frame.

use serde::{Deserialize, Serialize};

use crate::{
    campaign::Region,
    play::{KINDS, Play},
};

pub const PAGES: usize = Region::ALL.len();
/// Stars for the wardrobe that a full page pays, and again once it is all golden.
pub const PAGE_PAY: u16 = 4;

/// One bit per game, for each region.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Album {
    found: [u8; PAGES],
    golden: [u8; PAGES],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Found,
    Golden,
    /// The page is complete now.
    Page,
    GoldenPage,
}

impl Album {
    pub fn is_empty(&self) -> bool {
        self.finds() == 0
    }

    pub fn has(&self, region: Region, play: Play) -> bool {
        self.found[region as usize] & 1 << play as usize != 0
    }

    pub fn golden(&self, region: Region, play: Play) -> bool {
        self.golden[region as usize] & 1 << play as usize != 0
    }

    /// Sticks a find in, if it is new or now deserves its golden frame.
    pub fn collect(&mut self, region: Region, play: Play, stars: u8) -> Option<News> {
        let (page, bit) = (region as usize, 1 << play as usize);
        if stars < 2 {
            return None;
        }
        let fresh = self.found[page] & bit == 0;
        let shiny = stars >= 3 && self.golden[page] & bit == 0;
        self.found[page] |= bit;
        if shiny {
            self.golden[page] |= bit;
        }
        if shiny && self.golden[page] == u8::MAX {
            Some(News::GoldenPage)
        } else if fresh && self.found[page] == u8::MAX {
            Some(News::Page)
        } else if fresh {
            Some(News::Found)
        } else {
            shiny.then_some(News::Golden)
        }
    }

    /// A find from the ground of an island: something still missing on the page of its
    /// region, or a golden frame once the page is full.
    pub fn unearth(&mut self, region: Region) -> Option<(News, Play)> {
        let missing = |golden: bool| {
            Play::ALL.into_iter().find(|&play| {
                !if golden {
                    self.golden(region, play)
                } else {
                    self.has(region, play)
                }
            })
        };
        let (play, stars) = missing(false)
            .map(|play| (play, 2))
            .or_else(|| missing(true).map(|play| (play, 3)))?;
        self.collect(region, play, stars).map(|news| (news, play))
    }

    pub fn count(&self, region: Region) -> u32 {
        self.found[region as usize].count_ones()
    }

    pub fn finds(&self) -> u32 {
        self.found.iter().map(|page| page.count_ones()).sum()
    }

    pub fn pay(&self) -> u16 {
        self.found
            .iter()
            .chain(&self.golden)
            .filter(|&&page| page == u8::MAX)
            .count() as u16
            * PAGE_PAY
    }
}

/// The name of a find.
pub fn name(region: Region, play: Play) -> &'static str {
    const NAMES: [[&str; KINDS]; PAGES] = [
        [
            "Goldbrasse",
            "Möwenfeder",
            "Holzkreisel",
            "Kleine Amphore",
            "Siegerband",
            "Meerglas",
            "Mohnblüte",
            "Herzmuschel",
        ],
        [
            "Rotbarbe",
            "Adlerfeder",
            "Tonmurmel",
            "Öllampe",
            "Wagenrad",
            "Mosaikstein",
            "Rosenblüte",
            "Jakobsmuschel",
        ],
        [
            "Koi",
            "Kranichfeder",
            "Papierkranich",
            "Teeschale",
            "Windrad",
            "Jade",
            "Kirschblüte",
            "Meeresschnecke",
        ],
        [
            "Hering",
            "Rabenfeder",
            "Holzpferdchen",
            "Runenstein",
            "Wimpel",
            "Bernstein",
            "Heidekraut",
            "Miesmuschel",
        ],
        [
            "Buntbarsch",
            "Falkenfeder",
            "Stoffkamel",
            "Wunderlampe",
            "Seidentuch",
            "Wüstenrose",
            "Jasminblüte",
            "Ammonit",
        ],
    ];
    NAMES[region as usize][play as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_fill_up_and_pay_once() {
        let mut album = Album::default();
        let region = Region::ALL[2];
        assert_eq!(album.collect(region, Play::Dig, 1), None);
        assert_eq!(album.collect(region, Play::Dig, 2), Some(News::Found));
        assert_eq!(album.collect(region, Play::Dig, 2), None);
        assert_eq!(album.collect(region, Play::Dig, 3), Some(News::Golden));
        let last = Play::ALL
            .into_iter()
            .map(|play| album.collect(region, play, 2))
            .collect::<Vec<_>>()[7];
        assert_eq!(last, Some(News::Page));
        assert_eq!((album.pay(), album.finds()), (PAGE_PAY, 8));
        let last = Play::ALL
            .into_iter()
            .map(|play| album.collect(region, play, 3))
            .collect::<Vec<_>>()[7];
        assert_eq!(last, Some(News::GoldenPage));
        assert_eq!(album.pay(), 2 * PAGE_PAY);
    }

    #[test]
    fn every_find_has_its_own_name() {
        let names: std::collections::HashSet<_> = Region::ALL
            .into_iter()
            .flat_map(|region| Play::ALL.map(|play| name(region, play)))
            .collect();
        assert_eq!(names.len(), PAGES * KINDS);
    }
}
