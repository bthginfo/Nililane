//! Boulders, veins of ore, trees and clouds, sculpted once and used in every scene.

use bevy::prelude::*;

use super::{
    adventure::value_noise,
    clay::Clay,
    mesh::{Batch, Finish, Grain, Tint, mix, rgba, shift, v},
};

/// The stones of a boulder: where, how large and how they are turned.
fn stones(size: f32, seed: u32) -> [(Vec3, Vec3, f32); 4] {
    let mut grain = Grain::new(seed.wrapping_mul(7919) | 1);
    let turn = grain.span(0.0, 6.3);
    std::array::from_fn(|i| {
        let scale = [1.0, 0.66, 0.48, 0.30][i];
        let a = turn + i as f32 * 2.2;
        let away = [0.0, 0.32, 0.38, 0.50][i] * size;
        let high = size * scale * grain.span(0.36, 0.46);
        (
            v(a.cos() * away, high * 0.55, a.sin() * away * 0.85),
            v(
                size * scale * grain.span(0.40, 0.46),
                high,
                size * scale * grain.span(0.34, 0.42),
            ),
            a,
        )
    })
}

/// A soft grassy hill whose foot breaks off in bare rock.
pub(super) fn mound(b: &mut Batch, at: Vec3, size: Vec3, seed: u32, grass: Tint, cliff: Tint) {
    const RINGS: usize = 9;
    const SPOKES: usize = 26;
    let mut corners = Vec::new();
    for ring in 0..=RINGS {
        let t = ring as f32 / RINGS as f32;
        for spoke in 0..SPOKES {
            let a = spoke as f32 / SPOKES as f32 * std::f32::consts::TAU;
            let dir = Vec2::from_angle(a);
            let wave = value_noise(dir * 1.6 + Vec2::splat(9.0), seed) - 0.5;
            let fine = value_noise(dir * (2.0 + t * 5.0) + Vec2::splat(31.0), seed + 5) - 0.5;
            // The lower third is a steep step, the rest a round top.
            let (r, y) = if t < 0.34 {
                let k = t / 0.34;
                (1.0 - 0.09 * k, -0.30 + 0.66 * k)
            } else {
                let k = (t - 0.34) / 0.66 * std::f32::consts::FRAC_PI_2;
                (0.91 * k.cos(), 0.36 + 0.60 * k.sin())
            };
            let r = r * (1.0 + wave * 0.42 + fine * 0.16 * (1.0 - t));
            let y = y + fine * 0.16 * (1.0 - t) + wave * 0.14 * (1.0 - t);
            let green = shift(grass, (fine * 30.0 + t * 16.0) as i16 - 6);
            let stone = shift(
                cliff,
                (fine * 46.0) as i16 + if ring % 2 == 0 { 7 } else { -8 },
            );
            let tint = mix(stone, green, (t - 0.26 + fine * 0.22) / 0.09);
            corners.push((
                at + v(dir.x * r, y, dir.y * r) * size,
                rgba(tint, Finish::Matte.alpha()),
            ));
        }
    }
    let point = |ring: usize, spoke: usize| (ring * SPOKES + spoke % SPOKES) as u32;
    let mut triangles = Vec::new();
    for ring in 0..RINGS {
        for spoke in 0..SPOKES {
            let (low, next) = (point(ring, spoke), point(ring, spoke + 1));
            let (high, over) = (point(ring + 1, spoke), point(ring + 1, spoke + 1));
            triangles.push([low, high, next]);
            triangles.push([next, high, over]);
        }
    }
    b.smooth(&corners, &triangles);
}

/// A chiselled boulder, about `size` wide, with moss where rain collects.
pub(super) fn boulder(b: &mut Batch, at: Vec3, size: f32, seed: u32, tint: Tint, moss: Tint) {
    for (i, (p, r, spin)) in stones(size, seed).into_iter().enumerate() {
        let tone = shift(tint, [4, -8, 10, -2][i]);
        b.rock(at + p, r.x, r.y, r.z, spin, tone);
        if i < 2 {
            let top = at + p + Vec3::Y * r.y * 0.86;
            let green = mix(tone, moss, 0.78);
            b.gem(top, r.x * 0.46, r.y * 0.17, r.z * 0.46, spin, green);
            b.gem(
                top + v(r.x * 0.30, -r.y * 0.10, r.z * 0.16),
                r.x * 0.26,
                r.y * 0.13,
                r.z * 0.28,
                spin,
                shift(green, 9),
            );
        }
    }
}

/// Metal shining through broken rock.
pub(super) fn vein(b: &mut Batch, at: Vec3, size: f32, seed: u32, rock: Tint, metal: Tint) {
    let mut grain = Grain::new(seed.wrapping_mul(52_711) | 1);
    for (i, (p, r, spin)) in stones(size, seed).into_iter().enumerate() {
        b.rock(at + p, r.x, r.y, r.z, spin, shift(rock, [0, 9, -7, 5][i]));
        let nuggets = [9, 5, 3, 1][i];
        b.with(Finish::Gloss, |b| {
            for n in 0..nuggets {
                let a = n as f32 * 2.399 + spin;
                let up = grain.span(0.05, 0.80);
                let flat = (1.0 - up * up).sqrt() * 0.95;
                let q = at + p + v(a.cos() * flat, up * 0.92, a.sin() * flat) * r;
                let s = size * grain.span(0.055, 0.095);
                let tone = shift(metal, grain.span(-14.0, 22.0) as i16);
                b.rock(q, s, s * 0.85, s * 0.9, a, tone);
            }
        });
    }
}

/// Six-sided crystals that break out of a rock.
pub(super) fn crystals(b: &mut Batch, at: Vec3, size: f32, seed: u32, rock: Tint, tint: Tint) {
    boulder(b, at, size * 0.92, seed, rock, shift(rock, 20));
    let mut grain = Grain::new(seed.wrapping_mul(9_973) | 1);
    b.with(Finish::Gloss, |b| {
        for i in 0..9 {
            let a = i as f32 * 2.399;
            let lean = if i == 0 { 0.06 } else { grain.span(0.30, 0.95) };
            let turn = Quat::from_rotation_y(a) * Quat::from_rotation_z(-lean);
            let long = size * if i == 0 { 0.50 } else { grain.span(0.22, 0.40) };
            let wide = long * 0.19;
            let root = at + v(a.cos() * size * 0.14, size * 0.24, -a.sin() * size * 0.14);
            let tone = shift(tint, grain.span(-22.0, 10.0) as i16);
            let spoke = |n: usize| {
                let c = n as f32 / 6.0 * std::f32::consts::TAU;
                v(c.cos() * wide, 0.0, c.sin() * wide)
            };
            for n in 0..6 {
                let (p, q) = (spoke(n), spoke(n + 1));
                let up = Vec3::Y * long;
                let tip = root + turn * (Vec3::Y * long * 1.28);
                let shade = if n % 2 == 0 { 8 } else { -16 };
                b.face(
                    &[
                        root + turn * p,
                        root + turn * (p + up),
                        root + turn * (q + up),
                        root + turn * q,
                    ],
                    shift(tone, shade),
                );
                b.face(
                    &[root + turn * (p + up), tip, root + turn * (q + up)],
                    shift(tone, shade + 24),
                );
            }
        }
    });
}

/// A tall pine with a curved trunk and flat, layered crowns.
pub(super) fn pine(b: &mut Batch, at: Vec3, s: f32, seed: u32, leaves: Tint) {
    let mut grain = Grain::new(seed.wrapping_mul(3_571) | 1);
    let bark: Tint = [134, 88, 62];
    let lean = v(grain.span(-0.20, 0.20), 0.0, grain.span(-0.14, 0.14));
    let spot = |t: f32| at + (lean * t * t + v(0.0, t * 1.95, 0.0)) * s;
    let trunk: Vec<Vec3> = (0..=6).map(|i| spot(i as f32 / 6.0)).collect();
    b.cord(&trunk, 0.070 * s, bark);
    b.frustum(
        at - Vec3::Y * 0.02,
        0.16 * s,
        0.075 * s,
        0.26 * s,
        9,
        shift(bark, -10),
    );
    for (i, (t, away, wide)) in [
        (0.52, 0.46, 0.40),
        (0.68, 0.42, 0.42),
        (0.80, 0.34, 0.40),
        (0.92, 0.22, 0.42),
        (1.04, 0.0, 0.46),
    ]
    .into_iter()
    .enumerate()
    {
        let a = i as f32 * 2.399 + seed as f32;
        let end = spot(t) + v(a.cos() * away, 0.16, a.sin() * away) * s;
        b.cord(&[spot(t - 0.08), end], 0.032 * s, bark);
        b.leaves(
            end + Vec3::Y * 0.05 * s,
            wide * s,
            wide * 0.50 * s,
            wide * 0.92 * s,
            a,
            shift(leaves, i as i16 * 6 - 12),
        );
    }
}

/// A broad, round tree with three or four full crowns.
pub(super) fn broadleaf(b: &mut Batch, at: Vec3, s: f32, seed: u32, leaves: Tint) {
    let mut grain = Grain::new(seed.wrapping_mul(1_913) | 1);
    let bark: Tint = [122, 84, 60];
    let top = at + v(grain.span(-0.08, 0.08), 0.78, 0.0) * s;
    b.cord(
        &[at, at.lerp(top, 0.5) + v(0.03, 0.0, 0.02) * s, top],
        0.085 * s,
        bark,
    );
    b.frustum(
        at - Vec3::Y * 0.02,
        0.19 * s,
        0.09 * s,
        0.20 * s,
        9,
        shift(bark, -10),
    );
    for i in 0..4 {
        let a = i as f32 * 2.1 + seed as f32;
        let away = if i == 3 { 0.05 } else { 0.32 };
        let up = if i == 3 { 1.52 } else { grain.span(1.02, 1.20) };
        let p = at + v(a.cos() * away, up, a.sin() * away) * s;
        b.cord(&[top - Vec3::Y * 0.12 * s, p], 0.040 * s, bark);
        let r = grain.span(0.40, 0.48) * s;
        b.leaves(p, r, r * 0.82, r, a, shift(leaves, i * 7 - 12));
    }
}

/// A plump summer cloud, lit from above.
pub(super) fn cloud(seed: u32) -> Mesh {
    let mut grain = Grain::new(47 + seed * 4_611);
    let mut clay = Clay::default();
    for i in 0..13 {
        let x = (i as f32 - 6.0) * 0.46;
        let middle = 1.0 - (x / 3.3).powi(2);
        let r = 0.36 + middle * grain.span(0.22, 0.62);
        let row = [-0.45, 0.35, 0.0][i % 3];
        clay.egg(
            v(x, r * 0.75 - 0.35 + middle * 0.10, row * middle),
            v(r, r * 0.92, r),
            0.10,
            [255, 255, 255],
        );
    }
    clay.egg(
        v(0.0, -0.22, 0.0),
        v(2.9, 0.26, 0.85),
        0.16,
        [255, 255, 255],
    );
    let mut b = Batch::default();
    clay.fire_with(&mut b, 0.24, |p, _| {
        let up = ((p.y + 0.55) / 1.6).clamp(0.0, 1.0);
        let up = up * up * (3.0 - 2.0 * up);
        Vec3::from_array(mix([164, 188, 200], [250, 252, 248], up).map(f32::from))
    });
    b.mesh()
}

/// A gull with a round body and long, bent wings.
pub(super) fn gull() -> Mesh {
    let white: Tint = [250, 246, 236];
    let pale: Tint = [222, 229, 234];
    let tip: Tint = [92, 96, 110];
    let mut clay = Clay::default();
    clay.egg(v(0.0, 0.0, 0.0), v(0.058, 0.052, 0.135), 0.04, white)
        .egg(v(0.0, 0.032, 0.135), v(0.042, 0.040, 0.050), 0.04, white)
        .egg(v(0.0, 0.008, -0.150), v(0.045, 0.014, 0.060), 0.03, white);
    let mut b = Batch::default();
    clay.fire(&mut b, 0.026);
    b.gem(
        v(0.0, 0.024, 0.192),
        0.012,
        0.011,
        0.034,
        0.0,
        [240, 170, 70],
    );
    for side in [-1.0, 1.0] {
        b.gem(
            v(side * 0.034, 0.045, 0.158),
            0.008,
            0.009,
            0.008,
            0.0,
            [40, 36, 44],
        );
        // Broad pale arms, a slim hand that sweeps back and only the last tip dark.
        let wing = [
            (v(0.030, 0.014, 0.075), v(0.030, 0.010, -0.105), white),
            (v(0.130, 0.062, 0.105), v(0.125, 0.052, -0.110), white),
            (v(0.260, 0.100, 0.100), v(0.245, 0.088, -0.092), pale),
            (v(0.400, 0.086, 0.040), v(0.370, 0.078, -0.105), pale),
            (v(0.520, 0.048, -0.035), v(0.480, 0.046, -0.125), white),
            (v(0.600, 0.018, -0.110), v(0.575, 0.020, -0.138), tip),
        ];
        for pair in wing.windows(2) {
            let flip = |p: Vec3| v(p.x * side, p.y, p.z);
            let quad = [
                flip(pair[0].0),
                flip(pair[1].0),
                flip(pair[1].1),
                flip(pair[0].1),
            ];
            let back: Vec<Vec3> = quad.iter().rev().copied().collect();
            b.face(&quad, pair[1].2);
            b.face(&back, shift(pair[1].2, -6));
        }
    }
    b.mesh()
}
