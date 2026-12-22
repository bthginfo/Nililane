//! Street games: short, playful breaks between the errands of a day. Each one asks for
//! something different, from a steady hand while fishing to herding runaway hens, and
//! every region has one that is played nowhere else. They only ever pay; ignoring them
//! costs nothing.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{
    adventure::unit,
    campaign::{CHAPTERS, Chapter, Goal, Region},
    layout::{LOT_SPACING, Layout},
    model::{Phase, QuestState, Town},
    patrons::Keepsake,
};

pub const KINDS: usize = 13;
/// The games that are played in every region.
pub const COMMON: usize = 8;
/// What a region plays: the common games and one of its own.
pub const LOCAL: usize = COMMON + 1;
/// Games that come up on one day.
pub const SLOTS: usize = 3;
/// How long the result stays on the screen.
pub const CURTAIN: f32 = 3.2;
/// Nili joins in from this close.
pub const JOIN: f32 = 1.4;
/// Half the depth of the lane that everything in a game keeps to.
const DEPTH: f32 = 1.25;
/// The day passes slowly while Nili plays.
pub const DAY_PACE: f32 = 0.30;

const WINDOWS: [(f32, f32); SLOTS] = [(0.06, 0.36), (0.36, 0.67), (0.67, 0.95)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Play {
    Fishing,
    Gulls,
    Hide,
    Dig,
    Race,
    Dance,
    Orchard,
    Hens,
    /// Greece: carrying water without spilling it.
    Pitcher,
    /// Rome: remembering an order of tiles.
    Mosaic,
    /// Japan: keeping lanterns alight.
    Lanterns,
    /// The north: snowballs at sliding snowmen.
    Snow,
    /// The oases: watching the lamp with the genie.
    Lamps,
}

impl Play {
    pub const ALL: [Self; KINDS] = [
        Self::Fishing,
        Self::Gulls,
        Self::Hide,
        Self::Dig,
        Self::Race,
        Self::Dance,
        Self::Orchard,
        Self::Hens,
        Self::Pitcher,
        Self::Mosaic,
        Self::Lanterns,
        Self::Snow,
        Self::Lamps,
    ];

    /// The game that only this region plays.
    pub fn of(region: Region) -> Self {
        Self::ALL[COMMON + region as usize]
    }

    /// All games of a region, its own one last.
    pub fn local(region: Region) -> [Self; LOCAL] {
        std::array::from_fn(|n| {
            if n < COMMON {
                Self::ALL[n]
            } else {
                Self::of(region)
            }
        })
    }

    /// Its place among the games of a region.
    pub fn seat(self) -> usize {
        (self as usize).min(COMMON)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fishing => "Angeln",
            Self::Gulls => "Möwenalarm",
            Self::Hide => "Verstecken",
            Self::Dig => "Schatzsuche",
            Self::Race => "Fähnchenlauf",
            Self::Dance => "Tanz im Takt",
            Self::Orchard => "Obstregen",
            Self::Hens => "Ausgebüxt",
            Self::Pitcher => "Volle Krüge",
            Self::Mosaic => "Mosaik",
            Self::Lanterns => "Laternenwacht",
            Self::Snow => "Schneeballschlacht",
            Self::Lamps => "Wunderlampe",
        }
    }

    /// One sentence that is enough to start playing.
    pub fn rule(self) -> &'static str {
        match self {
            Self::Fishing => "Zieh, wenn der Zeiger im hellen Feld steht!",
            Self::Gulls => "Lauf zu den Möwen, bevor sie die Fische klauen!",
            Self::Hide => "Such die Kinder in den Körben. Heiß heißt ganz nah!",
            Self::Dig => "Grab! Die Zahl sagt, wie viele Felder es noch sind.",
            Self::Race => "Lauf die Fähnchen der Reihe nach ab!",
            Self::Dance => "Klatsch, wenn die Note im Kreis ist!",
            Self::Orchard => "Fang das Obst auf, aber nicht das faule!",
            Self::Hens => "Treib die Hühner in den Kreis!",
            Self::Pitcher => {
                "Hol Wasser am Brunnen und trag es zum Pfeil. Langsam, sonst schwappt es!"
            }
            Self::Mosaic => "Merk dir die Steine und tritt sie in dieser Reihenfolge!",
            Self::Lanterns => "Lauf zu Laternen, die flackern! Auch dunkle gehen wieder an.",
            Self::Snow => "Wirf, kurz bevor ein Schneemann vor dir ist!",
            Self::Lamps => "Schau genau hin: In welcher Lampe steckt der Geist?",
        }
    }

    /// The label of the button that acts in the game, if it has one.
    pub fn verb(self) -> Option<&'static str> {
        match self {
            Self::Fishing => Some("Ziehen"),
            Self::Hide => Some("Nachsehen"),
            Self::Dig => Some("Graben"),
            Self::Dance => Some("Klatschen"),
            Self::Mosaic => Some("Auftreten"),
            Self::Snow => Some("Werfen"),
            Self::Lamps => Some("Reiben"),
            _ => None,
        }
    }

    /// The picture on markers and in lists.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Fishing => "play_fishing",
            Self::Gulls => "play_gulls",
            Self::Hide => "play_hide",
            Self::Dig => "play_dig",
            Self::Race => "play_race",
            Self::Dance => "play_dance",
            Self::Orchard => "play_orchard",
            Self::Hens => "play_hens",
            Self::Pitcher => "play_pitcher",
            Self::Mosaic => "play_mosaic",
            Self::Lanterns => "play_lanterns",
            Self::Snow => "play_snow",
            Self::Lamps => "play_lamps",
        }
    }

    /// The quest „Beim Angeln gewinnen“.
    pub fn quest(self) -> &'static str {
        match self {
            Self::Fishing => "Am Steg angeln",
            Self::Gulls => "Möwen verscheuchen",
            Self::Hide => "Verstecken spielen",
            Self::Dig => "Einen Schatz ausgraben",
            Self::Race => "Den Fähnchenlauf schaffen",
            Self::Dance => "Im Takt tanzen",
            Self::Orchard => "Obst auffangen",
            Self::Hens => "Hühner einfangen",
            Self::Pitcher => "Volle Krüge tragen",
            Self::Mosaic => "Ein Mosaik nachlaufen",
            Self::Lanterns => "Laternen hüten",
            Self::Snow => "Schneemänner treffen",
            Self::Lamps => "Den Lampengeist finden",
        }
    }

    fn seconds(self) -> f32 {
        match self {
            Self::Fishing => 40.0,
            Self::Gulls => 24.0,
            Self::Hide => 45.0,
            Self::Dig => 45.0,
            Self::Race => 46.0,
            Self::Dance => 16.0,
            Self::Orchard => 25.0,
            Self::Hens => 40.0,
            Self::Pitcher => 34.0,
            Self::Mosaic => 52.0,
            Self::Lanterns => 26.0,
            Self::Snow => 32.0,
            Self::Lamps => 50.0,
        }
    }

    /// Nili stands still and the button does the work.
    pub fn standing(self) -> bool {
        matches!(self, Self::Fishing | Self::Dance)
    }
}

/// Coins and renown for one, two and three stars.
pub const PRIZES: [(u32, u32); 4] = [(1, 0), (4, 1), (7, 1), (11, 2)];

/// A game that is on right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offer {
    pub slot: usize,
    pub play: Play,
    pub at: Vec2,
}

/// Every harbor has its own order; all nine games come up before one returns. Later
/// rounds are mixed anew, and the game of the region never waits longer than a day.
fn order(chapter: usize, round: usize) -> [Play; LOCAL] {
    let local = Play::local(CHAPTERS[chapter].region);
    let mut order: [Play; LOCAL] = std::array::from_fn(|n| {
        if n < COMMON {
            local[n * 3 % COMMON]
        } else {
            local[n]
        }
    });
    for turn in 0..=round {
        let last: [Play; SLOTS] = std::array::from_fn(|n| order[LOCAL - SLOTS + n]);
        if chapter + turn > 0 {
            crate::tips::shuffle(&mut order[..COMMON], (chapter * 977 + turn * 53) as u32);
        }
        if turn > 0 {
            // What was just played comes last.
            order.sort_by_key(|play| last.contains(play));
        }
        let own = order.iter().position(|play| play.seat() == COMMON);
        // The very first morning in Greece stays with what everybody knows.
        let first = if chapter + turn == 0 {
            SLOTS
        } else {
            chapter % SLOTS
        };
        if let Some(own) = own {
            order.swap(own, first);
        }
    }
    order
}

/// The games of one day. They change daily, and a quest gets its game every day.
pub fn plan(town: &Town, chapter: &Chapter) -> [Play; SLOTS] {
    let start = (town.day as usize - 1) * SLOTS;
    let order = order(town.chapter, start / LOCAL);
    let mut plays = std::array::from_fn(|slot| order[start % LOCAL + slot]);
    let wanted = town
        .quests(chapter)
        .into_iter()
        .find_map(|(goal, state)| match goal {
            Goal::Play(play, _) if state == QuestState::Active => Some(play),
            _ => None,
        });
    if let Some(play) = wanted
        && !plays.contains(&play)
    {
        // It takes turns between the slots, so the other games keep coming up too.
        plays[2 - town.day as usize % SLOTS] = play;
    }
    plays
}

pub fn offer(town: &Town, chapter: &Chapter) -> Option<Offer> {
    let Phase::Open(day) = &town.phase else {
        return None;
    };
    let fraction = day.seconds / chapter.day_seconds();
    let slot = WINDOWS
        .iter()
        .position(|&(from, to)| (from..to).contains(&fraction))?;
    if day.games_played & 1 << slot != 0 {
        return None;
    }
    let play = rehearsal().unwrap_or_else(|| plan(town, chapter)[slot]);
    Some(Offer {
        slot,
        play,
        at: place(play, town, slot, chapter.layout),
    })
}

/// Lets a developer try one game: `NILILANE_PLAY=3` offers nothing but the fourth.
fn rehearsal() -> Option<Play> {
    if !cfg!(debug_assertions) {
        return None;
    }
    static CHOICE: std::sync::OnceLock<Option<Play>> = std::sync::OnceLock::new();
    *CHOICE.get_or_init(|| {
        let index: usize = std::env::var("NILILANE_PLAY").ok()?.parse().ok()?;
        Play::ALL.get(index).copied()
    })
}

/// How far the lane reaches to both sides.
fn reach(layout: Layout) -> f32 {
    (layout.width() as f32 - 1.0) * LOT_SPACING * 0.5 + 0.7
}

fn place(play: Play, town: &Town, slot: usize, layout: Layout) -> Vec2 {
    if play == Play::Fishing {
        return Vec2::new(
            crate::world::route_position(crate::errands::Stop::Pier, layout).x,
            6.0,
        );
    }
    if rehearsal().is_some() {
        return Vec2::ZERO;
    }
    let seed = town.chapter as u32 * 71 + town.day * 29 + slot as u32 * 7;
    let side = if unit(seed) < 0.5 { -1.0 } else { 1.0 };
    Vec2::new(side * (0.15 + 0.35 * unit(seed + 1)) * reach(layout), 0.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Gull,
    Basket,
    OpenBasket,
    Child,
    Mound,
    Hole,
    Treasure,
    Flag,
    NextFlag,
    Fruit,
    GoldFruit,
    Rotten,
    Hen,
    Pen,
    Float,
    Fish,
    Drum,
    Spring,
    Vat,
    Jug,
    Puddle,
    Tile(u8),
    Lantern,
    DarkLantern,
    Snowman,
    GoldSnowman,
    Snowball,
    SnowPile,
    Lamp,
    Genie,
}

/// Something that lies, stands or flies about in the lane for a game.
#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub thing: Thing,
    pub at: Vec2,
    pub height: f32,
    pub yaw: f32,
    pub size: f32,
    /// Runs while something happens to it.
    pub age: f32,
    /// Shooed, caught, opened or dug up.
    pub done: bool,
    drive: Vec2,
}

impl Bit {
    fn new(thing: Thing, at: Vec2) -> Self {
        Self {
            thing,
            at,
            height: 0.0,
            yaw: 0.0,
            size: 1.0,
            age: 0.0,
            done: false,
            drive: Vec2::ZERO,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Good,
    Great,
    Miss,
    Tap,
}

/// A short word over the scene.
#[derive(Clone, Debug)]
pub struct Cheer {
    pub at: Vec3,
    pub text: String,
    pub tone: Tone,
}

/// What the gauge of the game card shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Gauge {
    None,
    /// A pointer running over a bar with a good and a golden zone.
    Sweep {
        pointer: f32,
        good: (f32, f32),
        gold: (f32, f32),
    },
    /// 0 is freezing, 1 is burning hot.
    Warm(f32),
    /// How high the water swings in the jug; above [`BRIM`] it spills.
    Slosh(f32),
    /// Notes on their way to the ring at 0; everything up to 1 is visible.
    Notes(Vec<f32>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Line {
    /// Waiting for a bite this much longer.
    Wait(f32),
    /// Something pulls; the pointer has been running this long.
    Bite(f32),
    /// The catch is shown.
    Show(f32),
}

/// Games in which first something is shown and then Nili has to answer.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    /// Shown for this long; negative while still waiting.
    Show(f32),
    Answer,
    Rest(f32),
}

pub struct Round {
    pub play: Play,
    pub slot: usize,
    pub bits: Vec<Bit>,
    pub score: u32,
    pub age: f32,
    /// Time since the end, once it is over.
    pub over: Option<f32>,
    /// Paid out already.
    pub paid: bool,
    centre: Vec2,
    reach: f32,
    seed: u32,
    /// Casts, digs, gates or fruits so far.
    count: u32,
    line: Line,
    notes: Vec<(f32, bool)>,
    secret: usize,
    busy: f32,
    /// Whether the button does something where Nili stands.
    pub near: bool,
    limit: f32,
    turn: Turn,
    /// The tiles in their order, or the place of every lamp.
    row: Vec<usize>,
    /// Two lamps changing places, and how far they are.
    swap: Option<(usize, usize, f32)>,
    /// Water in the jug, 0 to 1.
    fill: f32,
    wave: f32,
    last: Vec2,
}

const DIG_COLUMNS: usize = 5;
const DIG_ROWS: usize = 3;
pub const DIGS: u32 = 6;
const CASTS: u32 = 4;
const GULLS: u32 = 8;
const CHILDREN: u32 = 3;
const HENS: u32 = 3;
const FLAGS: u32 = 8;
const FRUITS: u32 = 18;
const PEN: f32 = 1.15;
/// Nili can look into a basket from this close.
const LOOK: f32 = 1.25;
const JUGS: u32 = 5;
/// Water that swings higher than this spills.
pub const BRIM: f32 = 0.62;
pub const TILES: usize = 6;
/// Every tile lights up for this long.
const BEAT: f32 = 0.66;
const LANTERNS: usize = 6;
/// With less oil than this a lantern flickers.
pub const FLICKER: f32 = 0.42;
const SNOWMEN: u32 = 14;
/// Time a snowball is in the air, however far Nili stands away.
const FLIGHT: f32 = 0.42;
/// Snowmen slide along the far side of the lane.
const SLIDE: f32 = -1.15;
const LAMPS: usize = 4;
const LAMP_GAP: f32 = 1.9;

impl Round {
    pub fn new(offer: Offer, layout: Layout, seed: u32) -> Self {
        let play = offer.play;
        let mut round = Self {
            play,
            slot: offer.slot,
            bits: Vec::new(),
            score: 0,
            age: 0.0,
            over: None,
            paid: false,
            centre: offer.at,
            reach: reach(layout),
            seed: seed.wrapping_mul(2_654_435) % 65_521,
            count: 0,
            line: Line::Wait(1.4),
            notes: Vec::new(),
            secret: 0,
            busy: 0.0,
            near: true,
            limit: play.seconds(),
            turn: Turn::Show(-0.7),
            row: Vec::new(),
            swap: None,
            fill: 0.0,
            wave: 0.0,
            last: offer.at,
        };
        // Games that need room move away from the ends of the lane.
        let room = |half: f32| (round.reach - half).max(0.0);
        let x = offer.at.x;
        match play {
            Play::Fishing => {
                let mut float = Bit::new(Thing::Float, offer.at + Vec2::new(0.9, 1.3));
                float.height = -0.4;
                round.bits.push(float);
            }
            Play::Gulls | Play::Orchard => {
                round.centre.x = x.clamp(-room(4.4), room(4.4));
            }
            Play::Hide => {
                let half = 5.4_f32.min(round.reach);
                round.centre.x = x.clamp(-room(half), room(half));
                for n in 0..8 {
                    let t = n as f32 / 7.0 * 2.0 - 1.0;
                    let z = if n % 2 == 0 { -1.12 } else { 0.78 };
                    let at = Vec2::new(round.centre.x + t * half, z);
                    round.bits.push(Bit::new(Thing::Basket, at));
                }
                round.secret = round.pick(8, 3);
            }
            Play::Dig => {
                round.centre.x = x.clamp(-room(3.0), room(3.0));
                for n in 0..DIG_COLUMNS * DIG_ROWS {
                    let (column, row) = (n % DIG_COLUMNS, n / DIG_COLUMNS);
                    let at = Vec2::new(
                        round.centre.x + (column as f32 - 2.0) * 1.35,
                        (row as f32 - 1.0) * 1.12,
                    );
                    let mut mound = Bit::new(Thing::Mound, at);
                    mound.yaw = round.roll(n as u32 + 40) * TAU;
                    round.bits.push(mound);
                }
                round.secret = round.pick(DIG_COLUMNS * DIG_ROWS, 5);
            }
            Play::Race => {
                let mut way = if x > 0.0 { -1.0 } else { 1.0 };
                let mut at = x;
                let mut length = 0.0;
                let mut last = offer.at;
                for n in 0..FLAGS {
                    if (at + way * 2.7).abs() > round.reach {
                        way = -way;
                    }
                    at += way * 2.7;
                    let flag = Vec2::new(at, if n % 2 == 0 { -1.05 } else { 1.05 });
                    length += last.distance(flag);
                    last = flag;
                    round.bits.push(Bit::new(Thing::Flag, flag));
                }
                round.bits[0].thing = Thing::NextFlag;
                // A good run is a little slower than Nili's top speed.
                round.limit = length / 5.4 * 2.2 + 4.0;
            }
            Play::Dance => {
                let mut at = 2.0;
                for n in 0..16 {
                    round.notes.push((at, false));
                    // Now and then two quick claps.
                    let quick = n % 4 == 2 && round.roll(n + 60) < 0.7;
                    at += if quick { 0.42 } else { 0.84 };
                }
                round.limit = at + 0.6;
                for side in [-1.0, 1.0] {
                    round.bits.push(Bit::new(
                        Thing::Drum,
                        offer.at + Vec2::new(side * 1.1, 0.35),
                    ));
                }
            }
            Play::Hens => {
                let side = if x > 0.0 { 1.0 } else { -1.0 };
                round.centre = Vec2::new(side * (round.reach - PEN - 0.2), 0.0);
                round.bits.push(Bit::new(Thing::Pen, round.centre));
                for n in 0..HENS {
                    let mut hen = Bit::new(
                        Thing::Hen,
                        Vec2::new(
                            (round.centre.x - side * (4.4 + n as f32 * 1.3))
                                .clamp(-round.reach + 0.6, round.reach - 0.6),
                            round.roll(n + 9) * 1.8 - 0.9,
                        ),
                    );
                    hen.yaw = round.roll(n + 19) * TAU;
                    round.bits.push(hen);
                }
            }
            Play::Pitcher => {
                let half = 4.3_f32.min(round.reach);
                round.centre.x = x.clamp(-room(half), room(half));
                let side = if x > 0.0 { 1.0 } else { -1.0 };
                let from = round.centre.x + side * half;
                round
                    .bits
                    .push(Bit::new(Thing::Spring, Vec2::new(from, -0.55)));
                for (n, far) in [0.42, 0.70, 0.98].into_iter().enumerate() {
                    let z = if n % 2 == 0 { 0.35 } else { -1.10 };
                    let at = Vec2::new(from - side * far * 2.0 * half, z);
                    round.bits.push(Bit::new(Thing::Vat, at));
                }
                round.secret = 1;
            }
            Play::Mosaic => {
                round.centre.x = x.clamp(-room(2.4), room(2.4));
                for n in 0..TILES {
                    let at = Vec2::new(
                        round.centre.x + ((n % 3) as f32 - 1.0) * 1.8,
                        // The houses in front would hide a row further down.
                        (n / 3) as f32 * 1.4 - 1.15,
                    );
                    round.bits.push(Bit::new(Thing::Tile(n as u8), at));
                }
                round.lay_order();
            }
            Play::Lanterns => {
                let half = 4.6_f32.min(round.reach);
                round.centre.x = x.clamp(-room(half), room(half));
                for n in 0..LANTERNS {
                    let t = n as f32 / (LANTERNS - 1) as f32 * 2.0 - 1.0;
                    let z = if n % 2 == 0 { -1.10 } else { 0.50 };
                    let at = Vec2::new(round.centre.x + t * half, z);
                    let mut lantern = Bit::new(Thing::Lantern, at);
                    // They burn down one after the other, not all at once.
                    lantern.size = 0.62 + 0.38 * round.roll(n as u32 + 5);
                    round.bits.push(lantern);
                }
            }
            Play::Snow => {
                round.centre.x = x.clamp(-room(4.6), room(4.6));
            }
            Play::Lamps => {
                let half = LAMP_GAP * 1.5 + 0.4;
                round.centre.x = x.clamp(-room(half), room(half));
                round.row = (0..LAMPS).collect();
                for n in 0..LAMPS {
                    let at = round.lamp_place(n);
                    round.bits.push(Bit::new(Thing::Lamp, at));
                }
                round.bits.push(Bit::new(Thing::Genie, round.centre));
                round.hide_genie();
            }
        }
        round
    }

    fn roll(&self, n: u32) -> f32 {
        unit(self.seed.wrapping_add(n.wrapping_mul(131)))
    }

    fn pick(&self, choices: usize, n: u32) -> usize {
        ((self.roll(n) * choices as f32) as usize).min(choices - 1)
    }

    pub fn left(&self) -> f32 {
        (self.limit - self.age).max(0.0)
    }

    /// The share of the time that is left.
    pub fn sand(&self) -> f32 {
        (self.left() / self.limit).clamp(0.0, 1.0)
    }

    /// The scores for one, two and three stars.
    pub fn steps(&self) -> [u32; 3] {
        match self.play {
            Play::Fishing => [1, 4, 6],
            Play::Gulls => [3, 5, 7],
            Play::Hide => [1, 2, 3],
            Play::Dig => [1, 2, 3],
            Play::Race => [1, 2, 3],
            Play::Dance => [10, 18, 25],
            Play::Orchard => [5, 9, 13],
            Play::Hens => [1, 2, 3],
            Play::Pitcher => [18, 33, 43],
            Play::Mosaic => [1, 2, 3],
            Play::Lanterns => [2, 4, 6],
            Play::Snow => [3, 6, 9],
            Play::Lamps => [1, 2, 3],
        }
    }

    pub fn stars(&self) -> u8 {
        self.steps()
            .iter()
            .filter(|&&step| self.score >= step)
            .count() as u8
    }

    /// What has been reached so far, in words.
    pub fn standing(&self) -> String {
        match self.play {
            Play::Fishing => format!("Wurf {} von {CASTS}", (self.count + 1).min(CASTS)),
            Play::Gulls => format!("{} verscheucht", self.score),
            Play::Hide => format!("{} von {CHILDREN} gefunden", self.score),
            Play::Dig => match DIGS - self.count.min(DIGS) {
                1 => "Noch 1 Versuch".into(),
                left => format!("Noch {left} Versuche"),
            },
            Play::Race => format!("Fähnchen {} von {FLAGS}", self.count),
            Play::Dance | Play::Snow if self.score == 1 => "1 Punkt".into(),
            Play::Dance => format!("{} Punkte", self.score),
            Play::Orchard => format!("{} im Korb", self.score),
            Play::Hens => format!("{} von {HENS} im Kreis", self.score),
            Play::Pitcher => format!(
                "Krug {} von {JUGS} · {} Liter",
                (self.count + 1).min(JUGS),
                self.score
            ),
            Play::Mosaic => match self.turn {
                Turn::Answer => format!("Stein {} von {}", self.count + 1, self.row.len()),
                _ => format!("Schau zu: {} Steine", self.row.len()),
            },
            Play::Lanterns => format!("{} von {LANTERNS} leuchten", self.alight()),
            Play::Snow => format!("{} Punkte", self.score),
            Play::Lamps => match self.turn {
                Turn::Answer => "Welche Lampe ist es?".into(),
                _ => format!("Runde {} von 3", (self.count + 1).min(3)),
            },
        }
    }

    pub fn gauge(&self, nili: Vec2) -> Gauge {
        if self.over.is_some() {
            return Gauge::None;
        }
        match (self.play, self.line) {
            (Play::Fishing, Line::Bite(time)) => {
                let (good, gold) = self.zones();
                Gauge::Sweep {
                    pointer: self.pointer(time),
                    good,
                    gold,
                }
            }
            (Play::Hide, _) => {
                let near = self.bits[self.secret].at.distance(nili);
                Gauge::Warm((1.0 - (near - 0.7) / 6.0).clamp(0.0, 1.0))
            }
            (Play::Pitcher, _) => Gauge::Slosh(if self.fill > 0.0 { self.wave } else { 0.0 }),
            (Play::Dance, _) => Gauge::Notes(
                self.notes
                    .iter()
                    .filter(|(at, hit)| !hit && *at > self.age - 0.22)
                    .map(|(at, _)| (at - self.age) / 2.0)
                    .filter(|&x| x < 1.0)
                    .collect(),
            ),
            _ => Gauge::None,
        }
    }

    fn pointer(&self, time: f32) -> f32 {
        let pace = 0.62 + 0.13 * self.count as f32;
        1.0 - ((time * pace).fract() * 2.0 - 1.0).abs()
    }

    fn zones(&self) -> ((f32, f32), (f32, f32)) {
        let half = [0.17, 0.14, 0.12, 0.10][self.count.min(3) as usize];
        let middle = 0.35 + self.roll(self.count + 80) * 0.45;
        (
            (middle - half, middle + half),
            (middle - half * 0.35, middle + half * 0.35),
        )
    }

    fn closest(&self, thing: Thing, nili: Vec2, within: f32) -> Option<usize> {
        self.bits
            .iter()
            .enumerate()
            .filter(|(_, bit)| bit.thing == thing && !bit.done)
            .map(|(n, bit)| (n, bit.at.distance(nili)))
            .filter(|&(_, far)| far <= within)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(n, _)| n)
    }

    fn in_reach(&self, nili: Vec2) -> bool {
        match self.play {
            Play::Hide => self.closest(Thing::Basket, nili, LOOK).is_some(),
            Play::Mosaic => self.tile(nili).is_some(),
            Play::Lamps => self.closest(Thing::Lamp, nili, LOOK).is_some(),
            _ => true,
        }
    }

    /// The strip of street that the houses in front must not hide: x and z of its middle
    /// and half its width.
    pub fn stage(&self) -> Option<(Vec2, f32)> {
        (self.play == Play::Mosaic).then(|| (Vec2::new(self.centre.x, 0.35), 1.9))
    }

    /// Where Nili waits while something is shown, so that she hides nothing.
    pub fn watching(&self) -> Option<Vec2> {
        if self.over.is_some() || !matches!(self.turn, Turn::Show(_)) {
            return None;
        }
        match self.play {
            Play::Mosaic => {
                let left = self.centre.x - 3.1;
                let x = if left < -self.reach {
                    self.centre.x + 3.1
                } else {
                    left
                };
                Some(Vec2::new(x, -0.5))
            }
            Play::Lamps => Some(Vec2::new(self.centre.x, -1.40)),
            _ => None,
        }
    }

    /// An arrow in the air over the thing that needs Nili now, with its height.
    pub fn arrow(&self) -> Option<(Vec2, f32)> {
        if self.over.is_some() {
            return None;
        }
        match self.play {
            Play::Pitcher => self
                .beacon()
                .map(|at| (at, if self.fill > 0.0 { 1.20 } else { 0.90 })),
            Play::Lanterns => self
                .bits
                .iter()
                .filter(|bit| !bit.done && bit.size < FLICKER)
                .min_by(|a, b| a.size.total_cmp(&b.size))
                .map(|bit| (bit.at, 1.08)),
            _ => None,
        }
    }

    /// The place that shines out to Nili: where to run next.
    pub fn beacon(&self) -> Option<Vec2> {
        match self.play {
            Play::Pitcher if self.over.is_none() => {
                Some(self.bits[if self.fill > 0.0 { self.secret } else { 0 }].at)
            }
            _ => self
                .bits
                .iter()
                .find(|bit| matches!(bit.thing, Thing::NextFlag | Thing::Treasure))
                .map(|bit| bit.at),
        }
    }

    /// How brightly something shines, 0 to 1.
    pub fn shine(&self, bit: &Bit) -> f32 {
        match bit.thing {
            Thing::Lantern if bit.size < FLICKER && (self.age * 5.0).fract() < 0.45 => 0.15,
            Thing::Lantern => 0.30 + 0.70 * bit.size,
            Thing::Tile(_) if bit.done => 1.0,
            Thing::Genie if !bit.done => 0.8,
            _ => 0.0,
        }
    }

    fn alight(&self) -> u32 {
        self.bits
            .iter()
            .filter(|bit| bit.thing == Thing::Lantern)
            .count() as u32
    }

    /// Whether Nili is digging, looking into a basket or pulling at the rod.
    pub fn busy(&self) -> bool {
        self.busy > 0.0
    }

    /// Lets the game run on. `act` is the button, pressed in this very moment.
    pub fn step(&mut self, nili: Vec2, act: bool, dt: f32) -> Vec<Cheer> {
        if let Some(over) = &mut self.over {
            *over += dt;
            for bit in &mut self.bits {
                bit.age += dt;
            }
            return Vec::new();
        }
        self.age += dt;
        self.near = self.in_reach(nili);
        self.busy = (self.busy - dt).max(0.0);
        for bit in &mut self.bits {
            bit.age += dt;
        }
        let mut cheers = Vec::new();
        let mut say = |at: Vec2, height: f32, text: String, tone: Tone| {
            cheers.push(Cheer {
                at: Vec3::new(at.x, height, at.y),
                text,
                tone,
            });
        };
        let ended = match self.play {
            Play::Fishing => self.fish(act, dt, &mut say),
            Play::Gulls => self.shoo(nili, dt, &mut say),
            Play::Hide => self.seek(nili, act, &mut say),
            Play::Dig => self.dig(nili, act, &mut say),
            Play::Race => self.race(nili, &mut say),
            Play::Dance => self.dance(nili, act, &mut say),
            Play::Orchard => self.pluck(nili, dt, &mut say),
            Play::Hens => self.herd(nili, dt, &mut say),
            Play::Pitcher => self.pour(nili, dt, &mut say),
            Play::Mosaic => self.tread(nili, act, dt, &mut say),
            Play::Lanterns => self.kindle(nili, dt, &mut say),
            Play::Snow => self.throw(nili, act, dt, &mut say),
            Play::Lamps => self.rub(nili, act, dt, &mut say),
        };
        self.last = nili;
        if ended || self.left() <= 0.0 {
            // Most of the flags are worth a star, even if time ran out.
            if self.play == Play::Race && self.score == 0 && self.count >= 5 {
                self.score = 1;
            }
            if self.play == Play::Lanterns {
                self.score = self.alight();
            }
            self.over = Some(0.0);
        }
        cheers
    }

    fn fish(&mut self, act: bool, dt: f32, say: &mut impl FnMut(Vec2, f32, String, Tone)) -> bool {
        let float = self.bits[0].at;
        self.line = match self.line {
            Line::Wait(left) if left > dt => {
                self.bits.truncate(1);
                self.bits[0].height = -0.4 + (self.age * 2.6).sin() * 0.025;
                Line::Wait(left - dt)
            }
            Line::Wait(_) => {
                say(float, 0.5, "Es beißt!".into(), Tone::Tap);
                Line::Bite(0.0)
            }
            Line::Bite(time) => {
                self.bits[0].height = -0.5 + (self.age * 21.0).sin() * 0.05;
                let (good, gold) = self.zones();
                let pointer = self.pointer(time);
                let within = |(from, to): (f32, f32)| (from..=to).contains(&pointer);
                if act || time > 5.5 {
                    let won = if act && within(gold) {
                        2
                    } else {
                        u32::from(act && within(good))
                    };
                    self.score += won;
                    self.busy = 0.5;
                    if won == 0 {
                        say(float, 0.6, "Entwischt …".into(), Tone::Miss);
                    } else {
                        let mut fish = Bit::new(Thing::Fish, float);
                        fish.size = if won == 2 { 1.35 } else { 0.95 };
                        self.bits.push(fish);
                        let (text, tone) = if won == 2 {
                            ("Prachtfisch!", Tone::Great)
                        } else {
                            ("Gefangen!", Tone::Good)
                        };
                        say(float, 1.3, text.into(), tone);
                    }
                    Line::Show(1.3)
                } else {
                    Line::Bite(time + dt)
                }
            }
            Line::Show(left) if left > dt => {
                if let Some(fish) = self.bits.get_mut(1) {
                    let t = (fish.age / 1.1).min(1.0);
                    fish.at = float.lerp(self.centre, t);
                    fish.height = -0.3 + (t * std::f32::consts::PI).sin() * 1.9 + t * 0.7;
                    fish.yaw = t * 5.0;
                }
                Line::Show(left - dt)
            }
            Line::Show(_) => {
                self.count += 1;
                Line::Wait(0.7 + self.roll(self.count + 30) * 1.3)
            }
        };
        self.count >= CASTS
    }

    fn shoo(&mut self, nili: Vec2, dt: f32, say: &mut impl FnMut(Vec2, f32, String, Tone)) -> bool {
        if self.count < GULLS && self.age > 0.5 + self.count as f32 * 2.2 {
            // Gulls prefer places away from Nili.
            let spots = (0..4).map(|n| {
                let k = self.count * 9 + n * 2;
                self.centre
                    + Vec2::new(
                        self.roll(k) * 8.4 - 4.2,
                        (self.roll(k + 1) * 2.0 - 1.0) * DEPTH * 0.9,
                    )
            });
            let at = spots
                .max_by(|a, b| {
                    let far = |p: &Vec2| p.distance(nili).min(4.5);
                    far(a).total_cmp(&far(b))
                })
                .unwrap_or(self.centre);
            let mut gull = Bit::new(Thing::Gull, at);
            gull.yaw = self.roll(self.count + 70) * TAU;
            self.bits.push(gull);
            self.count += 1;
        }
        let patience = 4.4 - 0.16 * self.count as f32;
        for gull in &mut self.bits {
            if gull.done {
                // Up and away over the roofs.
                gull.height += dt * 3.4;
                gull.at += gull.drive * dt * 3.0;
            } else {
                gull.height = (1.0 - gull.age / 0.45).max(0.0).powi(2) * 2.6;
                let shooed = gull.age > 0.3 && gull.at.distance(nili) < 1.05;
                if shooed || gull.age > patience {
                    gull.done = true;
                    gull.age = 0.0;
                    gull.drive = (gull.at - nili).normalize_or(Vec2::X);
                    gull.yaw = gull.drive.x.atan2(gull.drive.y);
                    if shooed {
                        self.score += 1;
                        say(gull.at, 1.0, "Husch!".into(), Tone::Good);
                    } else {
                        say(gull.at, 1.0, "Geklaut …".into(), Tone::Miss);
                    }
                }
            }
        }
        self.bits.retain(|gull| !gull.done || gull.age < 1.6);
        self.count >= GULLS && self.bits.is_empty()
    }

    fn seek(
        &mut self,
        nili: Vec2,
        act: bool,
        say: &mut impl FnMut(Vec2, f32, String, Tone),
    ) -> bool {
        if act
            && self.busy <= 0.0
            && let Some(at) = self.closest(Thing::Basket, nili, LOOK)
        {
            self.busy = 0.45;
            let place = self.bits[at].at;
            self.bits[at].thing = Thing::OpenBasket;
            if at == self.secret {
                self.score += 1;
                let mut child = Bit::new(Thing::Child, place + Vec2::Y * 0.35);
                child.yaw = 0.2;
                self.bits.retain(|bit| bit.thing != Thing::Child);
                self.bits.push(child);
                if self.score < CHILDREN {
                    say(place, 1.5, "Gefunden!".into(), Tone::Great);
                    // The next child hides anew, never in the same basket.
                    for basket in &mut self.bits {
                        if basket.thing == Thing::OpenBasket {
                            basket.thing = Thing::Basket;
                        }
                    }
                    let hop = 3 + self.pick(3, self.score + 50);
                    self.secret = (at + hop) % 8;
                }
            } else {
                say(place, 1.1, "Leer".into(), Tone::Miss);
            }
        }
        self.score >= CHILDREN
    }

    fn dig(
        &mut self,
        nili: Vec2,
        act: bool,
        say: &mut impl FnMut(Vec2, f32, String, Tone),
    ) -> bool {
        if act
            && self.busy <= 0.0
            && let Some(at) = self.closest(Thing::Mound, nili, 0.95)
        {
            self.busy = 0.5;
            self.count += 1;
            let place = self.bits[at].at;
            self.bits[at].done = true;
            if at == self.secret {
                self.bits[at].thing = Thing::Treasure;
                self.bits[at].age = 0.0;
                self.bits[at].yaw = 0.0;
                self.score = match self.count {
                    0..=4 => 3,
                    5 => 2,
                    _ => 1,
                };
                say(place, 1.2, "Der Schatz!".into(), Tone::Great);
                return true;
            }
            self.bits[at].thing = Thing::Hole;
            let steps = |n: usize| (n % DIG_COLUMNS, n / DIG_COLUMNS);
            let (a, b) = (steps(at), steps(self.secret));
            let far = a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
            say(
                place,
                0.9,
                if far == 1 {
                    "Noch 1 Feld!".into()
                } else {
                    format!("Noch {far} Felder")
                },
                Tone::Tap,
            );
            self.bits[at].size = far as f32;
        }
        self.count >= DIGS
    }

    fn race(&mut self, nili: Vec2, say: &mut impl FnMut(Vec2, f32, String, Tone)) -> bool {
        let next = self.count as usize;
        if self.bits[next].at.distance(nili) < 0.85 {
            self.bits[next].done = true;
            self.bits[next].thing = Thing::Flag;
            self.bits[next].age = 0.0;
            self.count += 1;
            say(
                self.bits[next].at,
                1.3,
                format!("{}", self.count),
                Tone::Good,
            );
            if self.count == FLAGS {
                self.score = match self.sand() {
                    left if left > 0.42 => 3,
                    left if left > 0.20 => 2,
                    _ => 1,
                };
                return true;
            }
            self.bits[next + 1].thing = Thing::NextFlag;
        }
        false
    }

    fn dance(
        &mut self,
        nili: Vec2,
        act: bool,
        say: &mut impl FnMut(Vec2, f32, String, Tone),
    ) -> bool {
        if act {
            self.busy = 0.0;
            let age = self.age;
            let hit = self
                .notes
                .iter_mut()
                .filter(|(at, hit)| !hit && (at - age).abs() < 0.20)
                .min_by(|a, b| (a.0 - age).abs().total_cmp(&(b.0 - age).abs()));
            if let Some((at, hit)) = hit {
                *hit = true;
                let perfect = (*at - age).abs() < 0.10;
                self.score += 1 + u32::from(perfect);
                let (text, tone) = if perfect {
                    ("Perfekt!", Tone::Great)
                } else {
                    ("Gut!", Tone::Good)
                };
                say(nili, 1.9, text.into(), tone);
            } else {
                say(nili, 1.9, "Daneben".into(), Tone::Miss);
            }
        }
        false
    }

    fn pluck(
        &mut self,
        nili: Vec2,
        dt: f32,
        say: &mut impl FnMut(Vec2, f32, String, Tone),
    ) -> bool {
        const PAUSE: f32 = 1.15;
        const FALL: f32 = 1.55;
        if self.count < FRUITS && self.age > 0.4 + self.count as f32 * PAUSE {
            let thing = match self.count % 9 {
                3 | 7 => Thing::Rotten,
                5 => Thing::GoldFruit,
                _ => Thing::Fruit,
            };
            let last = self.bits.last().map_or(self.centre, |bit| bit.at);
            // Never further than Nili can run in time.
            let way = (self.roll(self.count * 3) * 2.0 - 1.0) * 3.0;
            let x = (last.x + way).clamp(self.centre.x - 4.0, self.centre.x + 4.0);
            let z = (self.roll(self.count * 3 + 1) * 2.0 - 1.0) * DEPTH * 0.8;
            let mut fruit = Bit::new(thing, Vec2::new(x, z));
            fruit.height = 6.0;
            fruit.yaw = self.roll(self.count * 3 + 2) * TAU;
            self.bits.push(fruit);
            self.count += 1;
        }
        for fruit in &mut self.bits {
            if fruit.done {
                continue;
            }
            let fall = (fruit.age / FALL).min(1.0);
            fruit.height = 6.0 * (1.0 - fall * fall);
            // Rotten fruit has to hit her, good fruit only has to come close.
            let reach = if fruit.thing == Thing::Rotten {
                0.62
            } else {
                1.05
            };
            if fruit.height < 1.5 && fruit.at.distance(nili) < reach {
                fruit.done = true;
                fruit.age = 9.0;
                match fruit.thing {
                    Thing::Rotten => {
                        self.score = self.score.saturating_sub(1);
                        say(fruit.at, 1.5, "Igitt! −1".into(), Tone::Miss);
                    }
                    Thing::GoldFruit => {
                        self.score += 2;
                        say(fruit.at, 1.6, "+2".into(), Tone::Great);
                    }
                    _ => {
                        self.score += 1;
                        say(fruit.at, 1.5, "+1".into(), Tone::Good);
                    }
                }
            } else if fall >= 1.0 {
                // It lies there squashed for a moment.
                fruit.done = true;
                fruit.age = 0.0;
                fruit.height = 0.0;
            }
        }
        let _ = dt;
        let newest = self.bits.len().saturating_sub(1);
        let mut n = 0;
        self.bits.retain(|fruit| {
            n += 1;
            !fruit.done || fruit.age < 0.7 || n - 1 == newest && fruit.age < 0.7
        });
        self.count >= FRUITS && self.bits.is_empty()
    }

    fn herd(&mut self, nili: Vec2, dt: f32, say: &mut impl FnMut(Vec2, f32, String, Tone)) -> bool {
        let (pen, reach) = (self.centre, self.reach);
        for n in 1..self.bits.len() {
            let (roll, whim) = (self.roll(n as u32 * 7), self.age * 0.7 + n as f32 * 2.1);
            let hen = &mut self.bits[n];
            let home = hen.at.distance(pen);
            if hen.done {
                // Scratches about inside the ring.
                let place = n as f32 / HENS as f32 * TAU + whim.sin() * 0.5;
                let wander = pen + Vec2::from_angle(place) * 0.66;
                let step = (wander - hen.at) * (dt * 1.2).min(1.0);
                hen.at += step;
                hen.yaw = turn(hen.yaw, step.x.atan2(step.y), dt * 3.0);
                continue;
            }
            let away = hen.at - nili;
            let fright = (1.0 - (away.length() - 0.5) / 1.9).clamp(0.0, 1.0);
            let mut goal = away.normalize_or(Vec2::X) * (1.6 + 2.6 * fright) * fright.sqrt();
            // Hens slip along the edge instead of standing with the beak to the wall.
            if hen.at.y.abs() > DEPTH - 0.25 && goal.y * hen.at.y > 0.0 {
                goal.x += goal.x.signum() * goal.y.abs() * 0.7;
                goal.y = 0.0;
            }
            if fright == 0.0 {
                goal = Vec2::from_angle(whim.sin() * 3.0 + roll * TAU) * 0.35;
            }
            // Corn in the ring tempts the ones nearby.
            if fright > 0.0 && home < PEN + 1.3 {
                goal += (pen - hen.at).normalize_or_zero() * 1.5;
            }
            hen.drive = hen.drive.lerp(goal, (dt * 7.0).min(1.0));
            hen.at += hen.drive * dt;
            hen.at.x = hen.at.x.clamp(-reach, reach);
            hen.at.y = hen.at.y.clamp(-DEPTH, DEPTH);
            if hen.drive.length() > 0.1 {
                hen.yaw = turn(hen.yaw, hen.drive.x.atan2(hen.drive.y), dt * 9.0);
            }
            hen.height = (self.age * 13.0 + roll * 9.0).sin().abs() * 0.05 * hen.drive.length();
            if home < PEN * 0.8 {
                hen.done = true;
                hen.height = 0.0;
                self.score += 1;
                say(hen.at, 1.0, "Drin!".into(), Tone::Good);
            }
        }
        self.score >= HENS
    }

    /// Nili fills the jug at the spring and empties it into the amphora that shines.
    fn pour(&mut self, nili: Vec2, dt: f32, say: &mut impl FnMut(Vec2, f32, String, Tone)) -> bool {
        let speed = (nili.distance(self.last) / dt.max(1e-4)).min(7.0);
        let swing = speed / 4.55;
        // The water needs a moment to rise and calms down a little faster.
        let rate = if swing > self.wave { 2.4 } else { 4.2 };
        self.wave += (swing - self.wave) * (dt * rate).min(1.0);
        if self.fill <= 0.0 {
            if self.bits[0].at.distance(nili) < 1.15 {
                self.fill = 1.0;
                self.wave = 0.0;
                self.bits.push(Bit::new(Thing::Jug, nili));
                say(nili, 1.9, "Voll!".into(), Tone::Tap);
            }
            return false;
        }
        if self.wave > BRIM {
            self.fill = (self.fill - (self.wave - BRIM) * dt * 1.7).max(0.05);
            self.busy_drops(nili, dt);
        }
        if let Some(jug) = self.bits.iter_mut().find(|bit| bit.thing == Thing::Jug) {
            jug.at = nili;
            jug.height = 1.50;
            jug.size = self.wave;
        }
        if self.bits[self.secret].at.distance(nili) < 1.0 {
            let litres = (self.fill * 10.0).round() as u32;
            self.score += litres;
            self.count += 1;
            self.fill = 0.0;
            self.bits[self.secret].age = 0.0;
            say(
                self.bits[self.secret].at,
                1.3,
                format!("+{litres}"),
                if litres >= 9 { Tone::Great } else { Tone::Good },
            );
            self.bits.retain(|bit| bit.thing != Thing::Jug);
            // Near, middle, far and back again.
            self.secret = [1, 2, 3, 2, 1][self.count as usize % 5];
        }
        // The wrong amphora: say where to go instead of nothing at all.
        let wrong = self.fill > 0.0
            && self
                .bits
                .iter()
                .any(|bit| bit.thing == Thing::Vat && bit.at.distance(nili) < 0.95);
        let told = self.notes.last().is_some_and(|(at, _)| self.age - at < 3.0);
        if wrong && !told && self.wave < 0.35 {
            self.notes.push((self.age, true));
            say(nili, 1.9, "Weiter zum Pfeil!".into(), Tone::Tap);
        }
        self.count >= JUGS
    }

    /// Leaves puddles where the water went over the rim.
    fn busy_drops(&mut self, nili: Vec2, dt: f32) {
        let last = self
            .bits
            .iter()
            .filter(|bit| bit.thing == Thing::Puddle)
            .map(|bit| bit.age)
            .fold(f32::MAX, f32::min);
        if last > 0.22 + dt {
            self.bits.push(Bit::new(Thing::Puddle, nili));
        }
        self.bits
            .retain(|bit| bit.thing != Thing::Puddle || bit.age < 2.2);
    }

    /// A new order of tiles, one longer for every order Nili got right.
    fn lay_order(&mut self) {
        self.secret += 1;
        let long = 3 + self.score as usize;
        let mut at = self.pick(TILES, self.secret as u32 * 17);
        self.row = vec![at];
        for n in 1..long {
            at = (at + 1 + self.pick(TILES - 1, (self.secret * 17 + n) as u32)) % TILES;
            self.row.push(at);
        }
        self.count = 0;
        self.turn = Turn::Show(-0.7);
    }

    fn tile(&self, nili: Vec2) -> Option<usize> {
        (0..self.bits.len())
            .map(|n| (n, self.bits[n].at.distance(nili)))
            .filter(|&(_, far)| far <= 1.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(n, _)| n)
    }

    fn tread(
        &mut self,
        nili: Vec2,
        act: bool,
        dt: f32,
        say: &mut impl FnMut(Vec2, f32, String, Tone),
    ) -> bool {
        for tile in &mut self.bits {
            tile.done = false;
        }
        match self.turn {
            Turn::Show(time) => {
                let beat = time / BEAT;
                if beat >= 0.0 && beat.fract() < 0.74 {
                    self.bits[self.row[beat as usize]].done = true;
                }
                let next = time + dt;
                self.turn = if next >= BEAT * self.row.len() as f32 {
                    say(self.centre, 1.6, "Jetzt du!".into(), Tone::Tap);
                    Turn::Answer
                } else {
                    Turn::Show(next)
                };
            }
            Turn::Answer => {
                for tile in &mut self.bits {
                    tile.done = tile.size > 1.0 && tile.age < 0.35;
                }
                if act
                    && self.busy <= 0.0
                    && let Some(at) = self.tile(nili)
                {
                    self.busy = 0.22;
                    let place = self.bits[at].at;
                    if at == self.row[self.count as usize] {
                        self.count += 1;
                        self.bits[at].age = 0.0;
                        self.bits[at].size = 1.01;
                        if self.count as usize == self.row.len() {
                            self.score += 1;
                            say(place, 1.3, "Richtig!".into(), Tone::Great);
                            self.turn = Turn::Rest(0.6);
                        } else {
                            say(place, 1.0, self.count.to_string(), Tone::Good);
                        }
                    } else {
                        say(place, 1.2, "Falscher Stein".into(), Tone::Miss);
                        self.notes.push((self.age, false));
                        self.turn = Turn::Rest(0.6);
                    }
                }
            }
            Turn::Rest(left) if left > dt => self.turn = Turn::Rest(left - dt),
            // Three mistakes end the game.
            Turn::Rest(_) if self.score >= 3 || self.notes.len() >= 3 => return true,
            Turn::Rest(_) => self.lay_order(),
        }
        false
    }

    /// Lanterns burn down faster and faster; Nili trims them by coming close.
    fn kindle(
        &mut self,
        nili: Vec2,
        dt: f32,
        say: &mut impl FnMut(Vec2, f32, String, Tone),
    ) -> bool {
        let life = 8.2 - 3.4 * (self.age / self.limit);
        for n in 0..self.bits.len() {
            let whim = 0.82 + 0.36 * self.roll(n as u32 + 31);
            let lantern = &mut self.bits[n];
            if lantern.done {
                // A spark lights it again, but only half full.
                if lantern.age > 0.8 && lantern.at.distance(nili) < 1.0 {
                    lantern.done = false;
                    lantern.thing = Thing::Lantern;
                    lantern.size = 0.60;
                    lantern.age = 0.0;
                    say(lantern.at, 1.4, "Wieder an!".into(), Tone::Good);
                }
                continue;
            }
            lantern.size -= dt * whim / life;
            if lantern.size <= 0.0 {
                lantern.done = true;
                lantern.thing = Thing::DarkLantern;
                lantern.age = 0.0;
                say(lantern.at, 1.4, "Erloschen".into(), Tone::Miss);
            } else if lantern.size < 0.86 && lantern.at.distance(nili) < 1.0 {
                if lantern.size < FLICKER {
                    say(lantern.at, 1.5, "Gerettet!".into(), Tone::Great);
                } else if lantern.size < 0.65 {
                    say(lantern.at, 1.4, "Hell!".into(), Tone::Good);
                }
                lantern.size = 1.0;
                lantern.age = 0.0;
            }
        }
        self.alight() == 0
    }

    /// How fast the `n`th snowman slides, to the right if positive.
    fn slide(&self, n: u32) -> f32 {
        let way = if self.roll(n * 5 + 1) < 0.5 {
            -1.0
        } else {
            1.0
        };
        way * (1.2 + 0.9 * self.roll(n * 5 + 2) + if n % 5 == 4 { 0.6 } else { 0.0 })
    }

    fn throw(
        &mut self,
        nili: Vec2,
        act: bool,
        dt: f32,
        say: &mut impl FnMut(Vec2, f32, String, Tone),
    ) -> bool {
        self.fill = (self.fill - dt).max(0.0);
        if self.count < SNOWMEN && self.age > 0.3 + self.count as f32 * 1.9 {
            let golden = self.count % 5 == 4;
            let slide = self.slide(self.count);
            let from = self.centre.x - slide.signum() * 4.6;
            let mut man = Bit::new(
                if golden {
                    Thing::GoldSnowman
                } else {
                    Thing::Snowman
                },
                Vec2::new(from, SLIDE),
            );
            man.drive = Vec2::new(slide, 0.0);
            self.bits.push(man);
            self.count += 1;
        }
        if act && self.fill <= 0.0 {
            self.fill = 0.38;
            let mut ball = Bit::new(Thing::Snowball, nili);
            ball.height = 0.9;
            ball.drive = Vec2::new(0.0, (SLIDE - nili.y) / FLIGHT);
            self.bits.push(ball);
        }
        let mut landed = Vec::new();
        for bit in &mut self.bits {
            match bit.thing {
                Thing::Snowball if !bit.done => {
                    bit.at += bit.drive * dt;
                    let t = (bit.age / FLIGHT).min(1.0);
                    bit.height = 0.9 - 0.4 * t + (t * std::f32::consts::PI).sin() * 0.45;
                    if t >= 1.0 {
                        bit.done = true;
                        bit.thing = Thing::SnowPile;
                        bit.age = 0.0;
                        bit.height = 0.0;
                        landed.push(bit.at);
                    }
                }
                Thing::Snowman | Thing::GoldSnowman => bit.at += bit.drive * dt,
                _ => {}
            }
        }
        for at in landed {
            let hit = self
                .bits
                .iter_mut()
                .filter(|bit| matches!(bit.thing, Thing::Snowman | Thing::GoldSnowman))
                .filter(|man| (man.at.x - at.x).abs() < 0.70)
                .min_by(|a, b| (a.at.x - at.x).abs().total_cmp(&(b.at.x - at.x).abs()));
            if let Some(man) = hit {
                let golden = man.thing == Thing::GoldSnowman;
                self.score += 1 + u32::from(golden);
                man.thing = Thing::SnowPile;
                man.done = true;
                man.size = 1.7;
                man.age = 0.0;
                if golden {
                    say(at, 1.4, "Volltreffer! +2".into(), Tone::Great);
                } else {
                    say(at, 1.3, "Treffer!".into(), Tone::Good);
                }
            } else {
                say(at, 0.9, "Daneben".into(), Tone::Miss);
            }
        }
        let edge = self.centre.x;
        self.bits.retain(|bit| match bit.thing {
            Thing::SnowPile => bit.age < 0.9,
            Thing::Snowball => true,
            _ => (bit.at.x - edge).abs() < 4.75,
        });
        self.count >= SNOWMEN && self.bits.is_empty()
    }

    fn lamp_place(&self, seat: usize) -> Vec2 {
        Vec2::new(
            self.centre.x + (seat as f32 - (LAMPS as f32 - 1.0) * 0.5) * LAMP_GAP,
            -0.30,
        )
    }

    fn hide_genie(&mut self) {
        self.secret = self.pick(LAMPS, self.count * 7 + 3);
        self.turn = Turn::Show(-0.4);
        self.swap = None;
        self.notes.clear();
        self.show_genie();
    }

    fn show_genie(&mut self) {
        let at = self.bits[self.secret].at;
        let genie = &mut self.bits[LAMPS];
        genie.at = at + Vec2::new(0.0, 0.02);
        genie.age = 0.0;
        genie.done = false;
        genie.size = 1.0;
        genie.height = 0.55;
    }

    fn rub(
        &mut self,
        nili: Vec2,
        act: bool,
        dt: f32,
        say: &mut impl FnMut(Vec2, f32, String, Tone),
    ) -> bool {
        // The genie waves, then sinks into the lamp.
        const HELLO: f32 = 1.5;
        match self.turn {
            Turn::Show(time) => {
                self.turn = Turn::Show(time + dt);
                let sink = ((time - HELLO + 0.5) / 0.5).clamp(0.0, 1.0);
                self.bits[LAMPS].size = 1.0 - sink;
                self.bits[LAMPS].height = 0.55 - 0.35 * sink;
                if time < HELLO {
                    return false;
                }
                self.bits[LAMPS].done = true;
                let pace = [0.74, 0.60, 0.48][self.count.min(2) as usize];
                let swaps = 3 + 2 * self.count;
                let (a, b, t) = match self.swap {
                    Some(swap) => swap,
                    None if self.notes.len() as u32 >= swaps => {
                        say(self.centre, 1.6, "Welche ist es?".into(), Tone::Tap);
                        self.turn = Turn::Answer;
                        return false;
                    }
                    None => {
                        let n = self.count * 40 + self.notes.len() as u32 * 2;
                        // Mostly the lamp that matters moves.
                        let a = if self.roll(n + 11) < 0.7 {
                            self.secret
                        } else {
                            self.pick(LAMPS, n + 12)
                        };
                        let b = (a + 1 + self.pick(LAMPS - 1, n + 13)) % LAMPS;
                        (a, b, 0.0)
                    }
                };
                let t = (t + dt / pace).min(1.0);
                let ease = t * t * (3.0 - 2.0 * t);
                let (from, to) = (self.lamp_place(self.row[a]), self.lamp_place(self.row[b]));
                let bow = (ease * std::f32::consts::PI).sin() * 0.72;
                self.bits[a].at = from.lerp(to, ease) + Vec2::Y * bow;
                self.bits[b].at = to.lerp(from, ease) - Vec2::Y * bow;
                self.swap = if t >= 1.0 {
                    self.row.swap(a, b);
                    self.notes.push((0.0, false));
                    None
                } else {
                    Some((a, b, t))
                };
            }
            Turn::Answer => {
                if act
                    && self.busy <= 0.0
                    && let Some(at) = self.closest(Thing::Lamp, nili, LOOK)
                {
                    self.busy = 0.4;
                    let place = self.bits[at].at;
                    self.bits[at].age = 0.0;
                    if at == self.secret {
                        self.score += 1;
                        say(place, 1.9, "Gefunden!".into(), Tone::Great);
                    } else {
                        say(place, 1.0, "Leer …".into(), Tone::Miss);
                    }
                    self.show_genie();
                    self.count += 1;
                    self.turn = Turn::Rest(1.3);
                }
            }
            Turn::Rest(left) if left > dt => self.turn = Turn::Rest(left - dt),
            Turn::Rest(_) if self.count >= 3 => return true,
            Turn::Rest(_) => self.hide_genie(),
        }
        false
    }
}

/// Turns an angle towards another the short way.
fn turn(from: f32, to: f32, share: f32) -> f32 {
    let way = (to - from + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
    from + way * share.clamp(0.0, 1.0)
}

/// Books a finished game: coins, renown and the count for the quests.
pub fn finish(town: &mut Town, slot: usize, play: Play, stars: u8) -> (u32, u32) {
    let (mut coins, renown) = PRIZES[usize::from(stars.min(3))];
    if stars > 0 {
        coins += 4 * town.keepsakes(Keepsake::Drum);
    }
    let Phase::Open(day) = &mut town.phase else {
        return (0, 0);
    };
    if day.games_played & 1 << slot != 0 {
        return (0, 0);
    }
    day.games_played |= 1 << slot;
    if stars > 0 {
        day.tally.plays[play as usize] += 1;
    }
    day.tally.street_bonus += renown;
    town.tip(coins);
    (coins, renown)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn round(play: Play, seed: u32) -> Round {
        let layout = CHAPTERS[0].layout;
        let mut town = Town::new(0, &CHAPTERS[0]);
        town.day = 1 + seed % 9;
        let at = place(play, &town, 1, layout);
        Round::new(Offer { slot: 1, play, at }, layout, seed)
    }

    /// Plays a round with a simple strategy: where to run and whether to press.
    fn perform(mut round: Round, skill: f32) -> Round {
        let mut nili = round.centre;
        if round.play == Play::Hens {
            nili = Vec2::ZERO;
        }
        let mut rest = 0.0_f32;
        let mut candidates: Vec<usize> = (0..DIG_COLUMNS * DIG_ROWS).collect();
        let mut visited: Vec<usize> = Vec::new();
        let mut last_warm = 0;
        while round.over.is_none() {
            rest -= DT;
            let mut act = false;
            let goal = match round.play {
                Play::Fishing => {
                    if let Gauge::Sweep { pointer, gold, .. } = round.gauge(nili) {
                        act = (gold.0..gold.1).contains(&pointer);
                    }
                    nili
                }
                Play::Dance => {
                    act = round.notes.iter().any(|(at, hit)| {
                        !hit && (round.age - at) >= 0.0 && (round.age - at) < DT * 2.0
                    });
                    nili
                }
                Play::Gulls => round
                    .bits
                    .iter()
                    .filter(|gull| !gull.done)
                    .min_by(|a, b| a.at.distance(nili).total_cmp(&b.at.distance(nili)))
                    .map_or(nili, |gull| gull.at),
                Play::Hide => {
                    if round.score as usize != last_warm {
                        last_warm = round.score as usize;
                        visited.clear();
                    }
                    // Looks into the baskets one after the other, nearest first.
                    let next = (0..8)
                        .filter(|n| !visited.contains(n))
                        .min_by(|&a, &b| {
                            let far = |n: usize| round.bits[n].at.distance(nili);
                            far(a).total_cmp(&far(b))
                        })
                        .unwrap_or(0);
                    if round.bits[next].at.distance(nili) < 0.8 && !round.busy() {
                        act = true;
                        visited.push(next);
                    }
                    round.bits[next].at
                }
                Play::Dig => {
                    let next = if round.count == 0 { 7 } else { candidates[0] };
                    if round.bits[next].at.distance(nili) < 0.4 && !round.busy() {
                        act = true;
                        let steps = |n: usize| (n % DIG_COLUMNS, n / DIG_COLUMNS);
                        let far = |a: usize, b: usize| {
                            let (a, b) = (steps(a), steps(b));
                            a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
                        };
                        let told = far(next, round.secret);
                        candidates.retain(|&n| n != next && far(n, next) == told);
                    }
                    round.bits[next].at
                }
                Play::Race => round.bits[round.count as usize].at,
                Play::Orchard => round
                    .bits
                    .iter()
                    .filter(|fruit| !fruit.done && fruit.thing != Thing::Rotten)
                    .min_by(|a, b| a.height.total_cmp(&b.height))
                    .map_or(nili, |fruit| fruit.at),
                Play::Hens => {
                    let pen = round.centre;
                    round.bits[1..]
                        .iter()
                        .filter(|hen| !hen.done)
                        .max_by(|a, b| a.at.distance(pen).total_cmp(&b.at.distance(pen)))
                        .map_or(nili, |hen| {
                            // Get behind the hen first, then push.
                            let behind = hen.at + (hen.at - pen).normalize_or_zero() * 1.0;
                            let side = (nili.x - hen.at.x) * (hen.at.x - pen.x) > 0.0;
                            if side || (nili.x - hen.at.x).abs() > 2.6 {
                                Vec2::new(behind.x, behind.y)
                            } else {
                                let z = if hen.at.y > 0.0 { -1.5 } else { 1.5 };
                                Vec2::new(behind.x, z)
                            }
                        })
                }
                Play::Pitcher => {
                    let goal = if round.fill > 0.0 { round.secret } else { 0 };
                    // Runs until the water nearly spills, then waits a moment.
                    if round.fill > 0.0 && round.wave > BRIM - 0.04 {
                        nili
                    } else {
                        round.bits[goal].at
                    }
                }
                Play::Mosaic => {
                    if round.turn == Turn::Answer {
                        let next = round.bits[round.row[round.count as usize]].at;
                        act = next.distance(nili) < 0.5 && !round.busy();
                        next
                    } else {
                        round.watching().unwrap_or(nili)
                    }
                }
                Play::Lanterns => round
                    .bits
                    .iter()
                    .filter(|bit| !bit.done)
                    .min_by(|a, b| a.size.total_cmp(&b.size))
                    .map_or(nili, |bit| bit.at),
                Play::Snow => round
                    .bits
                    .iter()
                    .filter(|bit| matches!(bit.thing, Thing::Snowman | Thing::GoldSnowman))
                    .map(|bit| bit.at.x + bit.drive.x * (FLIGHT + round.fill))
                    .filter(|x| (x - round.centre.x).abs() < 4.6)
                    .min_by(|a, b| (a - nili.x).abs().total_cmp(&(b - nili.x).abs()))
                    .map_or(nili, |x| Vec2::new(x, 0.6)),
                Play::Lamps => {
                    if round.turn == Turn::Answer {
                        let lamp = round.bits[round.secret].at;
                        act = lamp.distance(nili) < 0.8 && !round.busy();
                        lamp
                    } else {
                        round.watching().unwrap_or(nili)
                    }
                }
            };
            if round.play == Play::Snow {
                act = round.fill <= 0.0
                    && round.bits.iter().any(|bit| {
                        matches!(bit.thing, Thing::Snowman | Thing::GoldSnowman)
                            && (bit.at.x + bit.drive.x * FLIGHT - nili.x).abs() < 0.25
                    });
            }
            if act && rest > 0.0 {
                act = false;
            }
            if !round.busy() && !round.play.standing() {
                let way = goal - nili;
                nili += way.clamp_length_max(4.9 * skill * DT);
            }
            if act {
                rest = 0.05;
            }
            round.step(nili, act, DT);
        }
        round
    }

    #[test]
    fn a_good_player_earns_three_stars_in_every_game() {
        for play in Play::ALL {
            let mut best = 0;
            let mut sum = 0;
            for seed in 0..24 {
                let stars = perform(round(play, seed), 1.0).stars();
                best = best.max(stars);
                sum += u32::from(stars);
            }
            assert_eq!(best, 3, "{play:?}");
            assert!(sum >= 24 * 2, "{play:?} is too hard: {sum} of 72");
        }
    }

    #[test]
    fn a_slow_player_still_wins_something_and_idling_never_does() {
        for play in Play::ALL {
            let won = (0..24)
                .filter(|&seed| perform(round(play, seed), 0.72).stars() > 0)
                .count();
            assert!(won >= 20, "{play:?}: only {won} of 24");
            let mut idle = round(play, 3);
            let away = Vec2::new(0.0, 40.0);
            while idle.over.is_none() {
                idle.step(away, false, DT);
            }
            assert_eq!(idle.stars(), 0, "{play:?}");
            assert!(idle.age <= 60.0, "{play:?}");
        }
    }

    #[test]
    fn everything_stays_within_the_lane_and_the_games_change_every_day() {
        for (index, chapter) in CHAPTERS.iter().enumerate() {
            let mut town = Town::new(index, chapter);
            let mut week = std::collections::HashSet::new();
            for day in 1..=4 {
                town.day = day;
                let plays = plan(&town, chapter);
                assert!(plays[0] != plays[1] && plays[1] != plays[2] && plays[0] != plays[2]);
                week.extend(plays);
                for (slot, play) in plays.into_iter().enumerate() {
                    let at = place(play, &town, slot, chapter.layout);
                    let round = Round::new(Offer { slot, play, at }, chapter.layout, day);
                    let end = reach(chapter.layout) + 0.31;
                    for bit in &round.bits {
                        if play != Play::Fishing {
                            assert!(bit.at.x.abs() <= end, "{play:?} in {}", chapter.district);
                            assert!(bit.at.y.abs() <= 1.4);
                        }
                    }
                }
            }
            // A quest may take the place of one game.
            assert!(week.len() + 1 >= LOCAL, "{}: {week:?}", chapter.district);
            assert!(week.contains(&Play::of(chapter.region)));
        }
    }

    #[test]
    fn a_game_pays_once_and_counts_for_the_quest() {
        let chapter = &CHAPTERS[0];
        let mut town = Town::new(0, chapter);
        assert!(offer(&town, chapter).is_none());
        assert!(town.open(chapter));
        town.tick(chapter, chapter.day_seconds() * 0.2);
        assert_eq!(
            offer(&town, chapter).unwrap().slot,
            0,
            "playing comes early"
        );
        town.tick(chapter, chapter.day_seconds() * 0.3);
        let open = offer(&town, chapter).unwrap();
        assert_eq!(open.slot, 1);
        assert_eq!(finish(&mut town, open.slot, open.play, 3), PRIZES[3]);
        assert_eq!(finish(&mut town, open.slot, open.play, 3), (0, 0));
        assert!(offer(&town, chapter).is_none());
        assert_eq!(town.live_goal(Goal::Play(open.play, 1)), (1, 1));
    }
}
