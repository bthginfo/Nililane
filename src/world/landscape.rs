use crate::{
    adventure::terrain::unit,
    campaign::Region,
    layout::{Layout, Shore, lot_id},
};
use bevy::prelude::*;

use super::{
    LOT_STEP,
    adventure::value_noise,
    buildings::{
        BLUE, CREAM, GOLD, IVORY, MARBLE, OAK, TEAL, amphora, column, cypress, flowerpot, olive,
    },
    lot_position,
    mesh::{Batch, Grain, Tint, mix, rgba, shift, v},
};

const LANDING_CENTER: f32 = 6.95;
const LANDING_DEPTH: f32 = 0.65;
pub(super) const LANDING_EDGE: f32 = LANDING_CENTER + LANDING_DEPTH * 0.5;
pub(super) const WATER_LEVEL: f32 = -0.442;
/// The sea shader knows the shore up to this distance; must match `water.wgsl`.
pub(super) const SHORE_REACH: f32 = 8.0;
pub(super) const WAKE_LEVEL: f32 = WATER_LEVEL + 0.025;

pub fn quay(layout: Layout) -> f32 {
    lot_position(layout.dock(), layout.width()).x + 1.78
}

/// The corners of the harbour island, clockwise from above.
fn coast(layout: Layout, grain: &mut Grain) -> [Vec2; 12] {
    let wide = layout.width() as f32 * LOT_STEP * 0.5 + 2.6;
    [
        (-wide - 0.7, -3.4),
        (-wide + 0.6, -5.6),
        (-wide * 0.53, -6.8),
        (wide * 0.22, -6.3),
        (wide * 0.80, -6.64),
        (wide + 0.65, -4.5),
        (wide + 0.25, 1.2),
        (wide - 0.25, 3.8),
        (wide * 0.52, 4.2),
        (-wide * 0.48, 4.55),
        (-wide + 0.33, 3.79),
        (-wide - 0.7, 1.2),
    ]
    .map(|(x, z)| {
        let normalized = x / wide;
        let (x, z) = match layout.shore {
            Shore::Cove if z > 2.0 => (x, z + normalized.abs() * 0.86),
            Shore::Headland if x < 0.0 => {
                (x - 1.35 * normalized.abs(), z + 0.62 * normalized.abs())
            }
            Shore::Terrace if z < -3.0 => (x, z - 2.05 * (1.0 - normalized.abs().min(1.0))),
            Shore::Lagoon if z > 2.0 => (x, z + 1.73 * (1.0 - normalized.abs().min(1.0))),
            _ => (x, z),
        };
        let waterfront = if z > 2.0 { 0.83 } else { 0.0 };
        (
            x + grain.span(-0.23, 0.24),
            z + waterfront + grain.span(-0.16, 0.19),
        )
    })
    .map(|(x, z)| Vec2::new(x, z))
}

/// Rounds the corners off into small bays and points.
fn shoreline(corners: &[Vec2; 12]) -> Vec<Vec2> {
    const STEPS: usize = 7;
    let n = corners.len();
    (0..n * STEPS)
        .map(|i| {
            let (corner, t) = (i / STEPS, (i % STEPS) as f32 / STEPS as f32);
            let [a, b, c, d] = [n - 1, 0, 1, 2].map(|k| corners[(corner + k) % n]);
            let smooth = 0.5
                * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            let nook = value_noise(smooth * 0.9, 77) - 0.5;
            smooth * (1.0 + nook * 0.022)
        })
        .collect()
}

/// Distance from the shoreline, positive on the water.
fn offshore(shore: &[Vec2], p: Vec2) -> f32 {
    let mut inside = false;
    let mut near = f32::MAX;
    for (i, &a) in shore.iter().enumerate() {
        let b = shore[(i + 1) % shore.len()];
        let along = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
        near = near.min(p.distance_squared(a + (b - a) * along));
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    near.sqrt() * if inside { -1.0 } else { 1.0 }
}

pub fn terrain(layout: Layout, chapter: usize) -> Mesh {
    let columns = layout.width();
    let mut b = Batch::default();
    let region = Region::of(chapter);
    let roman = region == Region::Rome;
    let japan = region == Region::Japan;
    let nordic = region == Region::Nordic;
    let oasis = region == Region::Oasis;
    let mut grain = Grain::new(401 + chapter as u32 * 4051);
    let wide = columns as f32 * LOT_STEP * 0.5 + 2.6;
    let coast = shoreline(&coast(layout, &mut grain));
    let (earth, edge) = if oasis {
        let earth = super::oasis::paving(2, 1, chapter);
        (shift(earth, -13), shift(earth, -46))
    } else if nordic {
        let earth = super::nordic::paving(2, 1, chapter);
        (shift(earth, -16), shift(earth, -53))
    } else if japan {
        let earth = super::japan::paving(2, 1, chapter);
        (shift(earth, -13), shift(earth, -54))
    } else if roman {
        let earth = [
            [176, 151, 124],
            [163, 159, 134],
            [174, 150, 132],
            [182, 159, 143],
            [166, 148, 133],
            [188, 165, 133],
        ][chapter % 6];
        (earth, shift(earth, -39))
    } else {
        let earth = [
            [184, 168, 123],
            [164, 164, 112],
            [187, 160, 135],
            [173, 169, 140],
            [186, 174, 119],
            [177, 162, 139],
            [168, 151, 130],
            [186, 172, 145],
        ][chapter % 8];
        (earth, shift(earth, -39))
    };
    let grass = match region {
        Region::Greece => [146, 160, 98],
        Region::Rome => [139, 157, 97],
        Region::Japan => [121, 153, 103],
        Region::Nordic => [119, 146, 107],
        Region::Oasis => [184, 162, 104],
    };
    island(&mut b, &coast, earth, grass, edge, chapter as u32);
    let ramp = lot_position(0, columns).x - 2.25;
    let steps = ((wide - ramp) / 0.52) as usize;
    for i in 0..steps {
        let x = ramp + i as f32 * 0.52;
        for row in 0..10 {
            let pz = -1.49 + row as f32 * 0.33;
            let palette = [
                [209, 177, 135],
                [224, 195, 150],
                [197, 167, 134],
                [227, 202, 163],
            ];
            b.slab(
                v(x + grain.span(-0.008, 0.008), 0.021, pz),
                v(0.501, grain.span(0.037, 0.054), 0.316),
                if oasis {
                    super::oasis::paving(i, row, chapter)
                } else if nordic {
                    super::nordic::paving(i, row, chapter)
                } else if japan {
                    super::japan::paving(i, row, chapter)
                } else if roman {
                    super::roman::paving(i, row)
                } else {
                    palette[(i * 19 + row * 3) % palette.len()]
                },
            );
        }
        for sign in [-1.0, 1.0] {
            b.slab(
                v(x, 0.055, sign * 1.71),
                v(0.51, 0.09, 0.13),
                shift(CREAM, 6),
            );
        }
    }

    for row in 0..2 {
        for col in 0..layout.row(row) {
            let p = lot_position(lot_id(row, col), columns);
            let borders = if oasis {
                [184, 130, 92]
            } else if nordic {
                [153, 153, 138]
            } else if japan {
                [176, 166, 145]
            } else {
                [206, 177, 132]
            };
            let yard = if oasis {
                [229, 185, 135]
            } else if nordic {
                [187, 181, 156]
            } else if japan {
                [201, 187, 157]
            } else {
                [220, 192, 151]
            };
            b.slab(p.with_y(0.021), v(2.84, 0.048, 2.44), borders);
            b.slab(p.with_y(0.040), v(2.65, 0.036, 2.21), yard);
            let path_z = if row == 0 { -1.79 } else { 1.83 };
            for n in 0..3 {
                b.slab(
                    v(p.x + (n as f32 - 1.0) * 0.25, 0.042, path_z),
                    v(0.225, 0.055, 0.28),
                    MARBLE,
                );
            }
            for sign in [-1.0, 1.0] {
                let x = p.x + 1.29 * sign;
                let z = p.z + 1.02;
                b.slab(v(x, 0.077, z), v(0.24, 0.037, 0.064), IVORY);
                b.slab(
                    v(x + 0.11 * sign, 0.077, z - 0.09),
                    v(0.064, 0.037, 0.225),
                    IVORY,
                );
            }
            if col + 1 < layout.row(row) {
                let p = v(p.x + LOT_STEP / 2.0, 0.01, p.z + 0.57);
                meadow(&mut b, p, 0.29, &mut grain);
            }
        }
    }
    for row in 0..2 {
        for col in layout.row(row)..columns {
            let at = lot_position(lot_id(row, col), columns);
            if oasis {
                super::oasis::garden(&mut b, at, chapter, &mut grain);
            } else if nordic {
                super::nordic::garden(&mut b, at, chapter, &mut grain);
            } else if japan {
                super::japan::garden(&mut b, at, chapter, &mut grain);
            } else {
                shore_garden(&mut b, at, roman, chapter + row + col, &mut grain);
            }
        }
    }
    for n in 0..90 {
        let x = grain.span(-wide + 0.8, wide - 0.63);
        let z = if n % 3 == 0 {
            grain.span(4.25, 4.56)
        } else {
            grain.span(-5.16, -3.62)
        };
        meadow(&mut b, v(x, 0.018, z), grain.span(0.14, 0.49), &mut grain);
    }
    promenade_wall(&mut b, wide, quay(layout));
    harbor(&mut b, quay(layout));
    if oasis {
        super::oasis::bank(&mut b, wide, chapter, &mut grain);
    } else if nordic {
        super::nordic::bank(&mut b, wide, chapter, &mut grain);
    } else if japan {
        super::japan::bank(&mut b, wide, chapter, &mut grain);
    } else if roman {
        super::roman::skyline(&mut b, wide, chapter, &mut grain);
        super::roman::quay_landmark(&mut b, -wide + 1.28, chapter);
        super::roman::quay_landmark(&mut b, wide - 1.45, chapter + 1);
    } else {
        sculpt_terraces(&mut b, wide, chapter, &mut grain);
        plaza(&mut b, -wide + 1.23, chapter);
    }
    market_rope(&mut b, -wide + 1.32, 1.0, -wide + 3.5, 1.04);
    market_rope(&mut b, wide - 3.44, -1.22, wide - 1.12, -1.28);
    b.mesh()
}

fn island(b: &mut Batch, shore: &[Vec2], earth: Tint, grass: Tint, cliff: Tint, seed: u32) {
    const RINGS: [f32; 10] = [0.0, 0.28, 0.46, 0.58, 0.68, 0.77, 0.85, 0.92, 0.97, 1.0];
    let n = shore.len();
    let mut corners = Vec::with_capacity(n * RINGS.len());
    let mut triangles = Vec::new();
    for (ring, &t) in RINGS.iter().enumerate() {
        for (i, &edge) in shore.iter().enumerate() {
            let p = edge * t;
            // Grass gathers behind the houses and at the ends of the street.
            let away =
                ((p.y.abs() - 3.3) * 0.9).max((edge.length() * t - edge.length() + 1.6) * 0.8);
            let patch = value_noise(p * 0.55, seed * 31 + 5) * 0.75
                + value_noise(p * 1.7, seed * 17 + 9) * 0.25;
            let green = ((patch - 0.40) * 3.2).clamp(0.0, 1.0) * away.clamp(0.0, 1.0);
            let tone = (value_noise(p * 1.1, seed + 3) - 0.5) * 15.0;
            let worn = if ring + 1 == RINGS.len() { -12.0 } else { 0.0 };
            let tint = shift(mix(earth, grass, green * 0.92), (tone + worn) as i16);
            corners.push((v(p.x, 0.0, p.y), rgba(tint, 1.0)));
            if ring + 1 < RINGS.len() {
                let at = |ring: usize, i: usize| (ring * n + i % n) as u32;
                // The shoreline runs clockwise from above, so these face the sky.
                triangles.push([at(ring, i), at(ring + 1, i + 1), at(ring + 1, i)]);
                if ring > 0 {
                    triangles.push([at(ring, i), at(ring, i + 1), at(ring + 1, i + 1)]);
                }
            }
        }
    }
    b.smooth(&corners, &triangles);
    // Layered rock below the lawn, with uneven courses.
    let layers = [
        (1.0, 0.0),
        (1.006, -0.07),
        (0.997, -0.21),
        (1.013, -0.34),
        (1.020, -0.66),
    ];
    let point = |i: usize, layer: usize| {
        let (out, y) = layers[layer];
        let edge = shore[i % n];
        let rough = if layer == 0 {
            0.0
        } else {
            unit((i % n) as u32 * 131 + layer as u32 * 977 + seed) - 0.5
        };
        let p = edge * (out + rough * 0.012);
        v(p.x, y + rough * 0.05, p.y)
    };
    for i in 0..n {
        for layer in 0..layers.len() - 1 {
            let tone = [14, -4, -15, -29][layer] + (i * 13 + layer * 7) as i16 % 11 - 5;
            b.face(
                &[
                    point(i, layer),
                    point(i + 1, layer),
                    point(i + 1, layer + 1),
                    point(i, layer + 1),
                ],
                shift(cliff, tone),
            );
        }
    }
    // A narrow beach that runs out under the water.
    let mut sand = Vec::with_capacity(n * 3);
    let mut faces = Vec::new();
    for (row, y, tint) in [
        (0, -0.30, [214, 198, 152]),
        (1, -0.385, [206, 190, 146]),
        (2, -0.50, [158, 160, 128]),
    ] {
        for i in 0..n {
            let edge = shore[i];
            let along = shore[(i + 1) % n] - shore[(i + n - 1) % n];
            let out = Vec2::new(along.y, -along.x).normalize_or_zero();
            let out = if out.dot(edge) < 0.0 { -out } else { out };
            let width = 0.34 + value_noise(edge * 0.42, seed + 11) * 0.42;
            let p = edge * 0.985 + out * (width * row as f32 * 0.5 + 0.12);
            sand.push((v(p.x, y, p.y), rgba(tint, 1.0)));
            if row < 2 {
                let at = |row: usize, i: usize| (row * n + i % n) as u32;
                faces.push([at(row, i), at(row, i + 1), at(row + 1, i + 1)]);
                faces.push([at(row, i), at(row + 1, i + 1), at(row + 1, i)]);
            }
        }
    }
    b.smooth(&sand, &faces);
}

fn meadow(b: &mut Batch, center: Vec3, size: f32, grain: &mut Grain) {
    for j in 0..5 {
        let p = center + v(grain.span(-size, size), 0.018, grain.span(-size, size));
        let green = shift([115, 128, 72], grain.span(-16.0, 18.0) as i16);
        let h = grain.span(0.12, 0.26);
        let tilt = grain.span(-0.12, 0.12);
        let left = p + v(-0.041, 0.0, 0.0);
        let right = p + v(0.041, 0.0, 0.0);
        let tip = p + v(tilt, h, 0.02);
        b.face(&[left, right, tip], green);
        b.face(&[right, left, tip], green);
        if j == 2 {
            b.gem(
                p + v(tilt, h, 0.02),
                0.031,
                0.028,
                0.031,
                0.0,
                [[247, 222, 141], [227, 148, 145], [224, 207, 184]][(grain.get() * 3.0) as usize],
            );
        }
    }
}

fn promenade_wall(b: &mut Batch, wide: f32, quay: f32) {
    let count = ((wide - 1.9) * 2.0 / 0.43) as usize;
    for i in 0..count {
        let x = -wide + 1.23 + i as f32 * 0.43;
        if (x - quay).abs() < 0.94 {
            continue;
        }
        let z = 4.49 + (x * 0.15).cos() * 0.22;
        b.slab(
            v(x, 0.12, z),
            v(0.422, 0.27, 0.37),
            shift(CREAM, (i * 11 % 27) as i16 - 10),
        );
        b.slab(v(x + 0.01, 0.271, z), v(0.429, 0.075, 0.41), MARBLE);
    }
    for i in 0..10 {
        let x = (i as f32 / 9.0 - 0.5) * (wide * 1.65);
        if (x - quay).abs() < 0.94 {
            continue;
        }
        b.slab(
            v(x, 0.31, 4.55 + (x * 0.15).cos() * 0.22),
            v(0.18, 0.29, 0.42),
            IVORY,
        );
        b.slab(
            v(x, 0.47, 4.55 + (x * 0.15).cos() * 0.22),
            v(0.23, 0.062, 0.47),
            CREAM,
        );
    }
}

fn sculpt_terraces(b: &mut Batch, wide: f32, chapter: usize, grain: &mut Grain) {
    let cliff = [[156, 145, 108], [143, 147, 107], [153, 137, 118]][chapter % 3];
    for n in 0..17 {
        let x = -wide + 0.35 + n as f32 * (wide * 2.0 - 0.9) / 17.0;
        let z = grain.span(-5.72, -4.85);
        let rise = grain.span(0.38, 0.89);
        b.rock(
            v(x, 0.13, z),
            grain.span(0.93, 1.63),
            rise,
            grain.span(0.8, 1.26),
            grain.span(-1.0, 1.0),
            shift(cliff, grain.span(-11.0, 12.0) as i16),
        );
        if n % 3 == 1 {
            cypress(
                b,
                v(x + 0.13, rise * 0.26, z + 0.11),
                grain.span(0.78, 1.32),
            );
        } else if n % 2 == 0 {
            olive(b, v(x, rise * 0.34, z), grain.span(0.72, 1.22));
        }
    }
    let x = -wide * 0.38;
    b.slab(v(x, 0.49, -4.20), v(3.58, 0.58, 0.77), CREAM);
    b.slab(v(x, 0.81, -4.27), v(3.67, 0.10, 0.85), IVORY);
    for i in 0..7 {
        let x = x - 1.45 + i as f32 * 0.48;
        let h = if (i + chapter) % 3 == 2 {
            0.43
        } else {
            1.30 + 0.12 * (chapter % 3) as f32
        };
        column(b, v(x, 0.86, -4.27), h, 0.115);
        if h > 1.0 && i != 6 {
            b.slab(v(x + 0.13, 0.96 + h, -4.27), v(0.61, 0.15, 0.28), MARBLE);
        }
    }
}

// Uneven rows end in small planted terraces. They leave the street open all the
// way to the headland and distinguish land that does not have a building plot.
fn shore_garden(b: &mut Batch, at: Vec3, roman: bool, seed: usize, grain: &mut Grain) {
    let soil = if roman {
        [175, 157, 116]
    } else {
        [179, 167, 114]
    };
    b.slab(at + v(0.0, 0.032, 0.18), v(2.32, 0.11, 1.70), soil);
    for x in [-1.09, 1.09] {
        b.slab(at + v(x, 0.11, 0.19), v(0.13, 0.25, 1.52), CREAM);
        b.slab(at + v(x, 0.26, 0.19), v(0.18, 0.07, 1.61), IVORY);
    }
    for x in [-0.87, 0.87] {
        b.slab(at + v(x * 0.8, 0.11, 0.94), v(0.86, 0.24, 0.13), CREAM);
        b.slab(at + v(x * 0.8, 0.25, 0.94), v(0.91, 0.07, 0.18), IVORY);
    }
    if roman || seed.is_multiple_of(2) {
        super::upgrades::bench(b, at + v(0.0, 0.11, 0.54), 1.31);
        cypress(b, at + v(-0.64, 0.09, -0.31), grain.span(0.46, 0.68));
        cypress(b, at + v(0.61, 0.09, -0.32), grain.span(0.51, 0.73));
    } else {
        olive(b, at + v(0.18, 0.09, -0.29), 0.80);
        flowerpot(b, at + v(-0.76, 0.09, 0.42), 0.65, [220, 117, 152]);
    }
    for i in 0..7 {
        meadow(
            b,
            at + v(-0.77 + i as f32 * 0.26, 0.09, grain.span(-0.27, 0.67)),
            0.20,
            grain,
        );
    }
}

fn harbor(b: &mut Batch, x: f32) {
    for n in 0..5 {
        b.slab(
            v(x, 0.031, 1.83 + n as f32 * 0.24),
            v(0.94, 0.061, 0.229),
            shift(CREAM, n * 4 - 10),
        );
    }
    for side in [-1.0, 1.0] {
        for n in 0..4 {
            let z = 3.2 + n as f32 * 1.08;
            let p = v(x + 0.62 * side, -0.64, z);
            b.frustum(p, 0.11, 0.095, 1.02, 8, OAK);
            b.frustum(p + Vec3::Y, 0.115, 0.115, 0.069, 8, CREAM);
            if n > 0 {
                let before = p + v(0.0, 0.93, -1.08);
                let middle = p + v(0.0, 0.72, -0.54);
                b.beam(before, middle, 0.038, IVORY);
                b.beam(middle, p + v(0.0, 0.93, 0.0), 0.038, IVORY);
            }
        }
    }
    for n in 0..23 {
        b.slab(
            v(x, 0.064, 3.05 + n as f32 * 0.175),
            v(1.39, 0.14, 0.166),
            shift([148, 101, 70], (n * 7 % 38) as i16 - 17),
        );
    }
    b.slab(
        v(x, 0.057, LANDING_CENTER),
        v(2.10, 0.15, LANDING_DEPTH),
        OAK,
    );
    for i in 0..3 {
        amphora(
            b,
            v(x - 0.49, 0.133, 3.7 + i as f32 * 0.32),
            0.75,
            if i == 1 { TEAL } else { [187, 107, 79] },
        );
    }
    b.beam(v(x - 0.74, 0.1, 3.00), v(x - 0.74, 2.10, 3.00), 0.081, OAK);
    b.face(
        &[
            v(x - 0.73, 1.97, 3.012),
            v(x - 0.73, 1.60, 3.012),
            v(x - 0.05, 1.79, 3.012),
        ],
        [212, 119, 78],
    );
}

fn plaza(b: &mut Batch, x: f32, chapter: usize) {
    let z = -1.94;
    b.frustum(v(x, 0.03, z), 0.89, 0.89, 0.052, 16, CREAM);
    b.frustum(v(x, 0.076, z), 0.67, 0.67, 0.018, 16, TEAL);
    for i in 0..12 {
        let angle = i as f32 / 12.0 * std::f32::consts::TAU;
        b.block(
            v(x + angle.cos() * 0.67, 0.10, z + angle.sin() * 0.67),
            v(0.16, 0.03, 0.25),
            Quat::from_rotation_y(-angle),
            if i % 3 != 0 { MARBLE } else { BLUE },
        );
    }
    b.frustum(v(x, 0.10, z), 0.22, 0.22, 0.081, 10, IVORY);
    b.frustum(v(x, 0.18, z), 0.14, 0.155, 0.54, 10, MARBLE);
    b.frustum(v(x, 0.58, z), 0.38, 0.49, 0.10, 12, TEAL);
    b.frustum(v(x, 0.655, z), 0.38, 0.41, 0.042, 12, [103, 192, 199]);
    flowerpot(
        b,
        v(x + 0.76, 0.012, z - 0.58),
        0.94,
        if chapter.is_multiple_of(2) {
            [222, 122, 142]
        } else {
            [180, 124, 176]
        },
    );
}

fn market_rope(b: &mut Batch, x1: f32, z1: f32, x2: f32, z2: f32) {
    for (x, z) in [(x1, z1), (x2, z2)] {
        b.slab(v(x, 1.13, z), v(0.074, 2.25, 0.074), OAK);
        b.gem(v(x, 2.27, z), 0.079, 0.08, 0.08, 0.4, GOLD);
    }
    let at = |t: f32| {
        v(
            x1 + (x2 - x1) * t,
            2.21 - t * (1.0 - t) * 0.86,
            z1 + (z2 - z1) * t,
        )
    };
    for n in 0..10 {
        let a = at(n as f32 * 0.1);
        let c = at((n + 1) as f32 * 0.1);
        b.beam(a, c, 0.022, OAK);
        let mid = (a + c) * 0.5;
        b.face(
            &[a, mid - v(0.0, 0.20, -0.022), c],
            [TEAL, MARBLE, GOLD, [175, 79, 61]][n % 4],
        );
    }
}

/// The open sea with the shallows painted around the island. The vertex alpha carries
/// the distance to the shore, see [`SHORE_REACH`].
pub fn water(layout: Layout, chapter: usize) -> Mesh {
    let region = Region::of(chapter);
    let shore = shoreline(&coast(layout, &mut Grain::new(401 + chapter as u32 * 4051)));
    let wide = layout.width() as f32 * LOT_STEP * 0.5 + 2.6;
    // Narrow cells around the island, wide ones out at sea.
    let axis = |near: f32, far: f32| {
        let mut lines = vec![0.0_f32];
        while lines[lines.len() - 1] < far {
            let x = lines[lines.len() - 1];
            lines.push(
                x + if x < near {
                    0.72
                } else {
                    0.72 + (x - near) * 0.22
                },
            );
        }
        let mirrored: Vec<f32> = lines.iter().skip(1).rev().map(|x| -x).collect();
        [mirrored, lines].concat()
    };
    let (xs, zs) = (axis(wide + 3.0, 74.0), axis(10.0, 66.0));
    let (shallow, deep): (Tint, Tint) = match region {
        Region::Greece => ([92, 200, 190], [22, 96, 138]),
        Region::Rome => ([122, 190, 168], [38, 98, 122]),
        Region::Japan => ([104, 188, 176], [32, 90, 128]),
        Region::Nordic => ([112, 166, 172], [36, 72, 108]),
        Region::Oasis => ([104, 200, 176], [20, 96, 116]),
    };
    let mut corners = Vec::with_capacity(xs.len() * zs.len());
    let mut triangles = Vec::new();
    for (row, &z) in zs.iter().enumerate() {
        for (col, &x) in xs.iter().enumerate() {
            let p = Vec2::new(x, z);
            let out = offshore(&shore, p);
            let banks = (value_noise(p * 0.16, chapter as u32 + 40) - 0.5) * 3.2;
            let depth = ((out + banks * (out / 4.0).clamp(0.0, 1.0)) / 13.0).clamp(0.0, 1.0);
            let tint = mix(shallow, deep, depth.powf(0.62));
            corners.push((
                v(x, WATER_LEVEL, z),
                rgba(tint, (out / SHORE_REACH).clamp(0.0, 1.0)),
            ));
            if row + 1 < zs.len() && col + 1 < xs.len() {
                let at = |row: usize, col: usize| (row * xs.len() + col) as u32;
                triangles.push([at(row, col), at(row + 1, col), at(row + 1, col + 1)]);
                triangles.push([at(row, col), at(row + 1, col + 1), at(row, col + 1)]);
            }
        }
    }
    let mut b = Batch::default();
    b.smooth(&corners, &triangles);
    b.mesh()
}

pub fn foam(columns: usize, lane: usize) -> Mesh {
    let mut b = Batch::default();
    let mut grain = Grain::new(238921 + lane as u32 * 717);
    let wide = columns as f32 * LOT_STEP * 0.5 + 2.6;
    for i in 0..95 {
        let x = grain.span(-wide - 10.0, wide + 10.0);
        let z = if i % 6 == 0 {
            grain.span(-13.0, -6.4)
        } else {
            grain.span(4.25, 15.7)
        };
        let len = grain.span(0.14, 1.46);
        let depth = grain.span(0.019, 0.063);
        b.face(
            &[
                v(x - len * 0.51, 0.0, z),
                v(x, 0.0, z + depth),
                v(x + len * 0.51, 0.0, z - 0.025),
                v(x, 0.0, z - depth),
            ],
            [116, 192, 185],
        );
    }
    b.mesh()
}

pub fn islands(chapter: usize) -> Mesh {
    if Region::of(chapter) == Region::Oasis {
        return super::oasis::distant(chapter);
    }
    if Region::of(chapter) == Region::Nordic {
        return super::nordic::distant(chapter);
    }
    if Region::of(chapter) == Region::Japan {
        return super::japan::distant(chapter);
    }
    if Region::of(chapter) == Region::Rome {
        return super::roman::far_bank(chapter);
    }
    let mut b = Batch::default();
    let mut grain = Grain::new(715 + chapter as u32 * 123);
    for (i, (x, z, w)) in [
        (-21.0, -17.0, 7.5),
        (2.0, -20.0, 8.0),
        (18.0, -16.0, 8.2),
        (32.0, -11.0, 5.4),
        (-5.0, -31.0, 7.2),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..6 {
            b.rock(
                v(
                    x + (j as f32 - 2.0) * (w * 0.44),
                    -0.56,
                    z + grain.span(-2.0, 2.0),
                ),
                w * grain.span(0.38, 0.72),
                w * grain.span(0.18, 0.38),
                w * 0.43,
                grain.span(0.0, 3.0),
                shift([116, 154, 152], 4 * i as i16 - j as i16),
            );
        }
    }
    b.mesh()
}
