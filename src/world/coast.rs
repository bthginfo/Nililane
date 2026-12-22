//! The sea around an adventure island: the islet with the old gate, the carved stones,
//! the reefs, the ripples around a swimming Nili and the runaway animal behind her.

use bevy::{pbr::NotShadowCaster, prelude::*, render::view::NoFrustumCulling};
use std::f32::consts::TAU;

use crate::{
    adventure::{Adventure, EncounterStatus, Event, ISLET, SEA, SIGNS, Terrain, unit},
    campaign::Region,
    game::{Game, View},
};

use super::{
    adventure::Palette,
    glow::{self, Glow, Halo},
    mesh::{Batch, Finish, Tint, bake_shade, mix, rgba, shift, v},
    surface::Matte,
};

const RIPPLES: usize = 3;
const BUBBLES: usize = 9;
/// How far Nili sinks in deep water, up to her shoulders.
const SINK: f32 = 0.56;
/// How far below the waves a dive takes her.
const DIP: f32 = 2.2;
/// How far the door of the gate sinks into the ground.
const DROP: f32 = 2.05;

#[derive(Component)]
pub(crate) enum Part {
    Door(f32),
    Plate(usize, f32),
    Reef(usize),
    Ripple(usize),
    Bubble(usize),
}

/// What shines: the stones Nili has not read yet, the reefs and the open gate.
#[derive(Component, Clone, Copy)]
pub(crate) enum Shine {
    Stone(usize),
    Reef(usize),
    Gate,
}

#[derive(Component)]
pub(crate) struct Stray;

/// Nili's height above the sea or the ground, and how far she leans forward.
pub(super) fn afloat(adventure: &Adventure, terrain: &Terrain, at: Vec2, clock: f32) -> (f32, f32) {
    let depth = terrain.depth(at);
    if depth <= 0.0 {
        return (terrain.height(at), 0.0);
    }
    let sunk = depth.min(SINK);
    let share = sunk / SINK;
    let dive = adventure.dive.as_ref().map_or(0.0, |dive| dive.depth());
    let bob = (clock * 2.1).sin() * 0.045 * share;
    let lean = if adventure.moved { 0.34 } else { 0.06 };
    (SEA - sunk + bob - dive * DIP, share * lean + dive * 0.5)
}

pub(super) fn spawn(
    root: &mut ChildSpawnerCommands,
    terrain: &Terrain,
    colors: &Palette,
    glow: &Glow,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    matte: &Handle<Matte>,
) {
    let region = terrain.level.region;
    let ground = |at: Vec2| v(at.x, terrain.height(at), at.y);
    let still = |root: &mut ChildSpawnerCommands, mesh: Handle<Mesh>, place: Transform| {
        root.spawn((Mesh3d(mesh), MeshMaterial3d(matte.clone()), place));
    };
    still(root, meshes.add(land(terrain, colors)), Transform::IDENTITY);
    let gate = ground(terrain.gate());
    let frame = meshes.add(bake_shade(portal(region, colors), 0.7, true));
    still(root, frame, Transform::from_translation(gate));
    root.spawn((
        Part::Door(gate.y),
        Mesh3d(meshes.add(door(region, colors))),
        MeshMaterial3d(matte.clone()),
        Transform::from_translation(gate),
    ));
    root.spawn((
        Shine::Gate,
        glow::halo(glow, gate + v(0.0, 0.9, 0.5), 2.6, 0.4),
    ));
    let hoard = meshes.add(super::trinkets::chest());
    still(
        root,
        hoard,
        Transform::from_translation(gate + v(0.0, 0.10, -0.17)).with_scale(Vec3::splat(0.95)),
    );
    for symbol in 0..SIGNS {
        let at = ground(terrain.plate(symbol));
        root.spawn((
            Part::Plate(symbol, at.y),
            Mesh3d(meshes.add(plate(symbol, colors))),
            MeshMaterial3d(matte.clone()),
            Transform::from_translation(at),
        ));
    }
    let tune = terrain.tune();
    for (step, &at) in terrain.signs.iter().enumerate() {
        let at = ground(at);
        let yaw = 0.12 + (step as f32 * 2.3).sin() * 0.22;
        still(
            root,
            meshes.add(bake_shade(stone(step, tune[step], colors), 0.6, false)),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(1.3)),
        );
        root.spawn((
            Shine::Stone(step),
            glow::halo(glow, at + v(0.0, 1.0, 0.45), 2.0, step as f32),
        ));
    }
    let bubbles = meshes.add(foam());
    for (id, &at) in terrain.reefs.iter().enumerate() {
        let at = v(at.x, SEA, at.y);
        root.spawn((
            Part::Reef(id),
            Mesh3d(meshes.add(reef(id as u32 * 71 + terrain.level.index as u32))),
            MeshMaterial3d(matte.clone()),
            Transform::from_translation(at),
        ))
        .with_children(|reef| {
            reef.spawn((Mesh3d(bubbles.clone()), MeshMaterial3d(matte.clone())));
            reef.spawn((
                Shine::Reef(id),
                glow::halo(glow, v(0.0, 0.35, 0.0), 2.4, id as f32 * 1.3),
            ));
        });
    }
    let ring = meshes.add(ring());
    for n in 0..RIPPLES {
        root.spawn((
            Part::Ripple(n),
            Mesh3d(ring.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(0.93, 1.0, 0.98, 0.0),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
    let bubble = meshes.add({
        let mut b = Batch::default();
        b.with(Finish::Gloss, |b| {
            b.gem(Vec3::ZERO, 0.10, 0.10, 0.10, 0.0, [214, 246, 246])
        });
        b.mesh()
    });
    for n in 0..BUBBLES {
        root.spawn((
            Part::Bubble(n),
            Mesh3d(bubble.clone()),
            MeshMaterial3d(matte.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
    let cat = !matches!(region, Region::Rome | Region::Nordic);
    root.spawn((Stray, Transform::default(), Visibility::Hidden))
        .with_children(|pet| {
            for (mesh, place) in super::pets::figure(cat) {
                pet.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(matte.clone()),
                    place,
                    NoFrustumCulling,
                ));
            }
        });
}

/// The ground of the islet, down to below the water line, with a few trees and rocks.
fn land(terrain: &Terrain, colors: &Palette) -> Mesh {
    const SPOKES: usize = 44;
    const RINGS: usize = 15;
    let mut b = Batch::default();
    let centre = terrain.islet;
    let tint = |p: Vec2| {
        let edge = terrain.shore(p);
        let noise = super::adventure::value_noise(p * 0.7, 91);
        let wet = shift(colors.coast, -22);
        let sand = mix(wet, colors.coast, (edge / 0.9).clamp(0.0, 1.0));
        let grass = shift(colors.turf, (noise * 22.0) as i16 - 9);
        let green = ((edge - 1.35 - noise * 0.8) / 0.5).clamp(0.0, 1.0);
        rgba(mix(sand, grass, green), Finish::Ground.alpha())
    };
    let mut corners = vec![(v(centre.x, terrain.height(centre), centre.y), tint(centre))];
    for ring in 1..=RINGS {
        let r = ring as f32 / RINGS as f32 * (ISLET + 2.4);
        for spoke in 0..SPOKES {
            let p = centre + Vec2::from_angle(spoke as f32 / SPOKES as f32 * TAU) * r;
            corners.push((v(p.x, terrain.height(p), p.y), tint(p)));
        }
    }
    let at = |ring: usize, spoke: usize| (1 + (ring - 1) * SPOKES + spoke % SPOKES) as u32;
    let mut faces = Vec::new();
    for spoke in 0..SPOKES {
        faces.push([0, at(1, spoke + 1), at(1, spoke)]);
        for ring in 1..RINGS {
            let (a, d) = (at(ring, spoke), at(ring, spoke + 1));
            let (c, e) = (at(ring + 1, spoke), at(ring + 1, spoke + 1));
            faces.push([a, d, e]);
            faces.push([a, e, c]);
        }
    }
    b.smooth(&corners, &faces);
    let seed = terrain.level.index as u32 * 83 + 7;
    let ground = |x: f32, z: f32| {
        let p = centre + Vec2::new(x, z);
        v(p.x, terrain.height(p), p.y)
    };
    for (n, (x, z, s)) in [(-2.75, -1.9, 0.92), (2.7, -2.1, 1.05), (3.3, -0.9, 0.66)]
        .into_iter()
        .enumerate()
    {
        let key = seed + n as u32 * 19;
        match terrain.level.region {
            Region::Nordic => super::nature::pine(&mut b, ground(x, z), s, key, colors.leaves),
            _ => super::nature::broadleaf(&mut b, ground(x, z), s, key, colors.leaves),
        }
    }
    for n in 0..9_u32 {
        let key = seed + 300 + n * 23;
        let ray = Vec2::from_angle(unit(key) * TAU) * (3.4 + unit(key + 1) * 0.9);
        let size = 0.16 + unit(key + 2) * 0.26;
        b.rock(
            ground(ray.x, ray.y),
            size * 1.3,
            size * 0.8,
            size,
            unit(key + 3) * 6.0,
            shift(colors.rock, (unit(key + 4) * 26.0) as i16 - 8),
        );
    }
    b.mesh()
}

fn masonry(region: Region) -> (Tint, Tint) {
    match region {
        Region::Greece => ([238, 230, 212], [58, 128, 164]),
        Region::Rome => ([214, 184, 150], [178, 74, 56]),
        Region::Japan => ([196, 70, 54], [58, 62, 66]),
        Region::Nordic => ([150, 152, 154], [92, 116, 146]),
        Region::Oasis => ([226, 184, 132], [42, 140, 138]),
    }
}

/// Two pillars, a lintel and an old wall behind them.
fn portal(region: Region, colors: &Palette) -> Mesh {
    let (wall, trim) = masonry(region);
    let mut b = Batch::default();
    let old = shift(colors.rock, 10);
    for (x, z, w, h, d) in [
        (0.0, -0.52, 2.5, 2.0, 0.24),
        (-1.12, -0.24, 0.30, 1.8, 0.72),
        (1.12, -0.24, 0.30, 1.8, 0.72),
    ] {
        b.block(v(x, h * 0.5 - 0.1, z), v(w, h, d), Quat::IDENTITY, old);
    }
    b.block(
        v(0.0, 0.04, 0.1),
        v(2.9, 0.16, 1.3),
        Quat::IDENTITY,
        shift(old, 16),
    );
    for x in [-0.98, 0.98] {
        b.lathe(
            v(x, 0.1, 0.22),
            &[
                (0.0, 0.27),
                (0.12, 0.27),
                (0.17, 0.20),
                (0.95, 0.185),
                (1.72, 0.17),
                (1.80, 0.25),
                (1.92, 0.26),
            ],
            18,
            |y| {
                if (0.10..0.90).contains(&y) {
                    wall
                } else {
                    trim
                }
            },
        );
    }
    b.block(
        v(0.0, 2.13, 0.08),
        v(2.75, 0.26, 0.86),
        Quat::IDENTITY,
        wall,
    );
    b.block(
        v(0.0, 2.33, 0.08),
        v(3.05, 0.16, 1.02),
        Quat::IDENTITY,
        trim,
    );
    if region == Region::Japan {
        for side in [-1.0_f32, 1.0] {
            b.block(
                v(side * 1.62, 2.41, 0.08),
                v(0.55, 0.14, 0.96),
                Quat::from_rotation_z(side * 0.28),
                trim,
            );
        }
    } else {
        b.face(
            &[
                v(-1.25, 2.41, 0.42),
                v(1.25, 2.41, 0.42),
                v(0.0, 2.98, 0.42),
            ],
            wall,
        );
        b.face(
            &[
                v(1.25, 2.41, -0.25),
                v(-1.25, 2.41, -0.25),
                v(0.0, 2.98, -0.25),
            ],
            wall,
        );
        for side in [-1.0_f32, 1.0] {
            b.beam(v(side * 1.42, 2.42, 0.08), v(0.0, 3.04, 0.08), 0.13, trim);
        }
        emblem(&mut b, 0, 0.19, [250, 206, 92], |p| {
            v(p.x, 2.62 + p.y, 0.44)
        });
    }
    b.mesh()
}

/// The stone door with all four symbols.
fn door(region: Region, colors: &Palette) -> Mesh {
    let (_, trim) = masonry(region);
    let mut b = Batch::default();
    let slab = shift(colors.rock, 26);
    b.block(
        v(0.0, 0.98, 0.16),
        v(1.62, 1.86, 0.20),
        Quat::IDENTITY,
        slab,
    );
    b.block(
        v(0.0, 0.98, 0.27),
        v(0.05, 1.70, 0.03),
        Quat::IDENTITY,
        shift(slab, -34),
    );
    for symbol in 0..SIGNS {
        let x = if symbol % 2 == 0 { -0.40 } else { 0.40 };
        let y = if symbol < 2 { 1.38 } else { 0.62 };
        emblem(&mut b, symbol, 0.25, trim, |p| v(x + p.x, y + p.y, 0.275));
    }
    b.mesh()
}

pub(super) const INKS: [Tint; SIGNS] = [
    [244, 170, 44],
    [104, 126, 214],
    [40, 158, 158],
    [218, 84, 92],
];

fn plate(symbol: usize, colors: &Palette) -> Mesh {
    let mut b = Batch::default();
    let stone = shift(colors.rock, 34);
    b.lathe(
        v(0.0, -0.08, 0.0),
        &[(0.0, 0.66), (0.17, 0.66), (0.20, 0.62), (0.20, 0.0)],
        24,
        |_| stone,
    );
    b.lathe(
        v(0.0, 0.122, 0.0),
        &[(0.0, 0.57), (0.006, 0.55), (0.006, 0.0)],
        24,
        |_| [250, 242, 222],
    );
    emblem(&mut b, symbol, 0.43, INKS[symbol], |p| v(p.x, 0.142, -p.y));
    b.mesh()
}

/// A standing stone: the symbol, and as many dots as its step in the tune.
pub(super) fn sign(step: usize, symbol: usize, rock: Tint) -> Batch {
    let mut b = Batch::default();
    b.rock(
        v(0.0, 0.02, 0.0),
        0.72,
        0.22,
        0.52,
        step as f32,
        shift(rock, -10),
    );
    b.block(
        v(0.0, 0.78, 0.0),
        v(1.02, 1.56, 0.34),
        Quat::from_rotation_z((step as f32 * 1.9).sin() * 0.05),
        shift(rock, 24),
    );
    b.block(
        v(0.0, 0.96, 0.17),
        v(0.84, 0.86, 0.03),
        Quat::IDENTITY,
        [250, 242, 222],
    );
    emblem(&mut b, symbol, 0.34, INKS[symbol], |p| {
        v(p.x, 0.96 + p.y, 0.197)
    });
    for dot in 0..=step {
        let x = (dot as f32 - step as f32 * 0.5) * 0.21;
        b.gem(v(x, 0.34, 0.17), 0.075, 0.075, 0.05, 0.0, [255, 214, 104]);
    }
    b
}

fn stone(step: usize, symbol: usize, colors: &Palette) -> Mesh {
    sign(step, symbol, colors.rock).mesh()
}

/// One of the four symbols, drawn with `place` from flat coordinates in -1..1 times `r`.
fn emblem(b: &mut Batch, symbol: usize, r: f32, ink: Tint, place: impl Fn(Vec2) -> Vec3) {
    let mut shape = |points: &[(f32, f32)], ink: Tint| {
        let points: Vec<_> = points
            .iter()
            .map(|&(x, y)| place(Vec2::new(x, y) * r))
            .collect();
        b.face(&points, ink);
    };
    let round = |x: f32, y: f32, w: f32, h: f32| -> Vec<(f32, f32)> {
        (0..18)
            .map(|n| {
                let (sin, cos) = (n as f32 / 18.0 * TAU).sin_cos();
                (x + cos * w, y + sin * h)
            })
            .collect()
    };
    let ray = |turn: f32, r: f32| {
        let (sin, cos) = turn.sin_cos();
        (sin * r, cos * r)
    };
    match symbol {
        0 => {
            shape(&round(0.0, 0.0, 0.54, 0.54), ink);
            for n in 0..8 {
                let turn = n as f32 / 8.0 * TAU;
                shape(
                    &[
                        ray(turn + 0.21, 0.66),
                        ray(turn, 1.0),
                        ray(turn - 0.21, 0.66),
                    ],
                    ink,
                );
            }
        }
        1 => {
            // The crescent between a wide arc and a smaller one that is moved aside.
            let outer = |t: f32| (0.12 - 0.92 * t.cos(), 0.92 * t.sin());
            let inner = |t: f32| (0.40 - 0.64 * t.cos(), 0.80 * t.sin());
            for n in 0..14 {
                let turn = |k: i32| (k as f32 / 14.0 - 0.5) * 3.5;
                let (a, c) = (turn(n), turn(n + 1));
                shape(&[outer(a), inner(a), inner(c), outer(c)], ink);
            }
        }
        2 => {
            shape(&round(-0.18, 0.0, 0.70, 0.46), ink);
            shape(&[(0.38, 0.0), (0.98, -0.50), (0.98, 0.50)], ink);
            shape(&[(-0.30, 0.38), (0.22, 0.32), (0.10, 0.74)], ink);
        }
        _ => {
            for n in 0..5 {
                let turn = n as f32 / 5.0 * TAU;
                let half = TAU / 10.0;
                shape(
                    &[
                        (0.0, 0.0),
                        ray(turn + half, 0.44),
                        ray(turn, 1.0),
                        ray(turn - half, 0.44),
                    ],
                    ink,
                );
            }
        }
    }
    if symbol == 2 {
        let eye: Vec<_> = round(-0.52, 0.10, 0.09, 0.09)
            .iter()
            .map(|&(x, y)| place(Vec2::new(x, y) * r))
            .collect();
        // Slightly in front of the body, towards the side the symbol faces.
        let out = (eye[6] - eye[0])
            .cross(eye[12] - eye[0])
            .normalize_or_zero()
            * 0.006;
        let eye: Vec<_> = eye.into_iter().map(|p| p + out).collect();
        b.face(&eye, [250, 248, 238]);
    }
}

/// Branches of coral that just break the surface.
pub(super) fn reef(seed: u32) -> Mesh {
    let mut b = Batch::default();
    const TINTS: [Tint; 4] = [
        [242, 108, 110],
        [250, 158, 84],
        [236, 126, 172],
        [246, 196, 96],
    ];
    for n in 0..7_u32 {
        let key = seed * 13 + n * 37;
        let turn = n as f32 * 2.4 + unit(key) * 0.7;
        let out = 0.18 + n as f32 * 0.105;
        let foot = v(turn.cos() * out, -0.55, turn.sin() * out);
        let tint = TINTS[(n as usize + seed as usize) % TINTS.len()];
        let tall = 0.62 + unit(key + 3) * 0.42;
        let top = foot + v(turn.cos() * 0.10, tall, turn.sin() * 0.10);
        b.with(Finish::Gloss, |b| {
            b.cord(
                &[foot, foot.lerp(top, 0.5) + v(0.03, 0.0, 0.02), top],
                0.062,
                tint,
            );
            b.gem(top, 0.085, 0.085, 0.085, 0.0, shift(tint, 22));
            for side in [-1.0_f32, 1.0] {
                let from = foot.lerp(top, 0.62);
                let lean = turn + side * 1.3;
                let tip = from
                    + v(
                        lean.cos() * 0.20,
                        0.17 + unit(key + 5) * 0.1,
                        lean.sin() * 0.20,
                    );
                b.cord(
                    &[from, from.lerp(tip, 0.6) - v(0.0, 0.03, 0.0), tip],
                    0.046,
                    tint,
                );
                b.gem(tip, 0.064, 0.064, 0.064, 0.0, shift(tint, 22));
            }
        });
    }
    b.mesh()
}

fn foam() -> Mesh {
    let mut b = Batch::default();
    b.with(Finish::Gloss, |b| {
        for n in 0..11 {
            let turn = n as f32 * 2.1;
            let r = 0.95 + (n as f32 * 1.7).sin() * 0.28;
            let size = 0.05 + (n % 4) as f32 * 0.018;
            b.gem(
                v(turn.cos() * r, 0.02, turn.sin() * r),
                size,
                size * 0.8,
                size,
                0.0,
                [226, 250, 248],
            );
        }
    });
    b.mesh()
}

/// A flat ring on the water with the radius one.
fn ring() -> Mesh {
    let mut b = Batch::default();
    const PARTS: usize = 40;
    for n in 0..PARTS {
        let edge = |k: usize, r: f32| {
            let (sin, cos) = (k as f32 / PARTS as f32 * TAU).sin_cos();
            v(cos * r, 0.0, sin * r)
        };
        b.face(
            &[
                edge(n, 0.93),
                edge(n + 1, 0.93),
                edge(n + 1, 1.0),
                edge(n, 1.0),
            ],
            [255, 255, 255],
        );
    }
    b.mesh()
}

/// A shell for the photo studio: open with its pearl, or a single half.
#[cfg(test)]
pub(super) fn pearl(inside: bool) -> Mesh {
    let mut b = Batch::default();
    let halves = [(-1.12_f32, 0.10, -0.16), (0.20, 0.0, 0.10)];
    for (lean, y, z) in halves.into_iter().skip(usize::from(!inside)) {
        // A single half stands upright and shows its ribs.
        let tilt = Quat::from_rotation_x(if inside { lean + 1.35 } else { -1.40 });
        for n in 0..9 {
            let turn = (n as f32 / 8.0 - 0.5) * 2.5;
            let tip = tilt * v(turn.sin() * 0.62, 0.05, turn.cos() * 0.62);
            let tone = if n % 2 == 0 {
                [240, 164, 170]
            } else {
                [252, 206, 200]
            };
            b.cord(
                &[
                    v(0.0, y, z),
                    v(0.0, y, z) + tip * 0.55 + tilt * v(0.0, -0.09, 0.0),
                    v(0.0, y, z) + tip,
                ],
                0.10,
                tone,
            );
        }
    }
    if inside {
        b.with(Finish::Gloss, |b| {
            b.gem(v(0.0, 0.30, 0.22), 0.27, 0.27, 0.27, 0.0, [252, 246, 250])
        });
    }
    b.mesh()
}

/// One branch of coral, for the photo studio.
#[cfg(test)]
pub(super) fn twig() -> Mesh {
    let mut b = Batch::default();
    let tint = [242, 108, 110];
    b.with(Finish::Gloss, |b| {
        b.cord(
            &[Vec3::ZERO, v(0.03, 0.4, 0.0), v(0.0, 0.92, 0.0)],
            0.10,
            tint,
        );
        b.gem(v(0.0, 0.92, 0.0), 0.14, 0.14, 0.14, 0.0, shift(tint, 26));
        for (y, x, up) in [(0.22, 0.40, 0.42), (0.34, -0.42, 0.40), (0.60, 0.26, 0.30)] {
            let tip = v(x, y + up, 0.04);
            b.cord(
                &[v(0.02, y, 0.0), v(x * 0.85, y + up * 0.35, 0.03), tip],
                0.078,
                tint,
            );
            b.gem(tip, 0.11, 0.11, 0.11, 0.0, shift(tint, 26));
        }
    });
    b.mesh()
}

/// A plate on its own, for the photo studio.
#[cfg(test)]
pub(super) fn token(symbol: usize) -> Mesh {
    plate(symbol, &super::adventure::palette(Region::Greece))
}

/// The closed gate, for the photo studio.
#[cfg(test)]
pub(super) fn closed_gate(region: Region) -> Vec<Mesh> {
    let colors = super::adventure::palette(region);
    vec![portal(region, &colors), door(region, &colors)]
}

#[allow(clippy::type_complexity)]
pub(crate) fn animate(
    game: Res<Game>,
    adventure: Res<Adventure>,
    time: Res<Time>,
    mut parts: Query<(
        &Part,
        &mut Transform,
        &mut Visibility,
        Option<&MeshMaterial3d<StandardMaterial>>,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut halos: Query<(&Shine, &mut Halo)>,
) {
    let Some((terrain, island)) = adventure
        .terrain
        .as_ref()
        .zip(adventure.active())
        .filter(|_| game.view == View::Adventure)
    else {
        return;
    };
    let here = Vec2::from_array(island.position);
    let depth = terrain.depth(here);
    let clock = game.clock;
    let ease = 1.0 - (-2.6 * time.delta_secs()).exp();
    let shown = |yes: bool| {
        if yes {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let diving = adventure.dive.as_ref().map_or(0.0, |dive| dive.depth());
    for (part, mut place, mut visible, material) in &mut parts {
        match *part {
            Part::Door(base) => {
                let goal = base - if island.gate { DROP } else { 0.0 };
                if (place.translation.y - goal).abs() > 0.002 {
                    place.translation.y += (goal - place.translation.y) * ease;
                }
            }
            Part::Plate(symbol, base) => {
                let down = island.gate || adventure.played.contains(&symbol);
                let goal = base - if down { 0.09 } else { 0.0 };
                if (place.translation.y - goal).abs() > 0.001 {
                    place.translation.y += (goal - place.translation.y) * (ease * 3.0).min(1.0);
                }
            }
            Part::Reef(id) => {
                visible.set_if_neq(shown(!island.pearl_taken(id)));
                place.translation.y = SEA + (clock * 1.5 + id as f32 * 1.9).sin() * 0.035;
            }
            Part::Ripple(n) => {
                let wet = depth > 0.12;
                visible.set_if_neq(shown(wet));
                if !wet {
                    continue;
                }
                let pace = if adventure.moved { 0.95 } else { 0.42 };
                let life = (clock * pace + n as f32 / RIPPLES as f32).fract();
                place.translation = v(here.x, SEA + 0.10, here.y);
                place.scale = Vec3::splat(0.55 + life * 1.35);
                if let Some(material) = material.and_then(|m| materials.get_mut(&m.0)) {
                    let alpha = (life * std::f32::consts::PI).sin() * 0.55;
                    material.base_color.set_alpha(alpha);
                }
            }
            Part::Bubble(n) => {
                let under = diving > 0.25;
                visible.set_if_neq(shown(under));
                if under {
                    let seed = n as f32 * 1.73;
                    let life = (clock * (0.75 + (n % 3) as f32 * 0.17) + seed).fract();
                    let turn = seed * 2.9 + life;
                    let out = 0.18 + (n % 4) as f32 * 0.12;
                    place.translation = v(
                        here.x + turn.cos() * out,
                        SEA + life * 0.42,
                        here.y + turn.sin() * out,
                    );
                    place.scale = Vec3::splat((0.6 + (n % 3) as f32 * 0.4) * (1.1 - life));
                }
            }
        }
    }
    for (shine, mut halo) in &mut halos {
        let twinkle = 0.72 + 0.28 * (clock * 2.2 + halo_phase(*shine)).sin();
        let strength = match *shine {
            Shine::Stone(step) if !island.knows_sign(step) => {
                let gap = terrain.signs[step].distance(here);
                (0.30 + 0.55 * (1.0 - gap / 14.0).clamp(0.0, 1.0)) * twinkle
            }
            Shine::Reef(id) if !island.pearl_taken(id) => 0.55 * twinkle,
            Shine::Gate if island.gate => 0.9 * twinkle,
            _ => 0.0,
        };
        halo.strength = strength;
    }
}

fn halo_phase(shine: Shine) -> f32 {
    match shine {
        Shine::Stone(n) => n as f32 * 1.4,
        Shine::Reef(n) => 2.0 + n as f32 * 1.1,
        Shine::Gate => 0.0,
    }
}

/// The runaway animal hides, follows Nili on her own path and sits down at home.
pub(crate) fn follow(
    game: Res<Game>,
    adventure: Res<Adventure>,
    time: Res<Time>,
    mut pet: Query<(&mut Transform, &mut Visibility), With<Stray>>,
    mut trail: Local<Vec<Vec2>>,
) {
    let Ok((mut place, mut visible)) = pet.single_mut() else {
        return;
    };
    let scene = adventure
        .terrain
        .as_ref()
        .zip(adventure.active())
        .filter(|_| game.view == View::Adventure);
    let found = scene.and_then(|(terrain, island)| {
        (0..terrain.level.encounter_count()).find_map(|slot| {
            let status = island.encounters.visits[slot].status;
            let stray = island.encounter(terrain.level, slot)?.event == Event::Stray;
            (stray && !matches!(status, EncounterStatus::Hidden | EncounterStatus::Offered))
                .then_some((terrain, island, slot, status))
        })
    });
    let Some((terrain, island, slot, status)) = found else {
        visible.set_if_neq(Visibility::Hidden);
        trail.clear();
        return;
    };
    visible.set_if_neq(Visibility::Inherited);
    let here = Vec2::from_array(island.position);
    let now = place.translation.xz();
    let mut goal = match status {
        EncounterStatus::Seeking => terrain.finds[slot],
        EncounterStatus::Carrying => {
            // Even steps along the way, however few frames there are.
            let mut last = *trail.last().unwrap_or(&now);
            if last.distance(here) > 9.0 {
                last = here;
            }
            while last.distance(here) > 0.25 {
                last = last.move_towards(here, 0.25);
                trail.push(last);
            }
            if trail.is_empty() {
                trail.push(last);
            }
            // A good step behind Nili, on the way she took.
            while trail.len() > 6 {
                trail.remove(0);
            }
            trail[0]
        }
        _ => terrain.events[slot] + Vec2::new(0.75, 1.15),
    };
    if status != EncounterStatus::Carrying {
        trail.clear();
    }
    let gap = goal - now;
    if gap.length() > 9.0 || status == EncounterStatus::Seeking {
        place.translation = v(goal.x, 0.0, goal.y);
    } else {
        goal = now + gap * (1.0 - (-7.0 * time.delta_secs()).exp());
        place.translation = v(goal.x, 0.0, goal.y);
    }
    let moving = gap.length() > 0.12 && status != EncounterStatus::Seeking;
    let hop = if moving {
        (game.clock * 13.0).sin().abs() * 0.10
    } else {
        0.0
    };
    // In the water only head and back show.
    place.translation.y = terrain.height(goal).max(SEA - 0.22) + hop;
    let look = if moving { gap } else { here - goal };
    if look.length_squared() > 0.01 {
        let turn = Quat::from_rotation_y(look.x.atan2(look.y));
        place.rotation = place
            .rotation
            .slerp(turn, 1.0 - (-8.0 * time.delta_secs()).exp());
    }
    place.scale = Vec3::splat(1.25);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adventure::Level;

    #[test]
    fn the_new_models_are_drawn_the_right_way_round_and_stay_light() {
        for region in Region::ALL {
            let first = region as usize * crate::campaign::CORE_HARBORS;
            let terrain = Terrain::new(Level::at(first));
            let colors = super::super::adventure::palette(region);
            let fixed = [
                land(&terrain, &colors),
                portal(region, &colors),
                door(region, &colors),
            ];
            let plates = (0..SIGNS).flat_map(|n| [plate(n, &colors), stone(n, n, &colors)]);
            let reefs = (0..terrain.reefs.len()).map(|n| reef(n as u32));
            let total: usize = fixed
                .into_iter()
                .chain(plates)
                .chain(reefs)
                .map(|mesh| mesh.count_vertices())
                .sum();
            assert!(total < 26_000, "{region:?}: {total}");
        }
        // Every symbol faces out of its stone and up from its plate.
        for (symbol, ink) in INKS.into_iter().enumerate() {
            for (up, place) in [
                (Vec3::Z, (|p: Vec2| v(p.x, p.y, 0.0)) as fn(Vec2) -> Vec3),
                (Vec3::Y, |p: Vec2| v(p.x, 0.0, -p.y)),
            ] {
                let mut b = Batch::default();
                emblem(&mut b, symbol, 1.0, ink, place);
                let mesh = b.mesh();
                let normals = mesh
                    .attribute(Mesh::ATTRIBUTE_NORMAL)
                    .and_then(|values| values.as_float3())
                    .unwrap();
                assert!(
                    normals.iter().all(|&n| Vec3::from_array(n).dot(up) > 0.9),
                    "{symbol}"
                );
            }
        }
    }
}
