//! The finds of Nili's album. The game shows them as pictures, so the models are only
//! needed by the photo studio.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use super::{
    mesh::{Batch, Finish, Tint, bake_shade, mix, shift, v},
    play::{BRASS, CREAM, OAK, RED, clay, fish},
};
use crate::{campaign::Region, play::Play};

/// A find for the album, seen from the front (+z).
pub(super) fn find(region: Region, play: Play) -> Mesh {
    let mut b = Batch::default();
    let r = region as usize;
    match play {
        Play::Fishing => {
            let (back, belly, fin, spots): (Tint, Tint, Tint, usize) = [
                ([214, 176, 104], [252, 240, 206], [236, 168, 74], 0),
                ([222, 112, 92], [252, 220, 200], [186, 70, 66], 2),
                ([250, 244, 232], [255, 250, 240], [232, 92, 52], 4),
                ([112, 140, 168], [234, 240, 242], [76, 100, 132], 0),
                ([64, 164, 170], [250, 214, 110], [236, 120, 60], 4),
            ][r];
            fish(&mut b, back, belly, fin, spots);
        }
        Play::Gulls => feather(
            &mut b,
            [
                ([250, 248, 240], [146, 164, 184]),
                ([150, 100, 62], [246, 226, 188]),
                ([255, 252, 246], [214, 62, 60]),
                ([62, 66, 88], [104, 120, 170]),
                ([222, 178, 120], [124, 82, 54]),
            ][r],
        ),
        Play::Hide => toy(&mut b, region),
        Play::Dig => relic(&mut b, region),
        Play::Race => trophy(&mut b, region),
        Play::Dance => stone(&mut b, region),
        Play::Orchard => bloom(&mut b, region),
        Play::Hens => shell(&mut b, region),
    }
    bake_shade(b.mesh(), 0.35, false)
}

fn feather(b: &mut Batch, (vane, tip): (Tint, Tint)) {
    let spine = |t: f32| v(-0.20 + t * 0.42, -0.28 + t * 0.62, (t * PI).sin() * 0.05);
    let line: Vec<Vec3> = (0..=10).map(|n| spine(n as f32 / 10.0)).collect();
    b.cord(&line, 0.011, CREAM);
    let out = v(0.83, -0.56, 0.0);
    for side in [-1.0, 1.0] {
        for n in 0..14 {
            let t = 0.22 + n as f32 / 14.0 * 0.76;
            let wide = 0.135 * ((t - 0.14) * 1.12 * PI).sin().max(0.12);
            let tint = mix(vane, tip, ((t - 0.62) / 0.16).clamp(0.0, 1.0));
            let (a, c) = (spine(t), spine((t + 0.075).min(1.0)));
            let sweep = (spine(1.0) - spine(0.0)) * 0.10;
            let quad = [
                a,
                a + out * (side * wide) + sweep,
                c + out * (side * wide) + sweep,
                c,
            ];
            let back: Vec<Vec3> = quad.iter().rev().copied().collect();
            let tint = shift(tint, if n % 2 == 0 { 0 } else { -9 });
            b.face(&quad, tint);
            b.face(&back, tint);
        }
    }
}

fn toy(b: &mut Batch, region: Region) {
    match region {
        Region::Greece => {
            b.with(Finish::Gloss, |b| {
                b.lathe(
                    v(0.0, -0.25, 0.0),
                    &[
                        (0.0, 0.0),
                        (0.06, 0.03),
                        (0.20, 0.17),
                        (0.29, 0.21),
                        (0.36, 0.19),
                        (0.39, 0.05),
                        (0.52, 0.035),
                        (0.55, 0.0),
                    ],
                    22,
                    |y| {
                        if (0.18..0.25).contains(&y) {
                            CREAM
                        } else if y > 0.38 {
                            BRASS
                        } else {
                            [84, 148, 204]
                        }
                    },
                );
            });
        }
        Region::Rome => b.with(Finish::Gloss, |b| {
            clay(b, 0.024, |c| {
                c.egg(Vec3::ZERO, v(0.24, 0.24, 0.24), 0.02, [214, 108, 74]);
                for n in 0..6 {
                    let a = n as f32;
                    c.blush(
                        v((a * 0.9).cos() * 0.2, a * 0.075 - 0.2, 0.17),
                        v(0.16, 0.030, 0.12),
                        1.0,
                        CREAM,
                    );
                }
            });
            b.gem(
                v(-0.09, 0.12, 0.19),
                0.035,
                0.03,
                0.02,
                0.0,
                [255, 250, 240],
            );
        }),
        Region::Japan => {
            // Folded from one sheet: body, neck, tail and two wings.
            let paper: Tint = [236, 92, 96];
            let both = |b: &mut Batch, corners: [Vec3; 3], tint: Tint| {
                b.face(&corners, tint);
                let [a, c, d] = corners;
                b.face(&[d, c, a], shift(tint, -10));
            };
            for side in [-1.0, 1.0] {
                let z = side * 0.08;
                both(
                    b,
                    [v(-0.12, 0.0, z), v(0.12, 0.0, z), v(0.0, -0.17, 0.0)],
                    paper,
                );
                both(
                    b,
                    [v(0.05, 0.02, z), v(0.10, -0.08, 0.0), v(0.30, 0.30, 0.0)],
                    shift(paper, 16),
                );
                both(
                    b,
                    [v(-0.05, 0.02, z), v(-0.10, -0.08, 0.0), v(-0.34, 0.24, 0.0)],
                    shift(paper, -12),
                );
                both(
                    b,
                    [v(-0.12, 0.0, z), v(0.12, 0.0, z), v(0.0, 0.30, side * 0.34)],
                    shift(paper, if side > 0.0 { 24 } else { -4 }),
                );
            }
            both(
                b,
                [v(0.30, 0.30, 0.0), v(0.26, 0.23, 0.02), v(0.40, 0.22, 0.0)],
                shift(paper, 10),
            );
        }
        Region::Nordic => {
            let pine: Tint = [206, 74, 62];
            clay(b, 0.024, |c| {
                c.egg(v(0.0, 0.0, 0.0), v(0.20, 0.11, 0.095), 0.05, pine)
                    .limb(
                        v(0.12, 0.04, 0.0),
                        v(0.21, 0.24, 0.0),
                        (0.085, 0.060),
                        0.05,
                        pine,
                    )
                    .limb(
                        v(0.20, 0.25, 0.0),
                        v(0.31, 0.19, 0.0),
                        (0.060, 0.043),
                        0.03,
                        pine,
                    );
                for (x, z) in [(-0.13, 0.05), (-0.13, -0.05), (0.12, 0.05), (0.12, -0.05)] {
                    c.limb(
                        v(x, -0.05, z),
                        v(x * 1.1, -0.27, z),
                        (0.045, 0.040),
                        0.02,
                        pine,
                    );
                }
            });
            for n in 0..5 {
                let t = n as f32 / 4.0;
                b.gem(
                    v(0.17 - t * 0.10, 0.33 - t * 0.21, 0.0),
                    0.035,
                    0.05,
                    0.04,
                    t,
                    CREAM,
                );
            }
            for x in [-0.05, 0.03] {
                b.slab(v(x, 0.0, 0.0), v(0.035, 0.235, 0.205), BRASS);
            }
            b.gem(v(0.225, 0.27, 0.052), 0.014, 0.016, 0.01, 0.0, [40, 32, 40]);
            b.beam(v(-0.19, 0.03, 0.0), v(-0.28, -0.12, 0.0), 0.045, CREAM);
        }
        Region::Oasis => {
            let cloth: Tint = [234, 184, 112];
            clay(b, 0.024, |c| {
                c.egg(v(0.0, 0.0, 0.0), v(0.20, 0.12, 0.10), 0.05, cloth)
                    .egg(v(-0.02, 0.12, 0.0), v(0.095, 0.095, 0.075), 0.07, cloth)
                    .limb(
                        v(0.16, 0.0, 0.0),
                        v(0.27, 0.19, 0.0),
                        (0.060, 0.045),
                        0.05,
                        cloth,
                    )
                    .limb(
                        v(0.26, 0.21, 0.0),
                        v(0.35, 0.18, 0.0),
                        (0.052, 0.040),
                        0.03,
                        cloth,
                    );
                for (x, z) in [(-0.12, 0.05), (-0.12, -0.05), (0.12, 0.05), (0.12, -0.05)] {
                    c.limb(v(x, -0.06, z), v(x, -0.28, z), (0.040, 0.036), 0.02, cloth);
                }
            });
            b.slab(v(-0.02, 0.10, 0.0), v(0.14, 0.13, 0.215), [128, 74, 140]);
            b.slab(v(-0.02, 0.045, 0.0), v(0.15, 0.03, 0.235), BRASS);
            for side in [-1.0, 1.0] {
                b.gem(
                    v(0.285, 0.225, side * 0.045),
                    0.014,
                    0.016,
                    0.01,
                    0.0,
                    [46, 34, 40],
                );
            }
        }
    }
}

fn relic(b: &mut Batch, region: Region) {
    let clay_red: Tint = [208, 116, 74];
    match region {
        Region::Greece => {
            b.lathe(
                v(0.0, -0.32, 0.0),
                &[
                    (0.0, 0.0),
                    (0.0, 0.08),
                    (0.05, 0.06),
                    (0.16, 0.16),
                    (0.32, 0.20),
                    (0.42, 0.15),
                    (0.48, 0.07),
                    (0.58, 0.07),
                    (0.62, 0.11),
                    (0.65, 0.11),
                    (0.65, 0.0),
                ],
                24,
                |y| {
                    if (0.22..0.36).contains(&y) || y > 0.60 {
                        [62, 44, 46]
                    } else {
                        clay_red
                    }
                },
            );
            for side in [-1.0, 1.0] {
                b.cord(
                    &[
                        v(side * 0.06, 0.24, 0.0),
                        v(side * 0.19, 0.25, 0.0),
                        v(side * 0.21, 0.12, 0.0),
                        v(side * 0.15, 0.05, 0.0),
                    ],
                    0.022,
                    [62, 44, 46],
                );
            }
        }
        Region::Rome | Region::Oasis => {
            let metal = if region == Region::Rome {
                clay_red
            } else {
                [246, 196, 86]
            };
            b.with(
                if region == Region::Rome {
                    Finish::Matte
                } else {
                    Finish::Gloss
                },
                |b| {
                    clay(b, 0.022, |c| {
                        c.egg(v(0.0, -0.05, 0.0), v(0.20, 0.10, 0.14), 0.05, metal)
                            .limb(
                                v(0.14, -0.05, 0.0),
                                v(0.36, 0.06, 0.0),
                                (0.065, 0.035),
                                0.05,
                                metal,
                            )
                            .egg(v(-0.02, 0.05, 0.0), v(0.11, 0.05, 0.09), 0.04, metal);
                        if region == Region::Oasis {
                            c.egg(v(-0.02, 0.13, 0.0), v(0.035, 0.05, 0.035), 0.03, metal);
                        }
                    });
                    b.cord(
                        &[
                            v(-0.17, 0.02, 0.0),
                            v(-0.33, 0.08, 0.0),
                            v(-0.36, -0.05, 0.0),
                            v(-0.26, -0.13, 0.0),
                            v(-0.16, -0.10, 0.0),
                        ],
                        0.024,
                        metal,
                    );
                    b.frustum(v(0.0, -0.20, 0.0), 0.13, 0.08, 0.07, 18, shift(metal, -16));
                },
            );
            b.with(Finish::Flame, |b| {
                b.gem(
                    v(0.375, 0.13, 0.0),
                    0.040,
                    0.075,
                    0.035,
                    0.0,
                    [255, 186, 84],
                );
            });
            if region == Region::Oasis {
                b.with(Finish::Gloss, |b| {
                    b.gem(
                        v(0.02, -0.04, 0.135),
                        0.045,
                        0.045,
                        0.02,
                        0.0,
                        [70, 176, 190],
                    );
                });
            }
        }
        Region::Japan => {
            b.with(Finish::Gloss, |b| {
                b.lathe(
                    v(0.0, -0.20, 0.0),
                    &[
                        (0.0, 0.0),
                        (0.0, 0.11),
                        (0.05, 0.12),
                        (0.10, 0.21),
                        (0.36, 0.25),
                        (0.37, 0.23),
                        (0.14, 0.19),
                        (0.13, 0.0),
                    ],
                    24,
                    |y| {
                        if y > 0.24 && y < 0.3 {
                            [236, 190, 92]
                        } else if y < 0.12 {
                            [70, 82, 96]
                        } else {
                            [84, 132, 138]
                        }
                    },
                );
                // Mended with gold.
                b.cord(
                    &[
                        v(0.05, 0.16, 0.25),
                        v(0.0, 0.07, 0.235),
                        v(0.05, -0.02, 0.22),
                        v(0.02, -0.10, 0.19),
                    ],
                    0.009,
                    [255, 210, 100],
                );
            });
        }
        Region::Nordic => {
            clay(b, 0.03, |c| {
                c.egg(
                    v(0.0, -0.02, 0.0),
                    v(0.20, 0.31, 0.085),
                    0.05,
                    [140, 148, 152],
                )
                .egg(
                    v(0.03, -0.24, 0.0),
                    v(0.21, 0.08, 0.10),
                    0.06,
                    [116, 140, 92],
                );
            });
            let glow: Tint = [120, 214, 232];
            b.with(Finish::Flame, |b| {
                let z = 0.092;
                for (a, c) in [
                    ((-0.05, 0.16), (-0.05, -0.10)),
                    ((-0.05, 0.15), (0.07, 0.07)),
                    ((-0.05, 0.05), (0.07, -0.02)),
                ] {
                    b.beam(v(a.0, a.1, z), v(c.0, c.1, z), 0.026, glow);
                }
            });
        }
    }
}

fn trophy(b: &mut Batch, region: Region) {
    let twice = |b: &mut Batch, corners: &[Vec3], tint: Tint| {
        b.face(corners, tint);
        let back: Vec<Vec3> = corners.iter().rev().copied().collect();
        b.face(&back, shift(tint, -12));
    };
    match region {
        Region::Greece => {
            // A wreath of olive leaves with a ribbon.
            for n in 0..22 {
                let a = 0.55 + n as f32 / 21.0 * (TAU - 1.1) - FRAC_PI_2;
                let p = v(a.cos() * 0.22, a.sin() * 0.22 + 0.03, 0.0);
                let along = v(-a.sin(), a.cos(), 0.0) * 0.13;
                for side in [-1.0, 1.0] {
                    let out = v(a.cos(), a.sin(), 0.35) * (side * 0.055);
                    b.leaf(p, p + along + out, v(0.0, 0.0, 1.0), 0.045, [112, 152, 84]);
                }
            }
            for side in [-1.0, 1.0] {
                twice(
                    b,
                    &[
                        v(0.0, -0.17, 0.05),
                        v(side * 0.10, -0.36, 0.05),
                        v(side * 0.03, -0.37, 0.05),
                    ],
                    RED,
                );
            }
            b.gem(v(0.0, -0.18, 0.05), 0.055, 0.045, 0.035, 0.0, RED);
        }
        Region::Rome => {
            let ring = |radius: f32| -> Vec<Vec3> {
                (0..=28)
                    .map(|n| {
                        let a = n as f32 / 28.0 * TAU;
                        v(a.cos() * radius, a.sin() * radius, 0.0)
                    })
                    .collect()
            };
            b.cord(&ring(0.27), 0.040, OAK);
            b.cord(&ring(0.305), 0.018, [120, 124, 132]);
            for n in 0..8 {
                let a = n as f32 / 8.0 * TAU;
                let out = v(a.cos(), a.sin(), 0.0);
                b.beam(out * 0.05, out * 0.26, 0.035, shift(OAK, 22));
            }
            b.gem(Vec3::ZERO, 0.075, 0.075, 0.06, 0.0, BRASS);
        }
        Region::Japan => {
            b.beam(
                v(0.0, -0.36, -0.02),
                v(0.0, 0.08, -0.02),
                0.026,
                [206, 168, 100],
            );
            for n in 0..6 {
                let turn = Quat::from_rotation_z(n as f32 / 6.0 * TAU);
                let centre = v(0.0, 0.08, 0.02);
                let p = |x: f32, y: f32, z: f32| centre + turn * v(x, y, z);
                let tint = [[236, 104, 112], [250, 214, 120], [110, 176, 206]][n % 3];
                twice(
                    b,
                    &[p(0.0, 0.0, 0.0), p(0.12, 0.06, 0.06), p(0.0, 0.25, 0.02)],
                    tint,
                );
                twice(
                    b,
                    &[p(0.0, 0.0, 0.0), p(0.12, 0.06, 0.06), p(0.07, 0.0, 0.07)],
                    shift(tint, 18),
                );
            }
            b.gem(v(0.0, 0.08, 0.09), 0.035, 0.035, 0.03, 0.0, BRASS);
        }
        Region::Nordic => {
            b.beam(v(-0.22, -0.36, 0.0), v(-0.22, 0.32, 0.0), 0.035, OAK);
            b.gem(v(-0.22, 0.34, 0.0), 0.04, 0.05, 0.04, 0.0, BRASS);
            for n in 0..5 {
                let (x0, x1) = (-0.20 + n as f32 * 0.10, -0.10 + n as f32 * 0.10);
                let wave = |x: f32| (x * 13.0).sin() * 0.035;
                let half = |x: f32| 0.17 - (x + 0.20) * 0.32;
                twice(
                    b,
                    &[
                        v(x0, 0.10 - half(x0), wave(x0)),
                        v(x1, 0.10 - half(x1), wave(x1)),
                        v(x1, 0.10 + half(x1), wave(x1)),
                        v(x0, 0.10 + half(x0), wave(x0)),
                    ],
                    [[64, 110, 156], [246, 240, 224]][n % 2],
                );
            }
        }
        Region::Oasis => {
            for n in 0..9 {
                let (a, c) = (n as f32 / 9.0, (n + 1) as f32 / 9.0);
                let line = |t: f32| {
                    v(
                        -0.28 + t * 0.56,
                        0.16 - (t * PI).sin() * 0.14,
                        (t * 9.0).sin() * 0.05,
                    )
                };
                let drop = |t: f32| v(0.0, 0.30 + (t * 7.0).sin() * 0.05, 0.0);
                let tint = [[150, 80, 158], [234, 178, 82], [66, 160, 164]][n % 3];
                twice(
                    b,
                    &[line(a) - drop(a), line(c) - drop(c), line(c), line(a)],
                    tint,
                );
                b.gem(line(a) - drop(a), 0.018, 0.03, 0.018, 0.0, BRASS);
            }
        }
    }
}

fn stone(b: &mut Batch, region: Region) {
    b.with(Finish::Gloss, |b| match region {
        Region::Greece => clay(b, 0.026, |c| {
            c.egg(v(0.0, 0.0, 0.0), v(0.25, 0.17, 0.10), 0.06, [104, 206, 186])
                .egg(
                    v(0.10, 0.09, 0.0),
                    v(0.13, 0.11, 0.08),
                    0.09,
                    [130, 222, 198],
                )
                .blush(
                    v(-0.10, 0.06, 0.10),
                    v(0.10, 0.05, 0.06),
                    0.9,
                    [226, 252, 244],
                );
        }),
        Region::Rome => {
            for x in 0..4 {
                for y in 0..4 {
                    let sun = (x as f32 - 1.5).hypot(y as f32 - 1.5);
                    let tint: Tint = if sun < 1.0 {
                        [246, 196, 82]
                    } else if (x + y) % 2 == 0 {
                        [62, 116, 168]
                    } else {
                        [214, 104, 78]
                    };
                    b.slab(
                        v((x as f32 - 1.5) * 0.125, (y as f32 - 1.5) * 0.125, 0.04),
                        v(0.110, 0.110, 0.05),
                        tint,
                    );
                }
            }
            b.slab(Vec3::ZERO, v(0.54, 0.54, 0.05), [238, 226, 200]);
        }
        Region::Japan => {
            // A ring of jade, turned on the lathe and set upright.
            let mut ring = Batch::default();
            ring.with(Finish::Gloss, |b| {
                b.lathe(
                    Vec3::ZERO,
                    &[
                        (-0.045, 0.09),
                        (-0.045, 0.21),
                        (-0.02, 0.24),
                        (0.02, 0.24),
                        (0.045, 0.21),
                        (0.045, 0.09),
                        (0.0, 0.075),
                        (-0.045, 0.09),
                    ],
                    26,
                    |_| [112, 190, 142],
                );
            });
            b.stamp(
                ring,
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            );
            b.cord(
                &[
                    v(0.0, 0.12, 0.03),
                    v(0.02, 0.26, 0.04),
                    v(-0.03, 0.36, 0.02),
                ],
                0.016,
                RED,
            );
        }
        Region::Nordic => clay(b, 0.024, |c| {
            c.egg(v(0.0, 0.0, 0.0), v(0.20, 0.235, 0.13), 0.05, [246, 166, 48])
                .egg(
                    v(0.09, -0.10, 0.02),
                    v(0.12, 0.10, 0.10),
                    0.08,
                    [232, 134, 34],
                )
                .blush(
                    v(-0.06, 0.09, 0.12),
                    v(0.09, 0.10, 0.07),
                    0.9,
                    [255, 226, 134],
                )
                .blush(
                    v(0.04, -0.02, 0.13),
                    v(0.035, 0.045, 0.05),
                    1.0,
                    [96, 52, 26],
                );
        }),
        Region::Oasis => {
            for n in 0..13 {
                let a = n as f32 * 2.399;
                let lift = n as f32 / 13.0;
                let turn = Quat::from_rotation_z(a) * Quat::from_rotation_x(0.35 + lift * 0.9);
                let mut petal = Batch::default();
                petal.gem(
                    v(0.0, 0.12, 0.0),
                    0.115,
                    0.13,
                    0.022,
                    0.0,
                    shift([226, 170, 128], (lift * 34.0) as i16 - 12),
                );
                b.stamp(
                    petal,
                    Transform::from_rotation(turn).with_scale(Vec3::splat(1.25 - lift * 0.5)),
                );
            }
        }
    });
}

fn bloom(b: &mut Batch, region: Region) {
    let (petal, heart, count, wide): (Tint, Tint, usize, f32) = [
        ([232, 72, 56], [54, 38, 44], 5, 0.125),
        ([238, 122, 146], [250, 206, 104], 11, 0.085),
        ([255, 200, 214], [236, 118, 150], 5, 0.100),
        ([196, 122, 186], [252, 226, 240], 8, 0.050),
        ([255, 252, 240], [250, 210, 92], 6, 0.068),
    ][region as usize];
    b.cord(
        &[
            v(0.05, -0.38, -0.05),
            v(-0.02, -0.18, -0.03),
            v(0.0, 0.05, 0.0),
        ],
        0.016,
        [96, 146, 78],
    );
    for side in [-1.0, 1.0] {
        b.leaf(
            v(0.0, -0.22, -0.03),
            v(side * 0.20, -0.12, 0.02),
            v(0.0, 0.3, 1.0),
            0.07,
            [112, 166, 84],
        );
    }
    let mut flower = |at: Vec3, size: f32| {
        clay(b, 0.022, |c| {
            for ring in 0..if count > 8 { 2 } else { 1 } {
                let reach = if ring == 0 { 0.150 } else { 0.080 };
                for n in 0..count {
                    let a = (n as f32 + ring as f32 * 0.5) / count as f32 * TAU + 0.3;
                    let out = v(a.cos(), a.sin(), 0.0);
                    c.turned_egg(
                        at + (out * reach + Vec3::Z * (0.02 + ring as f32 * 0.04)) * size,
                        v(wide * 1.15, wide, 0.030) * size,
                        Quat::from_rotation_z(a) * Quat::from_rotation_y(-0.35),
                        0.010,
                        shift(petal, (n % 2) as i16 * 10 - ring as i16 * 14),
                    );
                }
            }
            c.egg(
                at + Vec3::Z * 0.045 * size,
                v(0.055, 0.055, 0.040) * size,
                0.01,
                heart,
            );
        });
    };
    if region == Region::Nordic {
        for (x, y, size) in [
            (0.0, 0.20, 0.55),
            (-0.12, 0.08, 0.62),
            (0.12, 0.05, 0.62),
            (0.0, -0.05, 0.7),
        ] {
            flower(v(x, y, 0.02), size);
        }
    } else {
        flower(v(0.0, 0.10, 0.02), 1.15);
    }
}

fn shell(b: &mut Batch, region: Region) {
    let (light, dark): (Tint, Tint) = [
        ([255, 226, 206], [236, 150, 130]),
        ([252, 214, 168], [222, 126, 88]),
        ([250, 236, 214], [176, 120, 96]),
        ([92, 104, 150], [44, 50, 84]),
        ([222, 190, 150], [150, 104, 72]),
    ][region as usize];
    match region {
        Region::Greece | Region::Rome | Region::Nordic => {
            // A ribbed fan; mussels are slim and nearly smooth.
            let (ribs, open, tall) = match region {
                Region::Nordic => (7, 0.55, 0.50),
                Region::Rome => (11, 1.25, 0.46),
                _ => (9, 0.95, 0.44),
            };
            let root = v(0.0, -0.22, 0.0);
            b.with(Finish::Gloss, |b| {
                clay(b, 0.024, |c| {
                    for n in 0..ribs {
                        let t = n as f32 / (ribs - 1) as f32 * 2.0 - 1.0;
                        let a = t * open;
                        let long = tall * (1.0 - t * t * 0.22);
                        let tip = root + v(a.sin() * long, a.cos() * long, 0.02);
                        let bulge = root.lerp(tip, 0.6) + Vec3::Z * 0.09 * (1.0 - t * t * 0.7);
                        let tint = if n % 2 == 0 {
                            light
                        } else {
                            mix(light, dark, 0.45)
                        };
                        c.limb(root, bulge, (0.030, 0.052), 0.018, mix(tint, dark, 0.35))
                            .limb(bulge, tip, (0.052, 0.040), 0.018, tint);
                    }
                    c.egg(root, v(0.10, 0.045, 0.04), 0.03, dark);
                });
            });
        }
        Region::Japan | Region::Oasis => {
            let turns = 2.6;
            b.with(Finish::Gloss, |b| {
                clay(b, 0.022, |c| {
                    for n in 0..38 {
                        let t = n as f32 / 37.0;
                        let a = t * turns * TAU;
                        let far = 0.02 + t * 0.20;
                        let rise = if region == Region::Japan {
                            (1.0 - t) * 0.16
                        } else {
                            0.0
                        };
                        let tint = if n % 3 == 0 { dark } else { light };
                        c.egg(
                            v(a.cos() * far, a.sin() * far, rise),
                            Vec3::splat(0.030 + t * 0.062),
                            0.014,
                            tint,
                        );
                    }
                });
            });
        }
    }
}
