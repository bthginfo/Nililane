use super::*;
use crate::{
    adventure::{
        Adventure, Build, BuildingSite, Command, Dive, EncounterStatus, Event, Export, Good,
        HALL_STORAGE, IMPORT_PRICE, IMPORT_UNITS, Island, LANDMARK_REACH, Level, MAX_BUILD_CREW,
        Objective, PLAN_PRICE, Quest, SYMBOL_ART, SYMBOLS, Screen, Strike, Target, Task, Terrain,
        landmark_bonus, monument_name,
    },
    campaign::{CORE_HARBORS, Region},
    world::StreetCamera,
};

const GREEN: Color = Color::srgb(0.63, 0.87, 0.67);
const WARN: Color = Color::srgb(1.0, 0.69, 0.56);

pub(super) fn draw(root: &mut ChildSpawnerCommands, hud: &Hud, game: &Game, a: &Adventure) {
    if a.screen == Screen::Atlas {
        atlas(root, hud, a);
        return;
    }
    let Some((terrain, island)) = a.terrain.as_ref().zip(a.active()) else {
        return;
    };
    let level = terrain.level;
    match a.screen {
        Screen::Atlas => {}
        Screen::Brief => {
            panels::modal(
                root,
                hud,
                680.0,
                level.region.name(),
                level.name,
                level.region.icon(),
                |p| {
                    label(p, hud, level.theme, 21.0, Face::Body, SAND);
                    twist_note(p, hud, level, 18.0);
                    special_goals(p, hud, level, island);
                    let (art, hint) = match level.stage {
                        1 => (
                            "storehouse",
                            "Pack im Rathaus die erste Lieferung und bring sie zur Außenstation.",
                        ),
                        2 => (
                            "adventure_bricks",
                            "Aus Lehm, Holz und Wasser brennt die Ziegelei Ziegel.",
                        ),
                        3 => (
                            "adventure_forge",
                            "Werkzeug kommt aus der Schmiede. Dafür brauchst du Erz.",
                        ),
                        6 => (
                            "adventure_blueprint",
                            "Das Heiligtum kennt den Bauplan. Markiere den Weg im Auftragsbuch.",
                        ),
                        7 => (
                            "adventure_craft",
                            "Für den Bauplan lieferst du Waren am Heiligtum ab.",
                        ),
                        9 => (
                            "hammer",
                            "Du kannst schon bauen. Für die höheren Stufen brauchst du den Bauplan.",
                        ),
                        11 => (
                            "adventure_hill",
                            "Diese Insel braucht sowohl ein Fundstück als auch eine Warenlieferung.",
                        ),
                        _ => (
                            "book",
                            "Die Aufträge zeigen dir, welche Gebäude und Vorräte diese Insel braucht.",
                        ),
                    };
                    p.spawn(row(10.0)).with_children(|r| {
                        icon(r, hud, art, 42.0);
                        label(r, hud, hint, 19.0, Face::Bold, GOLD);
                    });
                    action(
                        p,
                        hud,
                        Command::Close,
                        "An Land gehen",
                        "ferry",
                        "A",
                        Style::Primary,
                        false,
                    );
                },
            );
        }

        Screen::Walk => walk(root, hud, game, a, island, level),
        Screen::Lot(lot) => {
            if let Some(site) = island.site(lot) {
                construction_panel(root, hud, a, island, level, lot, site);
            } else if let Some(property) = island.lots[lot] {
                property_panel(root, hud, island, terrain, lot, property);
            } else {
                build_menu(root, hud, a, island, level);
            }
        }
        Screen::Demolish(lot) => {
            let Some(property) = island.lots[lot] else {
                return;
            };
            panels::modal(root, hud, 520.0, "", "Gebäude abreißen?", "hammer", |p| {
                label(
                    p,
                    hud,
                    property.kind.name(level.region),
                    22.0,
                    Face::Bold,
                    SAND,
                );
                label(
                    p,
                    hud,
                    "Der Bauplatz wird frei. Du erhältst die Hälfte der ursprünglichen Baukosten zurück.",
                    20.0,
                    Face::Body,
                    MUTED,
                );
                p.spawn(row(9.0)).with_children(|r| {
                    action(
                        r,
                        hud,
                        Command::Close,
                        "Behalten",
                        "",
                        "B",
                        Style::Primary,
                        false,
                    );
                    action(
                        r,
                        hud,
                        Command::Remove,
                        "Abreißen",
                        "hammer",
                        "",
                        Style::Danger,
                        false,
                    );
                });
            });
        }
        Screen::Resource(id) => {
            let good = terrain.deposits[id].kind;
            let remaining = island.remaining(terrain, id);
            panels::modal(
                root,
                hud,
                580.0,
                good.district_name(),
                good.name(level.region),
                good.icon(level.region),
                |p| {
                    p.spawn(row(14.0)).with_children(|r| {
                        stock(r, hud, good, island.amount(good), level.region);
                        label(r, hud, "im Lager", 17.0, Face::Body, MUTED);
                        stock(r, hud, good, remaining, level.region);
                        label(r, hud, "an dieser Stelle", 17.0, Face::Body, MUTED);
                    });
                    team(p, hud, island, Task::Gather(id));
                    p.spawn(row(10.0)).with_children(|r| {
                        action(
                            r,
                            hud,
                            Command::Use(Target::Deposit(id)),
                            good.gather_action(),
                            good.icon(level.region),
                            "",
                            Style::Primary,
                            remaining == 0 || island.room_for(good) == 0,
                        );
                        back(r, hud, "Weitergehen");
                    });
                },
            );
        }
        Screen::Labor => labor(root, hud, a, terrain, island),
        Screen::Mission => mission(root, hud, a, island, level),
        Screen::Map => map(root, hud, a, terrain, island),
        Screen::Thanks => thanks(root, hud, island, level),
        Screen::Storage => storage(root, hud, a, island, level),
        Screen::Pause => {
            panels::modal(root, hud, 608.0, level.name, "Pause", "pause", |p| {
                action(
                    p,
                    hud,
                    Command::Close,
                    "Weiterspielen",
                    "",
                    "A",
                    Style::Primary,
                    false,
                );
                if island.completed {
                    action(
                        p,
                        hud,
                        Command::Summary,
                        "Siedlungsbilanz",
                        "check",
                        "",
                        Style::Quiet,
                        false,
                    );
                }
                button(
                    p,
                    hud,
                    Action::Wardrobe,
                    "Nilis Garderobe",
                    "nili",
                    "",
                    Style::Quiet,
                    false,
                );
                button(
                    p,
                    hud,
                    Action::Album,
                    "Album",
                    "album",
                    "",
                    Style::Quiet,
                    false,
                );
                action(
                    p,
                    hud,
                    Command::Help,
                    "Steuerung und Hilfe",
                    "guide",
                    "",
                    Style::Quiet,
                    false,
                );
                action(
                    p,
                    hud,
                    Command::Atlas,
                    "Inselkarte",
                    "chart",
                    "",
                    Style::Quiet,
                    false,
                );
                action(
                    p,
                    hud,
                    Command::Home,
                    "Hauptmenü",
                    "",
                    "",
                    Style::Quiet,
                    false,
                );
            });
        }
        Screen::Help if hud.phone => panels::modal(
            root,
            hud,
            660.0,
            level.name,
            "Spielhilfe",
            "guide",
            |page| phone::help(page, hud, Action::Adventure(Command::Close)),
        ),
        Screen::Help => {
            panels::modal(
                root,
                hud,
                680.0,
                level.name,
                "Steuerung und Hilfe",
                "guide",
                |p| {
                    for (art, title, input) in [
                        (
                            "nili",
                            "Nili bewegen",
                            "Linker Stick, WASD oder Touch-Stick",
                        ),
                        (
                            "adventure_wood",
                            "Sammeln oder öffnen",
                            "A, Eingabe oder auf den Ort tippen",
                        ),
                        (
                            "adventure_labor",
                            "Details und Bürger",
                            "Rechter Stick-Klick vor einem Rohstoff oder Y für alle",
                        ),
                        (
                            "chart",
                            "Wege markieren",
                            "X und ein Ziel auf der Karte wählen",
                        ),
                        ("book", "Inselziele ansehen", "RB oder auf Aufträge tippen"),
                    ] {
                        p.spawn(row(10.0)).with_children(|r| {
                            icon(r, hud, art, 38.0);
                            r.spawn(column(1.0)).with_children(|c| {
                                label(c, hud, title, 19.0, Face::Bold, SAND);
                                label(c, hud, input, 16.0, Face::Body, MUTED);
                            });
                        });
                    }
                    back(p, hud, "Zur Pause");
                },
            );
        }
        Screen::Finish => finish(root, hud, a, island, level),
    }
}

fn atlas(root: &mut ChildSpawnerCommands, hud: &Hud, a: &Adventure) {
    let level = Level::at(a.selected);
    let region = level.region;
    let start = region as usize * CORE_HARBORS;
    let complete = (start..start + CORE_HARBORS)
        .filter(|&index| a.completed(index))
        .count();
    let cover = format!("adventure_cover_{}", region as usize);
    let mut node = frame_node(Val::Percent(94.0), 12.0, 20.0);
    node.max_width = Val::Px(1110.0);
    overlay(root).with_children(|overlay| {
        card(overlay, node, INK).with_children(|p| {
            p.spawn(row(12.0)).with_children(|r| {
                icon(r, hud, "adventure", 58.0);
                r.spawn(column(0.0)).with_children(|c| {
                    label(c, hud, "Abenteuerkampagne", 44.0, Face::Serif, SAND);
                    label(
                        c,
                        hud,
                        "Sammeln, bauen und eine Insel zum Leben erwecken.",
                        18.0,
                        Face::Body,
                        MUTED,
                    );
                });
            });
            p.spawn(row(8.0)).with_children(|r| {
                for area in Region::ALL {
                    action(
                        r,
                        hud,
                        Command::Area(area),
                        area.name(),
                        area.icon(),
                        "",
                        if area == region {
                            Style::Selected
                        } else {
                            Style::Quiet
                        },
                        false,
                    );
                }
            });
            p.spawn(Node {
                align_items: AlignItems::Stretch,
                ..row(12.0)
            })
            .with_children(|r| {
                r.spawn(Node {
                    flex_grow: 1.0,
                    ..column(7.0)
                })
                .with_children(|list| {
                    for pair in (start..start + CORE_HARBORS).collect::<Vec<_>>().chunks(3) {
                        list.spawn(row(6.0)).with_children(|line| {
                            for &index in pair {
                                let l = Level::at(index);
                                button_shell(
                                    line,
                                    Action::Adventure(Command::Choose(index)),
                                    if index == a.selected {
                                        Style::Selected
                                    } else {
                                        Style::Quiet
                                    },
                                    false,
                                    Node {
                                        width: Val::Percent(32.5),
                                        min_height: Val::Px(49.0),
                                        padding: UiRect::all(Val::Px(5.0)),
                                        ..row(4.0)
                                    },
                                )
                                .with_children(|tile| {
                                    let state = if a.completed(index) {
                                        "check"
                                    } else if a.unlocked(index) {
                                        "adventure_hill"
                                    } else {
                                        "lock"
                                    };
                                    icon(tile, hud, state, 23.0);
                                    label(
                                        tile,
                                        hud,
                                        l.name,
                                        16.0,
                                        Face::Bold,
                                        if a.unlocked(index) { SAND } else { MUTED },
                                    );
                                });
                            }
                        });
                    }
                });
                let mut detail = frame_node(Val::Px(292.0), 4.0, 8.0);
                detail.flex_shrink = 0.0;
                card(r, detail, DEEP).with_children(|c| {
                    picture(c, hud, &cover, Val::Percent(100.0), Val::Px(103.0));
                    label(c, hud, level.name, 25.0, Face::Serif, SAND);
                    label(c, hud, level.theme, 16.0, Face::Body, MUTED);
                    if let Some(twist) = level.twist() {
                        panels::metric(c, hud, twist.icon(), twist.name());
                        label(c, hud, twist.line(region), 14.0, Face::Body, MUTED);
                    }
                    panels::metric(c, hud, "hammer", format!("{} Bauplätze", level.plots()));
                    panels::metric(
                        c,
                        hud,
                        "check",
                        format!("{complete} von {CORE_HARBORS} Inseln geschafft"),
                    );
                    if !a.unlocked(level.index) {
                        label(
                            c,
                            hud,
                            format!("Nach „{}“ verfügbar", Level::at(level.index - 1).name),
                            14.0,
                            Face::Bold,
                            GOLD,
                        );
                    }
                });
            });
            p.spawn(row(9.0)).with_children(|r| {
                let launch = if a.completed(a.selected) {
                    "Siedlung besuchen"
                } else if a.continuing(a.selected) {
                    "Fortsetzen"
                } else {
                    "Insel beginnen"
                };
                action(
                    r,
                    hud,
                    Command::Start,
                    launch,
                    "ferry",
                    "A",
                    Style::Primary,
                    !a.unlocked(a.selected),
                );
                action(
                    r,
                    hud,
                    Command::Tutorial,
                    if a.completed(0) {
                        "Einführung wiederholen"
                    } else {
                        "Einführung spielen"
                    },
                    "guide",
                    "",
                    Style::Quiet,
                    false,
                );
                button(
                    r,
                    hud,
                    Action::Wardrobe,
                    "Garderobe",
                    "nili",
                    "",
                    Style::Quiet,
                    false,
                );
                action(
                    r,
                    hud,
                    Command::Home,
                    "Hauptmenü",
                    "",
                    "B",
                    Style::Quiet,
                    false,
                );
            });
        });
    });
}

/// Width of the goals card in the top right corner of the island HUD.
const TASKS_WIDTH: f32 = 384.0;

fn walk(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    game: &Game,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    if hud.phone {
        phone::expedition(root, hud, game, a, island, level, |lane| {
            if let Some(mut node) = guidance(hud, a) {
                node.max_width = Val::Percent(100.0);
                guidance_card(lane, hud, a, island, node);
            }
        });
    } else {
        // The left column ends before the goals card, so a long stock row wraps
        // instead of running underneath it. The hint follows below the status.
        let mut lane = column(10.0);
        lane.position_type = PositionType::Absolute;
        lane.left = Val::Px(16.0);
        lane.top = Val::Px(14.0);
        lane.right = Val::Px(16.0 + TASKS_WIDTH + 14.0);
        lane.align_items = AlignItems::FlexStart;
        let mut lane = root.spawn((lane, FocusPolicy::Pass));
        lane.with_children(|lane| {
            let mut status = frame_node(Val::Auto, 5.0, 10.0);
            status.max_width = Val::Percent(100.0);
            card(lane, status, INK).with_children(|p| {
                p.spawn(row(10.0)).with_children(|r| {
                    icon(r, hud, level.region.icon(), 30.0);
                    label(r, hud, level.name, 25.0, Face::Serif, SAND);
                    let light = if island.phase < 0.18 || island.phase > 0.82 {
                        "moon"
                    } else {
                        "sun"
                    };
                    icon(r, hud, light, 24.0);
                    panels::metric(r, hud, "adventure_labor", free_staff(island));
                    let (found, hidden) = a.treasure();
                    panels::metric(r, hud, "wear_basket", format!("Truhen {found}/{hidden}"));
                    let dug = island.dug.count_ones();
                    panels::metric(
                        r,
                        hud,
                        "play_dig",
                        format!("Schätze {dug}/{}", crate::adventure::BURIED),
                    );
                });
                stock_row(p, hud, island, level);
            });
            if let Some(mut node) = guidance(hud, a) {
                node.max_width = Val::Percent(100.0);
                guidance_card(lane, hud, a, island, node);
            }
        });
        // Wide enough for both links in one row, so the goals start higher up.
        let mut tasks = frame_node(Val::Px(TASKS_WIDTH), 6.0, 10.0);
        tasks.position_type = PositionType::Absolute;
        tasks.right = Val::Px(16.0);
        tasks.top = Val::Px(14.0);
        card(root, tasks, INK).with_children(|c| {
            let (command, label, art) = if island.completed {
                (Command::Summary, "Siedlungsbilanz", "check")
            } else {
                (Command::Inspect(Target::Hall), "Aufträge", "book")
            };
            c.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(5.0),
                ..row(6.0)
            })
            .with_children(|links| {
                action(links, hud, command, label, art, "RB", Style::Quiet, false);
                action(
                    links,
                    hud,
                    Command::Storage,
                    "Lager",
                    "storehouse",
                    "L3",
                    Style::Quiet,
                    false,
                );
            });
            if !island.completed {
                objectives(c, hud, level, island);
            }
        });
    }
    if hud.phone {
        phone::pad(root, hud, !game.phone_walked);
    } else {
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                bottom: Val::Px(14.0),
                ..default()
            },
            FocusPolicy::Pass,
        ))
        .with_children(|foot| steering::pad(foot, hud));
    }
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(16.0),
            bottom: Val::Px(14.0),
            align_items: AlignItems::FlexEnd,
            ..column(8.0)
        },
        FocusPolicy::Pass,
    ))
    .with_children(|corner| {
        if let Some(load) = island.cargo {
            let node = frame_node(Val::Auto, 0.0, 10.0);
            card(corner, node, INK).with_children(|chip| {
                chip.spawn(row(8.0)).with_children(|line| {
                    icon(line, hud, load.kind.icon(level.region), 27.0);
                    label(
                        line,
                        hud,
                        format!(
                            "{} {}/{}",
                            load.kind.name(level.region),
                            load.units,
                            island.capacity()
                        ),
                        18.0,
                        Face::Bold,
                        SAND,
                    );
                    let at_site = matches!(a.waypoint, Some(Target::Plot(lot)) if island.site(lot).is_some())
                        || island.building_load.is_some();
                    label(line, hud, if at_site { "→ Baustelle" } else { "→ Rathaus" }, 17.0, Face::Bold, GOLD);
                });
            });
        } else if let Some(spec) = island.encounters.carrying().and_then(|slot| island.encounter(level, slot)) {
            card(corner, frame_node(Val::Auto, 0.0, 10.0), INK).with_children(|chip| {
                let what = if spec.event == Event::Stray { "Ein Tier" } else { "Fracht" };
                panels::metric(chip, hud, spec.icon(), format!("{what} für {}", spec.author.split(" · ").next().unwrap_or(spec.author)));
            });
        } else if island.market.packed.is_some() {
            card(corner, frame_node(Val::Auto, 0.0, 10.0), INK).with_children(|chip| {
                panels::metric(chip, hud, "sea_trade", "Handelsfracht zum Hafen");
            });
        } else if island.shipment.is_some() {
            let node = frame_node(Val::Auto, 0.0, 10.0);
            card(corner, node, INK).with_children(|chip| {
                panels::metric(
                    chip,
                    hud,
                    "storehouse",
                    format!("Fracht → {}", level.outpost()),
                );
            });
        }
        {
            // What Nili's nose says about a treasure under the ground.
            card(corner, frame_node(Val::Auto, 6.0, 12.0), INK)
                .insert((ScentCard, Visibility::Hidden))
                .with_children(|chip| {
                    chip.spawn(row(9.0)).with_children(|line| {
                        icon(line, hud, "play_dig", 28.0);
                        line.spawn((
                            ScentWord,
                            Text::new("Nili wittert etwas"),
                            TextFont {
                                font: hud.fonts[1].clone(),
                                font_size: 17.0,
                                ..default()
                            },
                            TextColor(SAND),
                            TextLayout::new_with_no_wrap(),
                            FocusPolicy::Pass,
                        ));
                    });
                    chip.spawn((
                        Node {
                            width: Val::Px(210.0),
                            height: Val::Px(7.0),
                            ..default()
                        },
                        BackgroundColor(CARD),
                        BorderRadius::all(Val::Px(3.0)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            ScentBar,
                            Node {
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(GOLD),
                            BorderRadius::all(Val::Px(3.0)),
                        ));
                    });
                });
        }
        if let Some(dive) = &a.dive {
            dive_card(corner, hud, dive);
        } else if let Some(harvest) = a.harvesting {
            let kind = a.terrain.as_ref().unwrap().deposits[harvest.site].kind;
            let node = frame_node(Val::Px(330.0), 7.0, 10.0);
            card(corner, node, INK).with_children(|chip| {
                chip.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(8.0)
                })
                .with_children(|line| {
                    let words = match harvest.strike {
                        Strike::Hit => "Goldtreffer!",
                        _ if a.rhythm > 1 => "Im Takt …",
                        _ => "Nili arbeitet …",
                    };
                    panels::metric(line, hud, kind.icon(level.region), words);
                    action(
                        line,
                        hud,
                        Command::Strike,
                        "Jetzt!",
                        "",
                        "A",
                        Style::Primary,
                        harvest.strike != Strike::Waiting,
                    );
                });
                chip.spawn((
                    Node {
                        height: Val::Px(14.0),
                        width: Val::Percent(100.0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(CARD),
                    BorderRadius::all(Val::Px(5.0)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        HarvestProgress,
                        Node {
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(MUTED),
                    ));
                    // The golden moment: press when the bar reaches it.
                    bar.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent((harvest.gold - harvest.margin()) * 100.0),
                            width: Val::Percent(harvest.margin() * 200.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(GOLD.with_alpha(0.82)),
                    ));
                });
            });
        } else if let Some(lot) = a.building.filter(|&lot| a.close_enough(Target::Plot(lot))) {
            let node = frame_node(Val::Px(330.0), 7.0, 10.0);
            let (art, title, progress) = if let Some(site) = island.site(lot) {
                ("hammer", "Nili baut mit …", (WorkProgress::Construction(lot), site.progress()))
            } else {
                let batch = island.batch(lot);
                let art = batch.map_or("adventure_tools", |batch| batch.output.kind.icon(level.region));
                let done = batch.map_or(0.0, |batch| batch.progress());
                (art, "Nili hilft mit …", (WorkProgress::Production(lot), done))
            };
            card(corner, node, INK).with_children(|chip| {
                chip.spawn(row(8.0)).with_children(|line| {
                    panels::metric(line, hud, art, title);
                    action(line, hud, Command::Strike, "Jetzt!", "", "A", Style::Primary, false);
                });
                // The hammer swings through its beat: strike when it is in the gold.
                chip.spawn((
                    Node {
                        height: Val::Px(16.0),
                        width: Val::Percent(100.0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(CARD),
                    BorderRadius::all(Val::Px(5.0)),
                ))
                .with_children(|bar| {
                    let (from, to) = crate::adventure::STRIKE_ZONE;
                    bar.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(from * 100.0),
                            width: Val::Percent((to - from) * 100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(GOLD.with_alpha(0.82)),
                    ));
                    bar.spawn((
                        WorkProgress::Hammer,
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(5.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(SAND),
                    ));
                });
                chip.spawn((
                    Node {
                        height: Val::Px(6.0),
                        width: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(CARD),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        progress.0,
                        Node {
                            width: Val::Percent(progress.1 * 100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(GOLD),
                    ));
                });
            });
        } else if let Some(target) = a.target {
            if matches!(target, Target::Plate(_)) {
                tune_card(corner, hud, a.terrain.as_ref().unwrap(), island, &a.played);
            }
            corner.spawn(row(8.0)).with_children(|r| {
                if matches!(target, Target::Deposit(_)) {
                    action(
                        r,
                        hud,
                        Command::Inspect(target),
                        "Details",
                        "adventure_labor",
                        "",
                        Style::Quiet,
                        false,
                    );
                } else if target == Target::Hall {
                    action(
                        r,
                        hud,
                        Command::Storage,
                        "Lager",
                        "storehouse",
                        if hud.phone { "" } else { "L3" },
                        Style::Quiet,
                        false,
                    );
                    if level.order(island.orders_delivered).is_some() {
                        action(r, hud, Command::Deliveries, "Lieferungen", "ferry", "", Style::Quiet, false);
                    }
                    if level.has_trading() && island.market.packed.is_none() {
                        action(r, hud, Command::Trading, "Küstenhandel", "sea_trade", "", Style::Quiet, false);
                    }
                    if a.delivery_action() == Some(Command::PackOrder) && let Some(lot) = a.supply_lot() {
                        action(r, hud, Command::TakeMaterial(lot), "Baumaterial", "hammer", "", Style::Quiet, false);
                    }
                } else if let Target::Plot(lot) = target && island.site(lot).is_some() {
                    action(r, hud, Command::Inspect(target), "Baustelle", "hammer", "R3", Style::Quiet, false);
                } else if let Target::Plot(lot) = target && island.can_help(lot) {
                    action(r, hud, Command::Inspect(target), "Gebäude", "house", "R3", Style::Quiet, false);
                }
                // Why the main action cannot run right now, shown beside it.
                let mut blocked: Option<&str> = None;
                let (label, art) = match target {
                    Target::Deposit(id) => {
                        let terrain = a.terrain.as_ref().unwrap();
                        let kind = terrain.deposits[id].kind;
                        if island.remaining(terrain, id) == 0 {
                            blocked = Some("Hier ist nichts mehr");
                        } else if island.room_for(kind) == 0 {
                            blocked = Some(full_hands(island));
                        }
                        (kind.gather_action(), kind.icon(level.region))
                    }
                    Target::Dropped(id) => {
                        if let Some(pile) = island.dropped_load(id) {
                            if island.room_for(pile.cargo.kind) == 0 {
                                blocked = Some(full_hands(island));
                            }
                            ("Fracht aufnehmen", pile.cargo.kind.icon(level.region))
                        } else {
                            ("Fracht aufnehmen", "adventure_craft")
                        }
                    }
                    Target::Encounter(id) | Target::EncounterSource(id) => {
                        let spec = island.encounter(level, id).expect("visible encounter");
                        let phase = island.encounters.visits[id].status;
                        if matches!(target, Target::EncounterSource(_)) {
                            if island.has_cargo() {
                                blocked = Some("Nili trägt schon etwas");
                            } else if spec.cargo.is_some_and(|cargo| !island.ready(&[cargo])) {
                                blocked = Some("Waren fehlen im Lager");
                            }
                        }
                        let name = if matches!(target, Target::Encounter(_)) && phase == EncounterStatus::Seeking {
                            "Auftrag ansehen"
                        } else {
                            spec.action(phase)
                        };
                        (name, spec.icon())
                    }
                    Target::TradeHarbor if island.market.packed.is_some() && island.market.crossing.is_none() =>
                        ("Handelsfracht versenden", "sea_trade"),
                    Target::TradeHarbor => ("Handel ansehen", "sea_trade"),
                    Target::Plot(lot) if island.site(lot).is_some() => {
                        let site = island.site(lot).unwrap();
                        if island.cargo.is_some_and(|load| site.missing(load.kind) > 0) {
                            ("Material ablegen", "storehouse")
                        } else if a.building == Some(lot) {
                            ("Baupause", "pause")
                        } else if site.ready() {
                            ("Mitbauen", "hammer")
                        } else {
                            ("Baustelle ansehen", "hammer")
                        }
                    }
                    Target::Plot(lot) if island.lots[lot].is_none() => ("Bauen", "hammer"),
                    Target::Plot(lot) if island.can_help(lot) => ("Mitarbeiten", "adventure_tools"),
                    Target::Plot(_) => ("Gebäude ansehen", "house"),
                    Target::Hall if island.cargo.is_some() => ("Fracht abladen", "storehouse"),
                    Target::Hall if a.delivery_action() == Some(Command::PackOrder) => {
                        ("Fracht packen", "ferry")
                    }
                    Target::Hall if a.supply_lot().is_some() => ("Baumaterial holen", "hammer"),
                    Target::Hall => ("Rathaus ansehen", "book"),
                    Target::Outpost if island.shipment.is_some() => {
                        ("Lieferung abgeben", "storehouse")
                    }
                    Target::Outpost => ("Lieferaufträge", "book"),
                    Target::Shrine if island.quest == Quest::Unheard => {
                        ("Auftrag annehmen", "adventure_blueprint")
                    }
                    Target::Shrine if island.quest == Quest::Carrying => {
                        ("Fundstück abgeben", "adventure_blueprint")
                    }
                    Target::Shrine if island.quest == Quest::Offering => {
                        ("Lieferung ansehen", "adventure_craft")
                    }
                    Target::Dig(_) => ("Graben!", "play_dig"),
                    Target::Reef(_) => ("Tauchen", "pearl"),
                    Target::Plate(symbol) => ("Auftreten", SYMBOL_ART[symbol]),
                    Target::Sign(_) | Target::Islet => ("Ansehen", "gate"),
                    Target::Relic => ("Fundstück nehmen", "adventure_blueprint"),
                    Target::Shrine => ("Auftrag ansehen", "book"),
                };
                if let Some(reason) = blocked {
                    card(r, frame_node(Val::Auto, 0.0, 8.0), INK).with_children(|why| {
                        badge_label(why, hud, reason, 16.0, WARN);
                    });
                    if island.cargo.is_some()
                        && island.building_load.is_none()
                        && matches!(target, Target::Deposit(_))
                    {
                        action(r, hud, Command::PutDown, "Ablegen", "storehouse", "", Style::Quiet, false);
                    }
                }
                action(
                    r,
                    hud,
                    Command::Use(target),
                    label,
                    art,
                    "A",
                    Style::Primary,
                    blocked.is_some(),
                );
            });
        }
        if !hud.phone {
            corner.spawn(row(7.0)).with_children(|r| {
                action(
                    r,
                    hud,
                    Command::Map,
                    "Karte",
                    "chart",
                    "X",
                    Style::Quiet,
                    false,
                );
                action(
                    r,
                    hud,
                    Command::Labor,
                    "Bürger",
                    "adventure_labor",
                    "Y",
                    Style::Quiet,
                    false,
                );
                action(
                    r,
                    hud,
                    Command::Pause,
                    "Pause",
                    "pause",
                    "",
                    Style::Quiet,
                    false,
                );
            });
        }
    });
    if let Some(target) = a.target {
        let mut node = frame_node(Val::Auto, 0.0, 8.0);
        node.position_type = PositionType::Absolute;
        // Below the HUD cards, so a building near the screen edge never covers them.
        card(root, node, INK)
            .insert((WorldTip(target), Visibility::Hidden, ZIndex(-1)))
            .with_children(|c| {
                c.spawn(row(8.0)).with_children(|r| {
                    icon(r, hud, target_icon(target, a), 24.0);
                    badge_label(r, hud, target_name(target, a), 17.0, SAND);
                    if let Target::Deposit(id) = target {
                        let remaining = island.remaining(a.terrain.as_ref().unwrap(), id);
                        badge_label(r, hud, format!("noch {remaining}"), 17.0, GOLD);
                    } else if let Target::Dropped(id) = target
                        && let Some(pile) = island.dropped_load(id)
                    {
                        badge_label(r, hud, format!("{} Stück", pile.cargo.units), 17.0, GOLD);
                    } else if target == Target::Hall {
                        let outside = island.overflow_total();
                        badge_label(
                            r,
                            hud,
                            format!("Lager {}/{}", island.raw_stock(), island.storage_capacity()),
                            17.0,
                            if island.free_storage() == 0 {
                                WARN
                            } else {
                                GOLD
                            },
                        );
                        if outside > 0 {
                            badge_label(r, hud, format!("· {outside} liegen davor"), 16.0, GOLD);
                        }
                    } else if let Target::Plot(lot) = target
                        && let Some(site) = island.site(lot)
                    {
                        let received = site.materials.iter().sum::<u16>();
                        let needed = site.needed.iter().sum::<u16>();
                        if site.ready() {
                            construction_bar(r, lot, site.progress(), 84.0);
                        } else {
                            badge_label(
                                r,
                                hud,
                                format!("Material {received}/{needed}"),
                                17.0,
                                GOLD,
                            );
                        }
                    }
                    if let Target::Plot(lot) = target
                        && let Some(recipe) = island.recipe_for(level, lot)
                        && let Some((good, need)) = recipe
                            .need
                            .into_iter()
                            .find(|&(good, need)| island.amount(good) < need)
                    {
                        badge_label(r, hud, "· fehlt", 16.0, WARN);
                        icon(r, hud, good.icon(level.region), 21.0);
                        badge_label(
                            r,
                            hud,
                            format!("{}/{}", island.amount(good), need),
                            16.0,
                            WARN,
                        );
                    }
                });
            });
    }
    root.spawn((
        PlayerPin,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(30.0),
            height: Val::Px(30.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(GOLD),
        BorderRadius::MAX,
        FocusPolicy::Pass,
    ))
    .with_children(|pin| icon(pin, hud, "nili", 26.0));
    if a.waypoint
        .or_else(|| a.tutorial().map(|item| item.2))
        .is_some()
    {
        let mut node = frame_node(Val::Auto, 0.0, 7.0);
        node.position_type = PositionType::Absolute;
        card(root, node, INK)
            .insert((RoutePointer, Visibility::Hidden, ZIndex(-1)))
            .with_children(|c| {
                c.spawn(row(5.0)).with_children(|r| {
                    icon(r, hud, "adventure_hill", 24.0);
                    r.spawn((
                        RouteArrow,
                        Text::new("↑"),
                        TextFont {
                            font: hud.fonts[1].clone(),
                            font_size: 23.0,
                            ..default()
                        },
                        TextColor(GOLD),
                    ));
                });
            });
    }
}

fn route_status(p: &mut ChildSpawnerCommands, hud: &Hud, a: &Adventure, target: Target) {
    p.spawn(row(8.0)).with_children(|r| {
        icon(r, hud, target_icon(target, a), 24.0);
        r.spawn(Node {
            flex_grow: 1.0,
            min_width: Val::Px(0.0),
            ..column(0.0)
        })
        .with_children(|copy| {
            label(copy, hud, target_name(target, a), 18.0, Face::Bold, SAND);
            copy.spawn((
                RouteDistance,
                Text::new(route_distance(a, target)),
                TextFont {
                    font: hud.fonts[1].clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb_u8(144, 255, 212)),
            ));
        });
        action(
            r,
            hud,
            Command::ClearRoute,
            "Ausblenden",
            "",
            "View",
            Style::Quiet,
            false,
        );
    });
}

fn route_distance(a: &Adventure, target: Target) -> String {
    if a.close_enough(target) {
        return "In Reichweite".to_owned();
    }
    let Some((at, island)) = a.target_position(target).zip(a.active()) else {
        return String::new();
    };
    let meters = at.distance(Vec2::from_array(island.position)).round() as u32;
    format!("{meters} m bis zum Ziel")
}

fn construction_panel(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
    lot: usize,
    site: &BuildingSite,
) {
    let ready = site.ready();
    let held = island.cargo.is_some_and(|load| site.missing(load.kind) > 0);
    panels::modal(
        root,
        hud,
        720.0,
        &format!("Baustelle · Stufe {}", site.property.tier),
        site.property.kind.name(level.region),
        build_icon(site.property.kind),
        |p| {
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(7.0),
                ..row(8.0)
            })
            .with_children(|r| {
                for good in Good::ALL
                    .into_iter()
                    .filter(|&good| site.needed[good as usize] > 0)
                {
                    let i = good as usize;
                    card(r, frame_node(Val::Auto, 3.0, 8.0), CARD).with_children(|card| {
                        card.spawn(row(7.0)).with_children(|chip| {
                            icon(chip, hud, good.icon(level.region), 26.0);
                            label(
                                chip,
                                hud,
                                format!("{} / {}", site.materials[i], site.needed[i]),
                                21.0,
                                Face::Bold,
                                if site.missing(good) == 0 { GREEN } else { GOLD },
                            );
                        });
                        label(card, hud, good.name(level.region), 16.0, Face::Body, SAND);
                    });
                }
            });
            if ready {
                panels::metric(p, hud, "check", "Baumaterial vollständig");
                construction_bar(p, lot, site.progress(), 320.0);
            } else {
                let (text, color) = construction_blocker(island, level, lot, site);
                label(p, hud, text, 18.0, Face::Body, color);
            }
            p.spawn(row(8.0)).with_children(|r| {
                action(
                    r,
                    hud,
                    Command::BuildCrew(lot, -1),
                    "−",
                    "",
                    "",
                    Style::Quiet,
                    site.crew == 0,
                );
                let workers = island.site_workers(lot);
                panels::metric(
                    r,
                    hud,
                    "adventure_labor",
                    match (workers, usize::from(site.crew)) {
                        (_, 0) => "Kein Bürger baut mit".to_owned(),
                        (0, _) if island.staff() == 0 => {
                            "Noch keine Bürger zum Mitbauen".to_owned()
                        }
                        (1, 1) => "1 Bürger baut mit".to_owned(),
                        (done, crew) if done == crew => format!("{crew} Bürger bauen mit"),
                        (done, crew) => format!("{done} von {crew} Bürgern bauen mit"),
                    },
                );
                action(
                    r,
                    hud,
                    Command::BuildCrew(lot, 1),
                    "+",
                    "",
                    "",
                    Style::Quiet,
                    site.crew >= MAX_BUILD_CREW,
                );
            });
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(7.0),
                ..row(8.0)
            })
            .with_children(|r| {
                if held || ready {
                    action(
                        r,
                        hud,
                        Command::Use(Target::Plot(lot)),
                        if held { "Material ablegen" } else { "Mitbauen" },
                        "hammer",
                        "A",
                        Style::Primary,
                        !a.close_enough(Target::Plot(lot)),
                    );
                } else if island.cargo.is_none()
                    && island.shipment.is_none()
                    && island.site_supply(lot).is_some()
                {
                    action(
                        r,
                        hud,
                        Command::TakeMaterial(lot),
                        "Baumaterial holen",
                        "storehouse",
                        "",
                        Style::Primary,
                        false,
                    );
                }
                back(r, hud, "Zur Insel");
                action(
                    r,
                    hud,
                    Command::CancelBuild(lot),
                    "Plan aufheben",
                    "",
                    "",
                    Style::Quiet,
                    false,
                );
            });
        },
    );
}

/// Why a site still waits for material, and who brings it.
fn construction_blocker(
    island: &Island,
    level: Level,
    lot: usize,
    site: &BuildingSite,
) -> (String, Color) {
    let absent: Vec<_> = Good::ALL
        .into_iter()
        .filter(|&good| site.missing(good) > 0 && island.amount(good) == 0)
        .filter(|&good| {
            !island
                .builders
                .iter()
                .any(|b| b.lot == lot && b.walk.cargo.is_some_and(|load| load.kind == good))
        })
        .map(|good| good.name(level.region))
        .collect();
    if !absent.is_empty() {
        return (
            format!(
                "Im Lager fehlt: {}. Beschaffe es zuerst.",
                absent.join(", ")
            ),
            WARN,
        );
    }
    if site.crew == 0 {
        return (
            "Kein Bautrupp eingeteilt. Erhöhe ihn mit „+“ oder trag das Material selbst."
                .to_owned(),
            WARN,
        );
    }
    if island.site_workers(lot) == 0 && island.available_staff() == 0 {
        return (
            "Kein Bürger frei. Trag das Material selbst oder stell Bürger frei.".to_owned(),
            WARN,
        );
    }
    (
        "Freie Bürger holen Baumaterial am Rathaus.".to_owned(),
        MUTED,
    )
}

fn construction_bar(p: &mut ChildSpawnerCommands, lot: usize, progress: f32, width: f32) {
    p.spawn((
        Node {
            width: Val::Px(width),
            height: Val::Px(7.0),
            ..default()
        },
        BackgroundColor(JADE),
        BorderRadius::MAX,
    ))
    .with_children(|track| {
        track.spawn((
            WorkProgress::Construction(lot),
            Node {
                width: Val::Percent(progress * 100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(GOLD),
            BorderRadius::MAX,
        ));
    });
}

fn build_menu(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    let Screen::Lot(lot) = a.screen else {
        return;
    };
    panels::modal(
        root,
        hud,
        924.0,
        level.name,
        "Was möchtest du bauen?",
        "hammer",
        |p| {
            p.spawn(row(8.0)).with_children(|r| {
                for (id, name, art) in [
                    (0, "Grundversorgung", "house"),
                    (1, "Werkstätten und Läden", "adventure_tools"),
                    (2, "Gemeinschaft", "shrine"),
                ] {
                    action(
                        r,
                        hud,
                        Command::Group(id),
                        name,
                        art,
                        "",
                        if a.group == id {
                            Style::Selected
                        } else {
                            Style::Quiet
                        },
                        false,
                    );
                }
            });
            let plans: Vec<_> = Build::all(level)
                .into_iter()
                .filter(|plan| plan.page() == a.group)
                .collect();
            let coast_needed = island.coast_needed(level, lot);
            for chunk in plans
                .iter()
                .skip(usize::from(a.page) * 6)
                .take(6)
                .copied()
                .collect::<Vec<_>>()
                .chunks(3)
            {
                p.spawn(Node {
                    align_items: AlignItems::Stretch,
                    ..row(7.0)
                })
                .with_children(|r| {
                    for &kind in chunk {
                        let costs = kind.cost(1);
                        let locked = island.locked(level, kind, 1);
                        let fits = kind.fits(level, lot);
                        let required = level.goals().any(|goal| goal.kind == kind)
                            || level
                                .work_order()
                                .is_some_and(|order| order.workshop == kind);
                        button_shell(
                            r,
                            Action::Adventure(Command::Build(kind)),
                            if required {
                                Style::Selected
                            } else {
                                Style::Quiet
                            },
                            locked || !fits,
                            Node {
                                width: Val::Percent(32.7),
                                min_height: Val::Px(97.0),
                                padding: UiRect::all(Val::Px(9.0)),
                                ..column(5.0)
                            },
                        )
                        .with_children(|tile| {
                            tile.spawn(row(7.0)).with_children(|head| {
                                icon(head, hud, build_icon(kind), 35.0);
                                label(head, hud, kind.name(level.region), 19.0, Face::Bold, SAND);
                                if required {
                                    icon(head, hud, "star", 19.0);
                                }
                            });
                            if !fits {
                                label(
                                    tile,
                                    hud,
                                    if kind == Build::Monument {
                                        "Braucht einen Bauplatz auf der Insel"
                                    } else {
                                        "Braucht einen Küstenbauplatz"
                                    },
                                    15.0,
                                    Face::Bold,
                                    MUTED,
                                );
                            } else if locked {
                                let message = if kind == Build::Monument {
                                    "Bauplan im Handelshafen"
                                } else if level.plan() == Some(kind) {
                                    "Bauplan aus dem Inselauftrag"
                                } else {
                                    "Auf einer späteren Insel verfügbar"
                                };
                                label(tile, hud, message, 15.0, Face::Bold, MUTED);
                            } else {
                                costs_row(tile, hud, level.region, island, &costs);
                                // What the building gives, so the choice is not a guess.
                                if let Some(recipe) = kind.recipe(1, level.region) {
                                    tile.spawn(row(4.0)).with_children(|makes| {
                                        label(makes, hud, "Macht", 15.0, Face::Body, MUTED);
                                        icon(makes, hud, recipe.output.0.icon(level.region), 20.0);
                                        label(
                                            makes,
                                            hud,
                                            format!(
                                                "{} {}",
                                                recipe.output.1,
                                                recipe.output.0.name(level.region)
                                            ),
                                            15.0,
                                            Face::Bold,
                                            SAND,
                                        );
                                    });
                                } else if let Build::Harbor(home) = kind
                                    && crate::model::Building::new(home).residents() > 1
                                {
                                    let helpers = crate::model::Building::new(home).residents() - 1;
                                    label(
                                        tile,
                                        hud,
                                        format!("{helpers} Bürger ziehen ein und helfen"),
                                        15.0,
                                        Face::Bold,
                                        SAND,
                                    );
                                } else if kind == Build::Monument {
                                    label(
                                        tile,
                                        hud,
                                        "Alle arbeiten in der Nähe schneller",
                                        15.0,
                                        Face::Bold,
                                        SAND,
                                    );
                                }
                                if coast_needed && kind != Build::Harbor(Kind::Fishery) {
                                    label(
                                        tile,
                                        hud,
                                        "Küstenplatz · frei lassen für die Fischerhütte",
                                        15.0,
                                        Face::Bold,
                                        WARN,
                                    );
                                }
                                if kind == Build::Harbor(Kind::Storehouse) {
                                    label(
                                        tile,
                                        hud,
                                        format!(
                                            "+{} Rohstoffplätze",
                                            Island::warehouse_capacity(1)
                                        ),
                                        15.0,
                                        Face::Bold,
                                        GOLD,
                                    );
                                }
                            }
                        });
                    }
                });
            }
            p.spawn(row(8.0)).with_children(|r| {
                back(r, hud, "Zur Insel");
                paging(r, hud, a.page, plans.len(), 6);
                label(
                    r,
                    hud,
                    "Goldener Stern = Inselziel",
                    16.0,
                    Face::Body,
                    MUTED,
                );
            });
        },
    );
}

fn property_panel(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    island: &Island,
    terrain: &Terrain,
    lot: usize,
    property: crate::adventure::Property,
) {
    let level = terrain.level;
    panels::explained_modal(
        root,
        hud,
        730.0,
        &format!("STUFE {} / {}", property.tier, MAX_LEVEL),
        property.kind.name(level.region),
        build_icon(property.kind),
        island
            .recipe_for(level, lot)
            .map(|_| (Info::Workshop, level.region.currency())),
        |p| {
            // Only one button is gold: the step that helps most right now.
            let mut primary_taken = false;
            if let Some(recipe) = island.recipe_for(level, lot) {
                if let Some(order) = level
                    .work_order()
                    .filter(|order| order.workshop == property.kind)
                {
                    let unlocked = island.masterwork_unlocked(level, lot);
                    let masterwork = island.makes_masterwork(lot);
                    p.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(6.0),
                        ..row(7.0)
                    })
                    .with_children(|r| {
                        for (enable, good) in [(false, order.base), (true, Good::Masterwork)] {
                            action(
                                r,
                                hud,
                                Command::Masterwork(lot, enable),
                                good.name(level.region),
                                good.icon(level.region),
                                "",
                                if enable == masterwork {
                                    Style::Selected
                                } else {
                                    Style::Quiet
                                },
                                enable && !unlocked,
                            );
                        }
                    });
                    if property.tier < order.tier {
                        panels::metric(
                            p,
                            hud,
                            "hammer",
                            format!("Neue Rezeptur ab Stufe {}", order.tier),
                        );
                    }
                    if island.base_crafted < order.base_needed {
                        panels::metric(
                            p,
                            hud,
                            order.base.icon(level.region),
                            format!(
                                "Grundware herstellen · {}/{}",
                                island.base_crafted, order.base_needed
                            ),
                        );
                    }
                }
                let fishing = recipe.output.0 == Good::Fish;
                let staffed = island.assignment(Task::Produce(lot));
                let batch = island.batch(lot);
                let paused = batch.is_some_and(|batch| batch.paused);
                p.spawn(row(12.0)).with_children(|r| {
                    if recipe.need.is_empty() {
                        label(r, hud, "Ohne Verbrauch", 17.0, Face::Body, MUTED);
                    } else {
                        costs_row(r, hud, level.region, island, &recipe.need);
                    }
                    label(r, hud, "→", 23.0, Face::Bold, GOLD);
                    stock(r, hud, recipe.output.0, recipe.output.1, level.region);
                    label(
                        r,
                        hud,
                        recipe.output.0.name(level.region),
                        17.0,
                        Face::Bold,
                        SAND,
                    );
                });
                if let Some(batch) = batch {
                    panels::metric(
                        p,
                        hud,
                        if fishing { "fishery" } else { "guest_wait" },
                        if batch.left == 0.0 {
                            "Fertig · wartet auf Lagerplatz"
                        } else if paused {
                            "Arbeitsgang pausiert"
                        } else if fishing {
                            "Das Fischerboot ist unterwegs."
                        } else {
                            "Ein Arbeitsgang läuft."
                        },
                    );
                    if batch.output.kind != recipe.output.0 {
                        label(
                            p,
                            hud,
                            format!(
                                "Dieser Arbeitsgang ergibt {}.",
                                batch.output.kind.name(level.region)
                            ),
                            16.0,
                            Face::Body,
                            MUTED,
                        );
                    }
                    p.spawn((
                        Node {
                            height: Val::Px(7.0),
                            width: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(CARD),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            WorkProgress::Production(lot),
                            Node {
                                width: Val::Percent(batch.progress() * 100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(GOLD),
                        ));
                    });
                } else if fishing && staffed == 0 {
                    panels::metric(
                        p,
                        hud,
                        "adventure_labor",
                        "Weise der Fischerhütte einen Bürger zu.",
                    );
                } else if fishing && !island.fish_available(terrain, lot) {
                    panels::metric(p, hud, "fishery", "Die Fischgründe sind erschöpft.");
                } else if !island.ready(&recipe.need) {
                    label(
                        p,
                        hud,
                        "Es fehlen Vorräte. Rot markierte Zutaten zuerst beschaffen.",
                        17.0,
                        Face::Bold,
                        WARN,
                    );
                } else if !island.room_for_recipe(&recipe) {
                    label(
                        p,
                        hud,
                        "Das Rohstofflager ist voll.",
                        17.0,
                        Face::Bold,
                        WARN,
                    );
                } else {
                    let crew = 1.0 + 0.48 * staffed.saturating_sub(1) as f32;
                    let seconds =
                        recipe.seconds / (crew * (1.0 + island.monument_bonus(terrain, lot)));
                    panels::metric(
                        p,
                        hud,
                        "guest_wait",
                        if fishing {
                            "Fahrzeit hängt vom Fanggebiet ab.".to_owned()
                        } else {
                            format!("Rund {:.0} s je Arbeitsgang", seconds)
                        },
                    );
                }
                team(p, hud, island, Task::Produce(lot));
                if island.can_help(lot) {
                    primary_taken = true;
                    p.spawn(row(10.0)).with_children(|r| {
                        action(
                            r,
                            hud,
                            Command::Work(lot),
                            "Mitarbeiten",
                            "adventure_tools",
                            "",
                            Style::Primary,
                            false,
                        );
                        label(
                            r,
                            hud,
                            "Nili packt mit an. Der Arbeitsgang läuft schneller.",
                            16.0,
                            Face::Body,
                            MUTED,
                        );
                    });
                } else if !fishing {
                    let blocked = staffed > 0
                        || !paused
                            && (batch.is_some()
                                || !island.ready(&recipe.need)
                                || !island.room_for_recipe(&recipe));
                    primary_taken |= !blocked;
                    action(
                        p,
                        hud,
                        Command::Work(lot),
                        if paused {
                            "Arbeitsgang fortsetzen"
                        } else {
                            "Arbeitsgang starten"
                        },
                        "adventure_tools",
                        "",
                        if blocked {
                            Style::Quiet
                        } else {
                            Style::Primary
                        },
                        blocked,
                    );
                    if staffed > 0 {
                        label(
                            p,
                            hud,
                            "Die Bürger hier starten jeden Arbeitsgang selbst.",
                            16.0,
                            Face::Body,
                            MUTED,
                        );
                    }
                }
            } else if property.kind == Build::Harbor(Kind::Storehouse) {
                panels::metric(
                    p,
                    hud,
                    "storehouse",
                    format!(
                        "{} Rohstoffplätze in diesem Speicher",
                        Island::warehouse_capacity(property.tier)
                    ),
                );
                if property.tier < MAX_LEVEL {
                    label(
                        p,
                        hud,
                        format!(
                            "Nach dem Ausbau {} Plätze",
                            Island::warehouse_capacity(property.tier + 1)
                        ),
                        17.0,
                        Face::Body,
                        MUTED,
                    );
                }
                action(
                    p,
                    hud,
                    Command::Storage,
                    "Rohstofflager öffnen",
                    "storehouse",
                    "",
                    Style::Quiet,
                    false,
                );
            } else if property.kind == Build::Monument {
                panels::metric(
                    p,
                    hud,
                    "adventure_tools",
                    format!(
                        "+{:.0} % Arbeitstempo im Umkreis von {LANDMARK_REACH:.0} Schritten",
                        landmark_bonus(property.tier) * 100.0
                    ),
                );
            } else if let Build::Harbor(kind) = property.kind {
                let residents = crate::model::Building::new(kind).residents();
                if residents > 0 {
                    panels::metric(
                        p,
                        hud,
                        "adventure_labor",
                        format!(
                            "{} Bürger können hier arbeiten",
                            residents - 1 + u16::from(property.tier - 1)
                        ),
                    );
                } else {
                    label(
                        p,
                        hud,
                        "Dieses Gebäude zählt zu deiner Siedlung.",
                        17.0,
                        Face::Body,
                        MUTED,
                    );
                }
            }
            if property.tier < MAX_LEVEL {
                line(p, LINE);
                let target = property.tier + 1;
                let costs = property.kind.cost(target);
                let locked = island.locked(level, property.kind, target);
                // What the next stage changes, in plain numbers.
                let gain = match property.kind {
                    Build::Harbor(kind) if crate::model::Building::new(kind).residents() > 0 => {
                        let helpers = crate::model::Building::new(kind).residents() - 1
                            + u16::from(property.tier - 1);
                        Some((
                            "adventure_labor",
                            format!("{helpers} → {} Bürger (+1)", helpers + 1),
                        ))
                    }
                    Build::Monument => Some((
                        "adventure_tools",
                        format!(
                            "+{:.0} % → +{:.0} % Arbeitstempo",
                            landmark_bonus(property.tier) * 100.0,
                            landmark_bonus(target) * 100.0
                        ),
                    )),
                    kind => kind
                        .recipe(property.tier, level.region)
                        .zip(kind.recipe(target, level.region))
                        .filter(|(now, next)| next.output.1 > now.output.1)
                        .map(|(now, next)| {
                            (
                                next.output.0.icon(level.region),
                                format!(
                                    "{} → {} {} je Arbeitsgang (+{})",
                                    now.output.1,
                                    next.output.1,
                                    next.output.0.name(level.region),
                                    next.output.1 - now.output.1
                                ),
                            )
                        }),
                };
                if let Some((art, change)) = gain {
                    p.spawn(row(10.0)).with_children(|r| {
                        label(
                            r,
                            hud,
                            format!("Ausbau auf Stufe {target}:"),
                            16.0,
                            Face::Bold,
                            GOLD,
                        );
                        panels::metric(r, hud, art, change);
                    });
                }
                p.spawn(row(11.0)).with_children(|r| {
                    action(
                        r,
                        hud,
                        Command::Build(property.kind),
                        &format!("Stufe {target} planen"),
                        "hammer",
                        "",
                        if primary_taken || !island.ready(&costs) {
                            Style::Quiet
                        } else {
                            Style::Primary
                        },
                        locked,
                    );
                    if locked {
                        label(r, hud, "Bauplan fehlt", 18.0, Face::Bold, WARN);
                    } else {
                        costs_row(r, hud, level.region, island, &costs);
                    }
                });
            }
            p.spawn(row(8.0)).with_children(|r| {
                back(r, hud, "Zur Insel");
                action(
                    r,
                    hud,
                    Command::Demolish,
                    "Abreißen …",
                    "",
                    "",
                    Style::Quiet,
                    false,
                );
            });
        },
    );
}

fn labor(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    terrain: &Terrain,
    island: &Island,
) {
    let level = terrain.level;
    let collection = a.group == 0;
    panels::explained_modal(
        root,
        hud,
        785.0,
        &free_staff(island),
        "Bürgeraufträge",
        "adventure_labor",
        Some((Info::Citizens, level.region.currency())),
        |p| {
            if island.staff() == 0 {
                label(
                    p,
                    hud,
                    "Baue ein Wohnhaus, damit Bürger einziehen und mitarbeiten können.",
                    19.0,
                    Face::Bold,
                    GOLD,
                );
            }
            p.spawn(row(8.0)).with_children(|r| {
                action(
                    r,
                    hud,
                    Command::Group(0),
                    "Rohstoffe sammeln",
                    "adventure_wood",
                    "",
                    if collection {
                        Style::Selected
                    } else {
                        Style::Quiet
                    },
                    false,
                );
                action(
                    r,
                    hud,
                    Command::Group(1),
                    "Gebäude betreiben",
                    "hammer",
                    "",
                    if collection {
                        Style::Quiet
                    } else {
                        Style::Selected
                    },
                    false,
                );
                if level.order(island.orders_delivered).is_some() || island.courier.is_some() {
                    action(
                        r,
                        hud,
                        Command::Deliveries,
                        "Lieferungen",
                        "ferry",
                        "",
                        Style::Quiet,
                        false,
                    );
                }
            });
            if let Some(courier) = &island.courier {
                panels::metric(
                    p,
                    hud,
                    "ferry",
                    if courier.order.is_some() {
                        "Ein Bürger bringt die Fracht zum Außenposten."
                    } else {
                        "Der Bürger kehrt zum Rathaus zurück."
                    },
                );
            }
            let jobs: Vec<_> = if collection {
                Good::RAW
                    .into_iter()
                    .flat_map(|good| {
                        let mut places = terrain
                            .deposits
                            .iter()
                            .enumerate()
                            .filter(move |(_, deposit)| deposit.kind == good);
                        places
                            .next()
                            .into_iter()
                            .chain(
                                places.filter(|(id, _)| island.assignment(Task::Gather(*id)) > 0),
                            )
                            .map(move |(id, _)| {
                                (
                                    Task::Gather(id),
                                    good.name(level.region),
                                    good.icon(level.region),
                                )
                            })
                    })
                    .collect()
            } else {
                island
                    .lots
                    .iter()
                    .enumerate()
                    .filter_map(|(lot, property)| {
                        let property = (*property)?;
                        property.kind.recipe(property.tier, level.region).map(|_| {
                            (
                                Task::Produce(lot),
                                property.kind.name(level.region),
                                build_icon(property.kind),
                            )
                        })
                    })
                    .collect()
            };
            if jobs.is_empty() {
                label(
                    p,
                    hud,
                    "Noch keine Werkstatt gebaut.",
                    18.0,
                    Face::Body,
                    MUTED,
                );
            }
            for &(task, name, art) in jobs.iter().skip(usize::from(a.page) * 6).take(6) {
                p.spawn(row(9.0)).with_children(|r| {
                    r.spawn(Node {
                        flex_grow: 1.0,
                        ..row(7.0)
                    })
                    .with_children(|entry| {
                        icon(entry, hud, art, 27.0);
                        label(entry, hud, name, 18.0, Face::Bold, SAND);
                        if let Task::Gather(id) = task {
                            let returning = island
                                .workers
                                .iter()
                                .zip(&island.hauls)
                                .filter(|(job, haul)| {
                                    **job == Task::Gather(id) && haul.cargo.is_some()
                                })
                                .count();
                            if returning > 0 && island.free_storage() == 0 {
                                label(entry, hud, "Lager voll", 15.0, Face::Bold, WARN);
                            } else if returning > 0 {
                                label(
                                    entry,
                                    hud,
                                    format!("{returning} zum Rathaus"),
                                    15.0,
                                    Face::Body,
                                    GOLD,
                                );
                            } else if island.assignment(task) > 0 {
                                label(entry, hud, "Sammeln und liefern", 15.0, Face::Body, MUTED);
                            }
                        }
                        if let Task::Produce(lot) = task {
                            match island.batch(lot) {
                                Some(batch) if batch.paused => {
                                    label(entry, hud, "Pausiert", 16.0, Face::Body, MUTED);
                                }
                                Some(batch) if batch.left == 0.0 => {
                                    label(
                                        entry,
                                        hud,
                                        "Wartet auf Lagerplatz",
                                        16.0,
                                        Face::Body,
                                        WARN,
                                    );
                                }
                                None if island
                                    .recipe_for(level, lot)
                                    .is_some_and(|recipe| !island.ready(&recipe.need)) =>
                                {
                                    label(entry, hud, "Vorräte fehlen", 16.0, Face::Body, WARN);
                                }
                                _ => {}
                            }
                        }
                    });
                    let target = match task {
                        Task::Gather(id) => island
                            .available_near(
                                terrain,
                                terrain.deposits[id].kind,
                                terrain.deposits[id].at,
                            )
                            .map(Target::Deposit),
                        Task::Produce(lot) => Some(Target::Plot(lot)),
                    };
                    action(
                        r,
                        hud,
                        Command::SetRoute(target.unwrap_or(Target::Hall)),
                        "Weg zeigen",
                        "chart",
                        "",
                        Style::Quiet,
                        target.is_none(),
                    );
                    assignment(r, hud, island, task);
                });
            }
            p.spawn(row(8.0)).with_children(|r| {
                back(r, hud, "Zur Insel");
                paging(r, hud, a.page, jobs.len(), 6);
            });
        },
    );
}

fn map(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    terrain: &Terrain,
    island: &Island,
) {
    let level = terrain.level;
    // Smaller on short screens, so the dialog keeps its button in view.
    let side = map_side(hud.height);
    panels::modal(
        root,
        hud,
        846.0,
        level.region.name(),
        level.name,
        "chart",
        |p| {
            p.spawn(Node {
                align_items: AlignItems::Stretch,
                ..row(16.0)
            })
            .with_children(|r| {
                // Every symbol on the map, named once, so a pin is never a riddle.
                let mut legend: Vec<(&str, &str)> = vec![("nili", "Hier bist du")];
                let mut chart = r.spawn(Node {
                    flex_shrink: 0.0,
                    ..column(7.0)
                });
                chart.with_children(|chart| {
                    chart
                        .spawn((
                            // Smaller on short screens, so the dialog keeps its button.
                            Node {
                                width: Val::Px(side),
                                height: Val::Px(side),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.083, 0.335, 0.38)),
                            BorderRadius::all(Val::Px(16.0)),
                        ))
                        .with_children(|map| {
                            if let Some((_, image)) = &hud.adventure_map {
                                map.spawn((
                                    ImageNode::new(image.clone()),
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    FocusPolicy::Pass,
                                    BorderRadius::all(Val::Px(16.0)),
                                ));
                            }
                            for at in terrain.plots.iter().copied() {
                                let mut node = pin_node(at, terrain, 5.0);
                                node.height = Val::Px(5.0);
                                map.spawn((
                                    node,
                                    BackgroundColor(PAPER),
                                    BorderRadius::all(Val::Px(2.0)),
                                ));
                            }
                            let mut pins = vec![(Target::Hall, Vec2::ZERO)];
                            pins.extend(
                                terrain.fishing.iter().map(|place| {
                                    (Target::Plot(place.lot), terrain.plots[place.lot])
                                }),
                            );
                            for (lot, site) in island.construction.iter().enumerate() {
                                if site.is_some() && !level.coastal(lot) {
                                    pins.push((Target::Plot(lot), terrain.plots[lot]));
                                }
                            }
                            if let Some(Target::Plot(lot)) = a.target
                                && !pins.iter().any(|(target, _)| *target == Target::Plot(lot))
                            {
                                pins.push((Target::Plot(lot), terrain.plots[lot]));
                            }
                            for good in Good::RAW {
                                if let Some(id) = island.available_near(
                                    terrain,
                                    good,
                                    Vec2::from_array(island.position),
                                ) {
                                    pins.push((Target::Deposit(id), terrain.deposits[id].at));
                                }
                            }
                            if let Some(vein) = (0..terrain.deposits.len()).find(|&id| {
                                terrain.deposits[id].rich() && island.remaining(terrain, id) > 0
                            }) && !pins
                                .contains(&(Target::Deposit(vein), terrain.deposits[vein].at))
                            {
                                pins.push((Target::Deposit(vein), terrain.deposits[vein].at));
                            }
                            pins.extend(island.dropped.iter().enumerate().filter_map(
                                |(id, pile)| {
                                    Some((
                                        Target::Dropped(id),
                                        Vec2::from_array(pile.as_ref()?.position),
                                    ))
                                },
                            ));
                            for slot in 0..level.encounter_count() {
                                for target in
                                    [Target::Encounter(slot), Target::EncounterSource(slot)]
                                {
                                    if let Some(position) = a.target_position(target) {
                                        pins.push((target, position));
                                    }
                                }
                            }
                            if level.order_count() > 0 {
                                pins.push((Target::Outpost, terrain.outpost));
                            }
                            if level.has_trading() {
                                pins.push((Target::TradeHarbor, terrain.trade_pier));
                            }
                            if level.plan().is_some() && island.quest != Quest::Finished {
                                pins.push((Target::Shrine, terrain.shrine));
                            }
                            if island.quest == Quest::Searching {
                                pins.push((Target::Relic, terrain.relic));
                            }
                            pins.extend(
                                (0..terrain.reefs.len())
                                    .filter(|&id| !island.pearl_taken(id))
                                    .map(|id| (Target::Reef(id), terrain.reefs[id])),
                            );
                            if !island.gate {
                                pins.push((Target::Islet, terrain.islet));
                            }
                            // Pins close together are nudged apart, so each one stays
                            // visible and can be tapped on its own.
                            let mut spots: Vec<Vec2> =
                                pins.iter().map(|&(_, at)| map_spot(at, terrain)).collect();
                            spread_pins(&mut spots, pin_gap(side));
                            for ((target, _), spot) in pins.into_iter().zip(spots) {
                                let art = target_icon(target, a);
                                if !legend.iter().any(|(known, _)| *known == art) {
                                    legend.push((art, target_name(target, a)));
                                }
                                button_shell(
                                    map,
                                    Action::Adventure(Command::SetRoute(target)),
                                    if a.waypoint == Some(target) {
                                        Style::Primary
                                    } else {
                                        Style::Quiet
                                    },
                                    false,
                                    pin_at(spot, 30.0),
                                )
                                .with_children(|pin| {
                                    icon(pin, hud, target_icon(target, a), 22.0);
                                });
                            }
                            let mut me = pin_node(Vec2::from_array(island.position), terrain, 23.0);
                            me.margin = UiRect::top(Val::Px(-16.0));
                            map.spawn((
                                me,
                                FocusPolicy::Pass,
                                BackgroundColor(GOLD),
                                BorderRadius::all(Val::Px(11.0)),
                            ))
                            .with_children(|pin| icon(pin, hud, "nili", 22.0));
                        });
                    chart
                        .spawn(Node {
                            width: Val::Px(side),
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: Val::Px(4.0),
                            ..row(12.0)
                        })
                        .with_children(|key| {
                            for (art, name) in legend {
                                key.spawn(row(4.0)).with_children(|entry| {
                                    icon(entry, hud, art, 20.0);
                                    badge_label(entry, hud, name, 14.0, MUTED);
                                });
                            }
                        });
                });
                r.spawn(Node {
                    flex_grow: 1.0,
                    ..column(7.0)
                })
                .with_children(|c| {
                    label(c, hud, "Lager", 25.0, Face::Serif, SAND);
                    storage_meter(c, hud, island);
                    let goods: Vec<_> = Good::ALL
                        .into_iter()
                        .filter(|&good| {
                            good.present_in(level.region)
                                && (good != Good::Imports || level.has_trading())
                                && (good != Good::Masterwork || level.work_order().is_some())
                        })
                        .collect();
                    for group in goods.chunks(2) {
                        c.spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            ..row(8.0)
                        })
                        .with_children(|r| {
                            for &good in group {
                                r.spawn(row(3.0)).with_children(|entry| {
                                    stock(entry, hud, good, island.amount(good), level.region);
                                    label(
                                        entry,
                                        hud,
                                        good.name(level.region),
                                        14.0,
                                        Face::Body,
                                        MUTED,
                                    );
                                });
                            }
                        });
                    }
                    line(c, LINE);
                    twist_note(c, hud, level, 16.0);
                    label(
                        c,
                        hud,
                        "Tippe auf ein Symbol auf der Karte. Dann zeigt dir ein Pfeil den Weg.",
                        18.0,
                        Face::Body,
                        MUTED,
                    );
                    action(
                        c,
                        hud,
                        Command::Storage,
                        "Rohstoffe verwalten",
                        "storehouse",
                        "",
                        Style::Quiet,
                        false,
                    );
                    if a.waypoint.is_some() {
                        action(
                            c,
                            hud,
                            Command::ClearRoute,
                            "Markierung löschen",
                            "",
                            "",
                            Style::Quiet,
                            false,
                        );
                    }
                    back(c, hud, "Zur Insel");
                });
            });
        },
    );
}

fn storage_meter(p: &mut ChildSpawnerCommands, hud: &Hud, island: &Island) {
    let full = island.free_storage() == 0;
    p.spawn(row(7.0)).with_children(|r| {
        icon(r, hud, "storehouse", 24.0);
        label(
            r,
            hud,
            format!(
                "{} von {} Lagerplätzen belegt",
                island.raw_stock(),
                island.storage_capacity()
            ),
            18.0,
            Face::Bold,
            if full { WARN } else { SAND },
        );
    });
    let fraction = (f32::from(island.raw_stock()) / f32::from(island.storage_capacity())).min(1.0);
    p.spawn((
        Node {
            height: Val::Px(6.0),
            width: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(CARD),
    ))
    .with_children(|bar| {
        bar.spawn((
            Node {
                width: Val::Percent(fraction * 100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(if full { WARN } else { GOLD }),
        ));
    });
}

fn storage(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    panels::modal(
        root,
        hud,
        684.0,
        level.hall(),
        "Rohstofflager",
        "storehouse",
        |p| {
            storage_meter(p, hud, island);
            if let Some(lot) = a.supply_lot() {
                action(
                    p,
                    hud,
                    Command::TakeMaterial(lot),
                    "Baumaterial holen",
                    "hammer",
                    "",
                    Style::Primary,
                    false,
                );
            }
            if level.order(island.orders_delivered).is_some() {
                p.spawn(row(8.0)).with_children(|r| {
                    action(
                        r,
                        hud,
                        Command::Deliveries,
                        "Lieferaufträge",
                        "ferry",
                        "",
                        Style::Quiet,
                        false,
                    );
                    if a.delivery_action() == Some(Command::PackOrder) {
                        action(
                            r,
                            hud,
                            Command::PackOrder,
                            "Fracht packen",
                            "storehouse",
                            "",
                            Style::Primary,
                            false,
                        );
                    }
                });
            }
            label(
                p,
                hud,
                format!(
                    "{HALL_STORAGE} Plätze im Rathaus · {} in Speichern",
                    island.storage_capacity() - HALL_STORAGE
                ),
                17.0,
                Face::Body,
                MUTED,
            );
            if island.free_storage() == 0 {
                label(
                    p,
                    hud,
                    "Baue oder erweitere einen Speicher, oder sortiere Vorräte aus.",
                    18.0,
                    Face::Bold,
                    WARN,
                );
            }
            let outside = island.overflow_total();
            let near = a.close_enough(Target::Hall);
            if outside > 0 {
                p.spawn(row(8.0)).with_children(|r| {
                    panels::metric(
                        r,
                        hud,
                        "adventure_craft",
                        format!("{outside} vor dem Rathaus"),
                    );
                    if !near {
                        action(
                            r,
                            hud,
                            Command::SetRoute(Target::Hall),
                            "Weg zum Rathaus",
                            "chart",
                            "",
                            Style::Quiet,
                            false,
                        );
                    }
                });
            }
            for kind in Good::ALL.into_iter().filter(|&kind| {
                kind.uses_storage() && (kind != Good::Fish || level.region == Region::Nordic)
            }) {
                let count = island.amount(kind);
                let rest = island.overflow[kind as usize];
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(8.0)
                })
                .with_children(|r| {
                    r.spawn(row(7.0)).with_children(|line| {
                        stock(line, hud, kind, count, level.region);
                        label(line, hud, kind.name(level.region), 18.0, Face::Bold, SAND);
                        if rest > 0 {
                            badge_label(line, hud, format!("+{rest} davor"), 16.0, GOLD);
                        }
                    });
                    r.spawn(row(5.0)).with_children(|actions| {
                        if rest > 0 && near {
                            let space = island.free_storage();
                            let caption = if space == 0 {
                                "Einlagern".to_owned()
                            } else {
                                format!("{} einlagern", rest.min(space))
                            };
                            action(
                                actions,
                                hud,
                                Command::StoreOverflow(kind),
                                &caption,
                                "storehouse",
                                "",
                                Style::Quiet,
                                space == 0,
                            );
                        }
                        if count > 0 {
                            action(
                                actions,
                                hud,
                                Command::ClearStock(kind),
                                &format!("{} aussortieren", count.min(5)),
                                "",
                                "",
                                Style::Quiet,
                                false,
                            );
                        }
                    });
                });
            }
            back(p, hud, "Zur Insel");
        },
    );
}

pub(super) fn map_image(terrain: &Terrain) -> Image {
    use bevy::{
        asset::RenderAssetUsages,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };
    const SIZE: u32 = 286;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    let region = terrain.level.region;
    let (grass, rock, sand) = [
        ([111, 148, 102], [186, 169, 128], [220, 186, 126]),
        ([133, 154, 107], [188, 160, 119], [217, 177, 124]),
        ([105, 156, 114], [173, 160, 136], [220, 185, 140]),
        ([103, 142, 124], [167, 184, 179], [194, 181, 143]),
        ([154, 143, 96], [198, 150, 107], [226, 181, 123]),
    ][region as usize];
    let span = terrain.span();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = (Vec2::new(x as f32, y as f32) / (SIZE - 1) as f32 * 2.0 - Vec2::ONE) * span;
            let edge = terrain.shore(p);
            let h = terrain.height(p);
            let tint = if edge < -4.0 {
                [34, 99, 115]
            } else if edge < -1.6 {
                [59, 126, 129]
            } else if edge < 0.0 {
                [82, 151, 140]
            } else if edge < 2.8 {
                sand
            } else if let Some(district) = terrain.district(p) {
                district.district_color()
            } else if h > 2.4 {
                rock
            } else {
                grass
            };
            let stroke = if edge > 0.0 && h.rem_euclid(1.3) < 0.063 {
                -15.0
            } else {
                0.0
            };
            let dapple = (p.x * 0.19).sin() * (p.y * 0.15).cos() * 5.0;
            let slope = (terrain.height(p + Vec2::new(0.9, 0.8)) - h) * 26.0;
            pixels.extend(
                tint.map(|color| (color as f32 + stroke + dapple + slope).clamp(0.0, 255.0) as u8),
            );
            pixels.push(255);
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn pin_node(at: Vec2, terrain: &Terrain, size: f32) -> Node {
    pin_at(map_spot(at, terrain), size)
}

/// Where a point of the island lies on the 400 px map, in percent of its side.
fn map_spot(at: Vec2, terrain: &Terrain) -> Vec2 {
    Vec2::splat(50.0) + at / terrain.span() * 50.0
}

/// A map pin of `size` pixels centred on `spot`, see [`map_spot`].
fn pin_at(spot: Vec2, size: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(spot.x - size * 0.125),
        top: Val::Percent(spot.y - size * 0.125),
        width: Val::Px(size),
        height: Val::Px(size),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

/// Side of the island map in interface pixels for a screen of `height`.
fn map_side(height: f32) -> f32 {
    (height * 0.56).clamp(260.0, 400.0)
}

/// Smallest distance between two 30 px map pins along one axis, in percent of a map
/// with `side` pixels, plus a little air.
fn pin_gap(side: f32) -> f32 {
    32.0 / side * 100.0
}

/// Pushes map pins apart along the axis where they are already furthest apart, until
/// no two squares of side `gap` overlap. Each pin moves as little as possible.
fn spread_pins(spots: &mut [Vec2], gap: f32) {
    for _ in 0..60 {
        let mut moved = false;
        for i in 0..spots.len() {
            for j in i + 1..spots.len() {
                let delta = spots[j] - spots[i];
                if delta.x.abs() >= gap || delta.y.abs() >= gap {
                    continue;
                }
                moved = true;
                let (axis, along) = if delta.x.abs() >= delta.y.abs() {
                    (Vec2::X, delta.x)
                } else {
                    (Vec2::Y, delta.y)
                };
                let side = if along == 0.0 {
                    if j % 2 == 0 { 1.0 } else { -1.0 }
                } else {
                    along.signum()
                };
                let push = (gap - along.abs()) * 0.5 + 0.01;
                spots[i] -= axis * side * push;
                spots[j] += axis * side * push;
            }
        }
        for spot in spots.iter_mut() {
            *spot = spot.clamp(Vec2::splat(gap * 0.5), Vec2::splat(100.0 - gap * 0.5));
        }
        if !moved {
            break;
        }
    }
}

/// Somebody from the island thanks Nili for the goals reached so far.
fn thanks(root: &mut ChildSpawnerCommands, hud: &Hud, island: &Island, level: Level) {
    let patron = crate::patrons::helper(level.region, island.index + island.boons.len());
    panels::modal(
        root,
        hud,
        860.0,
        &format!("{} · {}", level.name, patron.trade),
        &format!("{} sagt danke", patron.name),
        "star",
        |p| {
            panels::speech(
                p,
                hud,
                patron.portrait,
                "Schau, was du hier schon alles geschafft hast! Nimm dir etwas, das dir hilft.",
                "Das Geschenk wirkt auf dieser Insel bis zum Schluss.",
            );
            panels::choices(
                p,
                hud,
                island.boon_offer().map(|boon| {
                    (
                        Action::Adventure(Command::Boon(boon)),
                        boon.icon(),
                        boon.name(),
                        boon.effect(level),
                    )
                }),
            );
        },
    );
}

fn mission(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    // Wide on desktop, so the goal list with its hints fits in two columns.
    let width = if hud.phone { 692.0 } else { 860.0 };
    panels::modal(root, hud, width, level.hall(), "Aufträge", "book", |p| {
        if a.boon_waiting() {
            action(
                p,
                hud,
                Command::Thanks,
                "Jemand möchte sich bedanken · Geschenk aussuchen",
                "star",
                "",
                Style::Primary,
                false,
            );
        }
        if level.order_count() > 0 || level.plan().is_some() {
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(6.0),
                ..row(7.0)
            })
            .with_children(|tabs| {
                for (group, name, art, visible) in [
                    (0, "Bauziele", "hammer", true),
                    (1, "Lieferungen", "storehouse", level.order_count() > 0),
                    (2, "Bauplan", "adventure_blueprint", level.plan().is_some()),
                    (
                        3,
                        "Handwerk",
                        Good::Masterwork.icon(level.region),
                        level.work_order().is_some(),
                    ),
                    (
                        4,
                        "Begegnungen",
                        "star",
                        island
                            .encounters
                            .visits
                            .iter()
                            .any(|visit| visit.status != EncounterStatus::Hidden),
                    ),
                    (5, "Handel", "sea_trade", level.has_trading()),
                ] {
                    if visible {
                        action(
                            tabs,
                            hud,
                            Command::Group(group),
                            name,
                            art,
                            "",
                            if a.group == group {
                                Style::Selected
                            } else {
                                Style::Quiet
                            },
                            false,
                        );
                    }
                }
            });
        }
        if a.group == 1 && level.order_count() > 0 {
            shipment_panel(p, hud, a, island, level);
        } else if a.group == 3 && level.work_order().is_some() {
            work_order_panel(p, hud, a, island, level);
        } else if a.group == 4 {
            encounter_panel(p, hud, a, island, level);
        } else if a.group == 5 && level.has_trading() {
            trade_panel(p, hud, a, island, level);
        } else if a.group == 2
            && let Some(plan) = level.plan()
        {
            label(
                p,
                hud,
                format!("Bauplan für {}", plan.name(level.region)),
                23.0,
                Face::Serif,
                SAND,
            );
            let (art, instruction, target, interaction) = match island.quest {
                Quest::Unheard => (
                    "shrine",
                    format!("Hol dir den Auftrag bei „{}“.", level.landmark),
                    Target::Shrine,
                    "Auftrag annehmen",
                ),
                Quest::Searching => (
                    "adventure_hill",
                    format!("Suche am Berg nach „{}“.", level.relic),
                    Target::Relic,
                    "Fundstück nehmen",
                ),
                Quest::Carrying => (
                    "adventure_blueprint",
                    format!("Bring das Fundstück zu „{}“.", level.landmark),
                    Target::Shrine,
                    "Fundstück abgeben",
                ),
                Quest::Offering => {
                    let (good, count) = level.offering().unwrap();
                    (
                        good.icon(level.region),
                        format!(
                            "Liefere {count} {} bei „{}“ ab.",
                            good.name(level.region),
                            level.landmark
                        ),
                        Target::Shrine,
                        "Waren abgeben",
                    )
                }
                Quest::Finished => (
                    "check",
                    "Der Bauplan liegt in deinem Baumenü.".to_owned(),
                    Target::Shrine,
                    "",
                ),
            };
            p.spawn(row(9.0)).with_children(|r| {
                icon(r, hud, art, 37.0);
                label(r, hud, instruction, 20.0, Face::Body, MUTED);
            });
            if island.quest != Quest::Finished {
                let offering = level.offering().filter(|_| island.quest == Quest::Offering);
                if let Some(goods) = offering {
                    costs_row(p, hud, level.region, island, &[goods]);
                }
                if a.close_enough(target) {
                    action(
                        p,
                        hud,
                        Command::Use(target),
                        interaction,
                        "adventure_blueprint",
                        "A",
                        Style::Primary,
                        offering.is_some_and(|goods| !island.ready(&[goods])),
                    );
                } else {
                    action(
                        p,
                        hud,
                        Command::SetRoute(target),
                        "Weg markieren",
                        "chart",
                        "",
                        Style::Primary,
                        false,
                    );
                }
            }
        } else {
            explained_objectives(p, hud, level, island);
            if let Some(load) = island.cargo {
                action(
                    p,
                    hud,
                    if a.close_enough(Target::Hall) {
                        Command::Use(Target::Hall)
                    } else {
                        Command::SetRoute(Target::Hall)
                    },
                    if a.close_enough(Target::Hall) {
                        "Fracht abladen"
                    } else {
                        "Weg zum Rathaus"
                    },
                    load.kind.icon(level.region),
                    "",
                    Style::Primary,
                    false,
                );
            }
        }
        back(p, hud, "Zur Insel");
    });
}

fn trade_panel(
    p: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    let at_hall = a.close_enough(Target::Hall);
    let at_pier = a.close_enough(Target::TradeHarbor);
    let market = &island.market;
    let imports = island
        .cargo
        .filter(|load| load.kind == Good::Imports)
        .map_or(0, |load| load.units);
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: Val::Px(6.0),
        ..row(14.0)
    })
    .with_children(|r| {
        panels::metric(
            r,
            hud,
            "sea_trade",
            format!("Handel mit {}", level.trading_neighbor()),
        );
        panels::metric(r, hud, "coin", format!("{} Handelsmarken", market.marks));
    });
    if market.crossing.is_some() {
        panels::metric(p, hud, "ferry", "Das Schiff ist unterwegs.");
    }
    if let Some(export) = market.packed {
        let offer = level.export(export).unwrap();
        panels::metric(
            p,
            hud,
            offer.good.icon(level.region),
            format!("{} {} gepackt", offer.units, offer.good.name(level.region)),
        );
        action(
            p,
            hud,
            if at_pier {
                Command::SellExport
            } else {
                Command::SetRoute(Target::TradeHarbor)
            },
            if at_pier {
                "Handelsfracht versenden"
            } else {
                "Weg zum Handelshafen"
            },
            "ferry",
            "",
            Style::Primary,
            at_pier && market.crossing.is_some(),
        );
        if at_hall {
            action(
                p,
                hud,
                Command::UnpackExport,
                "Wieder einlagern",
                "storehouse",
                "",
                Style::Quiet,
                false,
            );
        }
    } else {
        for option in Export::ALL {
            let offer = level.export(option).unwrap();
            let enough = island.amount(offer.good) >= offer.units;
            card(p, frame_node(Val::Percent(100.0), 5.0, 9.0), DEEP).with_children(|entry| {
                entry
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(4.0),
                        ..row(9.0)
                    })
                    .with_children(|r| {
                        icon(r, hud, offer.good.icon(level.region), 25.0);
                        label(
                            r,
                            hud,
                            offer.good.name(level.region),
                            17.0,
                            Face::Bold,
                            SAND,
                        );
                        label(
                            r,
                            hud,
                            format!("{}/{}", island.amount(offer.good), offer.units),
                            16.0,
                            Face::Bold,
                            if enough { GREEN } else { WARN },
                        );
                        panels::metric(r, hud, "coin", format!("+{}", offer.marks));
                        if at_hall {
                            action(
                                r,
                                hud,
                                Command::PackExport(option),
                                "Packen",
                                "storehouse",
                                "",
                                Style::Quiet,
                                island.has_cargo() || !enough,
                            );
                        }
                    });
            });
        }
    }
    line(p, LINE);
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: Val::Px(5.0),
        ..row(7.0)
    })
    .with_children(|r| {
        if market.blueprint {
            panels::metric(
                r,
                hud,
                "check",
                format!("{} im Baumenü", monument_name(level.region)),
            );
        } else {
            action(
                r,
                hud,
                Command::BuyPlan,
                &format!("{} · Plan für {PLAN_PRICE}", monument_name(level.region)),
                "adventure_blueprint",
                "",
                Style::Quiet,
                !at_pier || market.marks < PLAN_PRICE,
            );
        }
        action(
            r,
            hud,
            Command::BuyImports,
            &format!(
                "{} ×{IMPORT_UNITS} · {IMPORT_PRICE} Marken",
                Good::Imports.name(level.region)
            ),
            "coin",
            "",
            Style::Quiet,
            !at_pier
                || market.marks < IMPORT_PRICE
                || island.room_for(Good::Imports) < IMPORT_UNITS,
        );
    });
    label(p, hud, "Markt", 18.0, Face::Bold, SAND);
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: Val::Px(5.0),
        ..row(7.0)
    })
    .with_children(|r| {
        for (item, offer) in level.shop().into_iter().enumerate() {
            action(
                r,
                hud,
                Command::Buy(item),
                &format!(
                    "{} {} · {} Marken",
                    offer.units,
                    offer.good.name(level.region),
                    offer.marks
                ),
                offer.good.icon(level.region),
                "",
                Style::Quiet,
                !at_pier || market.marks < offer.marks || island.room_for(offer.good) < offer.units,
            );
        }
    });
    panels::metric(
        p,
        hud,
        Good::Imports.icon(level.region),
        if imports > 0 {
            format!(
                "{imports} bei Nili · {} im Lager",
                island.amount(Good::Imports)
            )
        } else {
            format!("{} im Lager", island.amount(Good::Imports))
        },
    );
    let to_hall = imports > 0 || !at_hall && !island.has_cargo();
    let cheapest = level
        .shop()
        .iter()
        .map(|offer| offer.marks)
        .fold(IMPORT_PRICE, u16::min);
    let to_store = !at_pier && market.packed.is_none() && market.marks >= cheapest;
    if to_hall || to_store {
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(5.0),
            ..row(8.0)
        })
        .with_children(|routes| {
            if to_hall {
                action(
                    routes,
                    hud,
                    Command::SetRoute(Target::Hall),
                    if imports > 0 {
                        "Zum Rathaus"
                    } else {
                        "Weg zum Packplatz"
                    },
                    "chart",
                    "",
                    Style::Quiet,
                    false,
                );
            }
            if to_store {
                action(
                    routes,
                    hud,
                    Command::SetRoute(Target::TradeHarbor),
                    "Weg zum Einkauf",
                    "sea_trade",
                    "",
                    Style::Quiet,
                    false,
                );
            }
        });
    }
}

fn encounter_panel(
    p: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    let visible: Vec<_> = (0..level.encounter_count())
        .filter(|&slot| island.encounters.visits[slot].status != EncounterStatus::Hidden)
        .collect();
    let selected = visible
        .iter()
        .copied()
        .find(|&slot| slot == usize::from(a.page))
        .or_else(|| {
            visible
                .iter()
                .copied()
                .find(|&slot| island.encounters.visits[slot].status != EncounterStatus::Finished)
        })
        .or_else(|| visible.first().copied());
    let Some(slot) = selected else {
        panels::metric(p, hud, "ferry", "In der Siedlung ist es gerade ruhig.");
        return;
    };
    if visible.len() > 1 {
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(5.0),
            ..row(6.0)
        })
        .with_children(|r| {
            for entry in visible {
                let spec = island.encounter(level, entry).unwrap();
                let done = island.encounters.visits[entry].status == EncounterStatus::Finished;
                action(
                    r,
                    hud,
                    Command::Page(entry as u8),
                    spec.title,
                    if done { "check" } else { spec.icon() },
                    "",
                    if slot == entry {
                        Style::Selected
                    } else {
                        Style::Quiet
                    },
                    false,
                );
            }
        });
    }
    let spec = island.encounter(level, slot).unwrap();
    let status = island.encounters.visits[slot].status;
    panels::metric(p, hud, spec.icon(), spec.author);
    label(p, hud, spec.title, 27.0, Face::Serif, SAND);
    if status == EncounterStatus::Finished {
        panels::metric(
            p,
            hud,
            "check",
            format!(
                "Erledigt · {} {}",
                spec.reward.1,
                spec.reward.0.name(level.region)
            ),
        );
        return;
    }
    label(p, hud, spec.request, 17.0, Face::Body, MUTED);
    if status == EncounterStatus::Seeking
        && let Some(cargo) = spec.cargo
    {
        costs_row(p, hud, level.region, island, &[cargo]);
    }
    if status == EncounterStatus::Seeking && spec.event == Event::Fire {
        let source = a
            .encounter_well(slot)
            .and_then(|lot| island.lots[lot])
            .map_or("Flache Bucht", |property| property.kind.name(level.region));
        panels::metric(p, hud, "water", source);
    }
    if let Some(target) = a.encounter_target(slot) {
        let nearby = a.close_enough(target);
        let blocked = matches!(target, Target::EncounterSource(_))
            && (!island.free_for(spec.event)
                || spec.cargo.is_some_and(|cargo| !island.ready(&[cargo])));
        action(
            p,
            hud,
            if nearby {
                Command::Use(target)
            } else {
                Command::SetRoute(target)
            },
            if nearby {
                spec.action(status)
            } else {
                "Weg anzeigen"
            },
            if nearby { spec.icon() } else { "chart" },
            "",
            Style::Primary,
            status == EncounterStatus::Working || nearby && blocked,
        );
    }
    if status == EncounterStatus::Carrying && a.close_enough(Target::Hall) {
        action(
            p,
            hud,
            Command::ReturnEncounter,
            "Fracht zurücklegen",
            "storehouse",
            "",
            Style::Quiet,
            false,
        );
    }
}

fn work_order_panel(
    p: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    let Some(order) = level.work_order() else {
        return;
    };
    let delivered = level.work_order_delivered(island.orders_delivered);
    let index = level.order_count() - 1;
    let packed = island.shipment == Some(index)
        || island
            .courier
            .as_ref()
            .is_some_and(|trip| trip.order == Some(index));
    let workshop = island
        .lots
        .iter()
        .enumerate()
        .filter_map(|(lot, property)| {
            let property = property.filter(|property| property.kind == order.workshop)?;
            Some((property.tier, lot))
        })
        .max();
    let tier = workshop.map_or(0, |(tier, _)| tier);
    let ware = island.amount(Good::Masterwork).min(order.units);
    label(p, hud, order.title, 23.0, Face::Serif, SAND);
    goal(
        p,
        hud,
        order.base.icon(level.region),
        &format!("{} herstellen", order.base.name(level.region)),
        delivered || island.base_crafted >= order.base_needed,
        format!("{}/{}", island.base_crafted, order.base_needed),
    );
    goal(
        p,
        hud,
        build_icon(order.workshop),
        &format!("{} ausbauen", order.workshop.name(level.region)),
        delivered || tier >= order.tier,
        format!("Stufe {tier}/{}", order.tier),
    );
    goal(
        p,
        hud,
        Good::Masterwork.icon(level.region),
        &format!("{} herstellen", Good::Masterwork.name(level.region)),
        delivered || packed || ware >= order.units,
        format!(
            "{}/{}",
            if packed || delivered {
                order.units
            } else {
                ware
            },
            order.units
        ),
    );
    goal(
        p,
        hud,
        "ferry",
        "Zum Außenposten liefern",
        delivered,
        String::new(),
    );
    if delivered {
        return;
    }
    if let Some((_, lot)) = workshop {
        let target = Target::Plot(lot);
        let nearby = a.close_enough(target);
        if !packed && ware < order.units {
            action(
                p,
                hud,
                if nearby {
                    Command::Inspect(target)
                } else {
                    Command::SetRoute(target)
                },
                if nearby {
                    "Werkstatt öffnen"
                } else {
                    "Weg zur Werkstatt"
                },
                build_icon(order.workshop),
                "",
                Style::Quiet,
                false,
            );
        }
    }
    action(
        p,
        hud,
        Command::Group(1),
        "Zur Lieferliste",
        "ferry",
        "",
        Style::Quiet,
        false,
    );
}

fn shipment_panel(
    p: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    let Some(order) = level.order(island.orders_delivered) else {
        panels::metric(p, hud, "check", "Alle Lieferungen sind angekommen.");
        return;
    };
    label(p, hud, order.title, 25.0, Face::Serif, SAND);
    p.spawn(row(7.0)).with_children(|r| {
        panels::metric(
            r,
            hud,
            "storehouse",
            format!("Rathaus → {}", level.outpost()),
        );
        label(
            r,
            hud,
            format!(
                "{} / {} geliefert",
                island.orders_delivered,
                level.order_count()
            ),
            16.0,
            Face::Bold,
            GOLD,
        );
    });
    if island.shipment.is_some() {
        panels::metric(p, hud, "check", "Fracht ist gepackt.");
        let at_post = a.close_enough(Target::Outpost);
        action(
            p,
            hud,
            if at_post {
                Command::Use(Target::Outpost)
            } else {
                Command::SetRoute(Target::Outpost)
            },
            if at_post {
                "Lieferung abgeben"
            } else {
                "Weg zum Posten"
            },
            "ferry",
            "",
            Style::Primary,
            false,
        );
        if a.close_enough(Target::Hall) {
            action(
                p,
                hud,
                Command::ReturnOrder,
                "Fracht wieder einlagern",
                "storehouse",
                "",
                Style::Quiet,
                false,
            );
        }
    } else if island
        .courier
        .as_ref()
        .is_some_and(|trip| trip.order.is_some())
    {
        panels::metric(
            p,
            hud,
            "adventure_labor",
            "Ein Bürger trägt die Fracht zum Außenposten.",
        );
    } else {
        costs_row(p, hud, level.region, island, &order.goods);
        let command = a.delivery_action();
        let caption = match command {
            Some(Command::Use(Target::Hall)) => "Rohstoffe abladen",
            Some(Command::SetRoute(Target::Hall)) => "Weg zum Rathaus",
            _ => "Fracht packen",
        };
        let ready = island.order_ready(level);
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(7.0),
            ..row(8.0)
        })
        .with_children(|r| {
            action(
                r,
                hud,
                command.unwrap_or(Command::PackOrder),
                caption,
                "storehouse",
                "",
                Style::Primary,
                command.is_none(),
            );
            action(
                r,
                hud,
                Command::SendCourier,
                "Bürger schicken",
                "adventure_labor",
                "",
                Style::Quiet,
                !ready || island.available_staff() == 0 || island.courier.is_some(),
            );
        });
        if island.courier.is_some() {
            label(
                p,
                hud,
                "Der Bürger kehrt gerade zurück.",
                17.0,
                Face::Body,
                MUTED,
            );
        } else if island.available_staff() == 0 && ready {
            label(
                p,
                hud,
                "Für den Transport brauchst du einen freien Bürger.",
                17.0,
                Face::Body,
                MUTED,
            );
        }
    }
}

fn finish(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    level: Level,
) {
    let cover = format!("adventure_cover_{}", level.region as usize);
    let next = a.next_island();
    panels::modal(
        root,
        hud,
        775.0,
        level.name,
        if a.practice() {
            "Einführung geschafft"
        } else {
            "Deine Siedlung steht!"
        },
        "check",
        |p| {
            picture(p, hud, &cover, Val::Percent(100.0), Val::Px(138.0));
            p.spawn(row(9.0)).with_children(|r| {
                label(r, hud, "Siedlungsbilanz", 23.0, Face::Bold, SAND);
                if !a.practice() {
                    panels::metric(r, hud, "star", "2 Sterne verdient");
                }
            });
            let buildings = island.lots.iter().flatten().count();
            let extra = if level.order_count() > 0 {
                (
                    "ferry",
                    "Lieferungen",
                    format!("{} / {}", island.orders_delivered, level.order_count()),
                )
            } else {
                (
                    "hammer",
                    "Bürger im Einsatz",
                    island.assigned_staff().to_string(),
                )
            };
            for metrics in [
                [
                    (
                        "house",
                        "Bebaute Bauplätze",
                        format!("{buildings} / {}", level.plots()),
                    ),
                    ("age_adult", "Einwohner", island.staff().to_string()),
                ],
                [
                    (
                        "storehouse",
                        "Rohstoffe im Lager",
                        format!("{} / {}", island.raw_stock(), island.storage_capacity()),
                    ),
                    extra,
                ],
            ] {
                p.spawn(row(8.0)).with_children(|r| {
                    for (art, title, value) in metrics {
                        let mut tile = frame_node(Val::Percent(50.0), 4.0, 9.0);
                        tile.flex_direction = FlexDirection::Row;
                        tile.align_items = AlignItems::Center;
                        tile.column_gap = Val::Px(9.0);
                        card(r, tile, CARD).with_children(|cell| {
                            icon(cell, hud, art, 34.0);
                            cell.spawn(column(1.0)).with_children(|words| {
                                label(words, hud, value, 23.0, Face::Bold, GOLD);
                                label(words, hud, title, 17.0, Face::Body, SAND);
                            });
                        });
                    }
                });
            }
            twist_note(p, hud, level, 17.0);
            if let Some(next) = next {
                let destination = if next.region != level.region {
                    format!("{} · {}", next.region.name(), next.name)
                } else {
                    next.name.to_owned()
                };
                action(
                    p,
                    hud,
                    Command::Next,
                    &format!("Nächste Insel · {destination}"),
                    "ferry",
                    "A",
                    Style::Primary,
                    false,
                );
            }
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(7.0),
                ..row(8.0)
            })
            .with_children(|r| {
                action(
                    r,
                    hud,
                    Command::Close,
                    if a.practice() {
                        "Weiter üben"
                    } else {
                        "Bei Siedlung bleiben"
                    },
                    "house",
                    if next.is_some() { "B" } else { "A" },
                    if next.is_some() {
                        Style::Quiet
                    } else {
                        Style::Primary
                    },
                    false,
                );
                action(
                    r,
                    hud,
                    Command::Atlas,
                    "Inselkarte",
                    "chart",
                    "",
                    Style::Quiet,
                    false,
                );
                button(
                    r,
                    hud,
                    Action::Wardrobe,
                    "Garderobe",
                    "nili",
                    "",
                    Style::Quiet,
                    false,
                );
            });
        },
    );
}

struct Goal {
    objective: Objective,
    art: &'static str,
    title: String,
    done: bool,
    count: String,
}

/// The island's goal rows, open goals first.
fn goal_rows(level: Level, island: &Island) -> (Vec<Goal>, Vec<Goal>) {
    let (open, finished): (Vec<_>, Vec<_>) = level
        .objectives()
        .into_iter()
        .map(|objective| {
            let progress = island.progress_of(level, objective);
            Goal {
                objective,
                art: match objective {
                    Objective::Build(goal) => build_icon(goal.kind),
                    _ => objective.icon(level, island),
                },
                title: objective.title(level),
                done: progress.done(),
                count: progress.figure(),
            }
        })
        .partition(|goal| !goal.done);
    (open, finished)
}

fn objectives(p: &mut ChildSpawnerCommands, hud: &Hud, level: Level, island: &Island) {
    // What is still open comes first; finished goals fold into one line.
    let (open, finished) = goal_rows(level, island);
    for item in &open {
        goal(p, hud, item.art, &item.title, false, item.count.clone());
    }
    finished_goals(p, hud, &open, &finished);
}

fn finished_goals(p: &mut ChildSpawnerCommands, hud: &Hud, open: &[Goal], finished: &[Goal]) {
    if open.is_empty() || finished.len() < 2 {
        for item in finished {
            goal(p, hud, item.art, &item.title, true, item.count.clone());
        }
    } else {
        goal(
            p,
            hud,
            "check",
            &format!("{} Ziele erledigt", finished.len()),
            true,
            String::new(),
        );
    }
}

/// The goal list of the goals dialog: each open goal with one line on how it works.
fn explained_objectives(p: &mut ChildSpawnerCommands, hud: &Hud, level: Level, island: &Island) {
    let (open, finished) = goal_rows(level, island);
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::FlexStart,
        row_gap: Val::Px(6.0),
        column_gap: Val::Px(12.0),
        width: Val::Percent(100.0),
        ..default()
    })
    .with_children(|grid| {
        for item in &open {
            grid.spawn(Node {
                width: Val::Percent(if hud.phone { 100.0 } else { 48.5 }),
                align_items: AlignItems::FlexStart,
                ..row(8.0)
            })
            .with_children(|cell| {
                icon(cell, hud, item.art, 27.0);
                cell.spawn(Node {
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    min_width: Val::Px(0.0),
                    ..column(1.0)
                })
                .with_children(|words| {
                    words.spawn(row(6.0)).with_children(|head| {
                        head.spawn(Node {
                            flex_grow: 1.0,
                            flex_shrink: 1.0,
                            min_width: Val::Px(0.0),
                            ..default()
                        })
                        .with_children(|title| {
                            label(title, hud, &item.title, 16.0, Face::Bold, SAND)
                        });
                        if !item.count.is_empty() {
                            label(head, hud, item.count.clone(), 16.0, Face::Bold, GOLD);
                        }
                    });
                    label(
                        words,
                        hud,
                        item.objective.hint(level, island),
                        14.0,
                        Face::Body,
                        MUTED,
                    );
                });
            });
        }
    });
    finished_goals(p, hud, &open, &finished);
}

fn goal(
    p: &mut ChildSpawnerCommands,
    hud: &Hud,
    art: &str,
    title: &str,
    done: bool,
    count: String,
) {
    p.spawn(row(7.0)).with_children(|r| {
        icon(r, hud, if done { "check" } else { art }, 25.0);
        r.spawn(Node {
            flex_grow: 1.0,
            ..default()
        })
        .with_children(|c| {
            label(
                c,
                hud,
                title,
                16.0,
                Face::Bold,
                if done { GREEN } else { SAND },
            )
        });
        if !count.is_empty() {
            label(
                r,
                hud,
                count,
                16.0,
                Face::Bold,
                if done { GREEN } else { GOLD },
            );
        }
    });
}

/// The island's richer goals for its brief, each with how it works.
fn special_goals(p: &mut ChildSpawnerCommands, hud: &Hud, level: Level, island: &Island) {
    let challenges = level.challenges();
    if challenges.is_empty() {
        return;
    }
    label(p, hud, "Besondere Ziele", 17.0, Face::Bold, GOLD);
    for challenge in challenges {
        let objective = Objective::Challenge(challenge);
        p.spawn(row(9.0)).with_children(|r| {
            icon(r, hud, objective.icon(level, island), 30.0);
            r.spawn(Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: Val::Px(0.0),
                ..column(0.0)
            })
            .with_children(|c| {
                let title = match island.progress_of(level, objective).figure() {
                    figure if figure.is_empty() => objective.title(level),
                    figure => format!("{} · {figure}", objective.title(level)),
                };
                label(c, hud, title, 17.0, Face::Bold, SAND);
                label(
                    c,
                    hud,
                    objective.hint(level, island),
                    15.0,
                    Face::Body,
                    MUTED,
                );
            });
        });
    }
}

/// The node of the hint card under the status, if there is a hint or a route.
fn guidance(hud: &Hud, a: &Adventure) -> Option<Node> {
    if let Some((_, walkthrough)) = a.guide() {
        Some(frame_node(
            Val::Px(if hud.phone { 352.0 } else { 484.0 }),
            if walkthrough { 5.0 } else { 3.0 },
            if walkthrough { 10.0 } else { 8.0 },
        ))
    } else {
        a.waypoint.map(|_| frame_node(Val::Auto, 0.0, 8.0))
    }
}

/// The next step with its route button, or the route alone while one is shown.
fn guidance_card(
    root: &mut ChildSpawnerCommands,
    hud: &Hud,
    a: &Adventure,
    island: &Island,
    tip: Node,
) {
    if let Some((guide, walkthrough)) = a.guide() {
        card(root, tip, INK).with_children(|c| {
            c.spawn(row(if walkthrough { 9.0 } else { 7.0 }))
                .with_children(|r| {
                    icon(r, hud, guide.icon, if walkthrough { 38.0 } else { 26.0 });
                    r.spawn(Node {
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        min_width: Val::Px(0.0),
                        ..column(1.0)
                    })
                    .with_children(|c| {
                        label(
                            c,
                            hud,
                            guide.text.clone(),
                            if walkthrough { 18.0 } else { 16.0 },
                            Face::Bold,
                            SAND,
                        );
                        if walkthrough
                            && !hud.phone
                            && island.lots.iter().all(Option::is_none)
                            && island.amount(Good::Wood) == 0
                        {
                            label(
                                c,
                                hud,
                                if hud.device == Device::Keys {
                                    "Laufen mit WASD oder Pfeiltasten"
                                } else {
                                    "Laufen mit dem Stick oder durch Ziehen"
                                },
                                15.0,
                                Face::Body,
                                MUTED,
                            );
                        }
                    });
                    if !walkthrough
                        && a.waypoint.is_none()
                        && let Some(target) = guide.target
                        && !a.close_enough(target)
                    {
                        action(
                            r,
                            hud,
                            Command::SetRoute(target),
                            "Weg",
                            "adventure_hill",
                            "View",
                            Style::Quiet,
                            false,
                        );
                    }
                });
            if let Some(waypoint) = a.waypoint {
                route_status(c, hud, a, waypoint);
            } else if walkthrough
                && let Some(target) = guide.target
                && !a.close_enough(target)
            {
                action(
                    c,
                    hud,
                    Command::SetRoute(target),
                    "Weg anzeigen",
                    "adventure_hill",
                    "View",
                    Style::Quiet,
                    false,
                );
            }
        });
    } else if let Some(target) = a.waypoint {
        card(root, tip, INK).with_children(|c| {
            route_status(c, hud, a, target);
        });
    }
}

/// The island's twist as one short line with its name.
fn twist_note(p: &mut ChildSpawnerCommands, hud: &Hud, level: Level, size: f32) {
    let Some(twist) = level.twist() else {
        return;
    };
    p.spawn(row(8.0)).with_children(|r| {
        icon(r, hud, twist.icon(), size + 9.0);
        r.spawn(Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            min_width: Val::Px(0.0),
            ..column(0.0)
        })
        .with_children(|c| {
            label(c, hud, twist.name(), size, Face::Bold, GOLD);
            label(
                c,
                hud,
                twist.line(level.region),
                size - 1.0,
                Face::Body,
                SAND,
            );
        });
    });
}

/// The goods the island needs now, each with its amount and name. A goal amount
/// shows as "3/10".
pub(super) fn stock_row(p: &mut ChildSpawnerCommands, hud: &Hud, island: &Island, level: Level) {
    // Many goods wrap into a second line instead of widening the card.
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: Val::Px(2.0),
        ..row(5.0)
    })
    .with_children(|r| {
        let (reserve, count) = level.reserve();
        for good in island.watched_goods(level) {
            let n = island.amount(good);
            let (figure, color) = if good == reserve && n < count {
                (format!("{n}/{count}"), GOLD)
            } else {
                (n.to_string(), SAND)
            };
            stock_chip(r, hud, good, figure, color, level.region);
        }
    });
}

/// One figure of the status bar's stock row. It pops and glows when its amount grows,
/// see [`StockPulse`].
fn stock_chip(
    p: &mut ChildSpawnerCommands,
    hud: &Hud,
    good: Good,
    figure: String,
    rest: Color,
    region: Region,
) {
    p.spawn((
        StockChip(good),
        Node {
            padding: UiRect::axes(Val::Px(3.0), Val::Px(1.0)),
            ..row(3.0)
        },
        BackgroundColor(Color::NONE),
        BorderRadius::all(Val::Px(8.0)),
        FocusPolicy::Pass,
    ))
    .with_children(|r| {
        icon(r, hud, good.icon(region), 25.0);
        r.spawn((
            StockFigure { good, rest },
            Text::new(figure),
            TextFont {
                font: hud.fonts[Face::Bold as usize].clone(),
                font_size: 19.0,
                ..default()
            },
            TextColor(rest),
            FocusPolicy::Pass,
        ));
        // The good's name beside its figure, so no symbol has to be guessed.
        badge_label(r, hud, good.name(region), 14.0, MUTED);
    });
}

fn stock(p: &mut ChildSpawnerCommands, hud: &Hud, good: Good, n: u16, region: Region) {
    p.spawn(row(3.0)).with_children(|r| {
        icon(r, hud, good.icon(region), 25.0);
        label(r, hud, n.to_string(), 19.0, Face::Bold, SAND);
    });
}

fn costs_row(
    p: &mut ChildSpawnerCommands,
    hud: &Hud,
    region: Region,
    island: &Island,
    costs: &[(Good, u16)],
) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        ..row(8.0)
    })
    .with_children(|row| {
        for &(good, needed) in costs {
            row.spawn(self::row(3.0)).with_children(|cell| {
                let enough = island.amount(good) >= needed;
                icon(cell, hud, good.icon(region), 23.0);
                badge_label(
                    cell,
                    hud,
                    if enough {
                        needed.to_string()
                    } else {
                        format!("{}/{needed}", island.amount(good))
                    },
                    17.0,
                    if enough { SAND } else { WARN },
                );
                // Named, so a child never has to guess which good a symbol is.
                badge_label(cell, hud, good.name(region), 14.0, MUTED);
            });
        }
    });
}

/// How many citizens wait for a task, in words: "3 von 4 Bürgern frei".
fn free_staff(island: &Island) -> String {
    match (island.available_staff(), island.staff()) {
        (_, 0) => "Noch keine Bürger".to_owned(),
        (free, 1) => format!("{free} von 1 Bürger frei"),
        (free, staff) => format!("{free} von {staff} Bürgern frei"),
    }
}

fn team(p: &mut ChildSpawnerCommands, hud: &Hud, island: &Island, task: Task) {
    p.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: Val::Px(6.0),
        ..row(10.0)
    })
    .with_children(|r| {
        panels::metric(r, hud, "adventure_labor", free_staff(island));
        r.spawn(row(7.0)).with_children(|here| {
            label(here, hud, "Hier helfen:", 16.0, Face::Body, MUTED);
            assignment(here, hud, island, task);
        });
    });
}

fn assignment(p: &mut ChildSpawnerCommands, hud: &Hud, island: &Island, task: Task) {
    let assigned = island.assignment(task);
    action(
        p,
        hud,
        Command::Assign(task, false),
        "−",
        "",
        "",
        Style::Quiet,
        assigned == 0,
    );
    badge_label(
        p,
        hud,
        format!("{assigned} Bürger"),
        18.0,
        if assigned == 0 { MUTED } else { SAND },
    );
    action(
        p,
        hud,
        Command::Assign(task, true),
        "+",
        "",
        "",
        Style::Quiet,
        assigned >= 3 || island.available_staff() == 0,
    );
}

fn paging(p: &mut ChildSpawnerCommands, hud: &Hud, page: u8, total: usize, page_size: usize) {
    if total <= page_size {
        return;
    }
    action(
        p,
        hud,
        Command::Page(page.saturating_sub(1)),
        "‹",
        "",
        "",
        Style::Quiet,
        page == 0,
    );
    label(
        p,
        hud,
        format!("{} / {}", page + 1, total.div_ceil(page_size)),
        17.0,
        Face::Bold,
        MUTED,
    );
    action(
        p,
        hud,
        Command::Page(page + 1),
        "›",
        "",
        "",
        Style::Quiet,
        (usize::from(page) + 1) * page_size >= total,
    );
}

fn build_icon(kind: Build) -> &'static str {
    match kind {
        Build::Harbor(kind) => kind_icon(kind),
        Build::Sawmill => "adventure_sawmill",
        Build::Brickyard => "adventure_brickyard",
        Build::Forge => "adventure_forge",
        Build::Monument => "adventure_blueprint",
    }
}

fn target_icon(target: Target, a: &Adventure) -> &'static str {
    let terrain = a.terrain.as_ref().unwrap();
    match target {
        Target::Deposit(id) => terrain.deposits[id].kind.icon(terrain.level.region),
        Target::Dropped(_) => "adventure_craft",
        Target::TradeHarbor => "sea_trade",
        Target::Encounter(slot) => a.encounter_spec(slot).map_or("star", |spec| spec.icon()),
        Target::EncounterSource(slot) => {
            a.encounter_spec(slot)
                .map_or("star", |spec| match spec.event {
                    Event::Fire => "water",
                    Event::Relic => "adventure_blueprint",
                    _ => "storehouse",
                })
        }
        Target::Plot(id) if a.active().unwrap().site(id).is_some() => "hammer",
        Target::Plot(id) if terrain.level.coastal(id) => "fishery",
        Target::Plot(id) => {
            a.active().unwrap().lots[id].map_or("hammer", |property| build_icon(property.kind))
        }
        Target::Hall => "book",
        Target::Shrine => "shrine",
        Target::Relic => "adventure_blueprint",
        Target::Outpost => "storehouse",
        Target::Dig(_) => "play_dig",
        Target::Reef(_) => "pearl",
        Target::Sign(_) | Target::Islet => "gate",
        Target::Plate(symbol) => SYMBOL_ART[symbol],
    }
}

fn target_name(target: Target, a: &Adventure) -> &'static str {
    let terrain = a.terrain.as_ref().unwrap();
    match target {
        Target::TradeHarbor => "Handelshafen",
        Target::Dig(_) => "Vergrabener Schatz",
        Target::Reef(_) => "Perlenriff",
        Target::Sign(_) => "Zeichenstein",
        Target::Islet => "Altes Tor",
        Target::Plate(symbol) => SYMBOLS[symbol],
        Target::Deposit(id) if terrain.deposits[id].rich() => "Erzader",
        Target::Deposit(id) => terrain.deposits[id].kind.name(terrain.level.region),
        Target::Dropped(id) => a
            .active()
            .and_then(|island| island.dropped_load(id))
            .map_or("Abgelegte Fracht", |pile| {
                pile.cargo.kind.name(terrain.level.region)
            }),
        Target::Encounter(slot) => a
            .encounter_spec(slot)
            .map_or("Begegnung", |spec| spec.title),
        Target::EncounterSource(slot) => {
            a.encounter_spec(slot)
                .map_or("Auftragsziel", |spec| match spec.event {
                    Event::Fire => {
                        if a.encounter_well(slot).is_some() {
                            "Wasserstelle"
                        } else {
                            "Bucht"
                        }
                    }
                    Event::Relic => "Fundstück",
                    Event::Stray => "Weggelaufenes Tier",
                    _ => "Auftragsfracht",
                })
        }
        Target::Plot(id) if a.active().unwrap().site(id).is_some() => a
            .active()
            .unwrap()
            .site(id)
            .unwrap()
            .property
            .kind
            .name(terrain.level.region),
        Target::Plot(id) => a.active().unwrap().lots[id].map_or(
            if terrain.level.coastal(id) {
                "Küstenbauplatz"
            } else {
                "Freier Bauplatz"
            },
            |property| property.kind.name(terrain.level.region),
        ),
        Target::Hall => "Rathaus",
        Target::Shrine => terrain.level.landmark,
        Target::Relic => terrain.level.relic,
        Target::Outpost => terrain.level.outpost(),
    }
}

#[allow(clippy::too_many_arguments)]
fn action(
    p: &mut ChildSpawnerCommands,
    hud: &Hud,
    cmd: Command,
    title: &str,
    art: &str,
    hotkey: &str,
    style: Style,
    disabled: bool,
) {
    button(
        p,
        hud,
        Action::Adventure(cmd),
        title,
        art,
        hotkey,
        style,
        disabled,
    );
}

fn back(p: &mut ChildSpawnerCommands, hud: &Hud, title: &str) {
    action(p, hud, Command::Close, title, "", "B", Style::Quiet, false);
}

#[derive(Component)]
pub(crate) struct WorldTip(Target);
#[derive(Component)]
pub(crate) struct RoutePointer;
#[derive(Component)]
pub(crate) struct PlayerPin;
#[derive(Component)]
pub(crate) struct RouteArrow;
#[derive(Component)]
pub(crate) struct RouteDistance;

#[derive(Component)]
pub(crate) struct ScentCard;
#[derive(Component)]
pub(crate) struct ScentWord;
#[derive(Component)]
pub(crate) struct ScentBar;

/// Shows how close the next buried treasure is, only while one is in reach of the nose.
pub(crate) fn animate_scent(
    a: Res<Adventure>,
    mut cards: Query<&mut Visibility, With<ScentCard>>,
    mut words: Query<(&mut Text, &mut TextColor), With<ScentWord>>,
    mut bars: Query<(&mut Node, &mut BackgroundColor), With<ScentBar>>,
) {
    let scent = a.scent();
    for mut shown in &mut cards {
        shown.set_if_neq(if scent.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let Some(scent) = scent else { return };
    let heat = Color::srgb(0.42, 0.70, 0.88).mix(&Color::srgb(0.98, 0.46, 0.28), scent);
    for (mut text, mut color) in &mut words {
        let word = match scent {
            s if s > 0.985 => "Hier! Grab!",
            s if s > 0.80 => "Heiß! Ganz nah",
            s if s > 0.50 => "Warm, weiter so",
            s if s > 0.25 => "Nili wittert einen Schatz",
            _ => "Nili wittert etwas",
        };
        if text.0 != word {
            word.clone_into(&mut text.0);
        }
        color.0 = heat;
    }
    for (mut node, mut color) in &mut bars {
        node.width = Val::Percent(scent * 100.0);
        color.0 = heat;
    }
}

#[derive(Component)]
pub(crate) enum DiveBar {
    Air,
    Need,
}

/// Air, the way up and what Nili has found so far.
fn dive_card(corner: &mut ChildSpawnerCommands, hud: &Hud, dive: &Dive) {
    card(corner, frame_node(Val::Px(350.0), 7.0, 10.0), INK).with_children(|chip| {
        chip.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            ..row(8.0)
        })
        .with_children(|line| {
            let words = if dive.rising.is_some() {
                "Auf dem Weg nach oben"
            } else {
                "Nili taucht"
            };
            panels::metric(line, hud, "water", words);
            action(
                line,
                hud,
                Command::Surface,
                "Auftauchen",
                "",
                "A",
                Style::Primary,
                dive.rising.is_some(),
            );
        });
        chip.spawn((
            Node {
                height: Val::Px(16.0),
                width: Val::Percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(CARD),
            BorderRadius::all(Val::Px(5.0)),
        ))
        .with_children(|bar| {
            for (part, width, color) in [
                (DiveBar::Air, dive.air(), Color::srgb(0.45, 0.80, 0.94)),
                // As much air as the way up takes. Below that it gets tight.
                (DiveBar::Need, dive.need(), WARN.with_alpha(0.85)),
            ] {
                bar.spawn((
                    part,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(width * 100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(color),
                ));
            }
        });
        chip.spawn(row(5.0)).with_children(|line| {
            if dive.bag.is_empty() {
                label(
                    line,
                    hud,
                    "Auftauchen, bevor Blau das Rot erreicht!",
                    15.0,
                    Face::Body,
                    MUTED,
                );
            }
            for catch in &dive.bag {
                icon(line, hud, catch.icon(), 26.0);
            }
        });
    });
}

/// The bars run on between two redraws of the card.
pub(crate) fn animate_dive(a: Res<Adventure>, mut bars: Query<(&DiveBar, &mut Node)>) {
    let Some(dive) = &a.dive else { return };
    for (bar, mut node) in &mut bars {
        node.width = Val::Percent(match bar {
            DiveBar::Air => dive.air() * 100.0,
            DiveBar::Need => dive.need() * 100.0,
        });
    }
}

/// The order of the plates as far as Nili has read it on the stones.
fn tune_card(
    corner: &mut ChildSpawnerCommands,
    hud: &Hud,
    terrain: &Terrain,
    island: &Island,
    played: &[usize],
) {
    card(corner, frame_node(Val::Auto, 5.0, 10.0), INK).with_children(|chip| {
        label(
            chip,
            hud,
            "Reihenfolge der Platten",
            15.0,
            Face::Body,
            MUTED,
        );
        chip.spawn(row(7.0)).with_children(|line| {
            for (step, symbol) in island.known_tune(terrain).into_iter().enumerate() {
                let done = played.get(step).copied();
                line.spawn((
                    Node {
                        width: Val::Px(50.0),
                        height: Val::Px(50.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(if done.is_some() { JADE } else { CARD }),
                    BorderRadius::all(Val::Px(10.0)),
                ))
                .with_children(|slot| match done.or(symbol) {
                    Some(symbol) => icon(slot, hud, SYMBOL_ART[symbol], 40.0),
                    None => label(slot, hud, "?", 24.0, Face::Bold, MUTED),
                });
            }
        });
    });
}

/// Why nothing more fits into Nili's arms.
fn full_hands(island: &Island) -> &'static str {
    if island.cargo.is_some() {
        "Nili trägt schon voll · erst abladen"
    } else {
        "Nili hat die Hände voll"
    }
}

#[derive(Component)]
pub(crate) struct HarvestProgress;

/// A chip of the stock row, keyed to its good so a rebuilt HUD keeps the pulse.
#[derive(Component)]
pub(crate) struct StockChip(Good);

#[derive(Component)]
pub(crate) struct StockFigure {
    good: Good,
    rest: Color,
}

/// How long a stock chip pops and glows after its amount grew.
const PULSE_SECONDS: f32 = 0.4;
const PULSE_RISE: f32 = 0.07;
const PULSE_GROWTH: f32 = 0.25;
const GLOW: Color = Color::srgb(1.0, 0.84, 0.36);

/// The amounts seen last frame and when each good last grew. It lives outside the
/// HUD, which is rebuilt often, so a rebuild never restarts or cuts a pulse.
#[derive(Default)]
pub(crate) struct StockPulse {
    island: Option<(usize, bool)>,
    amounts: [u16; Good::ALL.len()],
    grew: [f32; Good::ALL.len()],
}

impl StockPulse {
    fn track(&mut self, key: (usize, bool), island: &Island, now: f32) {
        if self.island != Some(key) {
            *self = Self {
                island: Some(key),
                amounts: island.stores,
                grew: [f32::NEG_INFINITY; Good::ALL.len()],
            };
            return;
        }
        for (slot, &amount) in island.stores.iter().enumerate() {
            if amount > self.amounts[slot] {
                self.grew[slot] = now;
            }
        }
        self.amounts = island.stores;
    }

    /// 0 at rest, 1 at the top of the pop: a quick rise, then a smooth settle.
    fn strength(&self, good: Good, now: f32) -> f32 {
        let t = now - self.grew[good as usize];
        if !(0.0..PULSE_SECONDS).contains(&t) {
            return 0.0;
        }
        if t < PULSE_RISE {
            let rise = t / PULSE_RISE;
            return 1.0 - (1.0 - rise) * (1.0 - rise);
        }
        let fall = 1.0 - (t - PULSE_RISE) / (PULSE_SECONDS - PULSE_RISE);
        fall * fall * (3.0 - 2.0 * fall)
    }
}

fn blend(from: Color, to: Color, k: f32) -> Color {
    let (a, b) = (from.to_srgba(), to.to_srgba());
    Color::srgba(
        a.red + (b.red - a.red) * k,
        a.green + (b.green - a.green) * k,
        a.blue + (b.blue - a.blue) * k,
        a.alpha + (b.alpha - a.alpha) * k,
    )
}

#[derive(Component)]
pub(crate) enum WorkProgress {
    Construction(usize),
    Production(usize),
    /// The pointer of the hammer's beat.
    Hammer,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn project(
    a: Res<Adventure>,
    game: Res<Game>,
    ui_scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<StreetCamera>>,
    mut tips: Query<(&WorldTip, &ComputedNode, &mut Node, &mut Visibility)>,
    mut pointers: Query<(&mut Node, &mut Visibility), (With<RoutePointer>, Without<WorldTip>)>,
    mut player: Query<
        (&mut Node, &mut Visibility),
        (With<PlayerPin>, Without<WorldTip>, Without<RoutePointer>),
    >,
    mut arrow: Query<&mut Text, With<RouteArrow>>,
    mut distance: Query<&mut Text, (With<RouteDistance>, Without<RouteArrow>)>,
    mut progress: Query<
        &mut Node,
        (
            With<HarvestProgress>,
            Without<WorldTip>,
            Without<RoutePointer>,
            Without<PlayerPin>,
        ),
    >,
    mut batches: Query<
        (&WorkProgress, &mut Node),
        (
            Without<HarvestProgress>,
            Without<WorldTip>,
            Without<RoutePointer>,
            Without<PlayerPin>,
        ),
    >,
    real: Res<Time<Real>>,
    mut pulse: Local<StockPulse>,
    mut stock_row: (
        Query<(&StockChip, &mut Transform, &mut BackgroundColor)>,
        Query<(&StockFigure, &mut TextColor)>,
    ),
) {
    if let Some(island) = a.active() {
        let now = real.elapsed_secs();
        pulse.track((island.index, a.practice()), island, now);
        let (chips, figures) = &mut stock_row;
        for (chip, mut transform, mut fill) in chips.iter_mut() {
            let k = pulse.strength(chip.0, now);
            let scale = Vec3::splat(1.0 + PULSE_GROWTH * k);
            if transform.scale != scale {
                transform.scale = scale;
            }
            let glow = GOLD.with_alpha(0.3 * k);
            if fill.0 != glow {
                fill.0 = glow;
            }
        }
        for (figure, mut color) in figures.iter_mut() {
            let shown = blend(figure.rest, GLOW, pulse.strength(figure.good, now));
            if color.0 != shown {
                color.0 = shown;
            }
        }
    }
    if let Some(harvest) = a.harvesting
        && let Ok(mut bar) = progress.single_mut()
    {
        bar.width = Val::Percent((1.0 - harvest.left / harvest.duration) * 100.0);
    }
    if let Some(island) = a.active() {
        for (source, mut bar) in &mut batches {
            let progress = match *source {
                WorkProgress::Hammer => {
                    bar.left = Val::Percent(a.beat() * 98.0);
                    continue;
                }
                WorkProgress::Construction(lot) => island.site(lot).map(BuildingSite::progress),
                WorkProgress::Production(lot) => island.batch(lot).map(|batch| batch.progress()),
            };
            if let Some(progress) = progress {
                bar.width = Val::Percent(progress * 100.0);
            }
        }
    }
    if tips.is_empty() && pointers.is_empty() && player.is_empty() {
        return;
    }
    let Some((terrain, island)) = a.terrain.as_ref().zip(a.active()) else {
        return;
    };
    let (camera, transform) = *camera;
    let viewport = floating::SafeViewport::new(&window, ui_scale.0);
    let size = viewport.size;
    let project = |target, height| {
        let position = crate::world::adventure_position(terrain, a.target_position(target)?);
        camera
            .world_to_viewport(transform, position + Vec3::Y * height)
            .ok()
            .map(|point| viewport.point(point))
    };
    let mut labels = Vec::new();
    for (tip, computed, mut node, mut vis) in &mut tips {
        let height = match tip.0 {
            Target::Plot(lot) if island.lots[lot].is_some() => 2.6,
            Target::Plot(_) => 1.1,
            Target::Dropped(_) => 0.65,
            _ => 2.1,
        };
        let limits = Rect {
            min: Vec2::new(8.0, 56.0),
            max: size - Vec2::new(8.0, 76.0),
        };
        let extent = computed.size() * computed.inverse_scale_factor();
        if let Some(rect) = project(tip.0, height)
            .filter(|&point| point.cmpge(Vec2::ZERO).all() && point.cmple(size).all())
            .and_then(|point| floating::above(limits, point, extent, 3.0))
        {
            labels.push(rect);
            floating::place_box(&mut node, rect);
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    if let Ok((mut node, mut visible)) = player.single_mut() {
        let here = Vec2::from_array(island.position);
        let toward_camera = Vec2::new(0.18, 1.32).normalize();
        let obscured = terrain
            .plots
            .iter()
            .zip(&island.lots)
            .filter(|(_, property)| property.is_some())
            .map(|(&plot, _)| plot - here)
            .chain(std::iter::once(-here))
            .any(|delta| {
                (0.75..3.0).contains(&delta.dot(toward_camera))
                    && delta.perp_dot(toward_camera).abs() < 1.26
            });
        let point = crate::world::adventure_position(terrain, here) + Vec3::Y * 2.17;
        if obscured && let Ok(pixel) = camera.world_to_viewport(transform, point) {
            let pos = viewport.point(pixel) - Vec2::new(15.0, 22.0);
            let pin = Rect::from_corners(pos, pos + Vec2::splat(30.0));
            // The marker stands on top of a label instead of covering its words.
            let top = labels
                .iter()
                .filter(|label| !label.intersect(pin).is_empty())
                .map(|label| label.min.y - 32.0)
                .fold(pos.y, f32::min);
            node.left = Val::Px(pos.x);
            node.top = Val::Px(top);
            *visible = Visibility::Inherited;
        } else {
            *visible = Visibility::Hidden;
        }
    }
    if let Some(target) = a.waypoint.or_else(|| a.tutorial().map(|t| t.2))
        && !a.close_enough(target)
        && let Some(point) = project(target, 0.8)
    {
        let min = Vec2::new(55.0, if game.phone { 184.0 } else { 284.0 });
        let max = Vec2::new(
            (size.x
                - if game.phone && !game.quick_menu {
                    84.0
                } else {
                    321.0
                })
            .max(min.x + 5.0),
            (size.y - 136.0).max(min.y + 5.0),
        );
        let edge = point.clamp(min, max);
        let offscreen = point.distance(edge) > 18.0;
        let badge = if offscreen {
            edge
        } else {
            project(target, 3.3).unwrap_or(point).clamp(min, max)
        };
        for (mut node, mut visible) in &mut pointers {
            node.left = Val::Px(badge.x - 36.0);
            node.top = Val::Px(badge.y - 22.0);
            *visible = if offscreen || a.waypoint.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
        if let Ok(mut text) = arrow.single_mut() {
            let delta = point - edge;
            let direction = ((delta.y.atan2(delta.x) * 4.0 / std::f32::consts::PI).round() as i32)
                .rem_euclid(8) as usize;
            let glyph = if offscreen {
                ["→", "↘", "↓", "↙", "←", "↖", "↑", "↗"][direction]
            } else {
                "↓"
            };
            if text.0 != glyph {
                text.0 = glyph.to_owned();
            }
        }
    } else {
        for (_, mut visible) in &mut pointers {
            *visible = Visibility::Hidden;
        }
    }
    if let Some(target) = a.waypoint
        && let Ok(mut text) = distance.single_mut()
    {
        let message = route_distance(&a, target);
        if text.0 != message {
            text.0 = message;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crowded_map_pins_move_apart_and_stay_on_the_map() {
        // The smallest map a phone with large text shows.
        let gap = pin_gap(map_side(0.0));
        let overlapping = |spots: &[Vec2]| {
            spots.iter().enumerate().any(|(i, a)| {
                spots[i + 1..]
                    .iter()
                    .any(|b| (a.x - b.x).abs() < gap - 0.001 && (a.y - b.y).abs() < gap - 0.001)
            })
        };
        // A hall, a cluster of deposits on one spot and pins at the very edge.
        let mut spots = vec![
            Vec2::splat(50.0),
            Vec2::new(52.0, 51.0),
            Vec2::new(52.0, 51.0),
            Vec2::new(49.0, 55.0),
            Vec2::new(98.0, 50.0),
            Vec2::new(97.0, 52.0),
            Vec2::new(30.0, 30.0),
        ];
        let lonely = spots[6];
        spread_pins(&mut spots, gap);
        assert!(!overlapping(&spots), "{spots:?}");
        assert!(
            spots
                .iter()
                .all(|s| s.min_element() >= 4.0 && s.max_element() <= 96.0)
        );
        assert_eq!(spots[6], lonely, "a free pin keeps its place");
        // Every island's real pins fit as well.
        for index in 0..crate::adventure::LEVELS {
            let terrain = Terrain::new(Level::at(index));
            let mut spots: Vec<Vec2> = std::iter::once(Vec2::ZERO)
                .chain(terrain.deposits.iter().map(|d| d.at).take(6))
                .chain([
                    terrain.outpost,
                    terrain.trade_pier,
                    terrain.shrine,
                    terrain.relic,
                    terrain.islet,
                ])
                .chain(terrain.reefs.iter().copied())
                .map(|at| map_spot(at, &terrain))
                .collect();
            spread_pins(&mut spots, gap);
            assert!(!overlapping(&spots), "{}: {spots:?}", terrain.level.name);
        }
    }

    #[test]
    fn a_growing_stock_chip_pops_once_and_settles_while_others_rest() {
        let level = Level::at(3);
        let mut island = Island::new(level);
        let mut pulse = StockPulse::default();
        island.add(Good::Wood, 5);
        pulse.track((3, false), &island, 1.0);
        assert_eq!(
            pulse.strength(Good::Wood, 1.0),
            0.0,
            "kein Puls beim Betreten"
        );
        island.add(Good::Wood, 2);
        island.stores[Good::Stone as usize] = 0;
        pulse.track((3, false), &island, 2.0);
        let peak = pulse.strength(Good::Wood, 2.0 + PULSE_RISE);
        assert!((peak - 1.0).abs() < 1e-4);
        assert!(pulse.strength(Good::Wood, 2.2) > 0.0);
        assert_eq!(pulse.strength(Good::Wood, 2.0 + PULSE_SECONDS), 0.0);
        assert_eq!(pulse.strength(Good::Stone, 2.1), 0.0);
        // Spending never pops, and another island starts from rest.
        island.stores[Good::Wood as usize] = 1;
        pulse.track((3, false), &island, 3.0);
        assert_eq!(pulse.strength(Good::Wood, 3.1), 0.0);
        island.add(Good::Wood, 9);
        pulse.track((4, false), &island, 4.0);
        assert_eq!(pulse.strength(Good::Wood, 4.1), 0.0);
    }
}
