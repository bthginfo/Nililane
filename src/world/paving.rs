//! The street under Nili's feet. Every region lays its own floor: Greek flagstones,
//! Roman basalt, a Japanese garden path in gravel, northern planks, oasis brick.

use bevy::prelude::*;

use crate::campaign::Region;

use super::{
    adventure::value_noise,
    mesh::{Batch, Finish, Grain, Tint, mix, rgba, shift, v},
};

/// Half the width of the paved street.
pub(super) const HALF: f32 = 1.66;
/// The top of the paving; feet, wheels and coins stand on it.
const TOP: f32 = 0.046;
const BED: f32 = 0.016;

/// A worn stone: its rim falls off softly on all sides.
fn stone(b: &mut Batch, corners: [Vec2; 4], top: f32, tint: Tint) {
    let middle = corners.iter().sum::<Vec2>() / 4.0;
    let paint = rgba(tint, Finish::Matte.alpha());
    let rim = rgba(shift(tint, -16), Finish::Matte.alpha());
    let mut points = Vec::with_capacity(8);
    for p in corners {
        points.push((v(p.x, BED, p.y), rim));
    }
    for p in corners {
        let inward = (middle - p).normalize_or_zero() * 0.034;
        points.push((v(p.x + inward.x, top, p.y + inward.y), paint));
    }
    let mut faces = vec![[4, 6, 5], [4, 7, 6]];
    for i in 0..4_u32 {
        let j = (i + 1) % 4;
        faces.push([i, 4 + i, 4 + j]);
        faces.push([i, 4 + j, j]);
    }
    b.smooth(&points, &faces);
}

/// Four corners around `at`, each pushed about a little. Clockwise from above.
fn chipped(at: Vec2, size: Vec2, wear: f32, grain: &mut Grain) -> [Vec2; 4] {
    [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(x, z)| {
        at + Vec2::new(x, z) * size + Vec2::new(grain.span(-wear, wear), grain.span(-wear, wear))
    })
}

/// How a region paves: the row depth, the stone length and how uneven it is.
struct Style {
    rows: usize,
    length: (f32, f32),
    gap: f32,
    wear: f32,
    /// How often a stone is missing at the edge of the street.
    frayed: f32,
    tones: [Tint; 3],
    joint: Tint,
}

fn style(region: Region, chapter: usize) -> Style {
    let turn = (chapter % 5) as i16 * 3 - 6;
    let tones = |tones: [Tint; 3]| tones.map(|tone| shift(tone, turn));
    match region {
        Region::Greece => Style {
            rows: 8,
            length: (0.36, 0.72),
            gap: 0.030,
            wear: 0.026,
            frayed: 0.34,
            tones: tones([[226, 206, 172], [212, 188, 152], [234, 219, 190]]),
            joint: [174, 150, 112],
        },
        Region::Rome => Style {
            rows: 7,
            length: (0.40, 0.66),
            gap: 0.034,
            wear: 0.040,
            frayed: 0.22,
            tones: tones([[158, 150, 146], [141, 137, 138], [178, 166, 154]]),
            joint: [124, 112, 98],
        },
        Region::Japan => Style {
            rows: 5,
            length: (0.62, 1.10),
            gap: 0.045,
            wear: 0.012,
            frayed: 0.0,
            tones: tones([[190, 188, 180], [174, 175, 170], [204, 199, 186]]),
            joint: [150, 146, 126],
        },
        Region::Nordic => Style {
            rows: 1,
            length: (0.21, 0.29),
            gap: 0.018,
            wear: 0.008,
            frayed: 0.0,
            tones: tones([[172, 140, 106], [152, 124, 97], [186, 158, 124]]),
            joint: [104, 86, 68],
        },
        Region::Oasis => Style {
            rows: 11,
            length: (0.42, 0.56),
            gap: 0.022,
            wear: 0.012,
            frayed: 0.42,
            tones: tones([[214, 164, 118], [198, 144, 102], [226, 182, 136]]),
            joint: [172, 126, 88],
        },
    }
}

/// Lays the street from `from` to `to` along x.
pub(super) fn street(b: &mut Batch, region: Region, chapter: usize, from: f32, to: f32) {
    let mut grain = Grain::new(9_091 + chapter as u32 * 613);
    let style = style(region, chapter);
    let seed = chapter as u32 * 71 + 13;
    bed(b, from, to, style.joint, seed);
    let depth = HALF * 2.0 / style.rows as f32;
    for row in 0..style.rows {
        let z = -HALF + (row as f32 + 0.5) * depth;
        let outer = row == 0 || row + 1 == style.rows;
        // Japan keeps raked gravel left and right of a stone path.
        if region == Region::Japan && outer {
            pebbles(b, z, from, to, &mut grain);
            continue;
        }
        let mut x = from + grain.span(0.0, style.length.0);
        while x < to {
            let length = grain.span(style.length.0, style.length.1);
            let at = Vec2::new(x + length * 0.5, z);
            x += length;
            if outer && grain.get() < style.frayed {
                continue;
            }
            // Neighbouring stones share their weathering, so no chessboard appears.
            let worn = value_noise(at * 0.62, seed);
            let tone = if worn < 0.5 {
                mix(style.tones[1], style.tones[0], worn * 2.0)
            } else {
                mix(style.tones[0], style.tones[2], worn * 2.0 - 1.0)
            };
            let tone = shift(tone, grain.span(-9.0, 9.0) as i16);
            let tone = match region {
                // A band of blue glaze runs along the oasis street.
                Region::Oasis if row == 2 || row == 8 => {
                    if grain.get() < 0.22 {
                        [86, 158, 156]
                    } else {
                        shift(tone, 10)
                    }
                }
                Region::Greece if grain.get() < 0.035 => [160, 178, 186],
                _ => tone,
            };
            let size = Vec2::new(length - style.gap, depth - style.gap);
            let top = TOP - grain.span(0.0, 0.010);
            stone(b, chipped(at, size, style.wear, &mut grain), top, tone);
            if region == Region::Nordic {
                for side in [-1.0, 1.0] {
                    b.gem(
                        v(at.x, TOP, side * (HALF - 0.22)),
                        0.022,
                        0.010,
                        0.022,
                        0.0,
                        [84, 78, 74],
                    );
                }
            }
        }
    }
    curb(b, region, from, to, &mut grain);
}

/// The ground between the stones, with a soft edge instead of a ruler line.
fn bed(b: &mut Batch, from: f32, to: f32, joint: Tint, seed: u32) {
    let steps = ((to - from) / 0.42).ceil() as usize;
    let mut points = Vec::with_capacity((steps + 1) * 4);
    let mut faces = Vec::with_capacity(steps * 6);
    for i in 0..=steps {
        let x = from + (to - from) * i as f32 / steps as f32;
        for (k, z) in [-1.0_f32, -0.72, 0.72, 1.0].into_iter().enumerate() {
            let rim = k == 0 || k == 3;
            let wander = if rim {
                value_noise(Vec2::new(x * 1.3, z * 9.0), seed) * 0.26 - 0.05
            } else {
                0.0
            };
            let y = if rim { 0.002 } else { BED + 0.006 };
            points.push((
                v(x, y, z * (HALF + 0.03) + wander * z),
                rgba(joint, Finish::Ground.alpha()),
            ));
        }
        if i > 0 {
            let (a, c) = ((i as u32 - 1) * 4, i as u32 * 4);
            for k in 0..3 {
                faces.push([a + k, a + k + 1, c + k + 1]);
                faces.push([a + k, c + k + 1, c + k]);
            }
        }
    }
    b.smooth(&points, &faces);
}

/// Raked gravel with a few round stones.
fn pebbles(b: &mut Batch, z: f32, from: f32, to: f32, grain: &mut Grain) {
    let mut x = from;
    while x < to {
        x += grain.span(0.10, 0.34);
        let size = grain.span(0.035, 0.080);
        b.gem(
            v(x, 0.024, z + grain.span(-0.24, 0.24)),
            size,
            size * 0.42,
            size * 0.86,
            x,
            shift([196, 192, 178], grain.span(-22.0, 18.0) as i16),
        );
    }
}

/// Uneven curb stones; here and there one has sunk in or gone missing.
fn curb(b: &mut Batch, region: Region, from: f32, to: f32, grain: &mut Grain) {
    let tint: Tint = match region {
        Region::Greece => [238, 226, 200],
        Region::Rome => [212, 196, 172],
        Region::Japan => [158, 160, 152],
        Region::Nordic => [128, 98, 74],
        Region::Oasis => [230, 196, 150],
    };
    for side in [-1.0, 1.0] {
        let mut x = from;
        while x < to {
            let length = grain.span(0.34, 0.74);
            let gone = grain.get() < 0.10;
            if !gone {
                b.block(
                    v(
                        x + length * 0.5,
                        0.040 + grain.span(-0.014, 0.008),
                        side * (HALF + 0.085) + grain.span(-0.018, 0.018),
                    ),
                    v(length - 0.035, 0.085, 0.135),
                    Quat::from_rotation_y(grain.span(-0.035, 0.035)),
                    shift(tint, grain.span(-12.0, 8.0) as i16),
                );
            }
            x += length;
        }
    }
}

/// The trodden ground of a building plot. It rises gently out of the lawn and frays at
/// the edges; wooden pegs mark the corners.
pub(super) fn plot(b: &mut Batch, at: Vec3, yard: Tint, grass: Tint, seed: u32) {
    const N: usize = 12;
    let (half_x, half_z) = (1.40, 1.22);
    let mut points = Vec::with_capacity((N + 1) * (N + 1));
    let mut faces = Vec::with_capacity(N * N * 2);
    for j in 0..=N {
        for i in 0..=N {
            let q = Vec2::new(i as f32 / N as f32, j as f32 / N as f32) * 2.0 - Vec2::ONE;
            let p = Vec2::new(at.x + q.x * half_x, at.z + q.y * half_z);
            // 0 in the middle, 1 at the rim of a rounded square.
            let rim = (q.x.powi(4) + q.y.powi(4)).powf(0.25);
            let ragged = value_noise(p * 2.3, seed) * 0.34 + value_noise(p * 0.9, seed + 7) * 0.22;
            let green = ((rim + ragged - 1.02) / 0.26).clamp(0.0, 1.0);
            let y = 0.034 * (1.0 - ((rim - 0.62) / 0.36).clamp(0.0, 1.0));
            let tone = (value_noise(p * 1.5, seed + 3) - 0.5) * 20.0;
            let tint = mix(shift(yard, tone as i16), grass, green);
            points.push((v(p.x, y + 0.004, p.y), rgba(tint, Finish::Ground.alpha())));
            if i < N && j < N {
                let k = |i: usize, j: usize| (j * (N + 1) + i) as u32;
                faces.push([k(i, j), k(i, j + 1), k(i + 1, j + 1)]);
                faces.push([k(i, j), k(i + 1, j + 1), k(i + 1, j)]);
            }
        }
    }
    b.smooth(&points, &faces);
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let foot = at + v(x * 1.31, 0.0, z * 1.10);
            b.frustum(foot, 0.032, 0.026, 0.16, 6, [142, 104, 72]);
            b.gem(
                foot + v(0.0, 0.165, 0.0),
                0.030,
                0.020,
                0.030,
                0.0,
                [226, 204, 164],
            );
        }
    }
}

/// Stepping stones from the street to the door.
pub(super) fn steps(b: &mut Batch, x: f32, side: f32, region: Region, grain: &mut Grain) {
    let tint = style(region, 2).tones[2];
    for (n, shift_x) in [(0, -0.20), (1, 0.16), (2, -0.10)] {
        let at = Vec2::new(
            x + shift_x + grain.span(-0.04, 0.04),
            side * (HALF + 0.24 + n as f32 * 0.23),
        );
        let size = Vec2::new(grain.span(0.30, 0.42), grain.span(0.17, 0.22));
        let tone = shift(tint, grain.span(-10.0, 8.0) as i16);
        stone(b, chipped(at, size, 0.028, grain), TOP + 0.004, tone);
    }
}
