//! Each harbor's goals as a varied quest chain: building, improving, selling, Nili's
//! errands, guests and trade take turns, and each harbor starts somewhere else.

use crate::{
    campaign::{CHAPTERS, Chapter, Goal, harbor_stage, tutorial},
    campaign_orders::extra_goals,
    errands::Job,
    play::{COMMON, Play},
};

/// What a quest is about. The chain never brings two of the same theme in a row when it
/// can help it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Build,
    Improve,
    Sell,
    Nili,
    Guests,
    Trade,
}

impl Theme {
    const ALL: [Self; 6] = [
        Self::Build,
        Self::Sell,
        Self::Nili,
        Self::Improve,
        Self::Guests,
        Self::Trade,
    ];
}

pub fn theme(goal: Goal) -> Theme {
    match goal {
        Goal::Build(..) | Goal::Pair(..) | Goal::Rebuild(_) | Goal::Residents(_) => Theme::Build,
        Goal::Upgrade(..) | Goal::TradeUpgrade(_) => Theme::Improve,
        Goal::Serve(..) | Goal::Produce(..) | Goal::Sale(..) => Theme::Sell,
        Goal::Route(..)
        | Goal::RouteVariety(_)
        | Goal::TourDay(_)
        | Goal::Help(_)
        | Goal::Rush(_)
        | Goal::Dogs(_)
        | Goal::Clean(_)
        | Goal::Play(..)
        | Goal::Call(..)
        | Goal::Bell(_)
        | Goal::Water(_) => Theme::Nili,
        Goal::Streak(_)
        | Goal::SteadyMood(_)
        | Goal::GoodDay(_)
        | Goal::GuestCare(..)
        | Goal::FanDay(..)
        | Goal::FavoriteMenu(..)
        | Goal::Specials(_)
        | Goal::FeastGuests(_)
        | Goal::Variety(_)
        | Goal::FerryDay(_) => Theme::Guests,
        Goal::Earn(_)
        | Goal::MarketDay(_)
        | Goal::Renown(_)
        | Goal::CargoIncome(_)
        | Goal::CaravanIncome(_)
        | Goal::Voyages(_)
        | Goal::Caravans(_)
        | Goal::SpiceRoutes(_)
        | Goal::Catch(_)
        | Goal::Harvest(_) => Theme::Trade,
    }
}

/// The harbor's quests in the order they come up.
pub fn chain(chapter: &Chapter, index: usize) -> Vec<Goal> {
    let mut goals: Vec<Goal> = chapter
        .goals
        .into_iter()
        .chain(extra_goals(chapter, index).into_iter().flatten())
        .collect();
    if !tutorial(index) && harbor_stage(index) >= 2 {
        add_missing_themes(chapter, index, &mut goals);
    }
    bring_games(index, &mut goals);
    mix(goals, index)
}

/// Sweeping the lane and the second carrying job of a harbor make room for a street game,
/// a different one from harbor to harbor.
fn bring_games(index: usize, goals: &mut [Goal]) {
    if index == 0 {
        return;
    }
    let mut next = index * 3;
    let mut game = || {
        next += 5;
        // Every third harbor asks for the game that only its region plays.
        if index % 3 == 1 && next == index * 3 + 5 {
            Play::of(CHAPTERS[index].region)
        } else {
            Play::ALL[next % COMMON]
        }
    };
    if let Some(sweep) = goals.iter_mut().find(|goal| matches!(goal, Goal::Clean(_))) {
        *sweep = Goal::Play(game(), 1);
    }
    let errands = goals
        .iter()
        .filter(|&&goal| theme(goal) == Theme::Nili)
        .count();
    if errands >= 2
        && let Some(carry) = goals
            .iter_mut()
            .rev()
            .find(|goal| matches!(goal, Goal::Route(Job::Freight | Job::Water, _)))
    {
        *carry = Goal::Play(game(), 1);
    }
}

/// Quests a harbor's chain holds at most.
const MOST_QUESTS: usize = 7;

/// A harbor without an errand for Nili, without anything to improve, without a guest
/// challenge or without a money goal gets a short one, until it covers four themes.
fn add_missing_themes(chapter: &Chapter, index: usize, goals: &mut Vec<Goal>) {
    let stage = harbor_stage(index);
    let has = |goals: &[Goal], wanted: Theme| goals.iter().any(|&goal| theme(goal) == wanted);
    add_nili_and_improve(chapter, index, goals);
    let themes = |goals: &[Goal]| Theme::ALL.iter().filter(|&&t| has(goals, t)).count();
    if themes(goals) < 4 && !has(goals, Theme::Guests) {
        let streak = Goal::Streak(8 + stage as u32 / 2);
        // An extra quest may push out the last of three quests of one theme.
        make_room(goals);
        goals.push(streak);
    }
    if themes(goals) < 4 && !has(goals, Theme::Trade) {
        make_room(goals);
        goals.push(Goal::Earn(100 + 4 * stage as u32));
    }
}

/// Drops the last quest of the most repeated street errand theme when the chain is full.
fn make_room(goals: &mut Vec<Goal>) {
    if goals.len() < MOST_QUESTS {
        return;
    }
    let repeated = goals.iter().rposition(|&goal| {
        goals
            .iter()
            .filter(|&&other| theme(other) == theme(goal))
            .count()
            >= 3
            && goal.street_task()
    });
    if let Some(at) = repeated {
        goals.remove(at);
    }
}

fn add_nili_and_improve(chapter: &Chapter, index: usize, goals: &mut Vec<Goal>) {
    let stage = harbor_stage(index);
    let has = |goals: &[Goal], wanted: Theme| goals.iter().any(|&goal| theme(goal) == wanted);
    if !has(goals, Theme::Nili) {
        let job = [Job::Freight, Job::Welcome][index % 2];
        if job.unlocked(index) {
            goals.push(Goal::Route(job, 3 + stage as u32 / 10));
        }
    }
    if !has(goals, Theme::Improve) {
        let torn_down = |kind| {
            goals
                .iter()
                .any(|goal| matches!(goal, Goal::Rebuild(order) if order.old == kind))
        };
        let shop = chapter
            .starts
            .iter()
            .map(|&(_, kind)| kind)
            .filter(|kind| kind.service().is_some() && !torn_down(*kind))
            .nth(index % 2)
            .or_else(|| {
                chapter
                    .starts
                    .iter()
                    .map(|&(_, kind)| kind)
                    .find(|kind| kind.service().is_some() && !torn_down(*kind))
            });
        if let Some(kind) = shop {
            goals.push(Goal::Upgrade(kind, 2));
        }
    }
}

/// Whether `goal` may come up once the quests in `placed` are in the chain.
fn ready(goal: Goal, placed: &[Goal], waiting: &[Goal]) -> bool {
    let is_placed = |test: &dyn Fn(Goal) -> bool| placed.iter().any(|&g| test(g));
    let builds = |kind| {
        waiting
            .iter()
            .any(|goal| matches!(goal, Goal::Build(k, _) if *k == kind))
    };
    match goal {
        Goal::Sale(order, false) => !builds(order.shop),
        Goal::TradeUpgrade(_) => is_placed(&|g| matches!(g, Goal::Sale(_, false))),
        Goal::Sale(_, true) => is_placed(&|g| matches!(g, Goal::TradeUpgrade(_))),
        Goal::Upgrade(kind, _) => !builds(kind),
        _ => true,
    }
}

/// Orders the quests so the themes take turns, starting with a different theme in each
/// harbor, while a trade order keeps its steps in order.
fn mix(mut waiting: Vec<Goal>, index: usize) -> Vec<Goal> {
    let mut placed = Vec::with_capacity(waiting.len());
    let mut last = None;
    let start = index * 5;
    while !waiting.is_empty() {
        let turn = start + placed.len();
        let pick = (0..Theme::ALL.len())
            .map(|step| Theme::ALL[(turn + step) % Theme::ALL.len()])
            .filter(|&wanted| Some(wanted) != last)
            .find_map(|wanted| {
                waiting
                    .iter()
                    .position(|&goal| theme(goal) == wanted && ready(goal, &placed, &waiting))
            })
            .or_else(|| {
                waiting
                    .iter()
                    .position(|&goal| ready(goal, &placed, &waiting))
            })
            .unwrap_or(0);
        let goal = waiting.remove(pick);
        last = Some(theme(goal));
        placed.push(goal);
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::CHAPTERS;

    #[test]
    fn harbors_mix_their_quests_and_start_differently() {
        let mut openers = std::collections::BTreeSet::new();
        let mut repeats = 0;
        let mut pairs = 0;
        for (index, chapter) in CHAPTERS.iter().enumerate() {
            let goals = chain(chapter, index);
            if tutorial(index) {
                continue;
            }
            openers.insert(format!("{:?}", theme(goals[0])));
            let themes: Vec<_> = goals.iter().map(|&goal| theme(goal)).collect();
            assert!(themes.len() >= 4, "{}", chapter.district);
            // Later harbors cover at least four themes.
            let distinct: std::collections::BTreeSet<_> =
                themes.iter().map(|theme| format!("{theme:?}")).collect();
            assert!(distinct.len() >= 4, "{}: {themes:?}", chapter.district);
            repeats += themes.windows(2).filter(|pair| pair[0] == pair[1]).count();
            pairs += themes.len() - 1;
            // The trade steps stay in order.
            let at = |test: &dyn Fn(&Goal) -> bool| goals.iter().position(test);
            if let (Some(basic), Some(grow), Some(special)) = (
                at(&|g| matches!(g, Goal::Sale(_, false))),
                at(&|g| matches!(g, Goal::TradeUpgrade(_))),
                at(&|g| matches!(g, Goal::Sale(_, true))),
            ) {
                assert!(basic < grow && grow < special, "{}", chapter.district);
            }
        }
        assert!(openers.len() >= 5, "{openers:?}");
        assert!(
            repeats * 10 <= pairs,
            "{repeats} of {pairs} quests repeat a theme"
        );
    }
}
