//! Nili: a soft, seamless body, a head that looks around, blinks and beams, ears that
//! twitch and a tail that wags. The walk and the work poses live with the scene.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::{
    adventure::Adventure,
    cosmetics::{Category, Cosmetic},
    game::{Game, Panel, View},
    save::Campaign,
};

use super::{
    Hippo, Limb,
    clay::Clay,
    clothes,
    mesh::{Batch, Finish, Tint, shift, v},
    surface::Matte,
};

const HIDE: Tint = [183, 161, 210];
const SHADE: Tint = [152, 130, 185];
const BELLY: Tint = [214, 196, 226];
const MUZZLE: Tint = [234, 188, 200];
const ROSE: Tint = [230, 132, 150];
const DARK: Tint = [72, 44, 68];
const LIP: Tint = [142, 74, 98];
const LINEN: Tint = [240, 225, 190];
const SCARF: Tint = [240, 168, 66];

/// The head turns around this point in the neck.
const NECK: Vec3 = Vec3::new(0.0, 1.02, 0.0);
const TAIL: Vec3 = Vec3::new(0.0, 0.70, -0.33);
const EAR: Vec3 = Vec3::new(0.262, 1.49, 0.0);
const EYE: Vec3 = Vec3::new(0.188, 1.375, 0.330);

/// A moving part of Nili's face or body.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Feature {
    Head,
    Eye(f32),
    /// Closed, curved eyes for a moment of joy.
    Beam,
    /// The open mouth that goes with them.
    Laugh,
    Ear(f32),
    Tail,
    /// The plain linen, worn while nothing from the wardrobe covers it.
    Linen,
    /// The honey-coloured scarf, unless something else hangs around the neck.
    Scarf,
}

pub(super) fn spawn(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<Matte>,
) {
    let coat = MeshMaterial3d(material.clone());
    parent.spawn((Mesh3d(meshes.add(body())), coat.clone()));
    parent.spawn((
        Feature::Tail,
        Mesh3d(meshes.add(tail())),
        coat.clone(),
        Transform::from_translation(TAIL),
    ));
    parent.spawn((
        Feature::Linen,
        Mesh3d(meshes.add(linen())),
        coat.clone(),
        Transform::default(),
    ));
    parent.spawn((
        Feature::Scarf,
        Mesh3d(meshes.add(neckerchief())),
        coat.clone(),
        Transform::default(),
    ));
    for item in Cosmetic::ALL {
        if item.category() != Category::Head {
            clothes::hang(parent, item, meshes, material, Vec3::ZERO);
        }
    }
    parent
        .spawn((
            Feature::Head,
            Mesh3d(meshes.add(head())),
            coat.clone(),
            Transform::from_translation(NECK),
        ))
        .with_children(|face| {
            let mut add = |feature, mesh: Mesh, at: Vec3, shown| {
                face.spawn((
                    feature,
                    Mesh3d(meshes.add(mesh)),
                    coat.clone(),
                    Transform::from_translation(at - NECK),
                    shown,
                ));
            };
            for side in [-1.0, 1.0] {
                let mirror = v(side, 1.0, 1.0);
                add(
                    Feature::Eye(side),
                    eye(side),
                    EYE * mirror,
                    Visibility::Inherited,
                );
                add(
                    Feature::Ear(side),
                    ear(side),
                    EAR * mirror,
                    Visibility::Inherited,
                );
            }
            add(Feature::Beam, beaming(), NECK, Visibility::Hidden);
            add(Feature::Laugh, laugh(), NECK, Visibility::Hidden);
            for item in Cosmetic::ALL {
                if item.category() == Category::Head {
                    clothes::hang(face, item, meshes, material, -NECK);
                }
            }
        });
    for side in [-1.0, 1.0] {
        for leg in [false, true] {
            let (pivot, geometry) = limb(side, leg);
            parent
                .spawn((
                    Limb { side, leg },
                    Mesh3d(meshes.add(geometry)),
                    coat.clone(),
                    Transform::from_translation(pivot),
                ))
                .with_children(|limb| {
                    if !leg {
                        clothes::sleeves(limb, side, meshes, material);
                    }
                });
        }
    }
}

fn body() -> Mesh {
    let mut clay = Clay::default();
    clay.egg(v(0.0, 0.76, -0.03), v(0.40, 0.40, 0.325), 0.12, HIDE)
        .egg(v(0.0, 0.94, -0.02), v(0.33, 0.20, 0.27), 0.16, HIDE)
        .egg(v(0.0, 0.70, 0.045), v(0.330, 0.30, 0.262), 0.12, HIDE);
    for side in [-1.0, 1.0] {
        clay.egg(v(side * 0.19, 0.50, -0.02), v(0.19, 0.17, 0.21), 0.10, HIDE);
    }
    clay.blush(v(0.0, 0.70, 0.36), v(0.30, 0.34, 0.24), 0.9, BELLY);
    clay.mesh(0.036, Finish::Skin)
}

fn head() -> Mesh {
    let at = |x, y, z| v(x, y, z) - NECK;
    let mut clay = Clay::default();
    clay.egg(at(0.0, 1.285, 0.035), v(0.405, 0.325, 0.335), 0.10, HIDE)
        .egg(at(0.0, 1.10, 0.0), v(0.30, 0.18, 0.25), 0.12, HIDE)
        // A broad muzzle with full cheeks and two nostril bumps.
        .egg(at(0.0, 1.115, 0.335), v(0.355, 0.185, 0.250), 0.09, MUZZLE);
    for side in [-1.0, 1.0] {
        clay.egg(
            at(side * 0.215, 1.095, 0.365),
            v(0.180, 0.165, 0.205),
            0.08,
            MUZZLE,
        )
        .egg(
            at(side * 0.155, 1.235, 0.470),
            v(0.088, 0.066, 0.090),
            0.07,
            MUZZLE,
        )
        // Brow bumps, so the eyes sit high up as a hippo's do.
        .egg(
            at(side * 0.190, 1.425, 0.215),
            v(0.115, 0.105, 0.115),
            0.09,
            HIDE,
        );
    }
    clay.egg(at(0.0, 0.985, 0.325), v(0.275, 0.090, 0.205), 0.05, MUZZLE);
    for side in [-1.0, 1.0] {
        clay.egg(
            at(side * 0.150, 1.262, 0.558),
            v(0.030, 0.022, 0.030),
            0.018,
            [150, 88, 112],
        )
        .carve()
        .blush(
            at(side * 0.325, 1.165, 0.400),
            v(0.105, 0.080, 0.14),
            0.75,
            ROSE,
        );
    }
    clay.blush(
        at(0.0, 1.62, 0.05),
        v(0.30, 0.10, 0.28),
        0.5,
        shift(HIDE, 14),
    )
    .blush(
        at(0.0, 1.33, 0.40),
        v(0.10, 0.16, 0.14),
        0.55,
        shift(HIDE, 16),
    );
    let mut batch = Batch::default();
    batch.with(Finish::Skin, |b| clay.fire(b, 0.027));
    // The smile follows the round muzzle, with a dimple at each end.
    let smile: Vec<Vec3> = (0..=20)
        .map(|i| {
            let t = i as f32 / 10.0 - 1.0;
            clay.settle(
                at(t * 0.235, 1.035 + t * t * 0.075, 0.60 - t * t * 0.08),
                0.0,
            )
        })
        .collect();
    batch.cord(&smile, 0.0105, LIP);
    for tip in [smile[0], smile[20]] {
        batch.gem(tip, 0.019, 0.017, 0.013, 0.0, LIP);
    }
    // Two little teeth peek out below it.
    for side in [-1.0, 1.0] {
        let mut tooth = Clay::default();
        let root = clay.settle(at(side * 0.080, 1.018, 0.60), -0.004);
        tooth.egg(root, v(0.030, 0.034, 0.018), 0.01, [255, 249, 232]);
        batch.with(Finish::Gloss, |b| tooth.fire(b, 0.012));
    }
    batch.mesh()
}

fn eye(side: f32) -> Mesh {
    let mut ball = Clay::default();
    ball.egg(Vec3::ZERO, v(0.064, 0.083, 0.046), 0.01, [42, 25, 44])
        // A warm glimmer in the lower half.
        .blush(
            v(0.0, -0.046, 0.034),
            v(0.056, 0.040, 0.05),
            0.85,
            [150, 86, 108],
        );
    let mut batch = Batch::default();
    batch.with(Finish::Gloss, |b| ball.fire(b, 0.0155));
    batch.with(Finish::Flame, |b| {
        for (x, y, r) in [(-0.019, 0.034, 0.0205), (0.022, -0.030, 0.0105)] {
            let mut spark = Clay::default();
            let at = ball.settle(v(x, y, 0.05), 0.0);
            spark.egg(at, v(r, r * 1.1, 0.008), 0.004, [255, 252, 246]);
            spark.fire(b, r * 0.5);
        }
    });
    // Lashes on the outer corner.
    for (up, long) in [(0.050, 0.036), (0.020, 0.030)] {
        let from = v(side * 0.052, up, 0.018);
        batch.cord(&[from, from + v(side * long, 0.022, -0.012)], 0.0075, DARK);
    }
    batch.mesh()
}

fn beaming() -> Mesh {
    let mut batch = Batch::default();
    for side in [-1.0, 1.0] {
        let arc: Vec<Vec3> = (0..=8)
            .map(|i| {
                let a = PI * (0.10 + 0.80 * i as f32 / 8.0);
                EYE * v(side, 1.0, 1.0) - NECK
                    + v(
                        a.cos() * 0.066,
                        a.sin() * 0.060 - 0.030,
                        0.026 + a.sin() * 0.006,
                    )
            })
            .collect();
        batch.cord(&arc, 0.0145, DARK);
    }
    batch.mesh()
}

fn laugh() -> Mesh {
    let at = |x, y, z| v(x, y, z) - NECK;
    let mut batch = Batch::default();
    let mut mouth = Clay::default();
    // A wide half moon: round below, flat above.
    mouth
        .egg(
            at(0.0, 1.030, 0.522),
            v(0.158, 0.094, 0.075),
            0.02,
            [112, 40, 64],
        )
        .egg(
            at(0.0, 1.135, 0.60),
            v(0.24, 0.085, 0.14),
            0.02,
            [112, 40, 64],
        )
        .carve();
    mouth.fire(&mut batch, 0.019);
    let mut tongue = Clay::default();
    tongue.egg(
        at(0.0, 0.982, 0.552),
        v(0.088, 0.036, 0.040),
        0.01,
        [244, 140, 152],
    );
    tongue.fire(&mut batch, 0.019);
    batch.mesh()
}

fn ear(side: f32) -> Mesh {
    let mut clay = Clay::default();
    let turn = Quat::from_rotation_z(-side * 0.42);
    clay.turned_egg(
        turn * v(0.0, 0.075, 0.0),
        v(0.098, 0.112, 0.070),
        turn,
        0.03,
        HIDE,
    )
    .limb(
        v(-side * 0.03, -0.06, 0.0),
        turn * v(0.0, 0.03, 0.0),
        (0.062, 0.060),
        0.04,
        HIDE,
    )
    .turned_egg(
        turn * v(0.0, 0.082, 0.068),
        v(0.058, 0.072, 0.040),
        turn,
        0.02,
        ROSE,
    )
    .carve();
    clay.mesh(0.022, Finish::Skin)
}

fn tail() -> Mesh {
    let mut clay = Clay::default();
    let line = [
        v(0.0, 0.0, 0.06),
        v(0.0, 0.02, -0.075),
        v(0.01, 0.075, -0.135),
        v(0.03, 0.140, -0.150),
    ];
    for (i, pair) in line.windows(2).enumerate() {
        let r = 0.050 - i as f32 * 0.007;
        clay.limb(pair[0], pair[1], (r, r - 0.007), 0.05, HIDE);
    }
    clay.egg(v(0.04, 0.175, -0.150), v(0.046, 0.056, 0.042), 0.03, SHADE);
    clay.mesh(0.017, Finish::Skin)
}

/// The joint an arm swings around.
pub(super) fn shoulder(side: f32) -> Vec3 {
    v(side * 0.355, 0.905, 0.01)
}

/// The limb and the joint it turns around.
fn limb(side: f32, leg: bool) -> (Vec3, Mesh) {
    let mut clay = Clay::default();
    let toe: Tint = [243, 214, 216];
    if leg {
        let pivot = v(side * 0.200, 0.44, 0.0);
        let at = |x: f32, y: f32, z: f32| v(side * x, y, z) - pivot;
        clay.limb(
            at(0.200, 0.46, -0.01),
            at(0.205, 0.17, 0.0),
            (0.165, 0.140),
            0.07,
            HIDE,
        )
        .egg(at(0.208, 0.105, 0.055), v(0.155, 0.100, 0.205), 0.07, HIDE);
        for i in -1..=1 {
            let x = 0.208 + i as f32 * 0.083;
            let z = 0.222 - (i as f32).abs() * 0.022;
            clay.egg(at(x, 0.075, z), v(0.046, 0.045, 0.044), 0.02, toe);
        }
        clay.blush(at(0.20, 0.0, 0.06), v(0.22, 0.06, 0.28), 0.6, SHADE);
        return (pivot, clay.mesh(0.030, Finish::Skin));
    }
    let pivot = shoulder(side);
    let at = |x: f32, y: f32, z: f32| v(side * x, y, z) - pivot;
    clay.limb(
        at(0.330, 0.895, 0.0),
        at(0.450, 0.690, 0.045),
        (0.112, 0.100),
        0.06,
        HIDE,
    )
    .egg(at(0.468, 0.610, 0.075), v(0.108, 0.106, 0.112), 0.06, HIDE)
    // A thumb.
    .egg(at(0.388, 0.622, 0.145), v(0.042, 0.054, 0.046), 0.03, HIDE);
    for i in 0..3 {
        let x = 0.425 + i as f32 * 0.048;
        clay.egg(at(x, 0.535, 0.135), v(0.026, 0.026, 0.026), 0.015, toe);
    }
    (pivot, clay.mesh(0.026, Finish::Skin))
}

/// A sleeveless linen shirt with soft folds and the honey-coloured scarf.
fn linen() -> Mesh {
    let mut batch = Batch::default();
    batch.drape(
        v(0.0, 0.0, -0.022),
        &[
            (0.425, 0.452, 0.402),
            (0.50, 0.456, 0.408),
            (0.64, 0.455, 0.408),
            (0.80, 0.436, 0.386),
            (0.93, 0.405, 0.352),
            (1.015, 0.338, 0.290),
        ],
        (11.0, 0.016),
        |along, _| {
            if along < 0.09 {
                [198, 150, 92]
            } else if along < 0.13 {
                [250, 238, 210]
            } else {
                LINEN
            }
        },
    );
    batch.mesh()
}

fn neckerchief() -> Mesh {
    let mut batch = Batch::default();
    scarf(&mut batch, SCARF);
    batch.mesh()
}

pub(super) fn scarf(batch: &mut Batch, tint: Tint) {
    let ring: Vec<Vec3> = (0..=28)
        .map(|i| {
            let a = i as f32 / 28.0 * TAU;
            let sag = 0.030 * (a.sin() * 0.5 + 0.5);
            v(
                a.cos() * (0.325 + 0.010 * (a * 7.0).sin()),
                0.998 - sag + 0.008 * (a * 5.0).cos(),
                a.sin() * 0.290 + 0.006,
            )
        })
        .collect();
    batch.cord(&ring, 0.062, tint);
    let knot = v(-0.205, 0.955, 0.285);
    batch.gem(knot, 0.074, 0.062, 0.058, 0.3, shift(tint, 8));
    for (x, long, tone) in [(-0.055, 0.215, -10), (0.040, 0.165, -22)] {
        let mut clay = Clay::default();
        clay.limb(
            knot + v(x * 0.3, -0.02, 0.0),
            knot + v(x * 1.6, -long, 0.052),
            (0.026, 0.058),
            0.02,
            shift(tint, tone),
        );
        clay.fire(batch, 0.022);
    }
    batch.with(Finish::Gloss, |b| {
        b.gem(
            knot + v(0.0, 0.0, 0.055),
            0.036,
            0.036,
            0.018,
            0.0,
            [214, 150, 62],
        );
    });
}

/// How long a happy moment lasts.
const JOY: f32 = 1.15;

/// The face and everything that moves by itself, in the street, on the islands and in
/// the wardrobe alike.
#[allow(clippy::type_complexity)]
pub(crate) fn animate(
    game: Res<Game>,
    save: Res<Campaign>,
    adventure: Res<Adventure>,
    time: Res<Time>,
    mut parts: Query<(&Feature, &mut Transform, &mut Visibility), Without<Hippo>>,
    mut pose: Local<(f32, Vec3)>,
) {
    let t = game.clock;
    let dt = time.delta_secs();
    let wardrobe = game.panel == Panel::Wardrobe;
    let island = game.view == View::Adventure;
    let moving = !wardrobe
        && if island {
            adventure.moved
        } else {
            game.walking
        };
    let recent = |since: f32| (0.0..JOY).contains(&(t - since));
    let joyful = game.delivery().is_some_and(|done| recent(done.since))
        || game
            .street_action
            .is_some_and(|(_, activity, since)| activity.animal() && recent(since))
        || game.pops.0.iter().any(|pop| pop.big && pop.age < JOY)
        || wardrobe && (t * 0.23).fract() < 0.16;
    let joy = if joyful { 1.0 } else { 0.0 };
    pose.0 += (joy - pose.0) * (1.0 - (-14.0 * dt).exp());
    // Idle glances: a new direction every few seconds, held for a moment.
    let beat = (t / 2.7).floor();
    let glance = |n: f32| {
        ((beat * 12.9898 + n * 78.233).sin() * 43_758.547)
            .fract()
            .abs()
    };
    let look = if moving {
        let step = if island {
            adventure.gait
        } else {
            game.walk_distance * 6.2
        };
        v(0.05 + (step * 2.0).sin() * 0.035, 0.0, step.sin() * 0.05)
    } else if adventure.harvesting.is_some() && island {
        v(0.20, 0.0, 0.0)
    } else {
        v(
            glance(1.0) * 0.12 - 0.05,
            glance(2.0) * 0.62 - 0.31,
            glance(3.0) * 0.16 - 0.08,
        )
    };
    let look = look * (1.0 - pose.0) + v(-0.13, 0.0, (t * 9.0).sin() * 0.06) * pose.0;
    let ease = 1.0 - (-6.5 * dt).exp();
    pose.1 = pose.1.lerp(look, ease);
    // Now and then a double blink.
    let span = (t / 3.3).floor();
    let into = t - span * 3.3 - glance(span + 5.0) * 1.2;
    let blink = |from: f32| 1.0 - ((into - from) / 0.075).abs().min(1.0);
    let lid = blink(0.3).max(if glance(7.0) > 0.6 { blink(0.56) } else { 0.0 });
    let wears = |category| {
        Cosmetic::ALL
            .into_iter()
            .any(|item| item.category() == category && save.wardrobe.wearing(item))
    };
    let clothed = wears(Category::Garment);
    let plain = !clothed && !wears(Category::Accessory);
    for (feature, mut transform, mut shown) in &mut parts {
        let visible = match feature {
            Feature::Eye(_) => pose.0 < 0.5,
            Feature::Beam | Feature::Laugh => pose.0 >= 0.5,
            Feature::Linen => !clothed,
            Feature::Scarf => plain,
            _ => true,
        };
        shown.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        match *feature {
            Feature::Head => {
                let breath = (t * 2.1).sin() * 0.004;
                transform.translation = NECK + Vec3::Y * (breath + pose.0 * 0.016);
                transform.rotation = Quat::from_euler(EulerRot::YXZ, pose.1.y, pose.1.x, pose.1.z);
            }
            Feature::Eye(_) => transform.scale.y = 1.0 - lid * 0.92,
            Feature::Ear(side) => {
                let flick = ((t * 0.31 + side * 0.17).fract() - 0.93).max(0.0) / 0.07;
                let twitch = (flick * PI).sin() * (flick * TAU * 2.0).sin() * 0.45;
                let flap = if moving { (t * 11.0).sin() * 0.07 } else { 0.0 };
                transform.rotation = Quat::from_rotation_z(side * (twitch + flap - pose.0 * 0.20));
            }
            Feature::Tail => {
                let speed = if pose.0 > 0.3 { 17.0 } else { 5.0 };
                let swing = 0.16 + pose.0 * 0.45 + if moving { 0.16 } else { 0.0 };
                transform.rotation = Quat::from_rotation_y((t * speed).sin() * swing);
            }
            _ => {}
        }
    }
}

/// Nili standing still, for the photo studio.
#[cfg(test)]
pub(super) fn figure(outfit: &[Cosmetic], happy: bool) -> Vec<(Mesh, Transform)> {
    let mut parts = vec![(body(), Vec3::ZERO), (tail(), TAIL), (head(), NECK)];
    for side in [-1.0, 1.0] {
        let mirror = v(side, 1.0, 1.0);
        parts.push((ear(side), EAR * mirror));
        if !happy {
            parts.push((eye(side), EYE * mirror));
        }
        for leg in [false, true] {
            let (pivot, mesh) = limb(side, leg);
            parts.push((mesh, pivot));
        }
    }
    if happy {
        parts.extend([(beaming(), NECK), (laugh(), NECK)]);
    }
    if !outfit
        .iter()
        .any(|item| item.category() == Category::Garment)
    {
        parts.push((linen(), Vec3::ZERO));
        if !outfit
            .iter()
            .any(|item| item.category() == Category::Accessory)
        {
            parts.push((neckerchief(), Vec3::ZERO));
        }
    }
    for &item in outfit {
        parts.push((clothes::model(item), Vec3::ZERO));
        for side in [-1.0, 1.0] {
            if let Some(mesh) = clothes::sleeve(item, side) {
                parts.push((mesh, shoulder(side)));
            }
        }
    }
    parts
        .into_iter()
        .map(|(mesh, at)| (mesh, Transform::from_translation(at)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nili_stays_light_enough_for_a_phone() {
        let parts = [
            body(),
            head(),
            eye(1.0),
            eye(-1.0),
            ear(1.0),
            ear(-1.0),
            tail(),
            linen(),
            limb(1.0, true).1,
            limb(-1.0, true).1,
            limb(1.0, false).1,
            limb(-1.0, false).1,
        ];
        let count: usize = parts.iter().map(Mesh::count_vertices).sum();
        assert!(count < 24_000, "{count}");
    }
}
