//! The hands-on side of a day: tips that guests leave in the street, the swing Nili gets
//! from running on, the lucky charm picked each morning and the short words that pop up
//! over the scene. All of it rewards playing along and never takes anything away.

use std::collections::VecDeque;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    adventure::unit,
    campaign::{CHAPTERS, Chapter, harbor_stage},
    layout::LOT_SPACING,
    model::{Origin, Phase, Town},
    street,
    world::motion,
};

/// How many coins can lie in the street at once.
pub const COINS: usize = 14;
/// A coin rolls away after this many seconds.
pub const COIN_LIFE: f32 = 22.0;
/// The hop from the door to the street.
pub const COIN_HOP: f32 = 0.5;
/// The flight from the street into Nili's purse.
pub const COIN_CATCH: f32 = 0.24;
const REACH: f32 = 0.62;
const MAGNET_REACH: f32 = 2.1;
const CHAIN_TIME: f32 = 5.0;
const CHAIN_STEP: u32 = 5;
const CHAIN_BONUS: u32 = 2;

/// What Nili takes along for one day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Charm {
    Purse,
    Hooves,
    Magnet,
    Chain,
    Flotsam,
    Heart,
    Haste,
}

impl Charm {
    pub const ALL: [Self; 7] = [
        Self::Purse,
        Self::Hooves,
        Self::Magnet,
        Self::Chain,
        Self::Flotsam,
        Self::Heart,
        Self::Haste,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Purse => "Praller Beutel",
            Self::Hooves => "Flinke Füße",
            Self::Magnet => "Magnetmuschel",
            Self::Chain => "Lange Serie",
            Self::Flotsam => "Strandgut",
            Self::Heart => "Großes Herz",
            Self::Haste => "Ruhige Hand",
        }
    }

    pub fn effect(self) -> &'static str {
        match self {
            Self::Purse => "Jeder zufriedene Gast gibt Trinkgeld.",
            Self::Hooves => "Nili läuft den ganzen Tag deutlich schneller.",
            Self::Magnet => "Trinkgeld fliegt Nili von weitem zu.",
            Self::Chain => "Mehr Zeit zwischen zwei Münzen, Bonus schon bei jeder dritten.",
            Self::Flotsam => "Fünf große Münzen liegen heute in der Gasse.",
            Self::Heart => "Aufräumen und Streicheln bringt doppeltes Ansehen.",
            Self::Haste => "Doppelt so viel Zeit für die schnelle Hilfe.",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Purse => "wear_satchel",
            Self::Hooves => "sandals",
            Self::Magnet => "wear_shell",
            Self::Chain => "wear_pearls",
            Self::Flotsam => "coin",
            Self::Heart => "mood",
            Self::Haste => "guest_wait",
        }
    }

    /// Whether the charm can do anything in this harbor today.
    fn useful(self, town: &Town, chapter: &Chapter) -> bool {
        match self {
            Self::Heart => harbor_stage(town.chapter) >= street::LITTER_STAGE,
            Self::Haste => town.next_favor(chapter).incident(),
            _ => true,
        }
    }

    /// The three charms of the morning. They stay the same when the day is reloaded.
    pub fn offer(town: &Town) -> [Self; 3] {
        let chapter = &CHAPTERS[town.chapter];
        // Going round an order of its own, no charm comes back before the others had a turn.
        let mut all = Self::ALL;
        shuffle(&mut all, town.chapter as u32 * 977 + 13);
        let choices: Vec<_> = all
            .into_iter()
            .filter(|charm| charm.useful(town, chapter))
            .collect();
        std::array::from_fn(|n| choices[(town.day as usize * 3 + n) % choices.len()])
    }

    /// The very first day stays simple; from the second on Nili picks a charm.
    pub fn waiting(town: &Town) -> bool {
        town.planning() && town.charm.is_none() && (town.chapter > 0 || town.day > 1)
    }
}

/// Puts things into an order that stays the same for the same seed.
pub(crate) fn shuffle<T>(items: &mut [T], seed: u32) {
    for last in (1..items.len()).rev() {
        let at = unit(seed + last as u32 * 131) * (last + 1) as f32;
        items.swap(last, (at as usize).min(last));
    }
}

/// Coins a happy guest of honour leaves in the lane.
const SHOWER: u32 = 6;

/// What happens around the guest of honour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Honour {
    Arrives,
    Delighted(Vec2),
}

/// The guest with the little crown: on most days one of the ferry's guests. Whoever
/// serves them well gets a shower of coins; nothing is lost if it does not work out.
pub fn honoured(town: &Town) -> Option<usize> {
    let Phase::Open(day) = &town.phase else {
        return None;
    };
    let seed = town.chapter as u32 * 3_331 + town.day * 457;
    if harbor_stage(town.chapter) == 0 || unit(seed) > 0.65 {
        return None;
    }
    let ferry: Vec<usize> = day
        .visits
        .iter()
        .enumerate()
        .filter(|(_, visit)| visit.origin == Origin::Ferry && visit.guided_to.is_none())
        .map(|(index, _)| index)
        .take(4)
        .collect();
    let pick = (unit(seed + 5) * ferry.len() as f32) as usize;
    ferry.get(pick).copied()
}

#[derive(Clone, Copy, Debug)]
pub struct Coin {
    pub at: Vec2,
    pub from: Vec2,
    pub age: f32,
    pub value: u32,
    /// Flotsam waits all day.
    pub stays: bool,
    /// Time since Nili caught it.
    pub caught: Option<f32>,
}

/// What Nili just picked up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Catch {
    pub at: Vec2,
    pub value: u32,
    pub combo: u32,
    pub bonus: u32,
}

#[derive(Default)]
pub struct Tips {
    pub coins: Vec<Coin>,
    pub combo: u32,
    left: f32,
    /// Today's guest of honour has already been announced.
    greeted: bool,
    day: Option<(usize, u32)>,
    seen: Vec<bool>,
}

impl Tips {
    /// Lets the guests served since the last call leave their tips. Tells when the
    /// guest of honour arrives and when they are delighted; the arrival waits until the
    /// message line is `free`.
    pub fn sow(&mut self, town: &Town, free: bool) -> Option<Honour> {
        let Phase::Open(day) = &town.phase else {
            *self = Self::default();
            return None;
        };
        let layout = CHAPTERS[town.chapter].layout;
        let seed = town.chapter as u32 * 7_919 + town.day * 613;
        if self.day != Some((town.chapter, town.day)) {
            *self = Self {
                day: Some((town.chapter, town.day)),
                seen: day.visits.iter().map(|visit| visit.resolved).collect(),
                ..default()
            };
            if town.charm == Some(Charm::Flotsam) && day.seconds < 2.0 {
                let span = (layout.width() as f32 - 1.0) * LOT_SPACING * 0.5;
                for n in 0..5 {
                    let x = (n as f32 / 4.0 * 2.0 - 1.0) * span;
                    let z = unit(seed + n * 71) * 2.2 - 1.1;
                    self.drop_coin(Vec2::new(x, z), Vec2::new(x, z), 3, true);
                }
            }
            return None;
        }
        let honoured = honoured(town);
        let mut news = None;
        if let Some(visit) = honoured
            .filter(|_| free && !self.greeted)
            .map(|guest| &day.visits[guest])
            && visit.at <= day.seconds + 5.0
            && !visit.resolved
        {
            self.greeted = true;
            news = Some(Honour::Arrives);
        }
        self.seen.resize(day.visits.len(), false);
        for (index, visit) in day.visits.iter().enumerate() {
            if !visit.resolved || std::mem::replace(&mut self.seen[index], true) {
                continue;
            }
            let Some(shop) = visit.shop else { continue };
            let key = seed + index as u32 * 17;
            if honoured == Some(index) {
                let door = motion::entrance(usize::from(shop), layout).xz();
                for n in 0..SHOWER {
                    let at = Vec2::new(
                        door.x + (n as f32 / (SHOWER - 1) as f32 - 0.5) * 3.2,
                        door.y.signum() * 0.2 + unit(key + n * 5) * 0.8 - 0.4,
                    );
                    self.drop_coin(door, at, 2, false);
                }
                news = Some(Honour::Delighted(door));
                continue;
            }
            let delighted = visit.specialty_bonus > 0;
            if !(delighted || town.charm == Some(Charm::Purse) || unit(key) < 0.7) {
                continue;
            }
            let door = motion::entrance(usize::from(shop), layout).xz();
            // The roofs of the front row reach over the edge of the lane.
            let depth = if door.y > 0.0 { 0.5 } else { 1.1 };
            let at = Vec2::new(
                door.x + unit(key + 1) * 1.7 - 0.85,
                door.y.signum() * (0.2 + unit(key + 2) * depth),
            );
            self.drop_coin(door, at, 1 + u32::from(delighted), false);
        }
        news
    }

    fn drop_coin(&mut self, from: Vec2, at: Vec2, value: u32, stays: bool) {
        if self.coins.len() >= COINS {
            // The oldest coin makes room, but never one that belongs to the charm.
            let Some(oldest) = self.coins.iter().position(|coin| !coin.stays) else {
                return;
            };
            self.coins.remove(oldest);
        }
        self.coins.push(Coin {
            at,
            from,
            age: 0.0,
            value,
            stays,
            caught: None,
        });
    }

    /// Moves the coins on and hands over the ones within Nili's reach.
    pub fn gather(&mut self, nili: Vec2, charm: Option<Charm>, dt: f32) -> Vec<Catch> {
        for coin in &mut self.coins {
            coin.age += dt;
            coin.caught = coin.caught.map(|time| time + dt);
        }
        self.coins.retain(|coin| {
            coin.caught
                .map_or(coin.stays || coin.age < COIN_LIFE, |time| time < COIN_CATCH)
        });
        self.left -= dt;
        if self.left <= 0.0 {
            self.combo = 0;
        }
        let chain = charm == Some(Charm::Chain);
        let reach = if charm == Some(Charm::Magnet) {
            MAGNET_REACH
        } else {
            REACH
        };
        let mut catches = Vec::new();
        for coin in &mut self.coins {
            if coin.caught.is_some() || coin.age < COIN_HOP || coin.at.distance(nili) > reach {
                continue;
            }
            coin.caught = Some(0.0);
            self.combo += 1;
            self.left = if chain { 2.0 * CHAIN_TIME } else { CHAIN_TIME };
            let step = if chain { 3 } else { CHAIN_STEP };
            catches.push(Catch {
                at: coin.at,
                value: coin.value,
                combo: self.combo,
                bonus: if self.combo.is_multiple_of(step) {
                    CHAIN_BONUS
                } else {
                    0
                },
            });
        }
        catches
    }
}

/// The pitch of the n-th coin of a chain: a pentatonic run that stays pleasant.
pub fn chime(combo: u32) -> f32 {
    const STEPS: [f32; 11] = [0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0, 19.0, 21.0, 24.0];
    let step = (combo.max(1) - 1).min(STEPS.len() as u32 - 1);
    2.0_f32.powf(STEPS[step as usize] / 12.0) * 0.8
}

/// Nili gathers pace while running on and loses it when stopping.
#[derive(Clone, Copy, Default)]
pub struct Stride(f32);

impl Stride {
    /// The speed factor for this frame.
    pub fn pace(&mut self, axis: Vec2, dt: f32, quick: f32) -> f32 {
        if axis.length() > 0.8 {
            self.0 = (self.0 + dt / 1.3).min(1.0);
        } else {
            self.0 = (self.0 - dt * 5.0).max(0.0);
        }
        1.0 + 0.4 * self.swing() + quick
    }

    /// 0 while walking, 1 at a full run.
    pub fn swing(self) -> f32 {
        let t = ((self.0 - 0.3) / 0.7).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    pub fn rest(&mut self) {
        self.0 = 0.0;
    }
}

/// A short word that rises over a place in the scene.
#[derive(Clone, Debug)]
pub struct Pop {
    pub at: Vec3,
    pub text: String,
    pub age: f32,
    pub big: bool,
}

pub const POPS: usize = 6;
pub const POP_LIFE: f32 = 1.15;

#[derive(Default)]
pub struct Pops(pub VecDeque<Pop>);

impl Pops {
    pub fn push(&mut self, at: Vec3, text: impl Into<String>, big: bool) {
        if self.0.len() == POPS {
            self.0.pop_front();
        }
        self.0.push_back(Pop {
            at,
            text: text.into(),
            age: 0.0,
            big,
        });
    }

    pub fn tick(&mut self, dt: f32) {
        for pop in &mut self.0 {
            pop.age += dt;
        }
        self.0.retain(|pop| pop.age < POP_LIFE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Building, Kind};

    fn market() -> Town {
        let chapter = &CHAPTERS[0];
        let mut town = Town::new(0, chapter);
        town.coins = 500;
        for (lot, kind) in [(0, Kind::House), (1, Kind::Well), (2, Kind::Bakery)] {
            town.lots[lot] = Some(Building::new(kind));
        }
        town
    }

    #[test]
    fn every_morning_offers_three_different_useful_charms() {
        for (index, chapter) in CHAPTERS.iter().enumerate() {
            let mut town = Town::new(index, chapter);
            for day in 1..9 {
                town.day = day;
                let offer = Charm::offer(&town);
                assert_eq!(offer, Charm::offer(&town));
                assert!(offer[0] != offer[1] && offer[1] != offer[2] && offer[0] != offer[2]);
                assert!(offer.iter().all(|charm| charm.useful(&town, chapter)));
            }
        }
    }

    #[test]
    fn a_charm_lasts_one_day_and_survives_a_reload() {
        let chapter = &CHAPTERS[0];
        let mut town = market();
        assert!(!Charm::waiting(&town), "the first day starts at once");
        town.day = 2;
        assert!(Charm::waiting(&town));
        town.charm = Some(Charm::Purse);
        assert!(!Charm::waiting(&town));
        let saved = serde_json::to_string(&town).unwrap();
        let mut town: Town = serde_json::from_str(&saved).unwrap();
        assert_eq!(town.charm, Some(Charm::Purse));
        assert!(town.open(chapter));
        assert!(town.tick(chapter, chapter.day_seconds()));
        assert!(town.advance());
        assert_eq!(town.charm, None);
        assert!(Charm::waiting(&town));
    }

    #[test]
    fn served_guests_leave_coins_that_pay_exactly_once() {
        let chapter = &CHAPTERS[0];
        let mut town = market();
        town.charm = Some(Charm::Purse);
        assert!(town.open(chapter));
        let mut tips = Tips::default();
        tips.sow(&town, true);
        let mut dropped = 0;
        let mut paid = 0;
        while !town.tick(chapter, 0.25) {
            let before = tips.coins.len();
            tips.sow(&town, true);
            dropped += tips.coins.len().saturating_sub(before);
            let layout = chapter.layout;
            for coin in &tips.coins {
                assert_eq!(
                    motion::ground(Vec3::new(coin.at.x, 0.0, coin.at.y), layout),
                    coin.at,
                    "coins land where Nili can walk"
                );
            }
            // Nili steps onto the first coin that has landed.
            let Some(at) = tips.coins.iter().find(|c| c.caught.is_none()).map(|c| c.at) else {
                tips.gather(Vec2::splat(99.0), None, 0.25);
                continue;
            };
            for catch in tips.gather(at, town.charm, 0.25) {
                town.tip(catch.value + catch.bonus);
                paid += catch.value + catch.bonus;
            }
        }
        assert!(dropped > 3, "{dropped}");
        assert!(paid > 0);
        let day = town.last_day.as_ref().unwrap();
        assert_eq!(day.tips, paid);
        assert!(day.income > paid);
    }

    #[test]
    fn a_chain_pays_a_bonus_and_breaks_after_a_pause() {
        let mut tips = Tips::default();
        for _ in 0..6 {
            tips.drop_coin(Vec2::ZERO, Vec2::ZERO, 1, false);
        }
        assert!(
            tips.gather(Vec2::ZERO, None, 0.1).is_empty(),
            "still in the air"
        );
        let catches = tips.gather(Vec2::ZERO, None, COIN_HOP);
        assert_eq!(catches.len(), 6);
        assert_eq!(catches[4].bonus, CHAIN_BONUS);
        assert_eq!(catches.iter().map(|c| c.bonus).sum::<u32>(), CHAIN_BONUS);
        assert!(tips.gather(Vec2::ZERO, None, 0.1).is_empty(), "paid twice");
        tips.gather(Vec2::ZERO, None, CHAIN_TIME);
        assert_eq!(tips.combo, 0);
        assert!(tips.coins.is_empty());
        assert!(chime(1) < chime(2) && chime(99).is_finite());
    }

    #[test]
    fn coins_out_of_reach_wait_and_then_roll_away() {
        let mut tips = Tips::default();
        tips.drop_coin(Vec2::ZERO, Vec2::new(1.6, 0.0), 1, false);
        tips.drop_coin(Vec2::ZERO, Vec2::new(5.0, 0.0), 3, true);
        assert!(tips.gather(Vec2::ZERO, None, 1.0).is_empty());
        assert_eq!(tips.gather(Vec2::ZERO, Some(Charm::Magnet), 0.1).len(), 1);
        tips.gather(Vec2::ZERO, None, COIN_LIFE);
        assert_eq!(tips.coins.len(), 1, "flotsam stays");
    }

    #[test]
    fn a_guest_of_honour_comes_on_most_days_and_showers_coins_once() {
        let index = 30;
        let chapter = &CHAPTERS[index];
        let mut festive = 0;
        for day in 1..=20 {
            let mut town = Town::new(index, chapter);
            town.day = day;
            assert!(honoured(&town).is_none());
            assert!(town.open(chapter));
            let Some(guest) = honoured(&town) else {
                continue;
            };
            festive += 1;
            let mut tips = Tips::default();
            assert!(tips.sow(&town, true).is_none());
            let Phase::Open(open) = &mut town.phase else {
                unreachable!()
            };
            open.seconds = open.visits[guest].at - 1.0;
            assert_eq!(tips.sow(&town, false), None);
            assert_eq!(tips.sow(&town, true), Some(Honour::Arrives));
            assert_eq!(tips.sow(&town, true), None);
            let Phase::Open(open) = &mut town.phase else {
                unreachable!()
            };
            open.visits[guest].resolved = true;
            open.visits[guest].shop = Some(chapter.starts[0].0 as u8);
            assert!(matches!(tips.sow(&town, true), Some(Honour::Delighted(_))));
            assert_eq!(tips.coins.len(), SHOWER as usize);
            assert_eq!(tips.sow(&town, true), None);
        }
        assert!((8..=18).contains(&festive), "{festive}");
    }

    #[test]
    fn running_on_makes_nili_faster_and_stopping_ends_it() {
        let mut stride = Stride::default();
        let slow = stride.pace(Vec2::X, 0.016, 0.0);
        for _ in 0..120 {
            stride.pace(Vec2::X, 0.016, 0.0);
        }
        let fast = stride.pace(Vec2::X, 0.016, 0.0);
        assert!(slow < 1.01 && fast > 1.35, "{slow} {fast}");
        assert!(stride.pace(Vec2::X, 0.016, 0.25) > fast);
        for _ in 0..20 {
            stride.pace(Vec2::ZERO, 0.016, 0.0);
        }
        assert_eq!(stride.swing(), 0.0);
    }
}
