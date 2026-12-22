//! Little sculptures of goods and signs. The photo studio turns them into the symbols
//! of the user interface; the game itself only ships the pictures.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{
    buildings::{GOLD, MARBLE, OAK, TERRACOTTA, amphora},
    clay::Clay,
    mesh::{Batch, Finish, Tint, shift, v},
    nature,
};

const LEAF: Tint = [104, 160, 84];
const INK: Tint = [64, 48, 60];
const PAPER: Tint = [252, 240, 212];

type Draw = fn(&mut Batch);

/// Every symbol by the name of its picture, with the camera's turn and height.
pub(super) const ALL: &[(&str, Draw, (f32, f32))] = &[
    ("bread", bread, (0.5, 0.65)),
    ("olive", olives, (0.2, 0.35)),
    ("meze", meze, (0.4, 0.85)),
    ("bed", bed, (0.75, 0.5)),
    ("coin", coin, (0.35, 0.12)),
    ("star", star, (0.22, 0.10)),
    ("sun", sun, (0.0, 0.0)),
    ("moon", moon, (0.0, 0.0)),
    ("sunset", sunset, (0.0, 0.12)),
    ("water", drop, (0.3, 0.15)),
    ("fire", fire, (0.1, 0.05)),
    ("cloud", cloud, (0.0, 0.12)),
    ("rain", rain, (0.0, 0.12)),
    ("storm", storm, (0.0, 0.12)),
    ("chart", chart, (0.35, 0.95)),
    ("book", ledger, (0.55, 0.75)),
    ("guest_book", guest_book, (0.0, 1.0)),
    ("guide", guide, (0.55, 0.75)),
    ("hammer", hammer, (0.35, 0.25)),
    ("lock", lock, (0.35, 0.15)),
    ("budget", purse, (0.25, 0.25)),
    ("mood", mood, (0.15, 0.08)),
    ("guest_happy", happy, (0.15, 0.08)),
    ("guest_mixed", mixed, (0.15, 0.08)),
    ("guest_down", down, (0.15, 0.08)),
    ("guest_wait", waiting, (0.15, 0.08)),
    ("guest_empty", empty_crate, (0.6, 0.6)),
    ("leaves", leaves, (0.2, 0.9)),
    ("scraps", scraps, (0.5, 0.6)),
    ("lampion", lampion, (0.3, 0.12)),
    ("rice_bowl", rice_bowl, (0.4, 0.5)),
    ("tea_cup", tea_cup, (0.4, 0.5)),
    ("hearth_bowl", hearth_bowl, (0.4, 0.5)),
    ("smoked_fish", fish, (0.35, 0.45)),
    ("woven_cloth", cloth, (0.6, 0.5)),
    ("caravan", camel, (1.0, 0.2)),
    ("sandals", sandals, (0.5, 0.75)),
    ("guest_steps", sandals, (0.5, 0.75)),
    ("savings", savings, (0.7, 0.25)),
    ("toolbox", toolbox, (0.5, 0.45)),
    (
        "medal_0",
        |b| medal(b, [104, 130, 134], [66, 96, 100]),
        (0.2, 0.08),
    ),
    (
        "medal_1",
        |b| medal(b, [222, 142, 88], [198, 92, 78]),
        (0.2, 0.08),
    ),
    (
        "medal_2",
        |b| medal(b, [206, 222, 230], [84, 140, 186]),
        (0.2, 0.08),
    ),
    (
        "medal_3",
        |b| medal(b, [255, 200, 80], [206, 74, 88]),
        (0.2, 0.08),
    ),
    ("album", album, (0.25, 0.75)),
    ("check", check, (0.0, 0.0)),
    ("wind", wind, (0.0, 0.0)),
    ("adventure", mountain, (0.3, 0.3)),
    ("adventure_hill", mountain, (0.3, 0.3)),
    ("adventure_wood", logs, (0.7, 0.4)),
    ("adventure_boards", boards, (0.7, 0.5)),
    ("adventure_stone", stones, (0.4, 0.45)),
    ("adventure_clay", clay_lumps, (0.4, 0.45)),
    ("adventure_bricks", bricks, (0.6, 0.5)),
    ("adventure_ore", ore, (0.4, 0.45)),
    ("adventure_tools", tools, (0.0, 0.0)),
    ("adventure_food", basket, (0.4, 0.5)),
    ("adventure_meals", stew, (0.4, 0.55)),
    ("adventure_craft", vases, (0.3, 0.2)),
    ("adventure_cloth", cloth_rolls, (0.7, 0.5)),
    ("adventure_blueprint", blueprint, (0.25, 0.95)),
];

fn clay(b: &mut Batch, finish: Finish, cell: f32, form: impl FnOnce(&mut Clay)) {
    let mut lump = Clay::default();
    form(&mut lump);
    b.with(finish, |b| lump.fire(b, cell));
}

fn ring(radius: f32, y: f32) -> Vec<Vec3> {
    (0..=32)
        .map(|i| {
            let a = (i % 32) as f32 / 32.0 * TAU;
            v(a.cos() * radius, y, a.sin() * radius)
        })
        .collect()
}

fn bread(b: &mut Batch) {
    clay(b, Finish::Matte, 0.035, |c| {
        c.egg(v(0.0, 0.26, 0.0), v(0.74, 0.30, 0.38), 0.05, [226, 156, 82])
            .blush(v(0.0, 0.0, 0.0), v(0.9, 0.16, 0.6), 0.8, [184, 112, 58]);
        for i in 0..4 {
            let x = -0.42 + i as f32 * 0.28;
            c.limb(
                v(x - 0.07, 0.56, 0.20),
                v(x + 0.07, 0.56, -0.20),
                (0.040, 0.040),
                0.04,
                [255, 226, 166],
            )
            .carve();
        }
    });
}

fn olives(b: &mut Batch) {
    b.cord(
        &[
            v(-0.60, 0.95, 0.0),
            v(-0.15, 0.82, 0.0),
            v(0.30, 0.90, 0.0),
            v(0.66, 1.05, 0.0),
        ],
        0.032,
        OAK,
    );
    for (x, y, tint) in [(-0.22, 0.46, [118, 140, 62]), (0.24, 0.40, [92, 70, 96])] {
        b.cord(&[v(x, 0.80, 0.0), v(x, 0.64, 0.02)], 0.018, OAK);
        clay(b, Finish::Gloss, 0.030, |c| {
            c.egg(v(x, y, 0.03), v(0.17, 0.23, 0.17), 0.02, tint);
        });
    }
    for (x, y, dx, dy) in [
        (-0.46, 0.90, -0.30, 0.30),
        (-0.10, 0.84, -0.04, 0.42),
        (0.30, 0.90, 0.20, 0.38),
        (0.55, 1.00, 0.36, 0.02),
        (-0.52, 0.92, -0.34, -0.20),
    ] {
        let root = v(x, y, 0.0);
        b.leaf(root, root + v(dx, dy, 0.05), Vec3::Z, 0.20, LEAF);
    }
}

fn plate(b: &mut Batch, tint: Tint) {
    b.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.34),
            (0.04, 0.40),
            (0.11, 0.70),
            (0.14, 0.74),
            (0.12, 0.66),
            (0.07, 0.46),
            (0.06, 0.0),
        ],
        32,
        |_| tint,
    );
}

fn meze(b: &mut Batch) {
    plate(b, [92, 156, 170]);
    for (x, z, r, tint) in [
        (-0.26, -0.10, 0.17, [246, 236, 208]),
        (0.16, -0.24, 0.16, [214, 84, 62]),
        (0.28, 0.12, 0.15, [150, 176, 84]),
        (-0.08, 0.26, 0.16, [236, 172, 78]),
    ] {
        clay(b, Finish::Gloss, 0.040, |c| {
            c.egg(v(x, 0.14, z), v(r, 0.11, r), 0.03, tint).egg(
                v(x + 0.05, 0.19, z - 0.03),
                v(r * 0.5, 0.08, r * 0.5),
                0.05,
                shift(tint, 14),
            );
        });
    }
    for (x, z) in [(0.02, 0.0), (-0.34, 0.18), (0.10, 0.36)] {
        b.gem(v(x, 0.16, z), 0.062, 0.062, 0.062, 0.0, [86, 66, 92]);
    }
}

fn bed(b: &mut Batch) {
    for x in [-0.72, 0.72] {
        for z in [-0.42, 0.42] {
            b.frustum(v(x, 0.0, z), 0.055, 0.055, 0.42, 8, OAK);
        }
    }
    b.slab(v(0.0, 0.30, 0.0), v(1.52, 0.14, 0.92), shift(OAK, 30));
    b.slab(v(-0.78, 0.50, 0.0), v(0.09, 0.62, 0.96), shift(OAK, 22));
    clay(b, Finish::Matte, 0.045, |c| {
        c.egg(v(0.0, 0.44, 0.0), v(0.80, 0.13, 0.47), 0.05, MARBLE);
    });
    clay(b, Finish::Matte, 0.045, |c| {
        c.egg(
            v(0.24, 0.50, 0.0),
            v(0.60, 0.15, 0.52),
            0.05,
            [84, 154, 176],
        )
        .blush(v(-0.34, 0.55, 0.0), v(0.13, 0.4, 0.7), 1.0, [240, 214, 150]);
    });
    clay(b, Finish::Matte, 0.035, |c| {
        c.egg(
            v(-0.54, 0.60, 0.0),
            v(0.16, 0.11, 0.34),
            0.04,
            [255, 246, 226],
        );
    });
}

fn coin(b: &mut Batch) {
    let mut face = Batch::default();
    face.with(Finish::Gloss, |b| {
        b.lathe(
            v(0.0, -0.08, 0.0),
            &[
                (0.0, 0.0),
                (0.0, 0.58),
                (0.02, 0.64),
                (0.14, 0.64),
                (0.17, 0.60),
                (0.16, 0.50),
                (0.125, 0.47),
                (0.125, 0.0),
            ],
            40,
            |t| {
                if t > 0.72 && t < 0.76 {
                    [224, 146, 44]
                } else {
                    [250, 190, 72]
                }
            },
        );
    });
    // Nili's own face is on the money.
    face.with(Finish::Gloss, |b| {
        let tone = [232, 156, 50];
        b.gem(v(0.0, 0.07, -0.05), 0.25, 0.06, 0.24, 0.0, tone);
        b.gem(v(0.0, 0.09, 0.12), 0.24, 0.07, 0.14, 0.0, [255, 206, 98]);
        for x in [-0.17, 0.17] {
            b.gem(v(x, 0.07, -0.27), 0.075, 0.05, 0.075, 0.0, tone);
            b.gem(
                v(x * 0.62, 0.12, -0.09),
                0.030,
                0.026,
                0.040,
                0.0,
                [130, 72, 30],
            );
            b.gem(
                v(x * 0.46, 0.155, 0.09),
                0.026,
                0.020,
                0.020,
                0.0,
                [176, 104, 36],
            );
        }
    });
    b.stamp(
        face,
        Transform::from_rotation(Quat::from_rotation_x(PI / 2.0)),
    );
}

fn star(b: &mut Batch) {
    let points: Vec<Vec3> = (0..10)
        .map(|i| {
            let a = i as f32 / 10.0 * TAU + PI / 2.0;
            let r = if i % 2 == 0 { 0.74 } else { 0.40 };
            v(a.cos() * r, a.sin() * r, 0.0)
        })
        .collect();
    let light = v(-0.45, 0.80, 0.40).normalize();
    for side in [1.0_f32, -1.0] {
        let heart = v(0.0, 0.0, side * 0.24);
        for i in 0..10 {
            let (p, q) = (points[i], points[(i + 1) % 10]);
            let out = (p - heart).cross(q - heart).normalize() * side;
            let tint = shift([255, 196, 74], (out.dot(light) * 34.0) as i16);
            let corners = if side > 0.0 {
                [heart, p, q]
            } else {
                [heart, q, p]
            };
            b.with(Finish::Gloss, |b| b.face(&corners, tint));
        }
    }
    let mut rim = points.clone();
    rim.push(points[0]);
    b.with(Finish::Gloss, |b| b.cord(&rim, 0.055, [255, 214, 112]));
}

fn sun(b: &mut Batch) {
    clay(b, Finish::Gloss, 0.045, |c| {
        c.egg(Vec3::ZERO, v(0.42, 0.42, 0.24), 0.02, [255, 198, 74]);
    });
    for i in 0..10 {
        let a = i as f32 / 10.0 * TAU;
        let d = v(a.cos(), a.sin(), 0.0);
        let long = if i % 2 == 0 { 0.80 } else { 0.72 };
        clay(b, Finish::Gloss, 0.030, |c| {
            c.limb(d * 0.56, d * long, (0.062, 0.030), 0.01, [255, 168, 58]);
        });
    }
}

fn moon(b: &mut Batch) {
    clay(b, Finish::Gloss, 0.040, |c| {
        c.egg(Vec3::ZERO, v(0.62, 0.62, 0.22), 0.02, [252, 230, 160])
            .egg(
                v(0.30, 0.18, 0.05),
                v(0.52, 0.52, 0.6),
                0.03,
                [224, 190, 116],
            )
            .carve();
    });
    for (x, y, r) in [
        (0.30, 0.34, 0.10),
        (0.52, -0.06, 0.065),
        (0.10, -0.02, 0.05),
    ] {
        clay(b, Finish::Gloss, r * 0.28, |c| {
            for k in 0..4 {
                let a = k as f32 * PI / 2.0;
                let d = v(a.cos(), a.sin(), 0.0) * r;
                c.limb(
                    v(x, y, 0.0),
                    v(x, y, 0.0) + d,
                    (r * 0.38, r * 0.10),
                    r * 0.35,
                    [255, 246, 208],
                );
            }
        });
    }
}

fn sunset(b: &mut Batch) {
    clay(b, Finish::Gloss, 0.050, |c| {
        c.egg(
            v(0.0, 0.10, -0.2),
            v(0.50, 0.50, 0.20),
            0.02,
            [255, 160, 74],
        )
        .blush(v(0.0, 0.62, 0.0), v(0.8, 0.5, 0.6), 0.8, [255, 204, 92]);
    });
    for (i, (z, y, w)) in [(0.0, -0.02, 0.86), (0.16, -0.16, 0.74), (0.32, -0.30, 0.56)]
        .into_iter()
        .enumerate()
    {
        let wave: Vec<Vec3> = (0..=24)
            .map(|k| {
                let t = k as f32 / 12.0 - 1.0;
                v(t * w, y + (t * 9.0 + i as f32).sin() * 0.030, z)
            })
            .collect();
        b.with(Finish::Gloss, |b| {
            b.cord(
                &wave,
                0.075,
                [[62, 140, 166], [74, 164, 180], [104, 190, 196]][i],
            );
        });
    }
}

fn drop(b: &mut Batch) {
    clay(b, Finish::Gloss, 0.040, |c| {
        c.egg(v(0.0, 0.42, 0.0), v(0.40, 0.42, 0.34), 0.10, [70, 162, 206])
            .limb(
                v(0.0, 0.55, 0.0),
                v(0.0, 1.16, 0.0),
                (0.27, 0.03),
                0.16,
                [96, 186, 222],
            )
            .blush(
                v(-0.18, 0.40, 0.32),
                v(0.13, 0.24, 0.2),
                0.85,
                [206, 240, 250],
            );
    });
}

fn fire(b: &mut Batch) {
    clay(b, Finish::Gloss, 0.045, |c| {
        c.egg(v(0.0, 0.34, 0.0), v(0.44, 0.36, 0.26), 0.12, [240, 92, 48])
            .limb(
                v(0.02, 0.50, 0.0),
                v(-0.06, 1.22, 0.0),
                (0.30, 0.03),
                0.12,
                [246, 112, 52],
            )
            .limb(
                v(0.24, 0.40, 0.0),
                v(0.42, 0.88, 0.0),
                (0.18, 0.03),
                0.10,
                [240, 92, 48],
            )
            .limb(
                v(-0.24, 0.36, 0.0),
                v(-0.42, 0.72, 0.0),
                (0.17, 0.03),
                0.10,
                [232, 78, 46],
            );
    });
    clay(b, Finish::Gloss, 0.035, |c| {
        c.egg(
            v(0.02, 0.28, 0.20),
            v(0.26, 0.24, 0.12),
            0.08,
            [255, 204, 84],
        )
        .limb(
            v(0.02, 0.34, 0.20),
            v(0.02, 0.76, 0.18),
            (0.17, 0.02),
            0.08,
            [255, 220, 110],
        );
    });
}

fn puff(b: &mut Batch, tint: Tint) {
    clay(b, Finish::Matte, 0.050, |c| {
        c.egg(v(-0.42, 0.24, 0.0), v(0.30, 0.26, 0.24), 0.06, tint)
            .egg(
                v(-0.06, 0.42, 0.0),
                v(0.40, 0.40, 0.30),
                0.06,
                shift(tint, 8),
            )
            .egg(v(0.38, 0.28, 0.0), v(0.34, 0.29, 0.26), 0.06, tint)
            .egg(
                v(0.0, 0.14, 0.0),
                v(0.66, 0.17, 0.26),
                0.08,
                shift(tint, -10),
            );
    });
}

fn cloud(b: &mut Batch) {
    puff(b, [232, 240, 242]);
}

fn rain(b: &mut Batch) {
    puff(b, [188, 206, 216]);
    for (x, y) in [(-0.38, -0.16), (0.02, -0.26), (0.42, -0.14)] {
        clay(b, Finish::Gloss, 0.026, |c| {
            c.limb(
                v(x, y - 0.12, 0.0),
                v(x + 0.07, y + 0.12, 0.0),
                (0.075, 0.018),
                0.02,
                [84, 172, 214],
            );
        });
    }
}

fn storm(b: &mut Batch) {
    puff(b, [118, 132, 154]);
    let bolt = [
        v(0.06, 0.10, 0.10),
        v(-0.18, -0.26, 0.10),
        v(0.00, -0.24, 0.10),
        v(-0.12, -0.62, 0.10),
        v(0.26, -0.12, 0.10),
        v(0.08, -0.14, 0.10),
        v(0.24, 0.10, 0.10),
    ];
    for (deep, tint) in [(0.0, [240, 150, 50]), (0.10, [255, 212, 92])] {
        let p = bolt.map(|p| p + Vec3::Z * deep);
        for tri in [[0, 1, 2], [0, 2, 6], [2, 5, 6], [2, 3, 5], [3, 4, 5]] {
            b.face(&[p[tri[0]], p[tri[1]], p[tri[2]]], tint);
        }
    }
}

fn chart(b: &mut Batch) {
    b.slab(v(0.0, 0.03, 0.0), v(1.40, 0.05, 1.00), PAPER);
    b.slab(v(0.0, 0.056, 0.0), v(1.26, 0.012, 0.86), [150, 206, 206]);
    for x in [-0.72, 0.72] {
        b.cord(
            &[v(x, 0.09, -0.52), v(x, 0.09, 0.52)],
            0.085,
            [236, 204, 150],
        );
    }
    for (x, z, r) in [
        (-0.36, -0.14, 0.17),
        (0.16, 0.18, 0.21),
        (0.42, -0.22, 0.13),
    ] {
        b.gem(v(x, 0.07, z), r, 0.07, r * 0.8, 0.3, [226, 200, 138]);
        b.gem(v(x, 0.10, z), r * 0.7, 0.07, r * 0.5, 0.3, LEAF);
    }
    for i in 0..5 {
        let t = i as f32 / 4.0;
        b.gem(
            v(-0.24 + t * 0.34, 0.085, -0.02 + (t * PI).sin() * 0.12),
            0.026,
            0.02,
            0.026,
            0.0,
            [206, 84, 72],
        );
    }
}

fn volume(b: &mut Batch, cover: Tint) {
    b.slab(v(0.0, 0.05, 0.0), v(0.98, 0.06, 1.26), cover);
    b.slab(v(0.02, 0.17, 0.0), v(0.88, 0.20, 1.16), PAPER);
    b.slab(v(0.0, 0.30, 0.0), v(0.98, 0.06, 1.26), shift(cover, 8));
    b.cord(
        &[v(-0.48, 0.175, -0.62), v(-0.48, 0.175, 0.62)],
        0.135,
        shift(cover, -14),
    );
}

fn ledger(b: &mut Batch) {
    volume(b, [58, 138, 142]);
    for (z, w) in [(-0.28, 0.52), (-0.12, 0.52), (0.04, 0.34)] {
        b.slab(v(0.02, 0.336, z), v(w, 0.014, 0.055), [240, 214, 150]);
    }
    b.gem(v(0.02, 0.34, 0.34), 0.11, 0.03, 0.11, 0.0, GOLD);
}

fn guide(b: &mut Batch) {
    volume(b, [206, 96, 84]);
    b.gem(v(0.02, 0.34, -0.08), 0.29, 0.03, 0.29, 0.0, [252, 232, 192]);
    clay(b, Finish::Gloss, 0.022, |c| {
        c.egg(
            v(0.02, 0.37, -0.22),
            v(0.045, 0.03, 0.045),
            0.01,
            [206, 96, 84],
        )
        .limb(
            v(0.02, 0.37, -0.10),
            v(0.02, 0.37, 0.10),
            (0.042, 0.042),
            0.01,
            [206, 96, 84],
        );
    });
    b.slab(v(0.30, 0.17, 0.66), v(0.12, 0.05, 0.22), GOLD);
}

fn guest_book(b: &mut Batch) {
    b.slab(v(0.0, 0.02, 0.0), v(1.62, 0.05, 1.14), [58, 138, 142]);
    for side in [-1.0_f32, 1.0] {
        b.block(
            v(side * 0.39, 0.10, 0.0),
            v(0.76, 0.05, 1.04),
            Quat::from_rotation_z(side * 0.10),
            PAPER,
        );
    }
    for z in [-0.28, -0.10, 0.08, 0.26] {
        b.block(
            v(0.40, 0.145, z),
            v(0.50, 0.01, 0.05),
            Quat::from_rotation_z(0.10),
            [200, 172, 130],
        );
    }
    b.gem(v(-0.40, 0.14, -0.05), 0.24, 0.04, 0.24, 0.0, [250, 196, 82]);
    for x in [-0.48, -0.32] {
        b.gem(v(x, 0.18, -0.11), 0.028, 0.02, 0.040, 0.0, INK);
    }
    let smile: Vec<Vec3> = (0..=8)
        .map(|i| {
            let a = PI * (0.15 + 0.70 * i as f32 / 8.0);
            v(-0.40 + a.cos() * 0.13, 0.185, -0.03 + a.sin() * 0.11)
        })
        .collect();
    b.cord(&smile, 0.017, INK);
}

/// A scrapbook with a shell on its cover.
fn album(b: &mut Batch) {
    volume(b, [206, 88, 92]);
    clay(b, Finish::Gloss, 0.03, |c| {
        for n in 0..7 {
            let a = (n as f32 / 3.0 - 1.0) * 0.95;
            let root = v(0.0, 0.33, 0.20);
            let tip = root + v(a.sin() * 0.38, 0.0, -a.cos() * 0.38);
            let tint = if n % 2 == 0 {
                [255, 232, 206]
            } else {
                [246, 190, 160]
            };
            c.limb(root, tip, (0.03, 0.06), 0.02, tint);
        }
    });
}

fn hammer(b: &mut Batch) {
    let mut h = Batch::default();
    clay(&mut h, Finish::Matte, 0.040, |c| {
        c.limb(
            v(0.0, -0.80, 0.0),
            v(0.0, 0.42, 0.0),
            (0.085, 0.060),
            0.02,
            [182, 122, 74],
        );
    });
    h.cord(
        &[v(0.0, -0.80, 0.0), v(0.0, -0.44, 0.0)],
        0.098,
        [94, 66, 74],
    );
    h.with(Finish::Gloss, |b| {
        b.block(
            v(0.0, 0.50, 0.0),
            v(0.62, 0.30, 0.30),
            Quat::IDENTITY,
            [138, 160, 176],
        );
        b.block(
            v(0.36, 0.50, 0.0),
            v(0.14, 0.38, 0.38),
            Quat::IDENTITY,
            [168, 190, 204],
        );
        b.block(
            v(-0.38, 0.50, 0.0),
            v(0.20, 0.20, 0.30),
            Quat::IDENTITY,
            [112, 134, 152],
        );
    });
    b.stamp(h, Transform::from_rotation(Quat::from_rotation_z(-0.62)));
}

fn lock(b: &mut Batch) {
    let bow: Vec<Vec3> = (0..=16)
        .map(|i| {
            let a = PI * i as f32 / 16.0;
            v(a.cos() * 0.30, 0.62 + a.sin() * 0.36, 0.0)
        })
        .collect();
    b.with(Finish::Gloss, |b| {
        b.cord(&bow, 0.075, [168, 184, 196]);
        b.block(
            v(0.0, 0.32, 0.0),
            v(0.98, 0.72, 0.36),
            Quat::IDENTITY,
            [244, 180, 72],
        );
        b.block(
            v(0.0, 0.32, 0.02),
            v(0.86, 0.60, 0.36),
            Quat::IDENTITY,
            [255, 200, 96],
        );
    });
    b.gem(v(0.0, 0.40, 0.20), 0.105, 0.105, 0.03, 0.0, INK);
    b.slab(v(0.0, 0.24, 0.205), v(0.075, 0.24, 0.02), INK);
}

fn purse(b: &mut Batch) {
    clay(b, Finish::Matte, 0.045, |c| {
        c.egg(v(0.0, 0.38, 0.0), v(0.52, 0.42, 0.40), 0.10, [188, 116, 74])
            .limb(
                v(0.0, 0.60, 0.0),
                v(0.0, 0.90, 0.0),
                (0.24, 0.15),
                0.10,
                [176, 104, 66],
            )
            .egg(v(0.0, 1.02, 0.0), v(0.25, 0.10, 0.20), 0.06, [204, 132, 86]);
    });
    b.cord(&ring(0.185, 0.86), 0.042, [250, 206, 110]);
    let mut money = Batch::default();
    coin(&mut money);
    b.stamp(
        money,
        Transform::from_xyz(0.0, 0.40, 0.40).with_scale(Vec3::splat(0.40)),
    );
}

fn face(b: &mut Batch, tint: Tint, smile: f32, eyes: f32) {
    clay(b, Finish::Gloss, 0.050, |c| {
        c.egg(Vec3::ZERO, v(0.62, 0.62, 0.42), 0.02, tint).blush(
            v(0.0, -0.62, 0.0),
            v(0.9, 0.5, 0.8),
            0.45,
            shift(tint, -34),
        );
        if smile > 0.0 {
            for x in [-0.36, 0.36] {
                c.blush(v(x, -0.10, 0.34), v(0.15, 0.11, 0.2), 0.6, [246, 130, 120]);
            }
        }
    });
    for x in [-0.20, 0.20] {
        b.with(Finish::Gloss, |b| {
            b.gem(v(x, 0.13, 0.385), 0.070, 0.095 * eyes, 0.040, 0.0, INK)
        });
        b.gem(
            v(x - 0.020, 0.13 + 0.035 * eyes, 0.425),
            0.020,
            0.022,
            0.010,
            0.0,
            [255, 255, 255],
        );
    }
    let mouth: Vec<Vec3> = (0..=12)
        .map(|i| {
            let t = i as f32 / 6.0 - 1.0;
            let y = -0.20 + (t * t - 0.5) * 0.24 * smile;
            v(t * 0.25, y, 0.42 - t * t * 0.045 - (y + 0.1).powi(2) * 0.3)
        })
        .collect();
    b.cord(&mouth, 0.034, INK);
}

fn mood(b: &mut Batch) {
    face(b, [104, 196, 160], 1.0, 1.0);
}

fn happy(b: &mut Batch) {
    face(b, [126, 212, 138], 1.3, 1.0);
}

fn mixed(b: &mut Batch) {
    face(b, [252, 200, 96], 0.0, 0.9);
}

fn down(b: &mut Batch) {
    face(b, [240, 128, 110], -1.1, 0.9);
}

fn waiting(b: &mut Batch) {
    clay(b, Finish::Gloss, 0.050, |c| {
        c.egg(Vec3::ZERO, v(0.62, 0.62, 0.42), 0.02, [168, 210, 220])
            .blush(v(0.0, -0.62, 0.0), v(0.9, 0.5, 0.8), 0.45, [120, 164, 184]);
    });
    for x in [-0.26, 0.0, 0.26] {
        b.with(Finish::Gloss, |b| {
            b.gem(v(x, 0.0, 0.405), 0.075, 0.075, 0.040, 0.0, INK)
        });
    }
}

fn empty_crate(b: &mut Batch) {
    let wood = [190, 134, 84];
    b.slab(v(0.0, 0.04, 0.0), v(1.10, 0.06, 0.90), shift(wood, -46));
    for side in [-1.0, 1.0] {
        for (i, y) in [0.14, 0.36, 0.58].into_iter().enumerate() {
            let tone = shift(wood, i as i16 * 7 - 6);
            b.slab(v(0.0, y, side * 0.46), v(1.16, 0.19, 0.06), tone);
            b.slab(v(side * 0.55, y, 0.0), v(0.06, 0.19, 0.90), shift(tone, -8));
        }
        for z in [-1.0, 1.0] {
            b.slab(
                v(side * 0.54, 0.36, z * 0.46),
                v(0.13, 0.72, 0.13),
                shift(wood, 18),
            );
        }
    }
}

fn leaves(b: &mut Batch) {
    for (i, (x, z, a)) in [
        (-0.34, 0.16, 2.2_f32),
        (0.10, -0.30, 1.3),
        (0.36, 0.26, 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let d = v(a.cos(), 0.0, -a.sin());
        let at = v(x, 0.08 + i as f32 * 0.07, z);
        let tint = [[236, 150, 60], [208, 88, 56], [246, 196, 86]][i];
        clay(b, Finish::Matte, 0.032, |c| {
            c.turned_egg(
                at,
                v(0.38, 0.045, 0.22),
                Quat::from_rotation_y(a),
                0.03,
                tint,
            )
            .limb(at + d * 0.26, at + d * 0.52, (0.09, 0.022), 0.09, tint);
        });
        b.cord(
            &[
                at - d * 0.58,
                at - d * 0.30 + Vec3::Y * 0.052,
                at + d * 0.40 + Vec3::Y * 0.050,
            ],
            0.020,
            shift(tint, -56),
        );
    }
}

fn scraps(b: &mut Batch) {
    clay(b, Finish::Matte, 0.050, |c| {
        c.egg(v(-0.20, 0.24, 0.0), v(0.34, 0.26, 0.28), 0.04, PAPER)
            .egg(
                v(-0.05, 0.34, 0.08),
                v(0.18, 0.16, 0.16),
                0.03,
                [236, 214, 170],
            )
            .egg(
                v(-0.36, 0.34, 0.10),
                v(0.14, 0.13, 0.14),
                0.03,
                [255, 246, 226],
            );
    });
    let mut shard = Batch::default();
    amphora(&mut shard, Vec3::ZERO, 0.8, TERRACOTTA);
    b.stamp(
        shard,
        Transform::from_xyz(0.18, 0.12, 0.30).with_rotation(Quat::from_rotation_z(-1.35)),
    );
}

fn lampion(b: &mut Batch) {
    b.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.20),
            (0.10, 0.36),
            (0.32, 0.50),
            (0.60, 0.53),
            (0.88, 0.48),
            (1.08, 0.34),
            (1.18, 0.20),
        ],
        32,
        |t| {
            if (t * 9.0).fract() < 0.18 {
                [196, 52, 48]
            } else {
                [240, 92, 66]
            }
        },
    );
    for (y, h) in [(-0.07, 0.10), (1.15, 0.10)] {
        b.frustum(v(0.0, y, 0.0), 0.21, 0.21, h, 20, INK);
    }
    b.cord(&[v(0.0, 1.24, 0.0), v(0.0, 1.46, 0.0)], 0.022, GOLD);
    b.cord(&[v(0.0, -0.06, 0.0), v(0.0, -0.42, 0.0)], 0.036, GOLD);
    b.with(Finish::Flame, |b| {
        b.gem(v(0.0, 0.60, 0.50), 0.17, 0.23, 0.05, 0.0, [255, 220, 130])
    });
}

fn bowl(b: &mut Batch, tint: Tint, band: Tint) {
    b.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.26),
            (0.06, 0.26),
            (0.08, 0.32),
            (0.22, 0.54),
            (0.46, 0.66),
            (0.50, 0.66),
            (0.46, 0.60),
            (0.36, 0.55),
        ],
        36,
        |t| {
            if (0.62..0.90).contains(&t) {
                band
            } else {
                tint
            }
        },
    );
}

fn steam(b: &mut Batch, y: f32) {
    for (i, x) in [-0.18, 0.06, 0.28].into_iter().enumerate() {
        let line: Vec<Vec3> = (0..=10)
            .map(|k| {
                let t = k as f32 / 10.0;
                v(x + (t * 7.0 + i as f32).sin() * 0.055, y + t * 0.40, 0.0)
            })
            .collect();
        b.cord(&line, 0.026, [240, 246, 244]);
    }
}

fn rice_bowl(b: &mut Batch) {
    bowl(b, [74, 114, 176], [240, 240, 232]);
    clay(b, Finish::Matte, 0.050, |c| {
        c.egg(
            v(0.0, 0.42, 0.0),
            v(0.58, 0.32, 0.58),
            0.04,
            [255, 252, 240],
        );
    });
    b.gem(v(0.05, 0.74, 0.10), 0.09, 0.07, 0.09, 0.0, [214, 74, 84]);
    for z in [-0.06, 0.08] {
        b.cord(
            &[v(-0.50, 0.62, z - 0.40), v(0.72, 0.90, z + 0.02)],
            0.026,
            [176, 66, 60],
        );
    }
}

fn tea_cup(b: &mut Batch) {
    bowl(b, [112, 156, 128], [224, 236, 214]);
    b.frustum(v(0.0, 0.36, 0.0), 0.56, 0.56, 0.04, 30, [158, 178, 72]);
    steam(b, 0.52);
}

fn hearth_bowl(b: &mut Batch) {
    bowl(b, [136, 92, 66], [176, 122, 82]);
    b.frustum(v(0.0, 0.36, 0.0), 0.56, 0.56, 0.04, 30, [206, 112, 56]);
    for (x, z, tint) in [
        (-0.22, 0.10, [250, 206, 100]),
        (0.20, 0.20, LEAF),
        (0.10, -0.22, [240, 146, 70]),
        (-0.16, -0.24, [250, 232, 190]),
    ] {
        b.gem(v(x, 0.42, z), 0.13, 0.07, 0.12, x * 9.0, tint);
    }
    steam(b, 0.52);
}

fn stew(b: &mut Batch) {
    plate(b, [236, 214, 176]);
    clay(b, Finish::Gloss, 0.045, |c| {
        c.egg(
            v(-0.08, 0.24, -0.06),
            v(0.36, 0.18, 0.28),
            0.05,
            [214, 128, 66],
        )
        .limb(
            v(0.20, 0.26, 0.02),
            v(0.48, 0.34, 0.12),
            (0.09, 0.045),
            0.05,
            [250, 236, 206],
        )
        .egg(
            v(0.52, 0.36, 0.13),
            v(0.07, 0.07, 0.07),
            0.03,
            [250, 236, 206],
        );
    });
    for (x, z) in [(-0.36, 0.26), (-0.12, 0.36), (0.14, 0.34)] {
        b.gem(v(x, 0.16, z), 0.11, 0.10, 0.11, 0.0, [220, 76, 62]);
        b.leaf(v(x, 0.25, z), v(x + 0.12, 0.31, z), Vec3::Y, 0.09, LEAF);
    }
}

fn fish(b: &mut Batch) {
    b.slab(v(0.0, 0.03, 0.0), v(1.64, 0.06, 0.72), [170, 116, 74]);
    clay(b, Finish::Gloss, 0.040, |c| {
        c.egg(
            v(0.04, 0.20, 0.0),
            v(0.58, 0.15, 0.24),
            0.08,
            [222, 138, 82],
        )
        .limb(
            v(-0.42, 0.20, 0.0),
            v(-0.72, 0.20, -0.17),
            (0.08, 0.05),
            0.07,
            [190, 98, 62],
        )
        .limb(
            v(-0.42, 0.20, 0.0),
            v(-0.72, 0.20, 0.17),
            (0.08, 0.05),
            0.07,
            [190, 98, 62],
        )
        .blush(
            v(0.10, 0.20, 0.24),
            v(0.6, 0.14, 0.16),
            0.8,
            [252, 206, 140],
        );
    });
    b.gem(v(0.42, 0.27, 0.14), 0.040, 0.040, 0.030, 0.0, INK);
    for x in [-0.16, 0.02, 0.20] {
        b.cord(
            &[v(x, 0.345, -0.10), v(x + 0.06, 0.345, 0.08)],
            0.016,
            [156, 76, 52],
        );
    }
}

fn cloth(b: &mut Batch) {
    for (i, tint) in [[74, 128, 160], [240, 194, 104], [204, 86, 92]]
        .into_iter()
        .enumerate()
    {
        let y = 0.12 + i as f32 * 0.25;
        // Each cloth lies folded over once, with its round edge to the front.
        for (level, tone) in [(-0.055, -14), (0.055, 6)] {
            b.slab(
                v(0.0, y + level, -0.06),
                v(1.26, 0.10, 0.86),
                shift(tint, tone),
            );
        }
        b.cord(&[v(-0.62, y, 0.36), v(0.62, y, 0.36)], 0.112, tint);
        for x in [-0.38, 0.38] {
            b.slab(v(x, y, -0.05), v(0.09, 0.224, 0.86), shift(tint, 44));
            b.cord(
                &[v(x - 0.045, y, 0.362), v(x + 0.045, y, 0.362)],
                0.116,
                shift(tint, 44),
            );
        }
    }
}

fn cloth_rolls(b: &mut Batch) {
    for (i, (x, y)) in [(-0.27, 0.24), (0.27, 0.24), (0.0, 0.68)]
        .into_iter()
        .enumerate()
    {
        let tint = [[176, 82, 140], [66, 146, 152], [240, 184, 92]][i];
        let mut roll = Batch::default();
        roll.lathe(
            v(0.0, -0.62, 0.0),
            &[
                (0.0, 0.0),
                (0.0, 0.24),
                (0.03, 0.26),
                (1.21, 0.26),
                (1.24, 0.24),
                (1.24, 0.0),
            ],
            28,
            |t| {
                if (0.16..0.24).contains(&t) || (0.80..0.98).contains(&t) {
                    shift(tint, 34)
                } else {
                    tint
                }
            },
        );
        for (r, tone) in [(0.19, -34), (0.12, 22), (0.055, -34)] {
            roll.frustum(
                v(0.0, 0.60 + (0.20 - r) * 0.12, 0.0),
                r,
                r,
                0.03,
                22,
                shift(tint, tone),
            );
        }
        b.stamp(
            roll,
            Transform::from_xyz(x, y, 0.0).with_rotation(Quat::from_rotation_x(PI / 2.0)),
        );
    }
}

fn camel(b: &mut Batch) {
    let coat = [224, 170, 104];
    clay(b, Finish::Matte, 0.042, |c| {
        c.egg(v(0.0, 0.82, 0.0), v(0.23, 0.24, 0.50), 0.08, coat)
            .egg(
                v(0.0, 1.08, -0.02),
                v(0.15, 0.24, 0.20),
                0.12,
                shift(coat, -10),
            )
            .limb(
                v(0.0, 0.84, 0.44),
                v(0.0, 0.92, 0.74),
                (0.13, 0.10),
                0.08,
                coat,
            )
            .limb(
                v(0.0, 0.92, 0.74),
                v(0.0, 1.34, 0.86),
                (0.10, 0.085),
                0.06,
                coat,
            )
            .egg(v(0.0, 1.40, 0.98), v(0.100, 0.098, 0.19), 0.05, coat)
            .limb(
                v(0.0, 0.90, -0.46),
                v(0.0, 0.58, -0.60),
                (0.035, 0.045),
                0.03,
                shift(coat, -40),
            );
        for x in [-0.13, 0.13] {
            for z in [-0.34, 0.34] {
                c.limb(v(x, 0.70, z), v(x, 0.10, z), (0.085, 0.052), 0.05, coat)
                    .egg(
                        v(x, 0.05, z + 0.03),
                        v(0.07, 0.05, 0.09),
                        0.03,
                        shift(coat, -44),
                    );
            }
            c.egg(
                v(x * 0.62, 1.52, 0.86),
                v(0.032, 0.062, 0.026),
                0.02,
                shift(coat, -16),
            );
        }
    });
    for x in [-1.0, 1.0] {
        b.gem(v(x * 0.082, 1.44, 1.03), 0.020, 0.026, 0.022, 0.0, INK);
        b.block(
            v(x * 0.29, 0.80, -0.02),
            v(0.16, 0.36, 0.42),
            Quat::from_rotation_z(-x * 0.10),
            [196, 82, 78],
        );
        b.slab(
            v(x * 0.375, 0.80, -0.02),
            v(0.016, 0.10, 0.42),
            [250, 206, 110],
        );
    }
    b.cord(
        &[
            v(-0.24, 1.0, -0.04),
            v(0.0, 1.10, 0.20),
            v(0.24, 1.0, -0.04),
        ],
        0.03,
        [64, 146, 150],
    );
}

fn mountain(b: &mut Batch) {
    for (x, z, r, h, seed) in [
        (-0.36, 0.10, 0.46, 0.80, 1.0),
        (0.42, 0.12, 0.42, 0.62, 2.0),
        (0.02, -0.16, 0.58, 1.24, 4.0),
    ] {
        let sides = 7;
        let at = |i: usize, t: f32| {
            let a = (i % sides) as f32 / sides as f32 * TAU + seed;
            let bump = 1.0 + 0.13 * ((i % sides) as f32 * 2.7 + seed).sin();
            v(
                x + a.cos() * r * bump * (1.0 - t),
                h * t,
                z + a.sin() * r * bump * (1.0 - t),
            )
        };
        for i in 0..sides {
            for (low, high, tint) in [
                (0.0, 0.30, [98, 146, 92]),
                (0.30, 0.68, [142, 140, 140]),
                (0.68, 1.0, [250, 250, 246]),
            ] {
                let tint = shift(tint, [0, -16, 8][i % 3]);
                if high < 1.0 {
                    b.face(
                        &[at(i, low), at(i, high), at(i + 1, high), at(i + 1, low)],
                        tint,
                    );
                } else {
                    b.face(&[at(i, low), v(x, h, z), at(i + 1, low)], tint);
                }
            }
        }
    }
    b.gem(v(0.0, 0.0, 0.02), 1.02, 0.10, 0.72, 0.0, [228, 202, 140]);
    b.beam(v(0.02, 1.20, -0.16), v(0.02, 1.58, -0.16), 0.030, OAK);
    b.face(
        &[
            v(0.03, 1.57, -0.16),
            v(0.03, 1.36, -0.16),
            v(0.32, 1.46, -0.16),
        ],
        [240, 120, 72],
    );
    b.face(
        &[
            v(0.03, 1.57, -0.16),
            v(0.32, 1.46, -0.16),
            v(0.03, 1.36, -0.16),
        ],
        [240, 120, 72],
    );
}

fn logs(b: &mut Batch) {
    for (x, y) in [(-0.27, 0.24), (0.27, 0.24), (0.0, 0.68)] {
        let mut log = Batch::default();
        log.fluted(v(0.0, -0.68, 0.0), 0.255, 0.255, 1.36, [150, 98, 64]);
        for (r, tone) in [
            (0.245, [236, 190, 124]),
            (0.175, [206, 150, 90]),
            (0.135, [240, 198, 134]),
            (0.06, [198, 140, 82]),
        ] {
            log.frustum(v(0.0, 0.67 + (0.25 - r) * 0.1, 0.0), r, r, 0.02, 24, tone);
        }
        b.stamp(
            log,
            Transform::from_xyz(x, y, 0.0).with_rotation(Quat::from_rotation_x(PI / 2.0)),
        );
    }
}

fn boards(b: &mut Batch) {
    for row in 0..4 {
        for i in 0..3 {
            let tone = ((row * 3 + i) * 7 % 5) as i16 * 7 - 12;
            b.block(
                v(
                    -0.36 + i as f32 * 0.36,
                    0.08 + row as f32 * 0.165,
                    (row as f32 * 1.7).sin() * 0.05,
                ),
                v(0.33, 0.13, 1.50),
                Quat::from_rotation_y(((row + i) as f32 * 2.1).sin() * 0.03),
                shift([222, 164, 98], tone),
            );
        }
    }
}

fn stones(b: &mut Batch) {
    nature::boulder(b, Vec3::ZERO, 1.35, 11, [178, 180, 186], [120, 158, 92]);
}

fn clay_lumps(b: &mut Batch) {
    clay(b, Finish::Gloss, 0.055, |c| {
        c.egg(
            v(-0.32, 0.24, 0.10),
            v(0.38, 0.27, 0.34),
            0.05,
            [206, 118, 82],
        )
        .egg(
            v(0.36, 0.22, 0.14),
            v(0.34, 0.25, 0.32),
            0.05,
            [190, 102, 72],
        )
        .egg(
            v(0.04, 0.50, -0.04),
            v(0.36, 0.29, 0.34),
            0.05,
            [220, 134, 96],
        )
        .blush(v(0.04, 0.80, 0.0), v(0.36, 0.2, 0.36), 0.6, [240, 166, 126]);
    });
}

fn bricks(b: &mut Batch) {
    for (row, count) in [3_usize, 2, 1].into_iter().enumerate() {
        for i in 0..count {
            let x = (i as f32 - (count - 1) as f32 / 2.0) * 0.54;
            let tone = ((row * 5 + i * 3) % 4) as i16 * 9 - 12;
            b.block(
                v(x, 0.15 + row as f32 * 0.31, 0.0),
                v(0.50, 0.28, 0.86),
                Quat::IDENTITY,
                shift([222, 106, 72], tone),
            );
        }
    }
}

fn ore(b: &mut Batch) {
    nature::vein(b, Vec3::ZERO, 1.35, 5, [124, 122, 134], [246, 158, 82]);
}

fn tools(b: &mut Batch) {
    for turn in [-0.70, 0.70] {
        let mut tool = Batch::default();
        clay(&mut tool, Finish::Matte, 0.040, |c| {
            c.limb(
                v(0.0, -0.78, 0.0),
                v(0.0, 0.60, 0.0),
                (0.066, 0.056),
                0.02,
                [186, 126, 76],
            );
        });
        tool.with(Finish::Gloss, |b| {
            if turn < 0.0 {
                b.block(
                    v(0.0, 0.62, 0.0),
                    v(0.58, 0.24, 0.24),
                    Quat::IDENTITY,
                    [146, 168, 184],
                );
            } else {
                // The axe blade widens towards its edge.
                for z in [-0.07_f32, 0.07] {
                    let mut blade = vec![
                        v(-0.02, 0.44, z),
                        v(0.40, 0.30, 0.0),
                        v(0.46, 0.60, 0.0),
                        v(0.40, 0.88, 0.0),
                        v(-0.02, 0.74, z),
                    ];
                    if z < 0.0 {
                        blade.reverse();
                    }
                    b.face(&blade, [186, 206, 216]);
                }
                b.block(
                    v(-0.05, 0.59, 0.0),
                    v(0.22, 0.30, 0.18),
                    Quat::IDENTITY,
                    [120, 142, 160],
                );
            }
        });
        b.stamp(
            tool,
            Transform::from_xyz(0.0, 0.0, turn * 0.12).with_rotation(Quat::from_rotation_z(turn)),
        );
    }
}

fn basket(b: &mut Batch) {
    b.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.0),
            (0.0, 0.42),
            (0.12, 0.50),
            (0.24, 0.54),
            (0.36, 0.60),
            (0.44, 0.61),
            (0.42, 0.54),
            (0.34, 0.50),
        ],
        30,
        |t| {
            if (t * 8.0).fract() < 0.4 {
                [192, 132, 74]
            } else {
                [222, 166, 100]
            }
        },
    );
    b.cord(&ring(0.60, 0.44), 0.050, [176, 116, 64]);
    for (x, z, y, r, tint) in [
        (-0.26, 0.10, 0.50, 0.21, [226, 78, 62]),
        (0.22, 0.18, 0.50, 0.20, [250, 184, 74]),
        (0.02, -0.22, 0.54, 0.23, [162, 190, 84]),
        (-0.02, 0.26, 0.48, 0.16, [236, 132, 62]),
        (0.30, -0.18, 0.48, 0.17, [196, 66, 92]),
    ] {
        clay(b, Finish::Gloss, 0.040, |c| {
            c.egg(v(x, y, z), v(r, r * 0.94, r), 0.01, tint);
        });
        b.leaf(
            v(x, y + r * 0.9, z),
            v(x + 0.14, y + r + 0.08, z),
            Vec3::Y,
            0.10,
            LEAF,
        );
    }
}

fn vases(b: &mut Batch) {
    for (x, z, s, tint, band) in [
        (-0.34, -0.06, 1.0, [66, 146, 152], [250, 220, 160]),
        (0.32, 0.10, 0.82, [222, 112, 74], [64, 52, 66]),
    ] {
        let mut vase = Batch::default();
        vase.lathe(
            Vec3::ZERO,
            &[
                (0.0, 0.17),
                (0.05, 0.17),
                (0.12, 0.13),
                (0.42, 0.33),
                (0.66, 0.36),
                (0.86, 0.26),
                (1.00, 0.13),
                (1.16, 0.13),
                (1.24, 0.20),
                (1.22, 0.10),
            ],
            30,
            |t| {
                if (0.44..0.60).contains(&t) {
                    band
                } else {
                    tint
                }
            },
        );
        for side in [-1.0, 1.0] {
            vase.cord(
                &[
                    v(side * 0.12, 1.12, 0.0),
                    v(side * 0.30, 1.12, 0.0),
                    v(side * 0.38, 0.94, 0.0),
                    v(side * 0.30, 0.76, 0.0),
                ],
                0.038,
                shift(tint, -20),
            );
        }
        b.stamp(
            vase,
            Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(s)),
        );
    }
}

fn blueprint(b: &mut Batch) {
    b.slab(v(0.0, 0.03, 0.0), v(1.40, 0.05, 1.04), [54, 118, 176]);
    b.cord(
        &[v(-0.70, 0.10, -0.53), v(-0.70, 0.10, 0.53)],
        0.095,
        [82, 146, 200],
    );
    let line = [226, 242, 250];
    let house = [
        v(-0.34, 0.07, 0.32),
        v(-0.34, 0.07, -0.06),
        v(0.06, 0.07, -0.36),
        v(0.46, 0.07, -0.06),
        v(0.46, 0.07, 0.32),
        v(-0.34, 0.07, 0.32),
    ];
    b.cord(&house, 0.024, line);
    b.cord(
        &[
            v(-0.42, 0.07, -0.02),
            v(0.06, 0.07, -0.38),
            v(0.54, 0.07, -0.02),
        ],
        0.024,
        line,
    );
    b.cord(
        &[
            v(-0.04, 0.07, 0.32),
            v(-0.04, 0.07, 0.08),
            v(0.16, 0.07, 0.08),
            v(0.16, 0.07, 0.32),
        ],
        0.020,
        line,
    );
}

fn sandals(b: &mut Batch) {
    for (x, z, turn) in [(-0.33, 0.06, 0.10), (0.35, -0.08, -0.08)] {
        let mut shoe = Batch::default();
        let mut sole = Batch::default();
        sole.lathe(
            Vec3::ZERO,
            &[
                (0.0, 0.22),
                (0.03, 0.25),
                (0.10, 0.25),
                (0.12, 0.23),
                (0.12, 0.0),
            ],
            32,
            |t| {
                if t < 0.75 {
                    [142, 90, 58]
                } else {
                    [232, 184, 122]
                }
            },
        );
        shoe.stamp(sole, Transform::from_scale(v(1.0, 1.0, 2.7)));
        for (at, high, tint) in [
            (0.26, 0.20, [232, 112, 78]),
            (-0.02, 0.24, [250, 200, 100]),
            (-0.36, 0.20, [232, 112, 78]),
        ] {
            let arc: Vec<Vec3> = (0..=12)
                .map(|i| {
                    let a = PI * i as f32 / 12.0;
                    v(a.cos() * 0.235, 0.08 + a.sin() * high, at)
                })
                .collect();
            shoe.cord(&arc, 0.042, tint);
        }
        shoe.with(Finish::Gloss, |b| {
            b.gem(v(0.0, 0.34, -0.02), 0.07, 0.05, 0.07, 0.0, GOLD)
        });
        b.stamp(
            shoe,
            Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(turn)),
        );
    }
}

/// A money box in Nili's own shape.
fn savings(b: &mut Batch) {
    let skin = [196, 170, 214];
    clay(b, Finish::Gloss, 0.042, |c| {
        c.egg(v(0.0, 0.52, -0.08), v(0.44, 0.40, 0.56), 0.05, skin)
            .egg(
                v(0.0, 0.56, 0.46),
                v(0.30, 0.26, 0.24),
                0.10,
                shift(skin, 8),
            )
            .egg(
                v(0.0, 0.46, 0.66),
                v(0.27, 0.19, 0.16),
                0.08,
                [226, 190, 214],
            );
        for x in [-1.0, 1.0] {
            c.egg(v(x * 0.19, 0.84, 0.40), v(0.075, 0.085, 0.05), 0.03, skin);
            for z in [-0.36, 0.22] {
                c.limb(
                    v(x * 0.24, 0.30, z),
                    v(x * 0.25, 0.08, z),
                    (0.13, 0.12),
                    0.05,
                    shift(skin, -10),
                );
            }
        }
        c.limb(
            v(-0.13, 0.95, -0.10),
            v(0.13, 0.95, -0.10),
            (0.030, 0.030),
            0.01,
            INK,
        )
        .carve();
    });
    for x in [-1.0, 1.0] {
        b.with(Finish::Gloss, |b| {
            b.gem(v(x * 0.17, 0.66, 0.64), 0.036, 0.048, 0.028, 0.0, INK)
        });
        b.gem(
            v(x * 0.10, 0.53, 0.80),
            0.030,
            0.022,
            0.018,
            0.0,
            [156, 110, 150],
        );
    }
    let mut money = Batch::default();
    coin(&mut money);
    b.stamp(
        money,
        Transform::from_xyz(0.0, 1.12, -0.10).with_scale(Vec3::splat(0.40)),
    );
}

fn toolbox(b: &mut Batch) {
    let wood = [206, 92, 72];
    b.slab(v(0.0, 0.30, 0.0), v(1.24, 0.56, 0.62), wood);
    b.slab(v(0.0, 0.59, 0.0), v(1.12, 0.03, 0.50), [96, 52, 54]);
    b.slab(v(0.0, 0.14, 0.0), v(1.28, 0.07, 0.66), [250, 200, 100]);
    for x in [-0.58, 0.58] {
        b.slab(v(x, 0.62, 0.0), v(0.09, 0.56, 0.16), shift(wood, -20));
    }
    b.cord(
        &[v(-0.60, 0.88, 0.0), v(0.60, 0.88, 0.0)],
        0.055,
        [226, 172, 110],
    );
    // A hammer and a trowel peek out.
    b.beam(v(-0.30, 0.5, 0.10), v(-0.36, 1.06, 0.14), 0.07, OAK);
    b.with(Finish::Gloss, |b| {
        b.block(
            v(-0.37, 1.10, 0.14),
            v(0.36, 0.16, 0.15),
            Quat::from_rotation_z(0.10),
            [150, 172, 188],
        );
        b.block(
            v(0.26, 0.92, 0.12),
            v(0.26, 0.40, 0.03),
            Quat::from_rotation_z(-0.16),
            [190, 208, 218],
        );
    });
}

fn check(b: &mut Batch) {
    clay(b, Finish::Gloss, 0.040, |c| {
        c.limb(
            v(-0.50, 0.02, 0.0),
            v(-0.16, -0.34, 0.0),
            (0.13, 0.13),
            0.03,
            [120, 206, 130],
        )
        .limb(
            v(-0.16, -0.34, 0.0),
            v(0.56, 0.44, 0.0),
            (0.13, 0.13),
            0.03,
            [136, 220, 140],
        );
    });
}

fn wind(b: &mut Batch) {
    for (y, long, size, tint) in [
        (0.26, 0.42, 0.20, [210, 236, 240]),
        (0.0, 0.66, 0.0, [178, 220, 230]),
        (-0.26, 0.26, -0.18, [210, 236, 240]),
    ] {
        let mut line: Vec<Vec3> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                v(-0.78 + t * (long + 0.78), y + (t * 6.0).sin() * 0.03, 0.0)
            })
            .collect();
        if size != 0.0_f32 {
            // The end curls up in a spiral.
            for i in 1..=14 {
                let t = i as f32 / 14.0;
                let a = t * 4.6;
                let r = size.abs() * (1.0 - t * 0.45);
                line.push(v(
                    long + a.sin() * r,
                    y + 0.02 + size.signum() * (size.abs() - a.cos() * r),
                    0.0,
                ));
            }
        }
        b.with(Finish::Gloss, |b| b.cord(&line, 0.062, tint));
    }
}

/// A round medal with a raised star on a ribbon.
fn medal(b: &mut Batch, metal: Tint, ribbon: Tint) {
    for (x, tone) in [(-1.0_f32, 0), (1.0, 14)] {
        for (lift, wide, tint) in [
            (0.0, 0.30, shift(ribbon, tone)),
            (0.02, 0.09, shift(ribbon, tone + 60)),
        ] {
            let (top, low) = (
                v(x * 0.34, 1.34, x * 0.02 - 0.08),
                v(x * 0.05, 0.50, x * 0.02 - 0.08),
            );
            let side = v(wide * 0.5, 0.0, 0.0);
            let deep = Vec3::Z * lift;
            b.face(
                &[
                    top - side + deep,
                    low - side + deep,
                    low + side + deep,
                    top + side + deep,
                ],
                tint,
            );
        }
    }
    let mut disc = Batch::default();
    disc.with(Finish::Gloss, |b| {
        b.lathe(
            v(0.0, -0.06, 0.0),
            &[
                (0.0, 0.0),
                (0.0, 0.52),
                (0.02, 0.57),
                (0.12, 0.57),
                (0.15, 0.53),
                (0.14, 0.45),
                (0.105, 0.42),
                (0.105, 0.0),
            ],
            40,
            |_| metal,
        );
    });
    b.stamp(
        disc,
        Transform::from_rotation(Quat::from_rotation_x(PI / 2.0)),
    );
    let mut mark = Batch::default();
    let points: Vec<Vec3> = (0..10)
        .map(|i| {
            let a = i as f32 / 10.0 * TAU + PI / 2.0;
            let r = if i % 2 == 0 { 0.34 } else { 0.17 };
            v(a.cos() * r, a.sin() * r, 0.04)
        })
        .collect();
    for i in 0..10 {
        let corners = [v(0.0, 0.0, 0.15), points[i], points[(i + 1) % 10]];
        mark.with(Finish::Gloss, |b| {
            b.face(&corners, shift(metal, if i % 2 == 0 { 30 } else { -14 }))
        });
    }
    b.stamp(mark, Transform::IDENTITY);
}
