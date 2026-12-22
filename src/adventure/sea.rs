//! The water around an island: Nili swims, dives for pearls and reaches the islet with
//! the old gate. Four carved stones on the island tell in which order its plates open it.

use bevy::prelude::*;

use super::{Island, Level, Property, Terrain, unit};

/// Height of the sea.
pub const SEA: f32 = -1.18;
/// Carved stones on the island, and as many plates in front of the gate.
pub const SIGNS: usize = 4;
/// Places to dive around every island, each with one pearl.
pub const REEFS: usize = 4;
/// Radius of the islet up to the water line.
pub const ISLET: f32 = 4.4;
/// How far Nili swims out from the nearest beach.
const RANGE: f32 = 9.0;
/// Water between the beach and the islet.
const STRAIT: f32 = 6.4;
/// Pearls for one star of the wardrobe.
pub const PEARLS_PER_STAR: u32 = 4;

/// The symbols on the stones and plates.
pub const SYMBOLS: [&str; SIGNS] = ["Sonne", "Mond", "Fisch", "Stern"];
pub const SYMBOL_ART: [&str; SIGNS] = ["sign_0", "sign_1", "sign_2", "sign_3"];

impl Terrain {
    /// Finds room for the islet, the reefs and the carved stones. Runs last, so nothing
    /// that older saves know moves.
    pub(super) fn open_sea(&mut self) {
        let seed = self.level.index as u32 * 6_217 + 911;
        let coast: Vec<Vec2> = (0..90)
            .map(|n| {
                let angle = n as f32 * std::f32::consts::TAU / 90.0;
                Vec2::from_angle(angle) * self.radius_at(angle)
            })
            .collect();
        let start = unit(seed) * std::f32::consts::TAU;
        let ships: Vec<Vec2> = self
            .fishing
            .iter()
            .flat_map(|ground| [ground.at, ground.launch])
            .chain(self.level.has_trading().then_some(self.trade_pier))
            .collect();
        let islet = (0..120)
            .map(|n| {
                let angle = start + n as f32 * 0.37;
                // On a bay the islet moves out until the strait is wide enough.
                let ray = Vec2::from_angle(angle);
                let mut out = self.radius_at(angle) + STRAIT + ISLET;
                let gap = |at: Vec2| {
                    coast
                        .iter()
                        .map(|point| point.distance(at))
                        .fold(f32::MAX, f32::min)
                };
                while gap(ray * out) < STRAIT + ISLET - 1.2 {
                    out += 0.4;
                }
                ray * out
            })
            .max_by(|&a, &b| {
                let room = |at: Vec2| {
                    let ships = ships
                        .iter()
                        .map(|ship| ship.distance(at))
                        .fold(17.0, f32::min);
                    // A short way across counts more than the last step away from a ship.
                    let across = self.radius_at(at.to_angle()) + STRAIT + ISLET;
                    ships - (at.length() - across).min(9.0)
                };
                room(a).total_cmp(&room(b))
            })
            .unwrap_or(Vec2::X * (self.radius * 1.3 + STRAIT));
        self.islet = islet;
        for attempt in 0..500 {
            if self.reefs.len() == REEFS {
                break;
            }
            let key = seed + 71 + attempt * 5;
            let angle = unit(key) * std::f32::consts::TAU;
            let at = Vec2::from_angle(angle) * (self.radius_at(angle) + 4.4 + unit(key + 1) * 2.4);
            let apart = (self.radius * 0.8).min(20.0) * (1.0 - attempt as f32 / 700.0);
            if self.swimmable(at)
                && self.islet.distance(at) > ISLET + 4.2
                && ships.iter().all(|ship| ship.distance(at) > 5.0)
                && self.reefs.iter().all(|reef| reef.distance(at) > apart)
            {
                self.reefs.push(at);
            }
        }
        for attempt in 0..900 {
            if self.signs.len() == SIGNS {
                break;
            }
            let key = seed + 5_003 + attempt * 3;
            let angle = unit(key) * std::f32::consts::TAU;
            let at =
                Vec2::from_angle(angle) * self.radius_at(angle) * (0.38 + unit(key + 1) * 0.50);
            let clear = |other: Vec2, gap: f32| other.distance(at) > gap;
            let apart = (self.radius * 0.72).min(19.0) * (1.0 - attempt as f32 / 1_500.0);
            if self.accessible(at)
                && self.height(at) < 5.5
                && at.length() > 9.5
                && self.plots.iter().all(|&plot| clear(plot, 4.6))
                && self.deposits.iter().all(|deposit| clear(deposit.at, 1.5))
                && self
                    .events
                    .iter()
                    .chain(&self.finds)
                    .chain(&self.chests)
                    .chain(&self.buried)
                    .all(|&p| clear(p, 3.0))
                && [
                    self.shrine,
                    self.relic,
                    self.outpost,
                    self.shore_intake,
                    self.trade_pier,
                    self.bottle,
                    self.lookout,
                ]
                .into_iter()
                .all(|p| clear(p, 3.8))
                && self.signs.iter().all(|&other| clear(other, apart))
            {
                self.signs.push(at);
            }
        }
    }

    /// The symbol that comes at each step, first to last.
    pub fn tune(&self) -> [usize; SIGNS] {
        let seed = self.level.index as u32 * 4_099 + 57;
        let mut tune = [0, 1, 2, 3];
        for i in (1..SIGNS).rev() {
            let pick = (unit(seed + i as u32 * 17) * (i + 1) as f32) as usize;
            tune.swap(i, pick.min(i));
        }
        tune
    }

    /// The plate with the given symbol, in a half circle before the gate.
    pub fn plate(&self, symbol: usize) -> Vec2 {
        let spot = [
            Vec2::new(-2.15, 0.35),
            Vec2::new(-0.82, 1.75),
            Vec2::new(0.82, 1.75),
            Vec2::new(2.15, 0.35),
        ][symbol.min(SIGNS - 1)];
        self.islet + spot
    }

    /// The gate itself, at the back of the islet.
    pub fn gate(&self) -> Vec2 {
        self.islet + Vec2::new(0.0, -1.35)
    }

    /// Where a swimmer steps onto the islet.
    pub fn landing(&self) -> Vec2 {
        self.islet + Vec2::new(0.0, 0.6)
    }

    pub(super) fn inside_gate(&self, at: Vec2) -> bool {
        let offset = (at - self.gate()).abs();
        offset.x < 1.45 && offset.y < 0.62
    }

    /// How deep the sea is here above the ground, zero on land.
    pub fn depth(&self, at: Vec2) -> f32 {
        (SEA - self.height(at)).max(0.0)
    }

    /// Open water within Nili's range, clear of the moored trade ship.
    pub fn swimmable(&self, at: Vec2) -> bool {
        let edge = self.shore(at);
        if !at.is_finite() || !(-RANGE..=1.20).contains(&edge) {
            return false;
        }
        if !self.level.has_trading() {
            return true;
        }
        let out = self.trade_pier.normalize_or_zero();
        let offset = at - self.trade_pier;
        let along = offset.dot(out);
        let beside = offset.dot(Vec2::new(out.y, -out.x));
        !((0.8..8.2).contains(&along) && (-1.2..4.3).contains(&beside))
    }

    /// Like [`Terrain::walk`], but the sea is open too.
    pub fn roam(&self, start: Vec2, delta: Vec2, lots: &[Option<Property>]) -> Vec2 {
        Self::stride(start, delta, |at| {
            self.swimmable(at) || self.walkable(at, lots)
        })
    }

    /// Whether `at` is part of the main island, not of the sea or the islet.
    pub fn mainland(&self, at: Vec2) -> bool {
        self.beach(at) > 1.20
    }

    /// A way for Nili. She stays dry where she can and swims where she must.
    pub fn voyage(
        &self,
        start: Vec2,
        goal: Vec2,
        reach: f32,
        lots: &[Option<Property>],
    ) -> Option<Vec<Vec2>> {
        let dry = self.mainland(start) && self.mainland(goal);
        dry.then(|| self.route(start, goal, reach, lots))
            .flatten()
            .or_else(|| {
                Self::find_way(start, goal, reach, |at| {
                    self.swimmable(at) || self.walkable(at, lots)
                })
            })
    }
}

/// What lies on the ground of the sea.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Catch {
    Mussel,
    Coral,
    Pearl,
}

impl Catch {
    pub fn name(self) -> &'static str {
        match self {
            Self::Mussel => "Muscheln",
            Self::Coral => "Koralle",
            Self::Pearl => "Perle",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Mussel => "mussel",
            Self::Coral => "coral",
            Self::Pearl => "pearl",
        }
    }
}

/// Seconds of air for one dive.
pub const AIR: f32 = 11.0;

/// Nili under water. The deeper she is, the longer the way back up takes.
#[derive(Clone, Debug)]
pub struct Dive {
    pub reef: usize,
    pub time: f32,
    /// When the way up began.
    pub rising: Option<f32>,
    ahead: Vec<(f32, Catch)>,
    pub bag: Vec<Catch>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dip {
    Under,
    Found(Catch),
    /// Back at the surface with everything.
    Surfaced,
    /// No air left: the finds sink back.
    Gasped,
}

impl Dive {
    pub fn new(reef: usize, seed: u32) -> Self {
        let mut at = 0.5;
        let mut ahead: Vec<_> = (0..7)
            .map(|n| {
                at += 0.85 + unit(seed + n * 13) * 0.95;
                let catch = if unit(seed + n * 13 + 5) < 0.62 {
                    Catch::Mussel
                } else {
                    Catch::Coral
                };
                (at, catch)
            })
            .collect();
        // The pearl is never the first find and always leaves time for the way up.
        let mut spot = 2 + (unit(seed + 401) * 3.0).min(2.0) as usize;
        while ahead[spot].0 > 6.4 {
            spot -= 1;
        }
        ahead[spot].1 = Catch::Pearl;
        Self {
            reef,
            time: 0.0,
            rising: None,
            ahead,
            bag: Vec::new(),
        }
    }

    pub fn air(&self) -> f32 {
        (1.0 - self.time / AIR).max(0.0)
    }

    /// Seconds from here to the surface.
    fn climb(&self) -> f32 {
        0.7 + self.rising.unwrap_or(self.time) * 0.26
    }

    /// The share of the air that the way up takes.
    pub fn need(&self) -> f32 {
        let left = self
            .rising
            .map_or(self.climb(), |since| self.climb() + since - self.time);
        (left / AIR).max(0.0)
    }

    /// How deep Nili is, from 0 to 1.
    pub fn depth(&self) -> f32 {
        let sunk = |time: f32| 1.0 - (-time * 1.4).exp();
        match self.rising {
            Some(since) => {
                sunk(since) * (1.0 - ((self.time - since) / self.climb()).clamp(0.0, 1.0))
            }
            None => sunk(self.time),
        }
    }

    pub fn surface(&mut self) {
        self.rising.get_or_insert(self.time);
    }

    pub fn step(&mut self, dt: f32) -> Dip {
        self.time += dt;
        if let Some(since) = self.rising
            && self.time >= since + self.climb()
        {
            return Dip::Surfaced;
        }
        if self.time >= AIR {
            return Dip::Gasped;
        }
        if self.rising.is_none()
            && let Some(&(at, catch)) = self.ahead.first()
            && self.time >= at
        {
            self.ahead.remove(0);
            self.bag.push(catch);
            return Dip::Found(catch);
        }
        Dip::Under
    }
}

impl Island {
    pub fn pearl_taken(&self, reef: usize) -> bool {
        self.pearls & 1 << reef != 0
    }

    pub fn pearl_count(&self) -> u16 {
        self.pearls.count_ones() as u16
    }

    pub fn knows_sign(&self, step: usize) -> bool {
        self.signs & 1 << step != 0
    }

    /// What Nili knows about the plates: the symbol of each step, if she saw its stone.
    pub fn known_tune(&self, map: &Terrain) -> [Option<usize>; SIGNS] {
        let tune = map.tune();
        std::array::from_fn(|step| self.knows_sign(step).then_some(tune[step]))
    }
}

/// Steps on a plate. `None` while the tune goes on, otherwise whether the gate opens.
pub fn tread(tune: &[usize; SIGNS], played: &mut Vec<usize>, symbol: usize) -> Option<bool> {
    if tune.get(played.len()) != Some(&symbol) {
        played.clear();
        return Some(false);
    }
    played.push(symbol);
    (played.len() == SIGNS).then_some(true)
}

/// Goods behind the gate.
pub fn hoard(level: Level) -> [(super::Good, u16); 2] {
    let more = level.stage as u16;
    [
        (super::Good::Craft, 8 + more),
        (super::Good::Tools, 4 + more / 2),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adventure::{LEVELS, terrain::HALL_DOOR};

    #[test]
    fn every_island_has_an_islet_reefs_and_stones_that_nili_can_reach() {
        for index in 0..LEVELS {
            let level = Level::at(index);
            let map = Terrain::new(level);
            let name = level.name;
            let lots = vec![None; level.plots()];
            assert_eq!(map.reefs.len(), REEFS, "{name}");
            assert_eq!(map.signs.len(), SIGNS, "{name}");
            let mut sorted = map.tune();
            sorted.sort_unstable();
            assert_eq!(sorted, [0, 1, 2, 3], "{name}");
            // Citizens never reach the islet, because they do not swim.
            assert!(
                map.route(HALL_DOOR, map.landing(), 0.5, &lots).is_none(),
                "{name}"
            );
            let across = map
                .voyage(HALL_DOOR, map.landing(), 0.75, &lots)
                .unwrap_or_else(|| panic!("{name}: kein Weg zum Inselchen"));
            assert!(
                across.iter().any(|&at| map.swimmable(at)) || across.len() == 1,
                "{name}"
            );
            for symbol in 0..SIGNS {
                assert!(map.walkable(map.plate(symbol), &lots), "{name}: {symbol}");
            }
            assert!(!map.walkable(map.gate(), &lots), "{name}");
            for &reef in &map.reefs {
                assert!(map.swimmable(reef) && map.depth(reef) > 0.6, "{name}");
                assert!(map.voyage(HALL_DOOR, reef, 1.0, &lots).is_some(), "{name}");
            }
            for &sign in &map.signs {
                assert!(map.mainland(sign), "{name}");
                assert!(map.route(HALL_DOOR, sign, 1.2, &lots).is_some(), "{name}");
            }
        }
    }

    #[test]
    fn a_careful_diver_brings_the_pearl_up_and_a_greedy_one_loses_it() {
        for seed in 0..400 {
            let mut dive = Dive::new(0, seed * 977);
            // Up with the pearl, after a relaxed second of thought.
            let end = loop {
                let pearl = dive.bag.contains(&Catch::Pearl);
                match dive.step(0.05) {
                    Dip::Surfaced => break true,
                    Dip::Gasped => break false,
                    _ if pearl && dive.time > 1.0 => dive.surface(),
                    _ => {}
                }
            };
            assert!(end && dive.bag.contains(&Catch::Pearl), "{seed}");
            let mut greedy = Dive::new(0, seed * 977);
            let lost = loop {
                match greedy.step(0.05) {
                    Dip::Surfaced => break false,
                    Dip::Gasped => break true,
                    _ => {}
                }
            };
            assert!(lost && greedy.bag.len() >= 4, "{seed}");
        }
        // Whoever waits until the air is as short as the way up is too late.
        let mut late = Dive::new(0, 7);
        while late.air() > late.need() {
            assert_ne!(late.step(0.05), Dip::Gasped);
        }
        late.surface();
        let end = loop {
            match late.step(0.05) {
                Dip::Under | Dip::Found(_) => {}
                end => break end,
            }
        };
        assert_eq!(end, Dip::Gasped);
    }

    #[test]
    fn the_plates_open_the_gate_only_in_the_right_order() {
        let tune = [2, 0, 3, 1];
        let mut played = Vec::new();
        assert_eq!(tread(&tune, &mut played, 2), None);
        assert_eq!(tread(&tune, &mut played, 3), Some(false));
        assert!(played.is_empty());
        assert_eq!(tread(&tune, &mut played, 2), None);
        assert_eq!(tread(&tune, &mut played, 0), None);
        assert_eq!(tread(&tune, &mut played, 3), None);
        assert_eq!(tread(&tune, &mut played, 1), Some(true));
    }
}
