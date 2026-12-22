//! What the photo studio can show, by name of the set.

use bevy::{
    prelude::*,
    render::mesh::{MeshAabb, VertexAttributeValues},
};

use crate::{
    adventure::Build,
    campaign::{CHAPTERS, Region},
    cosmetics::{Category, Cosmetic},
    model::Kind,
    play::Play,
};

use super::{
    buildings, clothes,
    mesh::{Batch, bake_shade},
    nature, nili, people, pets, ships, still_life,
    studio::Shot,
};

pub(super) fn shots(set: &str) -> Vec<Shot> {
    match set {
        "nili" => vec![
            Shot::new("front", nili::figure(&[], false))
                .from(0.0, 0.10)
                .sized(640, 640),
            Shot::new("schraeg", nili::figure(&[], false))
                .from(0.6, 0.45)
                .sized(640, 640),
            Shot::new("seite", nili::figure(&[], true))
                .from(1.4, 0.15)
                .sized(640, 640),
            Shot::new("freude", nili::figure(&[], true))
                .from(0.2, 0.35)
                .sized(640, 640),
            Shot::new("ruecken", nili::figure(&[], false))
                .from(2.7, 0.35)
                .sized(640, 640),
        ],
        "natur" => {
            let model = |name: &str, draw: &dyn Fn(&mut Batch)| {
                let mut b = Batch::default();
                draw(&mut b);
                Shot::new(name, vec![(b.mesh(), Transform::IDENTITY)])
            };
            let green = [96, 146, 84];
            let grey = [168, 160, 146];
            vec![
                Shot::new("katze", pets::figure(true)),
                Shot::new("hund", pets::figure(false)),
                Shot::new("moewe", vec![(nature::gull(), Transform::IDENTITY)]),
                Shot::new("wolke", vec![(nature::cloud(2), Transform::IDENTITY)]),
                model("fels", &|b| {
                    nature::boulder(b, Vec3::ZERO, 1.4, 3, grey, green)
                }),
                model("ader", &|b| {
                    nature::vein(b, Vec3::ZERO, 1.4, 3, [110, 108, 116], [222, 134, 74]);
                }),
                model("kristall", &|b| {
                    nature::crystals(b, Vec3::ZERO, 1.4, 4, [110, 108, 116], [116, 190, 226]);
                }),
                model("kiefer", &|b| nature::pine(b, Vec3::ZERO, 1.0, 4, green)),
                model("laubbaum", &|b| {
                    nature::broadleaf(b, Vec3::ZERO, 1.0, 4, green)
                }),
                Shot::new(
                    "haus",
                    vec![(buildings::model(Kind::House, 2), Transform::IDENTITY)],
                ),
                Shot::new(
                    "haus6",
                    vec![(buildings::model(Kind::House, 6), Transform::IDENTITY)],
                ),
                Shot::new(
                    "ufer",
                    vec![(buildings::outskirts(1.0, 2), Transform::IDENTITY)],
                ),
            ]
        }
        "kleider" => Cosmetic::ALL
            .into_iter()
            .enumerate()
            .map(|(i, item)| {
                Shot::new(format!("k{i:02}"), nili::figure(&[item], false))
                    .from(0.35, 0.30)
                    .sized(300, 300)
            })
            .collect(),
        "leute" => Region::ALL
            .into_iter()
            .flat_map(|region| (0..24).map(move |index| (region, index)))
            .map(|(region, index)| {
                let body = vec![(people::figure(index, region), Transform::IDENTITY)];
                Shot::new(format!("{}_{index:02}", region as usize), body).from(0.4, 0.15)
            })
            .collect(),
        "auftraggeber" => Region::ALL
            .into_iter()
            .flat_map(|region| [11, 12, 9, 6, 20, 19].map(|index| (region, index)))
            .enumerate()
            .map(|(n, (region, index))| {
                let name = format!("patron_{}_{}", region as usize, n % 6);
                Shot {
                    frame: Some((0.62, Vec3::new(0.0, 0.79, 0.0))),
                    ..Shot::new(
                        name,
                        vec![(people::figure(index, region), Transform::IDENTITY)],
                    )
                    .from(0.30, 0.10)
                }
            })
            .collect(),
        "symbole" => symbols(),
        "funde" => {
            let still = |mesh| vec![(mesh, Transform::IDENTITY)];
            let mut shots: Vec<_> = Play::ALL
                .into_iter()
                .map(|play| {
                    let name = play.icon();
                    Shot::new(name, still(super::play::stand(play))).from(0.42, 0.30)
                })
                .collect();
            for region in Region::ALL {
                for play in Play::local(region) {
                    let name = format!("find_{}_{}", region as usize, play.seat());
                    shots.push(
                        Shot::new(name, still(super::finds::find(region, play))).from(0.28, 0.16),
                    );
                }
            }
            shots
        }
        "insel" => {
            let still = |mesh| vec![(mesh, Transform::IDENTITY)];
            let mut shots = vec![
                Shot::new("pearl", still(super::coast::pearl(true))).from(0.35, 0.62),
                Shot::new("mussel", still(super::coast::pearl(false))).from(0.15, 0.10),
                Shot::new("coral", still(super::coast::twig())).from(0.1, 0.12),
                Shot::new(
                    "gate",
                    super::coast::closed_gate(Region::Greece)
                        .into_iter()
                        .map(|mesh| (mesh, Transform::IDENTITY))
                        .collect(),
                )
                .from(0.30, 0.16),
            ];
            for symbol in 0..crate::adventure::SIGNS {
                shots.push(
                    Shot::new(format!("sign_{symbol}"), still(super::coast::token(symbol)))
                        .from(0.0, 1.20),
                );
            }
            shots
        }
        "tore" => Region::ALL
            .into_iter()
            .map(|region| {
                let parts =
                    super::coast::closed_gate(region)
                        .into_iter()
                        .chain([super::trinkets::chest()
                            .scaled_by(Vec3::splat(0.95))
                            .translated_by(Vec3::new(0.0, 0.10, -0.17))]);
                Shot::new(
                    format!("tor_{}", region as usize),
                    parts.map(|mesh| (mesh, Transform::IDENTITY)).collect(),
                )
                .from(0.18, 0.40)
            })
            .collect(),
        "spielzeug" => super::play::THINGS
            .into_iter()
            .map(|thing| {
                Shot::new(
                    format!("{thing:?}"),
                    vec![(super::play::model(thing), Transform::IDENTITY)],
                )
            })
            .collect(),
        "abenteuer" => (0..Region::ALL.len()).map(cover).collect(),
        // A slice of the harbors, such as `haefen-20-40`.
        _ if set.starts_with("haefen-") => {
            let mut ends = set.split('-').skip(1).map(|n| n.parse().unwrap());
            let (from, to) = (ends.next().unwrap(), ends.next().unwrap());
            (from..to).map(harbor).collect()
        }
        _ => panic!("unknown set {set}"),
    }
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

fn symbols() -> Vec<Shot> {
    let still = |mesh| vec![(mesh, Transform::IDENTITY)];
    let mut shots = Vec::new();
    for kind in Kind::ALL {
        let region = CHAPTERS
            .iter()
            .find(|chapter| chapter.allowed().contains(&kind))
            .map_or(Region::Greece, |chapter| chapter.region);
        let mesh = bake_shade(super::model(region, kind, 3), 0.72, true);
        shots.push(Shot::new(snake(&format!("{kind:?}")), still(mesh)).from(0.48, 0.44));
    }
    for (name, draw, view) in still_life::ALL {
        let mut b = Batch::default();
        draw(&mut b);
        shots.push(Shot::new(*name, still(b.mesh())).from(view.0, view.1));
    }
    for item in Cosmetic::ALL {
        let mut parts = still(clothes::model(item));
        for side in [-1.0, 1.0] {
            if let Some(mesh) = clothes::sleeve(item, side) {
                parts.push((mesh, Transform::from_translation(nili::shoulder(side))));
            }
        }
        let high = if item.category() == Category::Head {
            0.42
        } else {
            0.24
        };
        shots.push(Shot::new(item.icon(), parts).from(0.38, high));
    }
    for (name, build) in [
        ("adventure_sawmill", Build::Sawmill),
        ("adventure_brickyard", Build::Brickyard),
        ("adventure_forge", Build::Forge),
    ] {
        let mesh = bake_shade(
            super::adventure::workshop(Region::Greece, build, 2),
            0.7,
            true,
        );
        shots.push(Shot::new(name, still(mesh)).from(0.48, 0.44));
    }
    for (name, class, region) in [
        ("ferry", 0, Region::Greece),
        ("sea_trade", 1, Region::Nordic),
    ] {
        let mut parts = still(ships::hull(region, class));
        parts.push((ships::sail(region, class), Transform::IDENTITY));
        shots.push(Shot::new(name, parts).from(0.35, 0.22));
    }
    shots.push(Shot::new("temple_bell", still(super::japan::bell())).from(0.3, 0.2));
    let bust = |name: &str, parts, height, at| Shot {
        frame: Some((height, at)),
        ..Shot::new(name, parts).from(0.32, 0.12)
    };
    shots.push(bust(
        "nili",
        nili::figure(&[], false),
        1.02,
        Vec3::new(0.0, 1.21, 0.0),
    ));
    shots.push(bust(
        "nili_freude",
        nili::figure(&[], true),
        1.02,
        Vec3::new(0.0, 1.21, 0.0),
    ));
    for (name, cat) in [("cat", true), ("dog", false)] {
        shots.push(bust(
            name,
            pets::figure(cat),
            0.52,
            Vec3::new(0.0, 0.57, 0.3),
        ));
    }
    for (name, index) in [("age_child", 0), ("age_adult", 9), ("age_senior", 19)] {
        let mesh = people::figure(index, Region::Greece);
        let top = mesh
            .compute_aabb()
            .map_or(1.2, |b| b.center.y + b.half_extents.y);
        shots.push(bust(
            name,
            still(mesh),
            0.66,
            Vec3::new(0.0, top - 0.30, 0.0),
        ));
    }
    // Two people for everything that is about citizens.
    let mut pair = Vec::new();
    for (index, x, z) in [(9, -0.17, 0.0), (12, 0.17, 0.06)] {
        pair.push((
            people::figure(index, Region::Greece),
            Transform::from_xyz(x, 0.0, z),
        ));
    }
    let top = pair[0]
        .0
        .compute_aabb()
        .map_or(1.2, |b| b.center.y + b.half_extents.y);
    shots.push(bust(
        "adventure_labor",
        pair,
        0.80,
        Vec3::new(0.0, top - 0.36, 0.0),
    ));
    shots
}

/// A harbor as it looks after a few good days.
fn harbor(chapter: usize) -> Shot {
    let rule = &CHAPTERS[chapter];
    let place = Transform::from_translation;
    let mut parts = vec![(
        bake_shade(super::landscape::terrain(rule.layout, chapter), 0.55, false),
        Transform::IDENTITY,
    )];
    let columns = rule.layout.width();
    let kinds = rule.allowed();
    for lot in (0..crate::model::LOTS).filter(|&lot| rule.layout.contains(lot)) {
        let kind = kinds[(lot * 5 + chapter) % kinds.len()];
        let level = 2 + ((lot + chapter) % 3) as u8;
        parts.push((
            bake_shade(super::model(rule.region, kind, level), 0.72, true),
            place(super::lot_position(lot, columns)),
        ));
    }
    if rule.region == Region::Greece {
        let bank = columns as f32 * super::LOT_STEP * 0.5;
        parts.push((buildings::outskirts(bank, chapter), Transform::IDENTITY));
    }
    let quay = super::landscape::quay(rule.layout);
    let boat = Vec3::new(quay - 3.4, -0.34, 9.2);
    let turn = Quat::from_rotation_y(0.25);
    for mesh in [ships::hull(rule.region, 1), ships::sail(rule.region, 1)] {
        parts.push((mesh, place(boat).with_rotation(turn)));
    }
    let night = rule.shift.night();
    let mut shot = Shot::new(format!("island_{chapter}"), parts);
    shot.sea = vec![(
        super::landscape::water(rule.layout, chapter),
        Transform::IDENTITY,
    )];
    shot.far = vec![(super::landscape::islands(chapter), Transform::IDENTITY)];
    shot.sky = if night {
        Color::srgb_u8(24, 52, 84)
    } else {
        Color::srgb_u8(119, 176, 178)
    };
    if night {
        shot.mood.night = 0.75;
    }
    let turn = 0.26 - (chapter % 3) as f32 * 0.24;
    let wide = columns as f32 * super::LOT_STEP + 5.5;
    shot.frame = Some((wide / 2.05, Vec3::new(0.0, 0.4, 0.4)));
    shot.from(turn, 0.62).sized(960, 468)
}

/// The settlement of one region, seen from the sea.
fn cover(region: usize) -> Shot {
    let (mut parts, sea) = super::adventure::vista(region * 12 + 4);
    // Nili welcomes everybody in the foreground.
    let place = Transform::from_xyz(14.6, 0.30, 4.4)
        .with_rotation(Quat::from_rotation_y(0.10))
        .with_scale(Vec3::splat(2.7));
    for (mut mesh, at) in nili::figure(&[], true) {
        // The bright scenery washes the pale lilac out, so it starts deeper.
        if let Some(VertexAttributeValues::Float32x4(colors)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            for color in colors {
                color[0] *= 0.74;
                color[1] *= 0.64;
                color[2] *= 0.82;
            }
        }
        parts.push((mesh, place * at));
    }
    let mut shot = Shot::new(format!("adventure_cover_{region}"), parts);
    shot.sea = vec![(sea, Transform::IDENTITY)];
    shot.sky = Color::srgb_u8(119, 176, 178);
    shot.frame = Some((12.6, Vec3::new(0.6, 1.5, 1.6)));
    shot.from(0.35, 0.44).sized(1440, 570)
}
