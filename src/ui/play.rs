//! The card of a street game, its curtain, and Nili's album of finds.

use super::*;
use crate::{
    album::{self, News},
    campaign::Region,
    play::{BRIM, Gauge, Play, Round},
};

const BAR: f32 = 420.0;
const NOTES: usize = 6;

/// The parts of the card that change every frame.
#[derive(Component, Clone, Copy)]
pub(crate) enum Live {
    Sand,
    Status,
    Star(u8),
    Gauge,
    Good,
    Gold,
    Pointer,
    Warm,
    WarmWord,
    Track,
    Note(usize),
}

/// What the street shows while a game is on: no lists, just the lane and one card.
pub(super) fn draw(p: &mut ChildSpawnerCommands, hud: &Hud, game: &Game, round: &Round) {
    p.spawn(Node {
        position_type: PositionType::Absolute,
        top: Val::Px(if hud.phone { 10.0 } else { 22.0 }),
        left: Val::Px(0.0),
        right: Val::Px(0.0),
        justify_content: JustifyContent::Center,
        ..default()
    })
    .with_children(|top| {
        if let Some(prize) = game.prize {
            curtain(top, hud, round, prize);
        } else {
            rules(top, hud, round);
        }
    });
    if game.prize.is_some() {
        return;
    }
    let edge = if hud.phone { 16.0 } else { 23.0 };
    if !round.play.standing() {
        p.spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(edge),
            bottom: Val::Px(edge),
            ..default()
        })
        .with_children(|corner| steering::pad(corner, hud));
    }
    p.spawn(Node {
        position_type: PositionType::Absolute,
        right: Val::Px(edge),
        bottom: Val::Px(edge),
        align_items: AlignItems::Center,
        ..row(10.0)
    })
    .with_children(|corner| {
        button(
            corner,
            hud,
            Action::LeavePlay,
            "Aufhören",
            "",
            "B",
            Style::Quiet,
            false,
        );
        if let Some(verb) = round.play.verb() {
            button(
                corner,
                hud,
                Action::PlayAct,
                if round.near { verb } else { "Näher ran" },
                round.play.icon(),
                "A",
                if round.near {
                    Style::Primary
                } else {
                    Style::Quiet
                },
                false,
            );
        }
    });
}

fn rules(p: &mut ChildSpawnerCommands, hud: &Hud, round: &Round) {
    let node = Node {
        padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
        align_items: AlignItems::Center,
        ..column(6.0)
    };
    card(p, node, INK).with_children(|card| {
        card.spawn(row(12.0)).with_children(|head| {
            icon(head, hud, round.play.icon(), 46.0);
            head.spawn(column(1.0)).with_children(|words| {
                label(words, hud, round.play.name(), 21.0, Face::Bold, SAND);
                label(words, hud, round.play.rule(), 16.0, Face::Body, MUTED);
            });
        });
        card.spawn(row(14.0)).with_children(|line| {
            line.spawn(row(3.0)).with_children(|stars| {
                for n in 0..3 {
                    stars.spawn((
                        Live::Star(n),
                        ImageNode::new(hud.pictures["star"].clone())
                            .with_color(Color::srgba(0.3, 0.42, 0.44, 0.55)),
                        Node {
                            width: Val::Px(26.0),
                            height: Val::Px(26.0),
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ));
                }
            });
            line.spawn((
                Live::Status,
                Text::new(round.standing()),
                TextFont {
                    font: hud.fonts[Face::Bold as usize].clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(GOLD),
                TextLayout::new_with_no_wrap(),
                FocusPolicy::Pass,
            ));
        });
        bar(card, 6.0, |track| {
            track.spawn((
                Live::Sand,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(GOLD),
                BorderRadius::all(Val::Px(3.0)),
            ));
        });
        gauge(card, hud, round.play);
    });
}

fn bar(p: &mut ChildSpawnerCommands, high: f32, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn((
        Node {
            width: Val::Px(BAR),
            height: Val::Px(high),
            ..default()
        },
        BorderRadius::all(Val::Px(high * 0.5)),
        BackgroundColor(LINE),
        FocusPolicy::Pass,
    ))
    .with_children(fill);
}

fn floating(color: Color, high: f32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            height: Val::Px(high),
            ..default()
        },
        BackgroundColor(color),
        BorderRadius::all(Val::Px(7.0)),
        FocusPolicy::Pass,
    )
}

fn gauge(p: &mut ChildSpawnerCommands, hud: &Hud, play: Play) {
    match play {
        Play::Fishing => {
            p.spawn((Live::Gauge, Node::default(), Visibility::Hidden))
                .with_children(|slot| {
                    bar(slot, 30.0, |track| {
                        track.spawn((Live::Good, floating(Color::srgb(0.42, 0.74, 0.55), 30.0)));
                        track.spawn((Live::Gold, floating(GOLD, 30.0)));
                        track.spawn((Live::Pointer, floating(SAND, 30.0)));
                    });
                });
        }
        Play::Hide | Play::Pitcher => {
            p.spawn(row(12.0)).with_children(|line| {
                bar(line, 16.0, |track| {
                    track.spawn((Live::Warm, floating(GOLD, 16.0)));
                });
                line.spawn((
                    Live::WarmWord,
                    Text::new(if play == Play::Hide { "Kalt" } else { "Ruhig" }),
                    TextFont {
                        font: hud.fonts[Face::Bold as usize].clone(),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(SAND),
                    TextLayout::new_with_no_wrap(),
                    Node {
                        width: Val::Px(118.0),
                        ..default()
                    },
                    FocusPolicy::Pass,
                ));
            });
        }
        Play::Dance => {
            p.spawn((
                Live::Track,
                Node {
                    width: Val::Px(BAR),
                    height: Val::Px(52.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(DEEP),
                BorderRadius::all(Val::Px(26.0)),
                FocusPolicy::Pass,
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(30.0),
                        width: Val::Px(46.0),
                        height: Val::Px(46.0),
                        border: UiRect::all(Val::Px(4.0)),
                        ..default()
                    },
                    BorderColor(GOLD),
                    BorderRadius::MAX,
                    FocusPolicy::Pass,
                ));
                for n in 0..NOTES {
                    track.spawn((
                        Live::Note(n),
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(30.0),
                            height: Val::Px(30.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.93, 0.45, 0.38)),
                        BorderRadius::MAX,
                        Visibility::Hidden,
                        FocusPolicy::Pass,
                    ));
                }
            });
        }
        _ => {}
    }
}

fn curtain(p: &mut ChildSpawnerCommands, hud: &Hud, round: &Round, prize: crate::game::Prize) {
    let node = Node {
        padding: UiRect::axes(Val::Px(30.0), Val::Px(14.0)),
        align_items: AlignItems::Center,
        ..column(7.0)
    };
    card(p, node, INK).with_children(|card| {
        let praise = ["Nächstes Mal!", "Geschafft!", "Klasse!", "Meisterhaft!"];
        label(
            card,
            hud,
            praise[usize::from(prize.stars.min(3))],
            30.0,
            Face::Serif,
            SAND,
        );
        card.spawn(row(8.0)).with_children(|stars| {
            for n in 0..3 {
                let color = if n < prize.stars {
                    Color::WHITE
                } else {
                    Color::srgba(0.3, 0.42, 0.44, 0.55)
                };
                stars.spawn((
                    ImageNode::new(hud.pictures["star"].clone()).with_color(color),
                    Node {
                        width: Val::Px(52.0),
                        height: Val::Px(52.0),
                        ..default()
                    },
                    FocusPolicy::Pass,
                ));
            }
        });
        panels::metric(card, hud, "coin", format!("+{}", prize.coins));
        if let Some((news, name)) = prize.find {
            card.spawn(row(10.0)).with_children(|find| {
                let place = Region::ALL
                    .into_iter()
                    .find(|&region| album::name(region, round.play) == name);
                if let Some(region) = place {
                    icon(find, hud, &picture_of(region, round.play), 60.0);
                }
                find.spawn(column(1.0)).with_children(|words| {
                    label(
                        words,
                        hud,
                        match news {
                            News::Found => "Neu im Album",
                            News::Golden => "Jetzt mit Goldrahmen",
                            News::Special => "Besonderer Fund · +2 Kleidersterne",
                            News::GoldenSpecial => "Besonderer Fund in Gold · +2 Kleidersterne",
                            News::Page => "Albumseite voll · +4 Kleidersterne",
                            News::GoldenPage => "Goldene Seite · +4 Kleidersterne",
                        },
                        15.0,
                        Face::Body,
                        MUTED,
                    );
                    label(words, hud, name, 22.0, Face::Bold, GOLD);
                });
            });
        } else if prize.stars < 2 {
            label(
                card,
                hud,
                "Ab zwei Sternen gibt es ein Fundstück für dein Album.",
                16.0,
                Face::Body,
                MUTED,
            );
        }
    });
}

#[allow(clippy::type_complexity)]
pub(crate) fn animate_play(
    game: Res<Game>,
    save: Res<Campaign>,
    mut parts: Query<(
        &Live,
        Option<&mut Node>,
        Option<&mut Visibility>,
        Option<&mut Text>,
        Option<&mut ImageNode>,
        Option<&mut BackgroundColor>,
    )>,
) {
    let Some(round) = &game.round else {
        return;
    };
    let nili = save
        .active_town()
        .and_then(|town| match &town.phase {
            Phase::Open(day) => day.nili,
            _ => None,
        })
        .map_or(Vec2::ZERO, |nili| Vec2::from_array(nili.position));
    let gauge = round.gauge(nili);
    let stars = round.stars();
    let set = |node: Option<Mut<Node>>, left: f32, width: f32| {
        if let Some(mut node) = node {
            node.left = Val::Px(left * BAR);
            node.width = Val::Px(width * BAR);
        }
    };
    for (part, node, visible, text, image, color) in &mut parts {
        match (*part, &gauge) {
            (Live::Sand, _) => {
                if let Some(mut node) = node {
                    node.width = Val::Percent(round.sand() * 100.0);
                }
            }
            (Live::Status, _) => {
                if let Some(mut text) = text {
                    let now = round.standing();
                    if text.0 != now {
                        text.0 = now;
                    }
                }
            }
            (Live::Star(n), _) => {
                if let Some(mut image) = image {
                    let next = if n < stars {
                        Color::WHITE
                    } else {
                        Color::srgba(0.3, 0.42, 0.44, 0.55)
                    };
                    if image.color != next {
                        image.color = next;
                    }
                }
            }
            (Live::Gauge, _) => {
                if let Some(mut visible) = visible {
                    visible.set_if_neq(if matches!(gauge, Gauge::Sweep { .. }) {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    });
                }
            }
            (Live::Good, Gauge::Sweep { good, .. }) => set(node, good.0, good.1 - good.0),
            (Live::Gold, Gauge::Sweep { gold, .. }) => set(node, gold.0, gold.1 - gold.0),
            (Live::Pointer, Gauge::Sweep { pointer, .. }) => {
                set(node, pointer * 0.982, 0.018);
            }
            (Live::Warm, Gauge::Warm(warm)) => {
                set(node, 0.0, warm.max(0.03));
                if let Some(mut color) = color {
                    color.0 =
                        Color::srgb(0.38, 0.66, 0.86).mix(&Color::srgb(0.96, 0.40, 0.26), *warm);
                }
            }
            (Live::Warm, Gauge::Slosh(wave)) => {
                set(node, 0.0, wave.clamp(0.02, 1.0));
                if let Some(mut color) = color {
                    color.0 = if *wave > BRIM {
                        Color::srgb(0.96, 0.40, 0.26)
                    } else {
                        Color::srgb(0.42, 0.72, 0.90)
                    };
                }
            }
            (Live::WarmWord, Gauge::Slosh(wave)) => {
                if let Some(mut text) = text {
                    let word = match wave {
                        w if *w > BRIM => "Es läuft!",
                        w if *w > BRIM * 0.6 => "Es schwappt",
                        _ => "Ruhig",
                    };
                    if text.0 != word {
                        word.clone_into(&mut text.0);
                    }
                }
            }
            (Live::WarmWord, Gauge::Warm(warm)) => {
                if let Some(mut text) = text {
                    let word = match warm {
                        w if *w > 0.90 => "Heiß!",
                        w if *w > 0.62 => "Warm",
                        w if *w > 0.35 => "Lauwarm",
                        _ => "Kalt",
                    };
                    if text.0 != word {
                        word.clone_into(&mut text.0);
                    }
                }
            }
            (Live::Note(n), Gauge::Notes(notes)) => {
                let note = notes.get(n);
                if let (Some(&x), Some(mut node)) = (note, node) {
                    node.left = Val::Px(38.0 + x * (BAR - 76.0));
                }
                if let Some(mut visible) = visible {
                    visible.set_if_neq(if note.is_some() {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    });
                }
            }
            (Live::Note(_), _) => {
                if let Some(mut visible) = visible {
                    visible.set_if_neq(Visibility::Hidden);
                }
            }
            _ => {}
        }
    }
}

fn picture_of(region: Region, play: Play) -> String {
    format!("find_{}_{}", region as usize, play.seat())
}

/// The album: one page per region with nine finds.
pub(super) fn album(p: &mut ChildSpawnerCommands, hud: &Hud, save: &Campaign, page: usize) {
    let region = Region::ALL[page.min(Region::ALL.len() - 1)];
    let title = format!("{} von {} gefunden", save.album.finds(), album::FINDS);
    panels::modal(p, hud, 900.0, &title, "Nilis Album", "album", |body| {
        body.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(6.0),
            ..row(7.0)
        })
        .with_children(|tabs| {
            for (n, other) in Region::ALL.into_iter().enumerate() {
                let count = save.album.count(other);
                button(
                    tabs,
                    hud,
                    Action::AlbumPage(n),
                    &format!("{} {count}/{}", other.name(), crate::play::LOCAL),
                    "",
                    "",
                    if n == page {
                        Style::TabOn
                    } else {
                        Style::Quiet
                    },
                    false,
                );
            }
        });
        for plays in Play::local(region).chunks(5) {
            body.spawn(Node {
                align_items: AlignItems::Stretch,
                ..row(9.0)
            })
            .with_children(|row| {
                for &play in plays {
                    find_card(row, hud, save, region, play);
                }
            });
        }
        label(
            body,
            hud,
            "Zwei Sterne in einem Gassenspiel bringen den Fund, drei den Goldrahmen. Eine volle Seite schenkt dir 4 Kleidersterne, der besondere Fund 2. In Gold gibt es beides noch einmal.",
            16.0,
            Face::Body,
            MUTED,
        );
        button(
            body,
            hud,
            Action::Back,
            "Zurück",
            "",
            "B",
            Style::Primary,
            false,
        );
    });
}

fn find_card(p: &mut ChildSpawnerCommands, hud: &Hud, save: &Campaign, region: Region, play: Play) {
    let has = save.album.has(region, play);
    let golden = save.album.golden(region, play);
    // The special find takes two places, so both rows line up.
    let special = play.seat() == crate::play::COMMON;
    let node = Node {
        flex_grow: if special { 2.0 } else { 1.0 },
        flex_basis: Val::Px(if special { 9.0 } else { 0.0 }),
        min_width: Val::Px(0.0),
        align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(if golden { 3.0 } else { 1.0 })),
        padding: UiRect::axes(Val::Px(6.0), Val::Px(7.0)),
        ..column(2.0)
    };
    card(p, node, if has { JADE } else { DEEP })
        .insert(BorderColor(if golden { GOLD } else { LINE }))
        .with_children(|tile| {
            let size = if hud.phone { 62.0 } else { 84.0 };
            if let Some(image) = hud.pictures.get(&picture_of(region, play)) {
                // What is missing shows as a silhouette.
                let tint = if has {
                    Color::WHITE
                } else {
                    Color::srgba(0.02, 0.09, 0.10, 0.80)
                };
                tile.spawn((
                    ImageNode::new(image.clone()).with_color(tint),
                    Node {
                        width: Val::Px(size),
                        height: Val::Px(size),
                        ..default()
                    },
                    FocusPolicy::Pass,
                ));
            }
            label(
                tile,
                hud,
                if has {
                    album::name(region, play)
                } else {
                    "???"
                },
                17.0,
                Face::Bold,
                if has { SAND } else { MUTED },
            );
            if special {
                let text = format!("{} · nur {}", play.name(), region.place());
                label(tile, hud, text, 14.0, Face::Bold, GOLD);
            } else {
                label(tile, hud, play.name(), 14.0, Face::Body, MUTED);
            }
        });
}
