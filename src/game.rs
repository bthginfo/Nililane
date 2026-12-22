use std::collections::VecDeque;

use bevy::{
    audio::{AudioSink, AudioSinkPlayback, Volume},
    prelude::*,
    window::PrimaryWindow,
};

use crate::{
    adventure::{Adventure, Command},
    campaign::{
        CHAPTERS, CORE_HARBORS, JAPAN_START, NORDIC_START, OASIS_START, REGION_SIZE, Region,
        main_route_end, next_harbor,
    },
    caravan::Contract,
    coach::{self, Lesson, Prompt, Step},
    controls::{self, Controls, Direction},
    cosmetics::{Category, Cosmetic},
    errands::{Job, ManualStage, NiliControl, Route, RouteStage},
    layout::{lot_col, lot_id, lot_row},
    medals::{self, Medal},
    model::{
        self, Assortment, GuestTip, HarborPlan, Kind, LOTS, Miss, Phase, Price, QuestState, Town,
        Weather,
    },
    patrons::Keepsake,
    play::{Play, Round, Tone},
    save::{self, Campaign, Channel},
    street::{self, Activity},
    tips::{self, Charm, Pops, Stride, Tips},
    trade::SailingRoute,
    ui::{self, Hud},
    world::{StreetCamera, motion},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Title,
    Chart,
    Street,
    Adventure,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Panel {
    #[default]
    None,
    Brief,
    /// The three lucky charms of the morning.
    Charm,
    /// A patron says thank you and lets Nili pick a keepsake.
    Thanks,
    Build,
    Details,
    Goals,
    Forecast,
    Nili,
    Pause,
    Options,
    Wardrobe,
    Medals,
    Album,
    Guide,
    Demolish,
    Report,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Adventure(Command),
    Begin,
    Resume,
    Chart,
    Title,
    Tutorial,
    Choose(usize),
    Region(Region),
    ChartPage(bool),
    Sail,
    /// Turns rough sea on or off for the next harbor.
    RoughSea,
    /// Leaves the rough sea in the running harbor; the first tap only asks.
    Calm,
    NextChapter,
    BonusHarbor,
    Back,
    Pause,
    Options,
    Wardrobe,
    Medals,
    Album,
    AlbumPage(usize),
    JoinPlay,
    /// Nili walks to a point by herself, given in hundredths.
    Stroll([i16; 2]),
    PlayAct,
    LeavePlay,
    WardrobeTab(Category),
    WardrobeRegion(Option<Region>),
    Wear(Cosmetic),
    /// Pays for the piece Nili is trying on.
    BuyWear(Cosmetic),
    Guide,
    GuideTab(usize),
    /// A volume control: a tap or A counts up and wraps, left/right steps.
    Volume(Channel),
    /// The − and + beside a volume control.
    VolumeStep(Channel, bool),
    LargeUi,
    QuickMenu,
    CameraView,
    Plot,
    Coach(Step),
    Lesson(bool),
    SelectLot(usize),
    LookAtLot(usize),
    StreetHelp(usize),
    /// The "?" of a busy panel: shows or hides its short explanation.
    Info(ui::Info),
    Goals,
    Forecast,
    Feedback,
    TomorrowNotes,
    GuestReview(usize),
    GuestAdvice(usize),
    ReviewReason(Miss),
    LedgerPage(usize),
    HarborPlan(HarborPlan),
    Build(Kind),
    BuildPage(usize),
    Upgrade,
    Assortment(Assortment),
    Price(Price),
    Demolish,
    ConfirmDemolish,
    Open,
    Charm(Charm),
    /// Takes or drops the wager of the day.
    Wager,
    Thanks,
    Gift(Keepsake),
    Aid,
    AidAt(usize),
    RingBell(usize),
    SendVoyage(usize, SailingRoute),
    SendCaravan(usize, Contract),
    Nili,
    ChooseJob(Job),
    Dispatch,
    DispatchTo(usize),
    DoErrand,
    CancelErrand,
    Speed,
    NextDay,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Cue {
    Confirm,
    Back,
    Blocked,
    Earned,
    Day,
    Build,
    Hammer,
    Ferry,
    Alert,
    Street(Activity),
    Aid,
    Sale,
    TempleBell,
    CastOff,
    Harvest(crate::adventure::Good),
    /// A tip picked up in the street.
    Tip,
    /// Focus moved to another button.
    Tick,
    /// One star of the evening report.
    Star,
    /// A harbor goal was just completed.
    Goal,
    /// Nili goes under water or comes up again.
    Splash,
}

impl Cue {
    fn file(self) -> &'static str {
        match self {
            Cue::Confirm => "embedded://audio/ui_choose.wav",
            Cue::Back => "embedded://audio/ui_back.wav",
            Cue::Blocked => "embedded://audio/ui_blocked.wav",
            Cue::Earned => "embedded://audio/chapter_chime.wav",
            Cue::Day => "embedded://audio/quest_accepted.wav",
            Cue::Build => "embedded://audio/build_place.wav",
            Cue::Hammer => "embedded://audio/tier_assembly.wav",
            Cue::Ferry => "embedded://audio/ferry_bell.wav",
            Cue::Alert => "embedded://audio/street_bell.wav",
            Cue::Street(Activity::Cat) => "embedded://audio/street_purr.wav",
            Cue::Street(Activity::Dog) => "embedded://audio/street_woof.wav",
            Cue::Street(_) => "embedded://audio/street_sweep.wav",
            Cue::Aid => "embedded://audio/nili_aid.wav",
            Cue::Sale => "embedded://audio/market_sale.wav",
            Cue::TempleBell => "embedded://audio/temple_bell.wav",
            Cue::CastOff => "embedded://audio/cast_off.wav",
            Cue::Harvest(crate::adventure::Good::Wood) => "embedded://audio/abenteuer/wood.wav",
            Cue::Harvest(crate::adventure::Good::Stone | crate::adventure::Good::Ore) => {
                "embedded://audio/abenteuer/stone.wav"
            }
            Cue::Harvest(_) => "embedded://audio/abenteuer/forage.wav",
            Cue::Tick => "embedded://audio/ui_tick.wav",
            Cue::Tip => "embedded://audio/ui_star.wav",
            Cue::Star => "embedded://audio/ui_star.wav",
            Cue::Goal => "embedded://audio/ui_goal.wav",
            Cue::Splash => "embedded://audio/splash.wav",
        }
    }

    /// Mix level per cue: frequent cues sit lower, rewards a little higher.
    fn volume(self) -> f32 {
        match self {
            Cue::Tick => 0.16,
            Cue::Sale | Cue::Tip => 0.24,
            Cue::Confirm | Cue::Back => 0.31,
            Cue::Blocked => 0.33,
            Cue::Harvest(_) | Cue::Street(_) | Cue::Splash => 0.34,
            Cue::Ferry | Cue::Alert | Cue::Aid | Cue::Day => 0.36,
            Cue::Build | Cue::Hammer | Cue::CastOff => 0.37,
            Cue::Star | Cue::Goal => 0.38,
            Cue::Earned | Cue::TempleBell => 0.40,
        }
    }

    /// Melodic cues keep their tuning; the others get a small random pitch so
    /// repeated clicks do not sound mechanical.
    fn varies(self) -> bool {
        !matches!(
            self,
            Cue::Star | Cue::Goal | Cue::Earned | Cue::TempleBell | Cue::Ferry | Cue::Tip
        )
    }

    /// The success fanfares of toasts and the evening report; the music
    /// makes room for them.
    fn ducks_music(self) -> bool {
        matches!(self, Cue::Star | Cue::Goal | Cue::Earned)
    }
}

/// A cue waiting in the sound queue.
#[derive(Clone, Copy)]
struct Sound {
    cue: Cue,
    delay: f32,
    pitch: Option<f32>,
}

pub const BUILD_TIME: f32 = 1.58;
pub const DELIVERY_TIME: f32 = 3.2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nearby {
    Building(usize),
    Activity(usize, Activity),
    /// A street game waits for Nili.
    Play(crate::play::Play),
}

#[derive(Clone, Copy)]
pub struct Delivery {
    pub route: Route,
    pub since: f32,
}

#[derive(Clone, Copy)]
pub struct Construction {
    pub since: f32,
    pub from: u8,
}

#[derive(Resource)]
pub struct Game {
    pub view: View,
    pub panel: Panel,
    pub selected: usize,
    pub chart: usize,
    pub guide: usize,
    pub wardrobe_tab: Category,
    /// What Nili tries on in front of the mirror without owning it.
    pub trying: Option<Cosmetic>,
    pub wardrobe_region: Option<Region>,
    pub album_page: usize,
    pub build_page: usize,
    pub ledger_page: usize,
    pub review_guest: Option<usize>,
    pub review_reason: Option<Miss>,
    /// The panel explanation that is open, if any.
    pub info: Option<ui::Info>,
    /// Whether shops and the evening show every figure; the "?" there switches it.
    pub figures: bool,
    pub return_to_guests: bool,
    /// The wardrobe was opened from the lane, not from the pause menu.
    pub from_lane: bool,
    pub job: Option<Job>,
    pub nearby: Option<Nearby>,
    pub destination: Option<usize>,
    /// Where Nili walks by herself after a tap on a sign.
    pub stroll: Option<Vec2>,
    pub street_action: Option<(usize, Activity, f32)>,
    pub bell_action: Option<(usize, f32)>,
    pub loading_cargo: Option<(usize, f32)>,
    pub saw_prices: bool,
    /// Nili was asked whether she really wants calm water.
    pub calm_asked: bool,
    pub lesson: Option<Lesson>,
    delivered: Option<Delivery>,
    pub focus: Option<Action>,
    pub dirty: bool,
    pub world_version: u32,
    pub note: String,
    pub note_left: f32,
    adventure_toasts: VecDeque<(String, bool)>,
    pub speed: u8,
    pub phone: bool,
    pub quick_menu: bool,
    pub phone_walked: bool,
    pub scroll_y: f32,
    pub zoom: f32,
    pub pan: Vec2,
    pub clock: f32,
    pub walk_axis: Vec2,
    pub walking: bool,
    pub walk_distance: f32,
    walk_pointer: Option<ui::WalkPointer>,
    pub work: [Option<Construction>; LOTS],
    pub preview: Town,
    preview_rome: Town,
    preview_japan: Town,
    preview_nordic: Town,
    preview_oasis: Town,
    checkpoint: f32,
    /// The main cue of this frame. A later assignment replaces an earlier one,
    /// so a specific result sound wins over the generic confirm click.
    cue: Option<Cue>,
    /// Harbor, day, objectives already complete and stars already secured, to announce
    /// newly finished goals and the moment three stars are certain. The last field marks the
    /// quests that still wait for their turn in the chain, to announce the one that comes up.
    goal_marks: Option<(usize, u32, u64, u8, u64)>,
    /// The harbor and quest whose thank-you has already opened by itself.
    thanks_seen: Option<(usize, usize)>,
    /// Seconds in which a choice that just opened ignores clicks meant for the street.
    pub(crate) guard: f32,
    /// Cues that play alongside the main one, optionally delayed.
    sounds: Vec<Sound>,
    /// Whether the current toast reports a failure.
    pub note_failed: bool,
    /// Counts the toasts, so the interface animates each one once.
    pub note_serial: u32,
    /// The action of the last pressed button (with a counter), so a rebuilt
    /// button can still show its press.
    pub pressed: Option<(Action, u32)>,
    pub tips: Tips,
    pub stride: Stride,
    pub pops: Pops,
    /// The street game that is on.
    pub round: Option<Round>,
    /// What the last street game brought, shown while its curtain falls.
    pub prize: Option<Prize>,
    /// The street game that has already been called out, by day and slot.
    called: Option<(usize, u32, usize)>,
}

/// The result of a street game.
#[derive(Clone, Copy, Debug)]
pub struct Prize {
    pub stars: u8,
    pub coins: u32,
    pub find: Option<(crate::album::News, &'static str)>,
}

impl Default for Game {
    fn default() -> Self {
        use Kind::*;
        let mut preview = Town::new(7, &CHAPTERS[7]);
        preview.lots[..12].copy_from_slice(&[
            Some(model::Building::new(House)),
            Some(model::Building::new(Well)),
            Some(model::Building::new(Potter)),
            Some(model::Building::new(Stoa)),
            Some(model::Building::new(Grove)),
            Some(model::Building::new(Inn)),
            Some(model::Building::new(Grove)),
            None,
            Some(model::Building::new(Bakery)),
            Some(model::Building::new(Taverna)),
            None,
            Some(model::Building::new(House)),
        ]);
        preview.lots[1].as_mut().unwrap().level = 2;
        preview.lots[3].as_mut().unwrap().level = 3;
        preview.lots[5].as_mut().unwrap().level = 2;
        let mut preview_rome = Town::new(JAPAN_START - 1, &CHAPTERS[JAPAN_START - 1]);
        preview_rome.lots[..12].copy_from_slice(&[
            Some(model::Building::new(House)),
            Some(model::Building::new(Well)),
            Some(model::Building::new(Grove)),
            Some(model::Building::new(Villa)),
            Some(model::Building::new(Aqueduct)),
            Some(model::Building::new(Forum)),
            None,
            Some(model::Building::new(Bakery)),
            Some(model::Building::new(Taverna)),
            Some(model::Building::new(Potter)),
            Some(model::Building::new(Baths)),
            Some(model::Building::new(Inn)),
        ]);
        for (lot, level) in [(3, 3), (4, 3), (5, 3), (10, 4)] {
            preview_rome.lots[lot].as_mut().unwrap().level = level;
        }
        preview_rome.lots[12] = Some(model::Building::new(Grove));
        preview_rome.lots[14] = Some(model::Building::new(Storehouse));
        preview_rome.lots[16] = Some(model::Building::new(Villa));
        let island = JAPAN_START + 5;
        let mut preview_japan = Town::new(island, &CHAPTERS[island]);
        for (lot, kind, level) in [
            (0, Storehouse, 1),
            (4, Machiya, 2),
            (6, PaperWorkshop, 2),
            (8, Temple, 3),
            (10, TeaHouse, 2),
        ] {
            preview_japan.lots[lot] = Some(model::Building {
                level,
                ..model::Building::new(kind)
            });
        }
        let island = NORDIC_START + 4;
        let mut preview_nordic = Town::new(island, &CHAPTERS[island]);
        for (lot, kind, level) in [
            (0, Storehouse, 1),
            (4, Longhouse, 3),
            (5, Fishery, 2),
            (6, FeastHall, 3),
            (7, Smokehouse, 2),
            (9, Boatyard, 3),
        ] {
            preview_nordic.lots[lot] = Some(model::Building {
                level,
                ..model::Building::new(kind)
            });
        }
        let island = OASIS_START + 14;
        let mut preview_oasis = Town::new(island, &CHAPTERS[island]);
        for (lot, kind, level) in [
            (0, OasisHome, 4),
            (5, MoonGarden, 3),
            (6, Perfumer, 2),
            (8, Caravanserai, 5),
            (10, OasisHome, 3),
            (11, Glassworks, 4),
        ] {
            preview_oasis.lots[lot] = Some(model::Building {
                level,
                ..model::Building::new(kind)
            });
        }
        Self {
            view: View::Title,
            panel: Panel::None,
            selected: 0,
            chart: 0,
            guide: 0,
            wardrobe_tab: Category::default(),
            trying: None,
            wardrobe_region: None,
            album_page: 0,
            build_page: 0,
            ledger_page: 0,
            review_guest: None,
            review_reason: None,
            info: None,
            figures: false,
            return_to_guests: false,
            from_lane: false,
            job: None,
            nearby: None,
            destination: None,
            stroll: None,
            street_action: None,
            bell_action: None,
            loading_cargo: None,
            saw_prices: false,
            calm_asked: false,
            lesson: None,
            delivered: None,
            focus: None,
            dirty: true,
            world_version: 0,
            note: String::new(),
            note_left: 0.0,
            adventure_toasts: VecDeque::new(),
            speed: 1,
            phone: !cfg!(target_os = "android")
                && std::env::var_os("NILILANE_PHONE_PREVIEW").is_some(),
            quick_menu: false,
            phone_walked: false,
            scroll_y: 0.0,
            zoom: 0.0,
            pan: Vec2::ZERO,
            clock: 0.0,
            walk_axis: Vec2::ZERO,
            walking: false,
            walk_distance: 0.0,
            walk_pointer: None,
            work: [None; LOTS],
            preview,
            preview_rome,
            preview_japan,
            preview_nordic,
            preview_oasis,
            checkpoint: 0.0,
            cue: None,
            goal_marks: None,
            thanks_seen: None,
            guard: 0.0,
            sounds: Vec::new(),
            note_failed: false,
            note_serial: 0,
            pressed: None,
            tips: Tips::default(),
            stride: Stride::default(),
            pops: Pops::default(),
            round: None,
            prize: None,
            called: None,
        }
    }
}

/// The pace that leaps to the evening.
pub const EVENING: u8 = 16;

impl Action {
    pub fn walk_to(at: Vec2) -> Self {
        Self::Stroll([(at.x * 100.0) as i16, (at.y * 100.0) as i16])
    }
}

impl Game {
    /// Whether Nili shows a piece, bought or just tried on.
    pub fn wears(&self, save: &Campaign, item: Cosmetic) -> bool {
        match self.trying {
            Some(tried) if tried.category() == item.category() => tried == item,
            _ => save.wardrobe.wearing(item),
        }
    }

    /// The caption of the button that changes the pace.
    pub fn pace_name(&self) -> &'static str {
        match self.speed {
            1 => "Tempo 1×",
            2 => "Tempo 2×",
            4 => "Tempo 4×",
            _ => "Bis zum Abend",
        }
    }

    pub fn lot_action(&self, town: &Town, lot: usize) -> Action {
        let chapter = &CHAPTERS[town.chapter];
        if town.favor_plan(chapter, lot).is_some()
            && (town
                .incident(chapter)
                .is_some_and(|(_, target)| target == lot)
                || matches!(
                    coach::next(town, chapter, self.selected, self.saw_prices),
                    Some(Step::Aid(target, _)) if target == lot
                ))
        {
            Action::AidAt(lot)
        } else {
            Action::LookAtLot(lot)
        }
    }

    pub fn nearby_action(&self, town: &Town, lot: usize) -> Action {
        let selected = self.lot_action(town, lot);
        if selected == Action::LookAtLot(lot) && town.bell_ready(&CHAPTERS[town.chapter], lot) {
            Action::RingBell(lot)
        } else {
            selected
        }
    }

    pub fn visible_town<'a>(&'a self, save: &'a Campaign) -> &'a Town {
        let region = match self.view {
            View::Street => return save.active_town().unwrap_or(&self.preview),
            View::Adventure => return &self.preview,
            View::Chart => Region::of(self.chart),
            View::Title => save
                .active_town()
                .map_or(Region::Greece, |town| Region::of(town.chapter)),
        };
        match region {
            Region::Greece => &self.preview,
            Region::Rome => &self.preview_rome,
            Region::Japan => &self.preview_japan,
            Region::Nordic => &self.preview_nordic,
            Region::Oasis => &self.preview_oasis,
        }
    }

    pub(crate) fn transition(&mut self, view: View, panel: Panel) {
        if view != self.view {
            self.world_version += 1;
            self.tips = Tips::default();
            self.stride.rest();
            self.pops.0.clear();
            self.round = None;
            self.prize = None;
            self.delivered = None;
            self.job = None;
            self.nearby = None;
            self.destination = None;
            self.stroll = None;
            self.street_action = None;
            self.bell_action = None;
            self.loading_cargo = None;
            self.work.fill(None);
        }
        self.view = view;
        self.show(panel);
    }

    pub(crate) fn show(&mut self, panel: Panel) {
        if !matches!(panel, Panel::Build | Panel::Details | Panel::Demolish) {
            self.return_to_guests = false;
        }
        self.panel = panel;
        self.trying = None;
        self.calm_asked = false;
        self.quick_menu = false;
        self.scroll_y = 0.0;
        self.lesson = None;
        self.info = match panel {
            Panel::Details if self.figures => Some(ui::Info::Shop),
            Panel::Report if self.figures => Some(ui::Info::Evening),
            _ => None,
        };
        self.focus = None;
        self.dirty = true;
    }

    pub(crate) fn phone_walk(&mut self, touch: Vec2) {
        if self.phone && !self.phone_walked && touch.length_squared() > 0.045 {
            self.phone_walked = true;
            self.dirty = true;
        }
    }

    pub fn delivery(&self) -> Option<Delivery> {
        self.delivered
            .filter(|item| self.clock - item.since < DELIVERY_TIME)
    }

    fn offer_lesson(&mut self, save: &Campaign, step: Option<Step>) -> bool {
        if self.work.iter().any(Option::is_some) {
            return false;
        }
        let Some(town) = save.active_town() else {
            return false;
        };
        let delivered = self.delivery().map(|item| item.route);
        let Some(lesson) = coach::lesson(town, step, delivered) else {
            return false;
        };
        self.lesson = Some(lesson);
        self.focus = None;
        self.dirty = true;
        self.pan = Vec2::ZERO;
        self.zoom = 0.0;
        if matches!(town.phase, Phase::Open(_)) {
            self.save(save);
        }
        true
    }

    fn guest_book(&mut self, guest: Option<usize>) {
        self.ledger_page = 1;
        self.review_guest = guest;
        self.show(Panel::Forecast);
        self.focus = Some(Action::LedgerPage(1));
    }

    fn build_effect(&mut self, from: u8) {
        let from = self.work[self.selected].map_or(from, |work| work.from);
        self.work[self.selected] = Some(Construction {
            since: self.clock,
            from,
        });
        self.world_version += 1;
        self.show(Panel::None);
    }

    fn message(&mut self, message: impl Into<String>, cue: Cue) {
        self.note = message.into();
        self.note_left = 3.2;
        self.note_failed = matches!(cue, Cue::Blocked);
        self.note_serial = self.note_serial.wrapping_add(1);
        self.cue = Some(cue);
    }

    /// Queues a cue in addition to the main cue of this frame.
    pub(crate) fn play(&mut self, cue: Cue) {
        self.play_later(cue, 0.0, None);
    }

    /// Queues a cue after `delay` seconds; `pitch` fixes the playback speed.
    pub(crate) fn play_later(&mut self, cue: Cue, delay: f32, pitch: Option<f32>) {
        if self.sounds.len() < 16 {
            self.sounds.push(Sound { cue, delay, pitch });
        }
    }

    /// Remembers a pressed button, so its rebuilt successor can still pulse.
    pub(crate) fn press(&mut self, action: Action) {
        let serial = self.pressed.map_or(0, |(_, n)| n.wrapping_add(1));
        self.pressed = Some((action, serial));
    }

    pub(crate) fn adventure_notice(&mut self, message: impl Into<String>, success: bool) {
        self.message(message, if success { Cue::Aid } else { Cue::Blocked });
    }

    pub(crate) fn adventure_toast(&mut self, message: impl Into<String>, success: bool) {
        let message = message.into();
        if self.note_left <= 0.0 {
            self.adventure_notice(message, success);
            self.note_left = 4.8;
        } else if self.adventure_toasts.len() < 6
            && !self
                .adventure_toasts
                .iter()
                .any(|(waiting, _)| *waiting == message)
        {
            self.adventure_toasts.push_back((message, success));
            // News that waits lets the current one go sooner, so it never lags behind.
            self.note_left = self.note_left.min(1.6);
        }
    }

    pub(crate) fn harvest(&mut self, good: crate::adventure::Good) {
        self.cue = Some(Cue::Harvest(good));
    }

    pub(crate) fn adventure_built(&mut self, name: &'static str) {
        self.message(name, Cue::Build);
    }

    pub(crate) fn adventure_complete(&mut self) {
        self.message("Insel abgeschlossen", Cue::Earned);
    }

    pub(crate) fn save(&mut self, save: &Campaign) {
        // Tests never touch the save of whoever runs them.
        if cfg!(test) {
            return;
        }
        if let Err(error) = save.save() {
            warn!("Nililane: {error}");
            self.message(
                "Der Spielstand konnte nicht gespeichert werden.",
                Cue::Blocked,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn frame(
    mut game: ResMut<Game>,
    mut save: ResMut<Campaign>,
    controls: Res<Controls>,
    time: Res<Time>,
    real: Res<Time<Real>>,
    hud: Res<Hud>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<StreetCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    wheel: EventReader<bevy::input::mouse::MouseWheel>,
    touches: Res<Touches>,
    changed: Query<(&Interaction, &ui::ButtonAction), Changed<Interaction>>,
    buttons: ui::FocusButtons,
    walk_pad: ui::WalkPad,
    mut adventure: ResMut<Adventure>,
    mut panel_touch: ui::PanelTouch,
) {
    if !game.phone && controls::phone_edition() {
        game.phone = true;
        game.dirty = true;
    }
    let dt = time.delta_secs();
    let real_dt = real.delta_secs();
    game.clock += dt;
    let now = game.clock;
    let mut finished = false;
    for lot in &mut game.work {
        if lot.is_some_and(|work| now - work.since >= BUILD_TIME) {
            *lot = None;
            finished = true;
        }
    }
    if finished {
        game.world_version += 1;
    }
    game.pops.tick(real_dt.min(0.1));
    game.guard = (game.guard - real_dt).max(0.0);
    // A loading hitch must not swallow the toast.
    game.note_left = (game.note_left - real_dt.min(0.1)).max(0.0);
    if game.view != View::Adventure {
        game.adventure_toasts.clear();
    } else if game.note_left == 0.0
        && let Some((message, success)) = game.adventure_toasts.pop_front()
    {
        game.adventure_toast(message, success);
    }

    let live = game.view == View::Street && game.panel == Panel::None;
    let pressed = changed.iter().find_map(|(state, action)| {
        (*state == Interaction::Pressed && !action.disabled).then_some(action.action)
    });
    let pressed = panel_touch.update(&mut game, &window, &touches, pressed);
    let walking_view = game.panel == Panel::None
        && game.lesson.is_none()
        && (game.view == View::Street
            || (game.view == View::Adventure
                && adventure.screen == crate::adventure::Screen::Walk));
    let pressed =
        if game.phone && walking_view && touches.iter().count() > 1 && touches.any_just_pressed() {
            panel_touch.second_thumb(&window, &touches)
        } else {
            pressed
        };
    // A tap beside a dialog closes it; no button should pulse for that.
    if let Some(action) = pressed
        && !changed
            .iter()
            .any(|(state, button)| *state == Interaction::Pressed && button.closes_dialog())
    {
        game.press(action);
    }
    if game.view == View::Adventure {
        crate::adventure::step(
            &mut adventure,
            &mut game,
            &mut save,
            &controls,
            &buttons,
            pressed,
            &hud,
            *window,
            camera.single().ok(),
            &mouse,
            &touches,
            &walk_pad,
            real_dt,
        );
        return;
    }
    game.walking = false;
    let running = game.view == View::Street
        && matches!(
            game.panel,
            Panel::None | Panel::Details | Panel::Nili | Panel::Forecast | Panel::Goals
        )
        && game.lesson.is_none()
        && window.focused;
    if running {
        let before = save.active_town().and_then(day_feedback);
        let previous_step = save.active_town().and_then(|town| {
            coach::next(
                town,
                &CHAPTERS[town.chapter],
                game.selected,
                game.saw_prices,
            )
        });
        let sky_before = save
            .active_town()
            .map(|town| town.sky_phase(&CHAPTERS[town.chapter]));
        let street_before = save.active_town().map(street_slots);
        let incident_before = save
            .active_town()
            .and_then(|town| town.incident(&CHAPTERS[town.chapter]));
        let phone_tour_list = game.phone && game.panel == Panel::Nili;
        let available_favor =
            |town: &Town| coach::harbor_favor(town, &CHAPTERS[town.chapter], game.selected);
        let favor_before = phone_tour_list.then(|| save.active_town().and_then(available_favor));
        let pulse_before = save.active_town().and_then(harbor_pulse);
        // The evening waits until a street game is over.
        let playing = game.round.is_some();
        let dusk = playing
            && save.active_town().is_some_and(|town| {
                let length = CHAPTERS[town.chapter].day_seconds();
                matches!(&town.phase, Phase::Open(day) if day.seconds > length - 1.0)
            });
        let completed_day = save.active_town_mut().is_some_and(|town| {
            !dusk
                && town.tick(
                    &CHAPTERS[town.chapter],
                    real_dt.min(0.25)
                        * if playing {
                            crate::play::DAY_PACE
                        } else {
                            f32::from(game.speed)
                        },
                )
        });
        if completed_day {
            finish_day(&mut game, &mut save);
            return;
        }
        let step = save.active_town().and_then(|town| {
            coach::next(
                town,
                &CHAPTERS[town.chapter],
                game.selected,
                game.saw_prices,
            )
        });
        if previous_step != step
            || favor_before
                .is_some_and(|before| before != save.active_town().and_then(available_favor))
        {
            game.dirty = true;
        }
        let after = save.active_town().and_then(day_feedback);
        if let (
            Some((time_before, sales_before, replies_before)),
            Some((time_after, sales_after, replies_after)),
        ) = (before, after)
        {
            if time_before < 8.0 && time_after >= 8.0 {
                game.dirty = true;
                game.cue = Some(Cue::Ferry);
            } else if sales_after > sales_before {
                game.cue = Some(Cue::Sale);
            }
            if replies_after != replies_before
                && matches!(game.panel, Panel::Details | Panel::Forecast | Panel::Goals)
            {
                game.dirty = true;
            }
        }
        if let Some(town) = save.active_town()
            && (sky_before != Some(town.sky_phase(&CHAPTERS[town.chapter]))
                || street_before != Some(street_slots(town)))
        {
            game.dirty = true;
        }
        if let Some((event, _)) = save
            .active_town()
            .and_then(|town| town.incident(&CHAPTERS[town.chapter]))
            && incident_before.is_none()
        {
            game.message(
                if event.shuts() {
                    format!("{}! Der Laden ist zu, bis Nili hilft", event.event_name())
                } else {
                    format!("{} · Schnelle Hilfe lohnt sich", event.event_name())
                },
                Cue::Alert,
            );
            game.dirty = true;
        }
        if let (Some(before), Some(town)) = (pulse_before, save.active_town()) {
            harbor_news(&mut game, town, before);
        }
        if let Some(town) = save.active_town() {
            goal_news(&mut game, town);
            call_play(&mut game, town);
            let free = game.note_left <= 0.0;
            match game.tips.sow(town, free) {
                Some(tips::Honour::Arrives) => {
                    game.message("Ein Ehrengast ist da · Folge der Krone", Cue::Ferry);
                }
                Some(tips::Honour::Delighted(door)) => {
                    let at = Vec3::new(door.x, 1.2, door.y);
                    game.pops.push(at, "Der Ehrengast ist begeistert!", true);
                    game.play_later(Cue::Star, 0.0, None);
                }
                _ => {}
            }
        }
        greet_patrons(&mut game, &mut save);
        if after.is_some() {
            game.checkpoint += real_dt;
            if game.checkpoint >= 5.0 {
                game.checkpoint = 0.0;
                game.save(&save);
            }
        }
        if live
            && game.job.is_none()
            // Beside a running street game nobody would see the lesson that stops the clock.
            && game.round.is_none()
            && save.active_town().and_then(active_route).is_none()
            && game.offer_lesson(&save, step)
        {
            return;
        }
    }

    game.walk_axis = Vec2::ZERO;
    let can_walk = live
        && game.lesson.is_none()
        && window.focused
        && save
            .active_town()
            .is_some_and(|town| matches!(town.phase, Phase::Open(_)));
    if can_walk {
        let touch = ui::walk_input(&walk_pad, &window, &touches, &mouse, &mut game.walk_pointer);
        game.phone_walk(touch);
        let mut axis = (touch + controls.walk).clamp_length_max(1.0);
        let arrived = if axis.length_squared() > 0.02 {
            game.stroll = None;
            false
        } else {
            stroll(&mut game, &save, &mut axis)
        };
        if let Some(town) = save.active_town_mut() {
            gather_tips(&mut game, town, real_dt.min(0.1));
        }
        if game.round.is_some() {
            let tapped = touches.any_just_pressed()
                || mouse.just_pressed(MouseButton::Left) && game.walk_pointer.is_none();
            let standing = game
                .round
                .as_ref()
                .is_some_and(|round| round.play.standing());
            if controls.got(controls::B) || pressed == Some(Action::LeavePlay) {
                game.round = None;
                game.prize = None;
                game.cue = Some(Cue::Back);
                game.dirty = true;
            } else if controls.got(controls::START) || pressed == Some(Action::Pause) {
                apply(Action::Pause, &mut game, &mut save);
            } else {
                let act = controls.got(controls::A)
                    || pressed == Some(Action::PlayAct)
                    || standing && tapped && pressed.is_none();
                drive_play(&mut game, &mut save, axis, act, real_dt.min(0.1));
            }
            return;
        }
        if save.active_town().and_then(active_route).is_some() {
            if controls.got(controls::B) || pressed == Some(Action::CancelErrand) {
                apply(Action::CancelErrand, &mut game, &mut save);
            } else if controls.got(controls::START) || pressed == Some(Action::Pause) {
                apply(Action::Pause, &mut game, &mut save);
            } else if controls.got(controls::Y) || pressed == Some(Action::Speed) {
                apply(Action::Speed, &mut game, &mut save);
            } else {
                drive_errand(
                    &mut game,
                    &mut save,
                    axis,
                    dt,
                    arrived || controls.got(controls::A) || pressed == Some(Action::DoErrand),
                );
            }
            return;
        }
        if let Some(town) = save.active_town_mut() {
            walk_day(&mut game, town, axis, dt);
        }
        // A tap on a cat or a heap of leaves means: go there and do it.
        if arrived && let Some(Nearby::Activity(slot, _)) = game.nearby {
            apply(Action::StreetHelp(slot), &mut game, &mut save);
            return;
        }
    } else {
        game.walk_pointer = None;
    }

    if let Some(lesson) = game.lesson {
        let accept = controls.got(controls::A)
            || (controls.got(controls::Y) && lesson.prompt == Prompt::Action(Step::StartDay))
            || (controls.got(controls::R3)
                && matches!(lesson.prompt, Prompt::Action(Step::Tour(..))));
        if let Some(Action::Lesson(accepted)) = pressed {
            apply(Action::Lesson(accepted), &mut game, &mut save);
        } else if controls.got(controls::B) {
            apply(Action::Lesson(false), &mut game, &mut save);
        } else if accept {
            apply(Action::Lesson(true), &mut game, &mut save);
        }
        return;
    }
    if let Some(action) = pressed {
        apply(action, &mut game, &mut save);
        return;
    }

    if controls.got(controls::B) {
        apply(Action::Back, &mut game, &mut save);
        return;
    }
    if controls.got(controls::START) && game.view == View::Street {
        if matches!(game.panel, Panel::None | Panel::Pause) {
            apply(Action::Pause, &mut game, &mut save);
        }
        return;
    }
    if game.view == View::Chart && game.panel == Panel::None {
        let shortcuts = [
            (controls::Y, Action::Tutorial),
            (controls::RB, Action::ChartPage(true)),
            (controls::LB, Action::ChartPage(false)),
        ];
        if let Some((_, action)) = shortcuts.into_iter().find(|(key, _)| controls.got(*key)) {
            apply(action, &mut game, &mut save);
            return;
        }
    }

    if let Some(forward) = [(controls::RB, true), (controls::LB, false)]
        .into_iter()
        .find_map(|(key, forward)| controls.got(key).then_some(forward))
        && let Some(action) = tab_step(&game, &save, forward)
    {
        apply(action, &mut game, &mut save);
        return;
    }

    if game.panel == Panel::Charm
        && controls.got(controls::Y)
        && save
            .active_town()
            .is_some_and(|town| town.wager_offer(&CHAPTERS[town.chapter]).is_some())
    {
        apply(Action::Wager, &mut game, &mut save);
        return;
    }
    if game.view == View::Street
        && controls.got(controls::VIEW)
        && matches!(game.panel, Panel::None | Panel::Forecast | Panel::Report)
    {
        let action = if game.panel == Panel::Forecast && game.ledger_page == 1 {
            Action::Back
        } else {
            Action::Feedback
        };
        apply(action, &mut game, &mut save);
        return;
    }

    if (live || game.panel == Panel::Nili)
        && controls.got(controls::R3)
        && save.active_town().is_some_and(|town| town.chapter > 0)
    {
        apply(Action::Nili, &mut game, &mut save);
        return;
    }
    if live {
        let Some(town) = save.active_town() else {
            return;
        };
        let chapter = &CHAPTERS[town.chapter];
        if controls.got(controls::X) {
            apply(Action::Goals, &mut game, &mut save);
            return;
        }
        if controls.got(controls::Y) && game.job.is_none() {
            let action = if town.planning() {
                Action::Open
            } else {
                Action::Speed
            };
            apply(action, &mut game, &mut save);
            return;
        }
        if controls.got(controls::A) {
            let action = if game.job.is_some() {
                Action::Dispatch
            } else if !town.planning() {
                match game.nearby {
                    Some(Nearby::Building(lot)) => game.nearby_action(town, lot),
                    Some(Nearby::Activity(slot, _)) => Action::StreetHelp(slot),
                    Some(Nearby::Play(_)) => Action::JoinPlay,
                    None => match game.lot_action(town, game.selected) {
                        action @ Action::AidAt(_) => action,
                        _ => return,
                    },
                }
            } else {
                Action::Plot
            };
            apply(action, &mut game, &mut save);
            return;
        }
        if controls.got(controls::RB) {
            apply(Action::Forecast, &mut game, &mut save);
            return;
        }
        if controls.got(controls::LB) {
            game.zoom = 0.0;
            game.pan = Vec2::ZERO;
        }
        if let Some(dir) = controls.direction
            && (town.planning() || game.job.is_some())
        {
            let row = lot_row(game.selected);
            let col = lot_col(game.selected);
            let (next_row, next_col) = match dir {
                Direction::Left => (row, col.saturating_sub(1)),
                Direction::Right => (row, col + 1),
                Direction::Up => (0, col),
                Direction::Down => (1, col),
            };
            select(
                &mut game,
                lot_id(next_row, next_col.min(chapter.layout.row(next_row) - 1)),
            );
        }
        let mut wheel = wheel;
        let scroll: f32 = wheel
            .read()
            .map(|event| {
                use bevy::input::mouse::MouseScrollUnit::*;
                match event.unit {
                    Line => event.y,
                    Pixel => event.y * 0.03,
                }
            })
            .sum();
        game.zoom = (game.zoom + controls.zoom * dt * 0.85 + scroll * 0.1).clamp(-0.45, 0.8);
        if controls.pan.length_squared() > 0.14 {
            game.pan += Vec2::new(controls.pan.x, -controls.pan.y) * dt * 6.0;
            game.pan = game.pan.clamp(Vec2::new(-5.0, -2.0), Vec2::new(5.0, 3.0));
        }
        // Marked requests take priority when tapping an occupied parcel.
        if game.walk_pointer.is_none()
            && !buttons
                .iter()
                .any(|(_, _, _, state)| *state != Interaction::None)
        {
            let touch = touches
                .iter_just_pressed()
                .next()
                .map(|touch| touch.position());
            let pointer = touch.or_else(|| {
                if mouse.just_pressed(MouseButton::Left) {
                    window.cursor_position()
                } else {
                    None
                }
            });
            if let (Some(pointer), Ok((camera, transform))) = (pointer, camera.single())
                && let Some(lot) = crate::world::pick(camera, transform, pointer, chapter.layout)
            {
                if game.job.is_none() && town.lots[lot].is_some() {
                    let action = game.lot_action(town, lot);
                    apply(action, &mut game, &mut save);
                } else if lot == game.selected && (town.planning() || game.job.is_some()) {
                    let action = if game.job.is_some() {
                        Action::Dispatch
                    } else {
                        Action::Plot
                    };
                    apply(action, &mut game, &mut save);
                } else {
                    select(&mut game, lot);
                }
            }
        }
    } else {
        if buttons.is_empty() {
            return;
        }
        if let Some(dir) = controls.direction {
            // Left and right set a focused volume control instead of moving on.
            if let (
                Panel::Options,
                Some(Action::Volume(channel)),
                Direction::Left | Direction::Right,
            ) = (game.panel, game.focus.or(hud.first), dir)
            {
                apply(
                    Action::VolumeStep(channel, dir == Direction::Right),
                    &mut game,
                    &mut save,
                );
                return;
            }
            game.focus = ui::move_focus(game.focus.or(hud.first), dir, &buttons).or(hud.first);
        }
        if controls.got(controls::A)
            && let Some(action) = game.focus.or(hud.first)
        {
            apply(action, &mut game, &mut save);
        }
    }
}

/// The neighbouring tab for LB/RB in panels with a tab row; it wraps around.
fn tab_step(game: &Game, save: &Campaign, forward: bool) -> Option<Action> {
    let next = |current: usize, count: usize, open: &dyn Fn(usize) -> bool| {
        (1..count)
            .map(|n| {
                if forward {
                    (current + n) % count
                } else {
                    (current + count - n) % count
                }
            })
            .find(|&page| open(page))
    };
    match game.panel {
        Panel::Forecast => {
            let report = save
                .active_town()
                .is_some_and(|town| matches!(town.phase, Phase::Report(_)));
            next(game.ledger_page, 4, &|page| {
                !(report && matches!(page, 0 | 2))
            })
            .map(Action::LedgerPage)
        }
        Panel::Guide if !game.phone => {
            next(game.guide, ui::GUIDE_PAGES, &|_| true).map(Action::GuideTab)
        }
        Panel::Wardrobe => {
            let current = Category::ALL
                .iter()
                .position(|&tab| tab == game.wardrobe_tab)?;
            next(current, Category::ALL.len(), &|_| true)
                .map(|tab| Action::WardrobeTab(Category::ALL[tab]))
        }
        Panel::Album => next(game.album_page, Region::ALL.len(), &|_| true).map(Action::AlbumPage),
        _ => None,
    }
}

fn active_route(town: &Town) -> Option<Route> {
    if let Phase::Open(day) = &town.phase {
        day.route
    } else {
        None
    }
}

fn take_control(town: &mut Town, game: &mut Game, resume: bool) {
    let Phase::Open(day) = &mut town.phase else {
        return;
    };
    if resume && day.nili.is_some() {
        return;
    }
    let layout = CHAPTERS[town.chapter].layout;
    let Some(route) = day.route else {
        day.nili.get_or_insert_with(|| NiliControl {
            position: if day.seconds == 0.0 {
                [0.0, 0.10]
            } else {
                motion::ground(motion::stop(day.nili_at, layout), layout).to_array()
            },
            yaw: 0.22,
            stage: ManualStage::Pickup,
        });
        return;
    };
    let current = motion::job_walk(route, day.seconds, layout);
    let stage = match route.stage(day.seconds).0 {
        RouteStage::Approach | RouteStage::Collect => ManualStage::Pickup,
        RouteStage::Carry | RouteStage::Deliver => ManualStage::Delivery,
    };
    let mut nili = day.nili.unwrap_or(NiliControl {
        position: motion::ground(current.at, layout).to_array(),
        yaw: current.yaw,
        stage,
    });
    nili.stage = stage;
    day.nili = Some(nili);
    game.zoom = 0.0;
    game.pan = Vec2::ZERO;
    game.walk_distance = 0.0;
    game.walk_axis = Vec2::ZERO;
    game.walk_pointer = None;
    game.checkpoint = 0.0;
    game.dirty = true;
}

fn street_slots(town: &Town) -> [Option<Activity>; street::SPOTS] {
    street::spots(town, &CHAPTERS[town.chapter]).map(|spot| spot.map(|spot| spot.activity))
}

fn steer(
    game: &mut Game,
    nili: &mut NiliControl,
    axis: Vec2,
    dt: f32,
    layout: crate::layout::Layout,
    quick: f32,
) {
    game.walk_axis = axis;
    let dt = dt.min(0.25);
    let pace = game.stride.pace(axis, dt, quick);
    let amount = motion::walk(nili, axis * (4.55 * pace * dt), layout);
    game.walk_distance += amount;
    game.walking = amount > 0.0001;
}

/// Picks up the tips around Nili, with a rising chime for each coin of a chain.
fn gather_tips(game: &mut Game, town: &mut Town, dt: f32) {
    let Phase::Open(day) = &town.phase else {
        return;
    };
    let Some(nili) = day.nili else { return };
    let catches = game
        .tips
        .gather(Vec2::from_array(nili.position), town.charm, dt);
    for (n, catch) in catches.into_iter().enumerate() {
        let value = catch.value + town.keepsakes(Keepsake::Shell);
        town.tip(value + catch.bonus);
        let at = Vec3::new(catch.at.x, 0.75, catch.at.y);
        if catch.bonus > 0 {
            game.pops.push(
                at,
                format!("Serie ×{} · +{}", catch.combo, value + catch.bonus),
                true,
            );
            game.play_later(Cue::Goal, 0.08, Some(1.12));
        } else {
            game.pops.push(at, format!("+{value}"), false);
        }
        game.play_later(Cue::Tip, n as f32 * 0.05, Some(tips::chime(catch.combo)));
    }
}

/// How much faster Nili runs than usual.
fn quickness(town: &Town) -> f32 {
    let charm = if town.charm == Some(Charm::Hooves) {
        0.25
    } else {
        0.0
    };
    charm + 0.12 * town.keepsakes(Keepsake::Sandals) as f32
}

/// Lets Nili walk by herself to the place that was tapped. True on arrival.
fn stroll(game: &mut Game, save: &Campaign, axis: &mut Vec2) -> bool {
    let Some(to) = game.stroll else {
        return false;
    };
    let Some(town) = save.active_town() else {
        return false;
    };
    let Phase::Open(day) = &town.phase else {
        return false;
    };
    let Some(nili) = day.nili else {
        return false;
    };
    let from = Vec2::from_array(nili.position);
    let layout = CHAPTERS[town.chapter].layout;
    if let Some(way) = motion::toward(from, to, layout) {
        *axis = way;
        return false;
    }
    game.stroll = None;
    true
}

fn walk_day(game: &mut Game, town: &mut Town, axis: Vec2, dt: f32) {
    let chapter = &CHAPTERS[town.chapter];
    take_control(town, game, true);
    let quick = quickness(town);
    let Phase::Open(day) = &mut town.phase else {
        return;
    };
    let Some(nili) = day.nili.as_mut() else {
        return;
    };
    if !game
        .street_action
        .is_some_and(|(_, _, since)| game.clock - since < 0.50)
    {
        steer(game, nili, axis, dt, chapter.layout, quick);
    }
    let position = nili.position;
    let lot = motion::nearby_lot(town, position, chapter.layout);
    if game.walking
        && game
            .job
            .is_some_and(|job| lot.is_some_and(|lot| job.plan(town, chapter, lot).is_ok()))
        && let Some(lot) = lot
    {
        select(game, lot);
    }
    let nearby = street::spots(town, chapter)
        .iter()
        .enumerate()
        .find_map(|(slot, spot)| {
            spot.filter(|spot| spot.in_range(position))
                .map(|spot| Nearby::Activity(slot, spot.activity))
        })
        .or_else(|| {
            crate::play::offer(town, chapter)
                .filter(|open| open.at.distance(Vec2::from_array(position)) < crate::play::JOIN)
                .map(|open| Nearby::Play(open.play))
        })
        .or_else(|| lot.map(Nearby::Building));
    if game.nearby != nearby {
        game.nearby = nearby;
        game.dirty = true;
    }
}

/// Calls out a street game once when it begins.
fn call_play(game: &mut Game, town: &Town) {
    let Some(open) = crate::play::offer(town, &CHAPTERS[town.chapter]) else {
        return;
    };
    let key = (town.chapter, town.day, open.slot);
    // Nobody can join in the middle of a tour, so the call waits for its end.
    let touring = matches!(&town.phase, Phase::Open(day) if day.route.is_some());
    if game.called == Some(key) || game.round.is_some() || touring {
        return;
    }
    // At high speed the sign would be gone before an earlier message ends.
    if game.note_left > 0.0 && game.speed <= 1 {
        return;
    }
    game.called = Some(key);
    game.message(format!("{} · Spiel mit!", open.play.name()), Cue::Alert);
    game.dirty = true;
}

/// Starts the street game Nili stands at.
fn join_play(game: &mut Game, town: &mut Town) -> bool {
    let chapter = &CHAPTERS[town.chapter];
    let Some(open) = crate::play::offer(town, chapter) else {
        return false;
    };
    let Phase::Open(day) = &mut town.phase else {
        return false;
    };
    let Some(nili) = &mut day.nili else {
        return false;
    };
    if day.route.is_some() || open.at.distance(Vec2::from_array(nili.position)) > crate::play::JOIN
    {
        return false;
    }
    if open.play.standing() {
        nili.position = open.at.to_array();
        nili.yaw = if open.play == Play::Fishing { 0.6 } else { 0.0 };
    }
    let seed = town.chapter as u32 * 947 + town.day * 61 + open.slot as u32 * 13;
    game.round = Some(Round::new(open, chapter.layout, seed));
    game.note_left = 0.0;
    game.prize = None;
    game.job = None;
    game.nearby = None;
    game.destination = None;
    game.zoom = 0.0;
    game.pan = Vec2::ZERO;
    game.stride.rest();
    game.cue = Some(Cue::Day);
    game.dirty = true;
    true
}

/// One frame of a street game.
fn drive_play(game: &mut Game, save: &mut Campaign, axis: Vec2, act: bool, dt: f32) {
    let Some(mut round) = game.round.take() else {
        return;
    };
    let tutorial = save.in_tutorial();
    let Some(town) = save.active_town_mut() else {
        return;
    };
    let chapter = &CHAPTERS[town.chapter];
    let quick = quickness(town);
    let Phase::Open(day) = &mut town.phase else {
        return;
    };
    let Some(nili) = day.nili.as_mut() else {
        return;
    };
    if !round.play.standing() && !round.busy() && round.over.is_none() {
        let axis = match round.watching() {
            Some(spot) => {
                let way = spot - Vec2::from_array(nili.position);
                if way.length() > 0.12 {
                    way.normalize() * (way.length() * 2.5).min(1.0)
                } else {
                    Vec2::ZERO
                }
            }
            None => axis,
        };
        steer(game, nili, axis, dt, chapter.layout, quick);
    }
    let at = Vec2::from_array(nili.position);
    let was = round.busy();
    let near = round.near;
    for cheer in round.step(at, act, dt) {
        let great = cheer.tone == Tone::Great;
        match cheer.tone {
            Tone::Good => {
                game.play_later(Cue::Tip, 0.0, Some(tips::chime(round.score.min(11))));
            }
            Tone::Great => game.play_later(Cue::Star, 0.0, None),
            Tone::Miss => game.play_later(Cue::Back, 0.0, None),
            Tone::Tap => game.play_later(Cue::Confirm, 0.0, None),
        }
        game.pops.push(cheer.at, cheer.text, great);
    }
    game.dirty |= round.near != near;
    if round.busy() && !was && round.play != Play::Fishing {
        // Nili bends down for a look or a dig.
        game.street_action = Some((usize::MAX, Activity::Scraps, game.clock));
        game.play_later(Cue::Street(Activity::Leaves), 0.0, None);
    }
    let Some(over) = round.over else {
        game.round = Some(round);
        return;
    };
    if !round.paid && over >= 0.35 {
        round.paid = true;
        let stars = round.stars();
        let (coins, renown) = crate::play::finish(town, round.slot, round.play, stars);
        let region = chapter.region;
        let find = if tutorial {
            None
        } else {
            save.album
                .collect(region, round.play, stars)
                .map(|news| (news, crate::album::name(region, round.play)))
        };
        let _ = renown;
        welcome(game, save);
        game.prize = Some(Prize { stars, coins, find });
        for n in 0..stars {
            game.play_later(Cue::Star, 0.15 + f32::from(n) * 0.24, None);
        }
        if stars == 3 || find.is_some() {
            game.play_later(Cue::Earned, 0.9, None);
        }
        game.dirty = true;
        game.save(save);
    }
    // The curtain falls by itself, or with the button.
    if over > crate::play::CURTAIN || act && over > 0.9 {
        game.prize = None;
        game.dirty = true;
    } else {
        game.round = Some(round);
    }
}

fn drive_errand(game: &mut Game, save: &mut Campaign, axis: Vec2, dt: f32, work: bool) {
    let Some(town) = save.active_town_mut() else {
        return;
    };
    let chapter = &CHAPTERS[town.chapter];
    let quick = quickness(town);
    let Phase::Open(day) = &mut town.phase else {
        return;
    };
    let Some((route, old)) = day.manual_route() else {
        return;
    };
    let nili = day.nili.as_mut().expect("manual route has a position");
    let layout = chapter.layout;
    let dt = dt.min(0.25);
    game.walk_axis = Vec2::ZERO;
    let mut checkpoint = false;
    match nili.stage {
        ManualStage::Pickup | ManualStage::Delivery => {
            steer(game, nili, axis, dt, layout, quick);
            if work {
                if motion::can_work(*nili, route, layout) {
                    let point = motion::stop(nili.target(route), layout).xz();
                    let turn = point - Vec2::from_array(nili.position);
                    if turn.length_squared() > 0.004 {
                        nili.yaw = turn.x.atan2(turn.y);
                    }
                    nili.stage = nili.stage.confirm();
                    game.walking = false;
                    game.cue = Some(Cue::Confirm);
                    checkpoint = true;
                } else {
                    game.message("Geh näher an die Markierung.", Cue::Blocked);
                }
            }
        }
        ManualStage::Collect(progress) => {
            let next = (progress + dt / 0.86).min(1.0);
            nili.stage = if next < 1.0 {
                ManualStage::Collect(next)
            } else {
                checkpoint = true;
                ManualStage::Delivery
            };
        }
        ManualStage::Unload(progress) => {
            nili.stage = ManualStage::Unload((progress + dt / 0.79).min(1.0));
        }
    }
    if checkpoint || motion::can_work(old, route, layout) != motion::can_work(*nili, route, layout)
    {
        game.dirty = true;
    }
    if let Some(route) = town.finish_controlled(chapter) {
        delivery_notice(game, save, route);
        return;
    }
    if checkpoint {
        game.checkpoint = 0.0;
        game.save(save);
    }
}

/// Announces a medal that is new since `before`.
fn medal_news(game: &mut Game, save: &Campaign, before: [usize; Medal::ALL.len()]) {
    if let Some((medal, tier, pay)) = medals::news(&before, save) {
        game.message(
            format!(
                "Medaille · {} in {} · +{pay} {}",
                medal.name(),
                Medal::metal(tier),
                if pay == 1 {
                    "Kleiderstern"
                } else {
                    "Kleidersterne"
                }
            ),
            Cue::Star,
        );
    }
}

/// How long a choice that opened by itself waits for a deliberate click.
const GUARD: f32 = 0.9;

fn finish_day(game: &mut Game, save: &mut Campaign) {
    let medals = medals::tiers(save);
    game.job = None;
    game.nearby = None;
    game.destination = None;
    game.street_action = None;
    game.round = None;
    game.prize = None;
    if let Some(town) = save.active_town()
        && let Phase::Report(report) = &town.phase
    {
        let (chapter, day, stars, income) = (
            town.chapter,
            town.day,
            report.stars,
            town.totals.income + town.totals.caravan_income,
        );
        let tally = report.tally.clone();
        let rough = town.rough;
        let won = if report.wager == Some(true) {
            town.wager_stars()
        } else {
            0
        };
        if stars > 0 {
            save.record(chapter, day, stars);
            save.record_income(chapter, income);
            if rough {
                save.record_storm(chapter, stars);
            }
        }
        if !save.in_tutorial() {
            save.feats.book(&tally);
            save.feats.wagers += won;
        }
        game.cue = Some(if stars > 0 { Cue::Earned } else { Cue::Day });
    }
    medal_news(game, save, medals);
    welcome(game, save);
    game.show(Panel::Report);
    game.save(save);
}

/// The first game or, at the latest, the first evening brings stars for new clothes.
fn welcome(game: &mut Game, save: &mut Campaign) {
    if save.feats.welcomed || save.in_tutorial() {
        return;
    }
    save.feats.welcomed = true;
    game.message(
        format!(
            "Geschenk: {} Kleidersterne! Schau in Nilis Garderobe.",
            medals::WELCOME
        ),
        Cue::Star,
    );
}

fn delivery_notice(game: &mut Game, save: &Campaign, route: Route) {
    game.delivered = Some(Delivery {
        route,
        since: game.clock,
    });
    if route.favor {
        let town = save.active_town().unwrap();
        let (title, rushed) = if let Phase::Open(day) = &town.phase {
            (day.favor.resolved_name(), day.favor_rushed)
        } else {
            ("Bitte vom Kai erfüllt", false)
        };
        let currency = Region::of(town.chapter).currency();
        let late = matches!(&town.phase, Phase::Open(day) if day.favor.incident())
            && town
                .quests(&CHAPTERS[town.chapter])
                .iter()
                .any(|(goal, state)| {
                    matches!(goal, crate::campaign::Goal::Rush(_))
                        && *state == model::QuestState::Active
                });
        game.message(
            if rushed {
                format!(
                    "{title} · Schnell geholfen! +{} {currency} · +{} Ansehen",
                    6 + model::RUSH_COINS,
                    2 + model::RUSH_RENOWN
                )
            } else if late {
                format!("{title} · +6 {currency} · Für den Auftrag war es zu spät")
            } else {
                format!("{title} · +6 {currency} · +2 Ansehen")
            },
            Cue::Aid,
        );
    } else {
        game.message(route.job.delivered(), Cue::Aid);
    }
    game.dirty = true;
    game.save(save);
}

/// A snapshot of the running day, compared before and after each simulation step.
#[derive(Clone, Copy)]
struct HarborPulse {
    streak: u16,
    seconds: f32,
}

fn harbor_pulse(town: &Town) -> Option<HarborPulse> {
    let Phase::Open(day) = &town.phase else {
        return None;
    };
    Some(HarborPulse {
        streak: day.streak,
        seconds: day.seconds,
    })
}

/// Toasts for what the last simulation step brought to the street.
fn harbor_news(game: &mut Game, town: &Town, before: HarborPulse) {
    let (Some(after), Phase::Open(day)) = (harbor_pulse(town), &town.phase) else {
        return;
    };
    let chapter = &CHAPTERS[town.chapter];
    if let Some(gathering) = day.event
        && before.seconds < gathering.at
        && after.seconds >= gathering.at
    {
        game.message(
            format!(
                "{} · Die Gäste sind da",
                gathering.event.title(chapter.region)
            ),
            Cue::Ferry,
        );
    }
    // A streak is nice to know but never hides a toast that is still on screen.
    let step = model::STREAK_STEP;
    if after.streak > before.streak
        && after.streak / step > before.streak / step
        && game.note_left <= 0.0
    {
        game.message(
            format!("Serie ×{} · +1 Ansehen", after.streak - after.streak % step),
            Cue::Aid,
        );
    }
}

/// The harbor and quest whose patron wants to thank Nili right now.
fn thankful(save: &Campaign) -> Option<(usize, (usize, crate::campaign::Goal))> {
    let town = save.active_town().filter(|_| !save.in_tutorial())?;
    Some((town.chapter, town.grateful(&CHAPTERS[town.chapter])?))
}

/// The thank-you opens by itself once, as soon as nothing else is going on.
fn greet_patrons(game: &mut Game, save: &mut Campaign) {
    if game.view != View::Street || game.panel != Panel::None || game.note_left > 0.0 {
        return;
    }
    if let Some((chapter, (index, _))) = thankful(save)
        && game.thanks_seen != Some((chapter, index))
    {
        apply(Action::Thanks, game, save);
        game.play_later(Cue::Goal, 0.0, None);
    }
}

/// Announces each objective the moment it is reached, whether by building in the morning
/// or by sales, a tour, the bell or help in the street during the day.
fn goal_news(game: &mut Game, town: &Town) {
    if matches!(town.phase, Phase::Report(_)) {
        return;
    }
    let chapter = &CHAPTERS[town.chapter];
    let met = town.goals_met(chapter);
    let mut stars = town.secured_stars(chapter);
    let quests = town.quests(chapter);
    let waiting = quests
        .iter()
        .enumerate()
        .filter(|(_, (_, state))| *state == QuestState::Waiting)
        .fold(0u64, |mask, (index, _)| mask | 1 << index.min(63));
    if let Some((island, day, before, secured, waited)) = game.goal_marks
        && (island, day) == (town.chapter, town.day)
    {
        let finale = stars == 3 && secured < 3;
        let reached = chapter
            .objectives(town.chapter)
            .enumerate()
            .find(|&(index, _)| (met & !before) & 1 << index.min(63) != 0);
        if let Some((_, goal)) = reached {
            // The last goal and the third star arrive together: one toast for both.
            game.message(
                if finale {
                    "Alle Ziele erreicht · Drei Sterne sind dir sicher".to_owned()
                } else if let Some(&(next, _)) =
                    quests.iter().enumerate().find_map(|(index, quest)| {
                        (waited & !waiting & 1 << index.min(63) != 0
                            && quest.1 == QuestState::Active)
                            .then_some(quest)
                    })
                {
                    format!("Erledigt: {} · Neu: {}", goal.label(), next.label())
                } else {
                    format!("Ziel erreicht: {}", goal.label())
                },
                Cue::Earned,
            );
            game.dirty = true;
        } else if finale && game.note_left <= 0.0 {
            game.message("Drei Sterne sind dir sicher", Cue::Earned);
            game.dirty = true;
        } else if finale {
            // Another toast is still showing; celebrate once it is gone.
            stars = secured;
        }
        if finale && stars == 3 {
            game.play_later(Cue::Star, 0.35, None);
        }
    }
    game.goal_marks = Some((town.chapter, town.day, met, stars, waiting));
}

fn day_feedback(town: &Town) -> Option<(f32, u32, u32)> {
    match &town.phase {
        Phase::Open(day) => Some((day.seconds, day.tally.served_total(), day.tally.responses())),
        _ => None,
    }
}

fn select(game: &mut Game, lot: usize) {
    if game.selected != lot {
        game.selected = lot;
        game.dirty = true;
    }
}

fn start(chapter: usize, tutorial: bool, game: &mut Game, save: &mut Campaign) {
    let available = if tutorial {
        chapter < coach::ISLANDS
    } else {
        save.unlocked(chapter)
    };
    if !available {
        return;
    }
    let rule = &CHAPTERS[chapter];
    let moored = (!tutorial).then(|| save.take_moored(chapter)).flatten();
    let resuming = moored.is_some();
    let rough = !tutorial && save.rough_sea();
    let mut town = moored.unwrap_or_else(|| {
        if rough {
            Town::rough(chapter, rule)
        } else {
            Town::new(chapter, rule)
        }
    });
    // Nobody brings savings along on rough sea.
    let bonus = if tutorial || resuming || town.rough {
        0
    } else {
        save.travel_bonus(chapter)
    };
    town.coins += bonus;
    game.saw_prices = false;
    game.delivered = None;
    game.bell_action = None;
    game.loading_cargo = None;
    game.selected = coach::next(&town, rule, 1, false)
        .and_then(Step::lot)
        .unwrap_or(1);
    save.enter_town(town, tutorial);
    game.chart = chapter;
    game.job = None;
    game.work.fill(None);
    game.zoom = 0.0;
    game.pan = Vec2::ZERO;
    game.speed = 1;
    game.checkpoint = 0.0;
    game.note_left = 0.0;
    game.transition(View::Street, Panel::Brief);
    if resuming {
        apply(Action::Resume, game, save);
    }
    if bonus > 0 {
        game.message(
            format!("+{bonus} Startmünzen aus dem letzten Hafen"),
            Cue::Earned,
        );
    }
    game.world_version += 1;
    game.save(save);
}

fn open_chart(game: &mut Game, save: &mut Campaign) {
    if save.leave_tutorial() {
        game.chart = save.town.as_ref().map_or(0, |town| town.chapter);
        game.saw_prices = false;
        game.speed = 1;
        game.zoom = 0.0;
        game.pan = Vec2::ZERO;
        game.checkpoint = 0.0;
        game.note_left = 0.0;
        game.save(save);
    } else if let Some(town) = &save.town {
        game.chart = town.chapter;
    }
    game.transition(View::Chart, Panel::None);
    game.focus = Some(Action::Choose(game.chart));
}

fn follow_step(step: Step, game: &mut Game, save: &mut Campaign) {
    if let Some(lot) = step.lot() {
        select(game, lot);
    }
    match step {
        Step::Build(..) | Step::Price(_) => apply(Action::Plot, game, save),
        Step::Upgrade(_) => {
            apply(Action::Plot, game, save);
            game.focus = Some(Action::Upgrade);
        }
        Step::StartDay => apply(Action::Open, game, save),
        Step::Aid(..) => apply(Action::Aid, game, save),
        Step::Tour(_, job) => {
            apply(Action::Nili, game, save);
            game.focus = Some(Action::ChooseJob(job));
        }
        Step::Arrivals | Step::Evening => {}
    }
}

pub(crate) fn apply(action: Action, game: &mut Game, save: &mut Campaign) {
    game.cue = Some(Cue::Confirm);

    match action {
        Action::Adventure(Command::Enter) => game.transition(View::Adventure, Panel::None),
        Action::Adventure(_) => {}
        Action::Begin => start(0, false, game, save),
        Action::Resume => {
            let Some(town) = save.active_town_mut() else {
                return;
            };
            game.chart = town.chapter;
            game.selected = if town.planning() {
                coach::next(town, &CHAPTERS[town.chapter], 1, game.saw_prices)
                    .and_then(Step::lot)
                    .unwrap_or(1)
            } else {
                1
            };
            game.job = None;
            game.transition(
                View::Street,
                if matches!(town.phase, Phase::Report(_)) {
                    Panel::Report
                } else {
                    Panel::None
                },
            );
            take_control(town, game, true);
        }
        Action::Chart => open_chart(game, save),
        Action::Title => game.transition(View::Title, Panel::None),
        Action::Tutorial => {
            if game.view == View::Chart && game.panel == Panel::None {
                start(0, true, game, save);
            }
        }
        Action::Choose(chapter) => {
            if game.chart == chapter && save.unlocked(chapter) {
                apply(Action::Sail, game, save);
                return;
            }
            game.chart = chapter;
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::Region(region) => {
            if Region::of(game.chart) != region {
                game.chart = (region.start()..region.start() + REGION_SIZE)
                    .find(|&n| save.records[n].stars == 0)
                    .unwrap_or(region.start() + REGION_SIZE - 1);
            }
            game.focus = Some(Action::Choose(game.chart));
            game.dirty = true;
        }
        Action::ChartPage(next) => {
            let offset = Region::of(game.chart).start();
            let local = game.chart - offset;
            game.chart = offset + if next { CORE_HARBORS } else { 0 };
            if (local >= CORE_HARBORS) != next {
                game.focus = Some(Action::Choose(game.chart));
                game.dirty = true;
            } else {
                game.chart = offset + local;
            }
        }
        Action::Sail => {
            if !save.unlocked(game.chart) {
                return;
            }
            if save.town.as_ref().is_some_and(|town| {
                town.chapter == game.chart
                    && !matches!(&town.phase, Phase::Report(report) if report.stars > 0)
            }) {
                apply(Action::Resume, game, save);
            } else {
                start(game.chart, false, game, save);
            }
        }
        Action::RoughSea => {
            if !save.in_progress(game.chart) {
                save.toggle_rough_sea();
                game.cue = Some(Cue::Confirm);
                game.dirty = true;
                game.save(save);
            }
        }
        Action::Calm => {
            if !game.calm_asked {
                game.calm_asked = true;
                game.dirty = true;
            } else if save.active_town_mut().is_some_and(|town| town.calm()) {
                game.calm_asked = false;
                game.show(Panel::None);
                game.message(
                    "Die See ist wieder ruhig. Pacht gibt es keine mehr.",
                    Cue::Day,
                );
                game.save(save);
            }
        }
        Action::NextChapter => {
            let Some(town) = save.active_town() else {
                return;
            };
            let tutorial = save.in_tutorial();
            if tutorial && town.chapter + 1 == coach::ISLANDS {
                open_chart(game, save);
                game.message("Tutorial abgeschlossen", Cue::Earned);
            } else if let Some(next) = next_harbor(town.chapter) {
                start(next, tutorial, game, save);
            } else {
                open_chart(game, save);
            }
        }
        Action::BonusHarbor => {
            if !save.in_tutorial()
                && let Some(town) = save.active_town()
                && main_route_end(town.chapter)
            {
                start(town.chapter + 1, false, game, save);
            }
        }
        Action::Back => {
            game.cue = Some(Cue::Back);
            if game.quick_menu {
                game.quick_menu = false;
                game.dirty = true;
                return;
            }
            if game.panel == Panel::None && game.job.take().is_some() {
                game.show(Panel::Nili);
                return;
            }
            if game.phone && game.panel == Panel::Nili && game.job.take().is_some() {
                game.show(Panel::Nili);
                return;
            }
            match game.panel {
                Panel::Options | Panel::Guide | Panel::Wardrobe | Panel::Medals | Panel::Album => {
                    let invoking = match game.panel {
                        Panel::Options => Action::Options,
                        Panel::Wardrobe => Action::Wardrobe,
                        Panel::Medals => Action::Medals,
                        Panel::Album => Action::Album,
                        _ => Action::Guide,
                    };
                    let lane = game.panel == Panel::Wardrobe && game.from_lane;
                    game.show(if game.view == View::Street && !lane {
                        Panel::Pause
                    } else {
                        Panel::None
                    });
                    game.focus = Some(invoking);
                }
                Panel::Details | Panel::Build if game.return_to_guests => {
                    game.guest_book(game.review_guest);
                    game.focus = game.review_guest.map(Action::GuestAdvice);
                }
                Panel::Forecast
                    if save
                        .active_town()
                        .is_some_and(|town| matches!(town.phase, Phase::Report(_))) =>
                {
                    game.show(Panel::Report);
                }
                Panel::Demolish => game.show(Panel::Details),
                Panel::Report => open_chart(game, save),
                Panel::None => match game.view {
                    View::Street => {
                        game.show(Panel::Pause);
                        game.save(save);
                    }
                    View::Chart => game.transition(View::Title, Panel::None),
                    View::Title | View::Adventure => {}
                },
                _ => game.show(Panel::None),
            }
        }
        Action::Pause => {
            if game.panel == Panel::Pause {
                game.show(Panel::None);
            } else {
                game.show(Panel::Pause);
                game.save(save);
            }
        }
        Action::Options => game.show(Panel::Options),
        Action::Wardrobe => {
            game.from_lane = game.view == View::Street && game.panel == Panel::None;
            game.show(Panel::Wardrobe);
        }
        Action::Medals => game.show(Panel::Medals),
        Action::Album => {
            // The islands turn to their own page when something is dug up.
            if game.view != View::Adventure {
                let here = save.active_town().map_or(game.chart, |town| town.chapter);
                game.album_page = Region::of(here) as usize;
            }
            game.show(Panel::Album);
        }
        Action::AlbumPage(page) => {
            game.album_page = page;
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::WardrobeTab(category) => {
            game.wardrobe_tab = category;
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::WardrobeRegion(region) => {
            game.wardrobe_region = region;
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::Wear(item) => {
            if game.panel == Panel::Wardrobe
                && !save.wardrobe.owns(item)
                && game.trying != Some(item)
            {
                // The first tap only tries a piece on, whatever it costs.
                game.trying = Some(item);
                game.focus = Some(Action::BuyWear(item));
                game.cue = Some(Cue::Confirm);
                game.dirty = true;
            } else if game.panel == Panel::Wardrobe && save.wardrobe.owns(item) && save.equip(item)
            {
                game.trying = None;
                game.focus = Some(action);
                game.dirty = true;
                game.save(save);
            }
        }
        Action::BuyWear(item) => {
            if game.panel == Panel::Wardrobe && game.trying == Some(item) && save.equip(item) {
                game.trying = None;
                game.cue = Some(Cue::Star);
                game.focus = Some(Action::Wear(item));
                game.dirty = true;
                game.save(save);
            }
        }
        Action::Guide => {
            game.guide = 0;
            game.show(Panel::Guide);
        }
        Action::GuideTab(page) => {
            game.guide = page;
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::QuickMenu => {
            game.quick_menu = !game.quick_menu;
            game.dirty = true;
        }
        Action::Info(topic) => {
            game.info = (game.info != Some(topic)).then_some(topic);
            if matches!(topic, ui::Info::Shop | ui::Info::Evening) {
                game.figures = game.info.is_some();
            }
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::Stroll([x, z]) => {
            game.stroll = Some(Vec2::new(f32::from(x), f32::from(z)) * 0.01);
            game.cue = Some(Cue::Confirm);
        }
        Action::CameraView => {
            // While Nili walks the camera is close, so the button shows the whole island.
            let other = if save
                .active_town()
                .is_some_and(|town| matches!(town.phase, Phase::Open(_)))
            {
                -0.26
            } else {
                0.44
            };
            game.zoom = if game.zoom.abs() > 0.1 { 0.0 } else { other };
            game.pan = Vec2::ZERO;
            game.quick_menu = false;
            game.dirty = true;
        }
        Action::LargeUi => {
            save.large_ui = !save.large_ui;
            game.save(save);
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::Volume(channel) | Action::VolumeStep(channel, _) => {
            let changed = match action {
                Action::VolumeStep(_, louder) => save.step_volume(channel, louder),
                _ => {
                    save.cycle_volume(channel);
                    true
                }
            };
            // The cue plays at the new level, so a sound step can be heard.
            game.cue = Some(match channel {
                _ if !changed => Cue::Blocked,
                Channel::Cues => Cue::Confirm,
                _ => Cue::Tick,
            });
            if changed {
                game.save(save);
            }
            game.focus = Some(Action::Volume(channel));
            game.dirty = true;
        }
        Action::Plot => {
            if let Some(town) = save.active_town() {
                let layout = CHAPTERS[town.chapter].layout;
                if !motion::can_inspect(town, game.selected, layout) {
                    if let Some(building) = town.lots[game.selected] {
                        game.destination = Some(game.selected);
                        game.stroll = Some(motion::entrance(game.selected, layout).xz());
                        game.show(Panel::None);
                        game.message(
                            format!("Geh mit Nili zu: {}", building.kind.name()),
                            Cue::Back,
                        );
                    }
                    return;
                }
                game.destination = None;
                game.build_page = 0;
                game.return_to_guests = false;
                if town.planning() && coach::recommended_price(town, game.selected).is_some() {
                    game.saw_prices = true;
                }
                game.show(if town.lots[game.selected].is_none() && town.planning() {
                    Panel::Build
                } else {
                    Panel::Details
                });
            }
        }
        Action::Coach(step) => {
            let Some(town) = save.active_town() else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            if coach::next(town, chapter, game.selected, game.saw_prices) == Some(step) {
                follow_step(step, game, save);
            }
        }
        Action::Lesson(accepted) => {
            let (Some(lesson), Some(town)) = (game.lesson.take(), save.active_town_mut()) else {
                return;
            };
            town.lessons |= lesson.moment.bit();
            game.focus = None;
            game.dirty = true;
            game.save(save);
            if accepted {
                match lesson.prompt {
                    Prompt::Action(step) => follow_step(step, game, save),
                    Prompt::Feedback(_) => apply(Action::Feedback, game, save),
                    Prompt::Delivered(..) => {}
                }
            }
        }
        Action::SelectLot(lot) | Action::LookAtLot(lot) => {
            let Some(town) = save.active_town() else {
                return;
            };
            if !CHAPTERS[town.chapter].layout.contains(lot) {
                return;
            }
            select(game, lot);
            if matches!(action, Action::LookAtLot(_)) {
                apply(Action::Plot, game, save);
            }
        }
        Action::JoinPlay => {
            if game.round.is_none()
                && let Some(town) = save.active_town_mut()
                && !join_play(game, town)
            {
                game.message("Geh näher an das Zeichen.", Cue::Blocked);
            }
        }
        // These only count while a game is on, which handles them itself.
        Action::PlayAct | Action::LeavePlay => {}
        Action::StreetHelp(slot) => {
            let Some(town) = save.active_town_mut() else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            let point = street::spots(town, chapter).get(slot).copied().flatten();
            if let Some(activity) = street::help(town, chapter, slot) {
                if let Phase::Open(day) = &mut town.phase
                    && let (Some(nili), Some(point)) = (&mut day.nili, point)
                {
                    let turn = Vec2::from_array(point.position) - Vec2::from_array(nili.position);
                    if turn.length_squared() > 0.001 {
                        nili.yaw = turn.x.atan2(turn.y);
                    }
                }
                game.street_action = Some((slot, activity, game.clock));
                game.nearby = None;
                game.dirty = true;
                game.message(
                    format!("+{} Ansehen bei Tagesende", activity.reward(town.charm)),
                    Cue::Street(activity),
                );
                game.save(save);
            }
        }
        Action::CancelErrand => {
            if let Some(town) = save.active_town_mut()
                && let Phase::Open(day) = &mut town.phase
                && day.route.take().is_some()
            {
                game.dirty = true;
                game.message("Auftrag abgebrochen", Cue::Back);
                game.save(save);
            }
        }
        Action::AidAt(lot) => {
            if save
                .active_town()
                .is_some_and(|town| town.favor_plan(&CHAPTERS[town.chapter], lot).is_some())
            {
                select(game, lot);
                apply(Action::Aid, game, save);
            }
        }
        Action::RingBell(lot) => {
            let Some(town) = save.active_town_mut() else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            let calling = town.calling(lot);
            if motion::can_inspect(town, lot, chapter.layout)
                && town.ring_bell(chapter, lot)
                && let Some(calling) = calling
            {
                let guests = town.bell_guests(lot);
                // Nili's pull at the bell rope doubles as the offering and the herald's call.
                game.bell_action = Some((lot, game.clock));
                game.show(Panel::None);
                game.message(
                    calling.announce(guests),
                    match calling {
                        model::Calling::Bell => Cue::TempleBell,
                        model::Calling::Offering => Cue::Aid,
                        model::Calling::Herald => Cue::Ferry,
                    },
                );
                game.save(save);
            }
        }
        Action::SendVoyage(lot, route) => {
            let Some(town) = save.active_town_mut() else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            if !motion::can_inspect(town, lot, chapter.layout) {
                return;
            }
            match town.send_voyage(chapter, lot, route) {
                Ok(voyage) => {
                    game.loading_cargo = Some((lot, game.clock));
                    game.show(Panel::None);
                    game.message(
                        format!("Schiff abgelegt · zurück ab Tag {}", voyage.arrival),
                        Cue::CastOff,
                    );
                    game.save(save);
                }
                Err(reason) => game.message(reason.hint(), Cue::Blocked),
            }
        }
        Action::SendCaravan(lot, contract) => {
            let Some(town) = save.active_town_mut() else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            if !motion::can_inspect(town, lot, chapter.layout) {
                return;
            }
            match town.send_caravan(chapter, lot, contract) {
                Ok(pay) => {
                    game.loading_cargo = Some((lot, game.clock));
                    game.show(Panel::None);
                    game.message(
                        format!("Karawane aufgebrochen · +{pay} Dirham"),
                        Cue::CastOff,
                    );
                    game.save(save);
                }
                Err(reason) => game.message(reason.label(), Cue::Blocked),
            }
        }
        Action::Thanks => {
            if let Some((chapter, (index, _))) = thankful(save) {
                game.thanks_seen = Some((chapter, index));
                game.show(Panel::Thanks);
                game.guard = GUARD;
            }
        }
        Action::Gift(_) | Action::Charm(_) if game.guard > 0.0 => game.cue = None,
        Action::Gift(gift) => {
            let accepted = save
                .active_town_mut()
                .is_some_and(|town| town.accept_gift(&CHAPTERS[town.chapter], gift));
            if accepted {
                game.show(Panel::None);
                game.message(format!("Andenken · {}", gift.name()), Cue::Star);
                let medals = medals::tiers(save);
                save.feats.quests += 1;
                medal_news(game, save, medals);
                game.save(save);
                apply(Action::Thanks, game, save);
            }
        }
        Action::Open if thankful(save).is_some() => apply(Action::Thanks, game, save),
        Action::Open if save.active_town().is_some_and(Charm::waiting) && !save.in_tutorial() => {
            game.show(Panel::Charm);
            game.guard = GUARD;
        }
        Action::Wager => {
            if let Some(town) = save.active_town_mut() {
                let chapter = &CHAPTERS[town.chapter];
                if town.toggle_wager(chapter) {
                    game.play(if town.betting() { Cue::Tip } else { Cue::Tick });
                    game.dirty = true;
                    game.save(save);
                } else {
                    game.message(
                        format!(
                            "Für die Wette brauchst du {} {}.",
                            town.wager_stake(),
                            chapter.region.currency()
                        ),
                        Cue::Blocked,
                    );
                }
            }
        }
        Action::Charm(charm) => {
            if let Some(town) = save.active_town_mut()
                && Charm::waiting(town)
                && Charm::offer(town).contains(&charm)
            {
                town.charm = Some(charm);
                apply(Action::Open, game, save);
            }
        }
        Action::Nili => {
            game.job = None;
            game.show(if game.panel == Panel::Nili {
                Panel::None
            } else {
                Panel::Nili
            });
        }
        Action::ChooseJob(job) => {
            let Some(town) = save.active_town() else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            let target = std::iter::once(game.selected)
                .chain(chapter.layout.lots())
                .find(|&lot| job.plan(town, chapter, lot).is_ok());
            if let Some(lot) = target {
                game.job = Some(job);
                select(game, lot);
                game.show(if game.phone { Panel::Nili } else { Panel::None });
            } else if game.phone {
                game.dirty = true;
            }
        }
        Action::Dispatch | Action::DispatchTo(_) => {
            let (Some(town), Some(job)) = (save.active_town_mut(), game.job) else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            let lot = match action {
                Action::DispatchTo(lot) => lot,
                _ => game.selected,
            };
            match town.dispatch(chapter, job, lot) {
                Ok(_) => {
                    select(game, lot);
                    game.job = None;
                    game.show(Panel::None);
                    take_control(town, game, false);
                    game.save(save);
                }
                Err(reason) => {
                    game.dirty |= game.phone;
                    game.message(reason.label(job), Cue::Blocked);
                }
            }
        }
        Action::Goals => game.show(Panel::Goals),
        Action::Forecast => {
            game.ledger_page = 0;
            game.review_guest = None;
            game.review_reason = None;
            game.show(Panel::Forecast);
            game.focus = Some(Action::LedgerPage(0));
        }
        Action::TomorrowNotes => {
            game.ledger_page = 3;
            game.show(Panel::Forecast);
            game.focus = Some(Action::LedgerPage(3));
        }
        Action::Feedback => {
            game.review_reason = None;
            game.guest_book(None);
        }
        Action::GuestReview(guest) => {
            if save.active_town().is_some_and(|town| {
                town.guest_history()
                    .get(guest)
                    .is_some_and(|v| v.verdict().is_some())
            }) {
                game.review_reason = None;
                game.guest_book(Some(guest));
            }
        }
        Action::GuestAdvice(guest) => {
            let Some(town) = save.active_town() else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            let Some(tip) = town.guest_tip(chapter, guest) else {
                return;
            };
            game.review_guest = Some(guest);
            match tip {
                GuestTip::Shop(lot) => {
                    select(game, lot);
                    apply(Action::Plot, game, save);
                }
                GuestTip::Build(lot, kind) => {
                    if !town.planning() {
                        game.message("Neue Gebäude kannst du morgen früh bauen.", Cue::Back);
                        return;
                    }
                    select(game, lot);
                    game.build_page = usize::from(
                        chapter
                            .allowed()
                            .iter()
                            .skip(8)
                            .any(|&choice| choice == kind),
                    );
                    game.show(Panel::Build);
                    if town.coins >= kind.cost() {
                        game.focus = Some(Action::Build(kind));
                    }
                }
            }
            game.return_to_guests = matches!(game.panel, Panel::Details | Panel::Build);
        }
        Action::ReviewReason(reason) => {
            game.review_guest = None;
            game.review_reason = if game.review_reason == Some(reason) {
                None
            } else {
                Some(reason)
            };
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::LedgerPage(page) => {
            game.ledger_page = page;
            if page != 1 {
                game.review_guest = None;
            }
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::BuildPage(page) => {
            game.build_page = page;
            game.focus = Some(action);
            game.dirty = true;
        }
        Action::Demolish => game.show(Panel::Demolish),
        Action::Speed => {
            game.speed = match game.speed {
                1 => 2,
                2 => 4,
                4 => EVENING,
                _ => 1,
            };
            game.dirty = true;
        }
        edit => {
            let Some(town) = save.active_town_mut() else {
                return;
            };
            let chapter = &CHAPTERS[town.chapter];
            let ok = match edit {
                Action::Build(kind) => town.build(chapter, game.selected, kind),
                Action::Upgrade => town.upgrade(game.selected),
                Action::Price(price) => town.set_price(game.selected, price),
                Action::Assortment(value) => town.set_assortment(game.selected, value),
                Action::HarborPlan(plan) => town.set_harbor(chapter, plan),
                Action::ConfirmDemolish => town.remove(game.selected),
                Action::Open => town.open(chapter),
                Action::Aid => town.aid(chapter, game.selected),
                Action::NextDay => town.advance(),
                _ => false,
            };
            if ok {
                match edit {
                    Action::Build(kind) => {
                        game.build_effect(0);
                        game.message(format!("Neubau · {}", kind.name()), Cue::Build);
                    }
                    Action::Upgrade => {
                        let building =
                            town.lots[game.selected].expect("an upgrade requires a building");
                        game.build_effect(building.level - 1);
                        game.message(
                            format!("{} · Stufe {}", building.kind.name(), building.level),
                            Cue::Hammer,
                        );
                    }
                    Action::ConfirmDemolish => {
                        game.work[game.selected] = None;
                        game.world_version += 1;
                        game.show(Panel::None);
                        game.message("Der Bauplatz ist wieder frei.", Cue::Back);
                    }
                    Action::Aid => {
                        if game.phone {
                            game.job = None;
                        }
                        game.show(Panel::None);
                        take_control(town, game, false);
                    }
                    Action::Open | Action::NextDay => {
                        // The chosen pace stays, only the leap to the evening ends.
                        if game.speed == EVENING {
                            game.speed = 1;
                        }
                        game.stroll = None;
                        game.delivered = None;
                        game.destination = None;
                        game.street_action = None;
                        game.bell_action = None;
                        game.loading_cargo = None;
                        if edit == Action::Open {
                            take_control(town, game, false);
                            if let Some(gathering) = town.day_event(chapter) {
                                let progress = gathering.at / chapter.day_seconds();
                                game.message(
                                    format!(
                                        "Heute: {} · ab {}",
                                        gathering.event.title(chapter.region),
                                        chapter.shift.clock(progress)
                                    ),
                                    Cue::Ferry,
                                );
                            }
                        } else if town.cargo_today > 0 {
                            game.message(
                                format!("Der Handel ist zurück · +{} Silber", town.cargo_today),
                                Cue::Earned,
                            );
                        }
                        if edit == Action::NextDay
                            && let Some(lot) =
                                coach::next(town, chapter, game.selected, game.saw_prices)
                                    .and_then(Step::lot)
                        {
                            select(game, lot);
                        }
                        game.show(Panel::None);
                    }
                    Action::HarborPlan(_) | Action::Price(_) | Action::Assortment(_) => {
                        game.focus = Some(edit);
                    }
                    _ => {}
                }
                game.dirty = true;
                game.save(save);
            } else {
                game.message("Das geht im Moment nicht.", Cue::Blocked);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Track {
    Menu(Region),
    Harbor { chapter: usize, evening: bool },
    Expedition(usize),
    ExpeditionNight(Region),
}

impl Track {
    fn asset(self) -> String {
        match self {
            Self::Menu(Region::Greece) => "embedded://audio/aegean.ogg".to_owned(),
            Self::Menu(Region::Rome) => "embedded://audio/roman_quay.ogg".to_owned(),
            Self::Menu(Region::Japan) => Self::Harbor {
                chapter: JAPAN_START,
                evening: true,
            }
            .asset(),
            Self::Menu(Region::Nordic) => Self::Harbor {
                chapter: NORDIC_START,
                evening: true,
            }
            .asset(),
            Self::Menu(Region::Oasis) => Self::Harbor {
                chapter: OASIS_START,
                evening: true,
            }
            .asset(),
            Self::Expedition(island) => {
                format!("{}audio/abenteuer/{island:02}.ogg", Self::asset_source())
            }
            Self::ExpeditionNight(region) => format!(
                "{}audio/abenteuer/nacht-{}.ogg",
                Self::asset_source(),
                region as usize
            ),
            Self::Harbor { chapter, evening } => {
                let suffix = if evening { "-abend" } else { "" };
                let source = Self::asset_source();
                format!("{source}audio/harbors/{chapter:02}{suffix}.ogg")
            }
        }
    }

    fn asset_source() -> &'static str {
        if cfg!(target_os = "android") {
            ""
        } else {
            "embedded://"
        }
    }
}

#[derive(Component)]
pub(crate) struct Music {
    track: Track,
    gain: f32,
}

#[derive(Component)]
pub(crate) struct Coast;

#[derive(Component)]
pub(crate) struct RainAudio;

type MusicVoices<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static mut Music, Option<&'static mut AudioSink>),
    (Without<Coast>, Without<RainAudio>),
>;

/// How long the outgoing music takes to fade out, and the incoming one to
/// fade in, when the track changes or the music is switched off.
const FADE_OUT: f32 = 0.55;
const FADE_IN: f32 = 0.72;
/// A success fanfare lowers the music by 30 % for 0.8 s.
const DUCK_DEPTH: f32 = 0.3;
const DUCK_TIME: f32 = 0.8;

/// Moves a music voice's envelope toward full level or silence.
fn envelope(gain: f32, audible: bool, elapsed: f32) -> f32 {
    let goal = if audible { 1.0 } else { 0.0 };
    gain + (goal - gain).clamp(-elapsed / FADE_OUT, elapsed / FADE_IN)
}

/// Eases a looping sound toward its level and pauses it once silent, so a
/// volume change or switching the sound off never clicks.
fn ease_loop(sink: &mut AudioSink, target: f32, focused: bool, elapsed: f32) {
    if !focused {
        sink.pause();
        return;
    }
    let level = sink.volume().to_linear();
    let next = if (level - target).abs() < 0.002 {
        target
    } else {
        level.lerp(target, (elapsed * 6.0).min(1.0))
    };
    sink.set_volume(Volume::Linear(next));
    if next > 0.001 {
        sink.play();
    } else {
        sink.pause();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn audio(
    mut commands: Commands,
    mut game: ResMut<Game>,
    save: Res<Campaign>,
    adventure: Res<Adventure>,
    assets: Res<AssetServer>,
    mut music: MusicVoices,
    time: Res<Time<Real>>,
    mut coast: Query<Option<&mut AudioSink>, (With<Coast>, Without<RainAudio>)>,
    mut rain: Query<Option<&mut AudioSink>, (With<RainAudio>, Without<Coast>)>,
    window: Single<&Window, With<PrimaryWindow>>,
    (controls, hud, mut mixer): (Res<Controls>, Res<Hud>, Local<Mixer>),
) {
    let town = game.visible_town(&save);
    let region = Region::of(town.chapter);
    let in_harbor = game.view == View::Street;
    let track = if game.view == View::Adventure {
        let region = crate::adventure::Level::at(adventure.selected).region;
        match adventure.terrain.as_ref().zip(adventure.active()) {
            Some((terrain, island)) if (0.18..=0.82).contains(&island.phase) => {
                Track::Expedition(terrain.level.index)
            }
            _ => Track::ExpeditionNight(region),
        }
    } else if in_harbor {
        Track::Harbor {
            chapter: town.chapter,
            evening: CHAPTERS[town.chapter].shift.night()
                || town.sky_phase(&CHAPTERS[town.chapter]) == 2,
        }
    } else {
        Track::Menu(region)
    };
    let (before, after, blend) = if in_harbor {
        town.sky_blend(&CHAPTERS[town.chapter])
    } else {
        (Weather::Clear, Weather::Clear, 1.0)
    };
    let swell = before.swell().lerp(after.swell(), blend);
    let rainfall = before.rain_strength().lerp(after.rain_strength(), blend);
    let focused = window.focused;
    let [music_gain, ambience_gain, cue_gain] =
        Channel::ALL.map(|channel| save::gain(save.volume(channel)));
    let audible = focused && music_gain > 0.0;
    let elapsed = time.delta_secs().min(0.1);
    mixer.advance(elapsed);
    if music_gain > 0.0 {
        mixer.music_gain = music_gain;
    }
    let has_track = music.iter().any(|(_, item, _)| item.track == track);
    let track_ready = music
        .iter()
        .any(|(_, item, sink)| item.track == track && sink.is_some());
    if !has_track {
        let mut settings = PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0));
        settings.paused = true;
        commands.spawn((
            Music { track, gain: 0.0 },
            AudioPlayer::new(assets.load(track.asset())),
            settings,
        ));
    }
    let incident = in_harbor
        .then(|| town.incident(&CHAPTERS[town.chapter]))
        .flatten();
    // Incidents and success fanfares lower the music so they can be heard.
    let song_volume = match incident {
        Some((model::Favor::LostGuests, _)) => 0.37,
        Some(_) => 0.31,
        None => 0.43,
    } * mixer.music_gain
        * mixer.duck_gain();
    // Wait for the incoming asset, then fade the outgoing instruments before
    // the new arrangement starts.
    let fading_out = music
        .iter()
        .any(|(_, item, sink)| item.track != track && item.gain > 0.0 && sink.is_some());
    for (entity, mut item, sink) in &mut music {
        let current = item.track == track;
        let Some(mut sink) = sink else {
            if !current {
                commands.entity(entity).despawn();
            }
            continue;
        };
        let ready_to_play = audible && if current { !fading_out } else { !track_ready };
        item.gain = envelope(item.gain, ready_to_play, elapsed);
        if !current && track_ready && (!focused || item.gain <= 0.0) {
            commands.entity(entity).despawn();
            continue;
        }
        let fade = item.gain * item.gain * (3.0 - 2.0 * item.gain);
        let mix = sink.volume().to_linear().lerp(song_volume, elapsed * 8.0);
        // Use a separate envelope for the handoff, so a new track starts silently.
        sink.set_volume(Volume::Linear(if item.gain < 1.0 {
            song_volume * fade
        } else {
            mix
        }));
        // Switching the music off fades it like a track change; only a
        // window in the background pauses at once.
        if focused && item.gain > 0.0 {
            sink.play();
        } else {
            sink.pause();
        }
    }
    match coast.single_mut() {
        Err(_) => {
            commands.spawn((
                Coast,
                AudioPlayer::new(assets.load("embedded://audio/shore_loop.wav")),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
            ));
        }
        Ok(Some(mut sink)) => {
            let coast_volume = if game.view == View::Adventure {
                adventure.terrain.as_ref().zip(adventure.active()).map_or(
                    0.08,
                    |(terrain, island)| {
                        (0.32 - terrain.shore(Vec2::from_array(island.position)) * 0.012)
                            .clamp(0.055, 0.33)
                    },
                )
            } else {
                0.35 + swell * 0.28
            };
            ease_loop(&mut sink, coast_volume * ambience_gain, focused, elapsed);
        }
        Ok(None) => {}
    }
    match rain.single_mut() {
        Err(_) => {
            let mut settings = PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0));
            settings.paused = true;
            commands.spawn((
                RainAudio,
                AudioPlayer::new(assets.load("embedded://audio/harbor_rain.ogg")),
                settings,
            ));
        }
        Ok(Some(mut sink)) => {
            let level = if rainfall > 0.01 {
                0.51 * rainfall
            } else {
                0.0
            };
            ease_loop(&mut sink, level * ambience_gain, focused, elapsed);
        }
        Ok(None) => {}
    }
    let focus = game.focus.or(hud.first);
    if controls.direction.is_some() && focus.is_some() && focus != mixer.focus {
        game.play(Cue::Tick);
    }
    mixer.focus = focus;
    if let Some(cue) = game.cue.take() {
        game.sounds.insert(
            0,
            Sound {
                cue,
                delay: 0.0,
                pitch: None,
            },
        );
    }
    if !(cue_gain > 0.0 && focused) {
        game.sounds.clear();
        return;
    }
    let mut index = 0;
    while index < game.sounds.len() {
        let sound = &mut game.sounds[index];
        sound.delay -= elapsed;
        if sound.delay > 0.0 {
            index += 1;
            continue;
        }
        let Sound { cue, pitch, .. } = game.sounds.remove(index);
        if !mixer.admit(cue) {
            continue;
        }
        let speed = pitch.unwrap_or_else(|| {
            if cue.varies() {
                0.94 + 0.12 * mixer.random()
            } else {
                1.0
            }
        });
        commands.spawn((
            AudioPlayer::new(assets.load(cue.file())),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(cue.volume() * cue_gain))
                .with_speed(speed),
        ));
    }
}

/// Bookkeeping for the interface cues.
#[derive(Default)]
pub(crate) struct Mixer {
    clock: f32,
    seed: u32,
    played: Vec<(std::mem::Discriminant<Cue>, f32)>,
    focus: Option<Action>,
    /// How much longer the music stays lowered for a fanfare.
    duck: f32,
    /// The last music volume that was not off; switching the music off
    /// fades out from it.
    music_gain: f32,
}

impl Mixer {
    fn advance(&mut self, elapsed: f32) {
        self.clock += elapsed;
        self.duck = (self.duck - elapsed).max(0.0);
    }

    /// Whether a due cue sounds now. The same cue twice within 60 ms would
    /// only double the volume, so the second one is dropped.
    fn admit(&mut self, cue: Cue) -> bool {
        let now = self.clock;
        let kind = std::mem::discriminant(&cue);
        if let Some(last) = self.played.iter_mut().find(|(other, _)| *other == kind) {
            if now - last.1 < 0.06 {
                return false;
            }
            last.1 = now;
        } else {
            self.played.push((kind, now));
        }
        if cue.ducks_music() {
            self.duck = DUCK_TIME;
        }
        true
    }

    /// The music level factor while a fanfare plays.
    fn duck_gain(&self) -> f32 {
        if self.duck > 0.0 {
            1.0 - DUCK_DEPTH
        } else {
            1.0
        }
    }

    /// A small xorshift generator; the cue pitch needs no better randomness.
    fn random(&mut self) -> f32 {
        let mut x = if self.seed == 0 {
            0x9E37_79B9
        } else {
            self.seed
        };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rough_sea_is_chosen_on_the_chart_and_left_only_on_purpose() {
        let mut game = Game::default();
        let mut save = Campaign::default();
        assert!(!save.may_be_rough());
        save.toggle_rough_sea();
        assert!(!save.rough_sea(), "the first harbor comes first");
        save.record(0, 4, 3);
        let stars = save.available_stars();
        save.toggle_rough_sea();
        assert!(save.rough_sea());

        start(1, false, &mut game, &mut save);
        assert!(save.active_town().unwrap().rough);
        assert!(save.rough_town(1));
        // The switch belongs to the next harbor, not to the running one.
        game.chart = 1;
        apply(Action::RoughSea, &mut game, &mut save);
        assert!(save.rough_sea());

        assert!(!save.cosmetic_available(crate::cosmetics::Cosmetic::Souwester));
        save.record_storm(1, 2);
        save.record_storm(1, 1);
        // Two for the harbor and one for the first medal.
        assert_eq!((save.storms(), save.available_stars()), (1, stars + 3));
        assert!(save.cosmetic_available(crate::cosmetics::Cosmetic::Souwester));

        apply(Action::Calm, &mut game, &mut save);
        assert!(save.active_town().unwrap().rough, "the first tap only asks");
        apply(Action::Calm, &mut game, &mut save);
        assert!(!save.active_town().unwrap().rough);
    }

    #[test]
    fn shoulder_buttons_cycle_tabs_and_wrap() {
        let save = Campaign::default();
        let mut game = Game {
            panel: Panel::Wardrobe,
            wardrobe_tab: Category::ALL[0],
            ..Game::default()
        };
        assert_eq!(
            tab_step(&game, &save, false),
            Some(Action::WardrobeTab(*Category::ALL.last().unwrap()))
        );
        game.panel = Panel::Guide;
        game.guide = ui::GUIDE_PAGES - 1;
        assert_eq!(tab_step(&game, &save, true), Some(Action::GuideTab(0)));
        game.panel = Panel::Forecast;
        game.ledger_page = 3;
        assert_eq!(tab_step(&game, &save, true), Some(Action::LedgerPage(0)));
        game.panel = Panel::None;
        assert_eq!(tab_step(&game, &save, true), None);
    }

    #[test]
    fn cues_queue_behind_the_main_cue() {
        let mut game = Game::default();
        game.message("Das geht im Moment nicht.", Cue::Blocked);
        assert!(game.note_failed);
        let serial = game.note_serial;
        game.adventure_notice("Lieferung angekommen", true);
        assert!(!game.note_failed);
        assert_ne!(game.note_serial, serial);
        for _ in 0..40 {
            game.play(Cue::Tick);
        }
        assert_eq!(game.sounds.len(), 16);
    }

    #[test]
    fn fanfares_duck_the_music_briefly_and_repeats_are_dropped() {
        let mut mixer = Mixer::default();
        mixer.advance(1.0 / 60.0);
        assert!(mixer.admit(Cue::Tick));
        assert_eq!(mixer.duck_gain(), 1.0);
        assert!(
            !mixer.admit(Cue::Tick),
            "a repeat within 60 ms only doubles"
        );
        assert!(mixer.admit(Cue::Star));
        assert!((mixer.duck_gain() - 0.7).abs() < 1e-6);
        for _ in 0..42 {
            mixer.advance(1.0 / 60.0);
        }
        assert!(mixer.duck_gain() < 1.0, "still lowered after 0.7 s");
        assert!(mixer.admit(Cue::Tick));
        for _ in 0..8 {
            mixer.advance(1.0 / 60.0);
        }
        assert_eq!(mixer.duck_gain(), 1.0, "back after 0.8 s");
        for cue in [Cue::Earned, Cue::Goal] {
            let mut mixer = Mixer::default();
            assert!(mixer.admit(cue));
            assert!(mixer.duck_gain() < 1.0);
        }
    }

    #[test]
    fn music_fades_instead_of_cutting() {
        let frames = |from: f32, audible: bool| {
            let mut gain = from;
            let mut count = 0;
            while gain != if audible { 1.0 } else { 0.0 } {
                gain = envelope(gain, audible, 1.0 / 60.0);
                count += 1;
                assert!(count < 600);
            }
            count as f32 / 60.0
        };
        let out = frames(1.0, false);
        let into = frames(0.0, true);
        assert!((0.5..0.7).contains(&out), "fade out takes {out} s");
        assert!((0.6..0.8).contains(&into), "fade in takes {into} s");
    }

    #[test]
    fn a_marked_request_starts_from_nilis_current_position() {
        let chapter = &CHAPTERS[0];
        let mut town = Town::new(0, chapter);
        let mut game = Game {
            selected: 1,
            ..Game::default()
        };
        assert!(town.build(chapter, 2, Kind::Bakery));
        assert!(town.open(chapter));
        take_control(&mut town, &mut game, false);
        assert_eq!(game.lot_action(&town, 2), Action::LookAtLot(2));
        assert!(!town.tick(chapter, 9.0));
        assert_eq!(game.lot_action(&town, 2), Action::AidAt(2));
        assert_eq!(game.lot_action(&town, 1), Action::LookAtLot(1));
        assert!(town.aid(chapter, 2));
        take_control(&mut town, &mut game, false);
        let Phase::Open(day) = &town.phase else {
            unreachable!()
        };
        let (route, nili) = day.manual_route().unwrap();
        assert_eq!(route.delivery, crate::errands::Stop::Parcel(2));
        assert_eq!(nili.position, [0.0, 0.10]);
        assert!(matches!(nili.stage, ManualStage::Pickup));
    }

    #[test]
    fn the_third_star_is_celebrated_once_and_never_over_another_toast() {
        let chapter = &CHAPTERS[0];
        let mut town = Town::new(0, chapter);
        // All goals open at once, so the totals set here count right away.
        town.quest_chain = false;
        town.totals.served[model::Service::Bread as usize] = 15;
        town.totals.reputation = 18;
        town.totals.favors = chapter.favor_goal;
        let mut game = Game::default();
        goal_news(&mut game, &town);
        assert!(game.note.is_empty());
        // The last goal and the third star share one toast.
        assert!(town.build(chapter, 2, Kind::Bakery));
        goal_news(&mut game, &town);
        assert_eq!(
            game.note,
            "Alle Ziele erreicht · Drei Sterne sind dir sicher"
        );
        game.note.clear();
        goal_news(&mut game, &town);
        assert!(game.note.is_empty());

        // Here the last request decides, while a reward toast is still showing.
        let mut town = Town::new(0, chapter);
        // All goals open at once, so the totals set here count right away.
        town.quest_chain = false;
        town.totals.served[model::Service::Bread as usize] = 15;
        town.totals.reputation = 18;
        town.totals.favors = chapter.favor_goal - 1;
        assert!(town.build(chapter, 2, Kind::Bakery));
        let mut game = Game::default();
        goal_news(&mut game, &town);
        town.totals.favors += 1;
        game.message("Bitte erfüllt", Cue::Aid);
        goal_news(&mut game, &town);
        assert_eq!(game.note, "Bitte erfüllt");
        game.note_left = 0.0;
        goal_news(&mut game, &town);
        assert_eq!(game.note, "Drei Sterne sind dir sicher");
        game.note.clear();
        goal_news(&mut game, &town);
        assert!(game.note.is_empty());
    }
}
