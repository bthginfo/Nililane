use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::{
    campaign::CHAPTERS,
    game::{Game, Panel, View},
    save::Campaign,
    street::{self, Activity, Spot},
};

use super::{
    clay::Clay,
    mesh::{Batch, Finish, Tint, shift, v},
};

#[derive(Component)]
pub(crate) struct StreetProp {
    slot: usize,
    activity: Activity,
}

#[derive(Component)]
pub(crate) struct PetJoint {
    slot: usize,
    activity: Activity,
    part: Part,
}

/// A pet as it stands, for the photo studio.
#[cfg(test)]
pub(super) fn figure(cat: bool) -> Vec<(Mesh, Transform)> {
    let (coat, fur) = colours(cat);
    let mut parts = vec![
        (torso(cat, coat, fur), Vec3::ZERO),
        (head(cat, coat, fur), v(0.0, 0.50, 0.255)),
        (tail(cat, coat, fur), v(0.0, 0.432, -0.313)),
    ];
    for x in [-0.114, 0.114] {
        for z in [-0.19, 0.20] {
            parts.push((leg(cat, coat, fur), v(x, 0.30, z)));
        }
    }
    parts
        .into_iter()
        .map(|(mesh, at)| (mesh, Transform::from_translation(at)))
        .collect()
}

fn colours(cat: bool) -> (Tint, Tint) {
    if cat {
        ([230, 150, 78], [255, 232, 190])
    } else {
        ([186, 122, 82], [250, 230, 200])
    }
}

#[derive(Clone, Copy)]
enum Part {
    Head,
    Tail,
    Leg(usize),
}

pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, art: Res<super::Art>) {
    let material = art.live.clone();
    let debris = [Activity::Leaves, Activity::Scraps].map(|activity| meshes.add(litter(activity)));
    for slot in [0, 2] {
        for (activity, mesh) in [Activity::Leaves, Activity::Scraps]
            .into_iter()
            .zip(&debris)
        {
            commands.spawn((
                StreetProp { slot, activity },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
            ));
        }
    }
    for activity in [Activity::Cat, Activity::Dog] {
        let slot = 1;
        let cat = activity == Activity::Cat;
        let (coat, fur) = colours(cat);
        commands
            .spawn((
                StreetProp { slot, activity },
                Mesh3d(meshes.add(torso(cat, coat, fur))),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|pet| {
                let mut joint = |part, rest, mesh| {
                    pet.spawn((
                        PetJoint {
                            slot,
                            activity,
                            part,
                        },
                        Mesh3d(meshes.add(mesh)),
                        MeshMaterial3d(material.clone()),
                        Transform::from_translation(rest),
                    ));
                };
                joint(Part::Head, v(0.0, 0.50, 0.255), head(cat, coat, fur));
                joint(Part::Tail, v(0.0, 0.432, -0.313), tail(cat, coat, fur));
                for n in 0..4 {
                    let rest = v(
                        if n % 2 == 0 { -0.114 } else { 0.114 },
                        0.30,
                        if n / 2 == 0 { -0.19 } else { 0.20 },
                    );
                    joint(Part::Leg(n), rest, leg(cat, coat, fur));
                }
            });
    }
}

fn torso(cat: bool, coat: Tint, fur: Tint) -> Mesh {
    let mut clay = Clay::default();
    let wide = if cat { 0.135 } else { 0.165 };
    clay.egg(v(0.0, 0.360, 0.0), v(wide * 0.94, 0.135, 0.260), 0.07, coat)
        .egg(
            v(0.0, 0.352, -0.180),
            v(wide * 1.08, 0.150, 0.150),
            0.08,
            coat,
        )
        .egg(
            v(0.0, 0.385, 0.185),
            v(wide * 0.98, 0.150, 0.140),
            0.08,
            coat,
        )
        .limb(
            v(0.0, 0.42, 0.20),
            v(0.0, 0.52, 0.27),
            (0.105, 0.090),
            0.06,
            coat,
        )
        .blush(v(0.0, 0.33, 0.31), v(0.13, 0.17, 0.13), 1.0, fur)
        .blush(v(0.0, 0.20, 0.02), v(0.14, 0.09, 0.32), 0.8, fur);
    if !cat {
        clay.blush(
            v(-0.13, 0.42, -0.12),
            v(0.12, 0.13, 0.16),
            0.9,
            [132, 82, 62],
        )
        .blush(v(0.12, 0.46, -0.19), v(0.12, 0.10, 0.12), 0.9, fur);
    }
    let mut b = Batch::default();
    b.with(Finish::Skin, |b| {
        clay.fire_with(b, 0.024, |p, colour| {
            if !cat {
                return colour;
            }
            // Tabby stripes across the back.
            let stripe = ((p.z * 62.0 + p.x.abs() * 14.0).sin() * 3.0 - 1.4).clamp(0.0, 1.0);
            let back = ((p.y - 0.36) / 0.08).clamp(0.0, 1.0);
            colour.lerp(v(172.0, 88.0, 50.0), stripe * back * 0.8)
        });
    });
    if !cat {
        let ring: Vec<Vec3> = (0..=18)
            .map(|i| {
                let a = (i % 18) as f32 / 18.0 * TAU;
                v(
                    a.cos() * 0.112,
                    0.462 + a.sin() * 0.072,
                    0.245 - a.sin() * 0.072,
                )
            })
            .collect();
        b.cord(&ring, 0.020, [56, 146, 146]);
        b.with(Finish::Gloss, |b| {
            b.gem(
                v(0.0, 0.375, 0.345),
                0.032,
                0.034,
                0.014,
                0.0,
                [246, 196, 90],
            );
        });
    }
    b.mesh()
}

fn head(cat: bool, coat: Tint, fur: Tint) -> Mesh {
    let mut clay = Clay::default();
    let dark: Tint = [44, 32, 38];
    let wide = if cat { 0.150 } else { 0.158 };
    let nose = if cat { 0.185 } else { 0.262 };
    clay.egg(v(0.0, 0.075, 0.050), v(wide, 0.134, 0.132), 0.05, coat);
    for side in [-1.0, 1.0] {
        // Round cheeks around a small muzzle.
        clay.egg(
            v(side * 0.042, 0.030, if cat { 0.150 } else { 0.165 }),
            v(0.056, 0.048, if cat { 0.050 } else { 0.085 }),
            0.035,
            fur,
        );
        if cat {
            clay.limb(
                v(side * 0.090, 0.140, 0.040),
                v(side * 0.118, 0.248, 0.030),
                (0.060, 0.014),
                0.030,
                coat,
            );
        } else {
            clay.blush(
                v(side * 0.075, 0.150, 0.140),
                v(0.05, 0.045, 0.06),
                0.9,
                fur,
            );
        }
    }
    if !cat {
        clay.egg(v(0.0, 0.040, 0.180), v(0.052, 0.050, 0.080), 0.03, fur)
            .blush(v(0.0, 0.17, 0.15), v(0.030, 0.12, 0.09), 1.0, fur);
    }
    clay.blush(v(0.0, -0.05, 0.10), v(0.13, 0.06, 0.12), 0.9, fur);
    let mut b = Batch::default();
    b.with(Finish::Skin, |b| {
        clay.fire_with(b, 0.0185, |p, colour| {
            if !cat {
                return colour;
            }
            let stripe = ((p.x.abs() * 95.0).cos() * 2.4 - 1.0).clamp(0.0, 1.0);
            let brow = ((p.y - 0.135) / 0.03).clamp(0.0, 1.0) * f32::from(p.y < 0.21);
            colour.lerp(v(172.0, 88.0, 50.0), stripe * brow * 0.8)
        });
    });
    for side in [-1.0, 1.0] {
        let eye = clay.settle(v(side * 0.066, 0.092, 0.24), 0.0);
        b.with(Finish::Gloss, |b| {
            let mut ball = Clay::default();
            if cat {
                ball.egg(eye, v(0.028, 0.032, 0.018), 0.005, [156, 190, 84]);
                ball.blush(eye + v(0.0, 0.0, 0.02), v(0.017, 0.034, 0.03), 1.0, dark);
            } else {
                ball.egg(eye, v(0.026, 0.031, 0.019), 0.005, dark);
            }
            ball.fire(b, 0.0085);
        });
        b.with(Finish::Flame, |b| {
            b.gem(
                eye + v(-0.007, 0.012, 0.018),
                0.008,
                0.009,
                0.005,
                0.0,
                [255, 252, 244],
            );
        });
        if cat {
            let inner = [
                v(side * 0.076, 0.170, 0.088),
                v(side * 0.128, 0.162, 0.074),
                v(side * 0.117, 0.234, 0.052),
            ];
            b.face(&inner, [232, 158, 160]);
            b.face(&[inner[1], inner[0], inner[2]], [232, 158, 160]);
            for n in 0..3 {
                b.cord(
                    &[
                        v(side * 0.070, 0.026 + n as f32 * 0.010, 0.188),
                        v(side * 0.190, 0.004 + n as f32 * 0.034, 0.168),
                    ],
                    0.0028,
                    [250, 238, 214],
                );
            }
        } else {
            // Soft ears hang down beside the head.
            let mut flap = Clay::default();
            flap.limb(
                v(side * 0.120, 0.155, 0.035),
                v(side * 0.178, 0.085, 0.050),
                (0.046, 0.050),
                0.03,
                shift(coat, -30),
            )
            .limb(
                v(side * 0.178, 0.085, 0.050),
                v(side * 0.180, 0.000, 0.066),
                (0.048, 0.036),
                0.03,
                shift(coat, -44),
            );
            b.with(Finish::Skin, |b| flap.fire(b, 0.019));
        }
        // The smile starts at the nose.
        let lip: Vec<Vec3> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                let y = 0.034 - (t * PI).sin() * 0.020;
                clay.settle(v(side * t * 0.056, y, 0.30), 0.0)
            })
            .collect();
        b.cord(&lip, 0.0045, [96, 58, 58]);
    }
    let tip = clay.settle(v(0.0, 0.062, 0.32), 0.0);
    b.with(Finish::Gloss, |b| {
        b.gem(
            tip.with_z(tip.z.min(nose)),
            0.022,
            0.017,
            0.016,
            0.0,
            if cat { [214, 122, 134] } else { [48, 36, 40] },
        );
    });
    b.mesh()
}

fn tail(cat: bool, coat: Tint, fur: Tint) -> Mesh {
    let points = if cat {
        [
            v(0.0, 0.0, 0.04),
            v(0.0, 0.060, -0.090),
            v(0.0, 0.190, -0.150),
            v(0.020, 0.320, -0.140),
            v(0.070, 0.390, -0.090),
        ]
    } else {
        [
            v(0.0, 0.0, 0.04),
            v(0.0, 0.050, -0.070),
            v(0.0, 0.140, -0.150),
            v(0.020, 0.230, -0.170),
            v(0.030, 0.290, -0.130),
        ]
    };
    let thick = if cat {
        [0.042, 0.038, 0.036, 0.034, 0.030]
    } else {
        [0.040, 0.040, 0.044, 0.040, 0.022]
    };
    let mut clay = Clay::default();
    for i in 0..4 {
        let tone = if i == 3 { fur } else { coat };
        clay.limb(
            points[i],
            points[i + 1],
            (thick[i], thick[i + 1]),
            0.03,
            tone,
        );
    }
    clay.mesh(0.020, Finish::Skin)
}

fn leg(cat: bool, coat: Tint, fur: Tint) -> Mesh {
    let mut clay = Clay::default();
    let wide = if cat { 0.044 } else { 0.053 };
    clay.limb(
        v(0.0, 0.0, 0.0),
        v(0.0, -0.215, 0.004),
        (wide * 1.25, wide * 0.80),
        0.03,
        coat,
    )
    .egg(
        v(0.0, -0.252, 0.024),
        v(wide, 0.040, wide * 1.45),
        0.03,
        fur,
    );
    clay.mesh(0.0195, Finish::Skin)
}

fn litter(activity: Activity) -> Mesh {
    let mut mesh = Batch::default();
    if activity == Activity::Leaves {
        for i in 0..6 {
            let angle = i as f32 * 2.399;
            let p = v(angle.cos() * 0.14, 0.023, angle.sin() * 0.15);
            let q = |x, y, z| p + Quat::from_rotation_y(angle) * v(x, y, z);
            let tone = [[199, 127, 62], [172, 142, 58], [217, 163, 75]][i % 3];
            for face in [
                [
                    q(-0.082, 0.004, 0.0),
                    q(0.0, 0.032, 0.0),
                    q(0.045, 0.018, 0.062),
                ],
                [
                    q(0.0, 0.032, 0.0),
                    q(0.12, 0.004, 0.0),
                    q(0.045, 0.018, 0.062),
                ],
                [
                    q(-0.082, 0.004, 0.0),
                    q(0.045, 0.006, -0.063),
                    q(0.0, 0.032, 0.0),
                ],
                [
                    q(0.0, 0.032, 0.0),
                    q(0.045, 0.006, -0.063),
                    q(0.12, 0.004, 0.0),
                ],
            ] {
                mesh.face(&face, tone);
            }
        }
    } else {
        mesh.gem(
            v(0.065, 0.059, -0.02),
            0.14,
            0.064,
            0.095,
            0.22,
            [233, 218, 170],
        );
        mesh.gem(
            v(-0.092, 0.032, 0.071),
            0.081,
            0.045,
            0.083,
            0.70,
            [197, 159, 111],
        );
        mesh.block(
            v(0.060, 0.025, -0.16),
            v(0.12, 0.025, 0.069),
            Quat::from_rotation_y(-0.54),
            [191, 100, 70],
        );
    }
    mesh.mesh()
}

type Roots<'w, 's> = Query<
    'w,
    's,
    (
        &'static StreetProp,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    Without<PetJoint>,
>;
type Joints<'w, 's> =
    Query<'w, 's, (&'static PetJoint, &'static mut Transform), Without<StreetProp>>;

pub fn animate(game: Res<Game>, save: Res<Campaign>, mut props: Roots, mut joints: Joints) {
    let town = game.visible_town(&save);
    let slots = if game.view == View::Street && game.panel != Panel::Wardrobe {
        street::spots(town, &CHAPTERS[town.chapter])
    } else {
        [None; street::SPOTS]
    };
    let reaction = |slot: usize, spot: Spot| {
        game.street_action
            .filter(|(id, _, _)| *id == slot && spot.claimed)
            .map_or(0.0, |(_, _, start)| {
                (1.0 - (game.clock - start) / 1.15).clamp(0.0, 1.0)
            })
    };
    for (prop, mut transform, mut visible) in &mut props {
        let Some(spot) = slots[prop.slot].filter(|spot| spot.activity == prop.activity) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let t = game.clock;
        let pulse = reaction(prop.slot, spot);
        let [x, z] = spot.position;
        *visible = Visibility::Inherited;
        let hop = if spot.walking {
            (t * 10.0).sin().abs() * 0.022
        } else {
            0.0
        };
        transform.translation = v(x, 0.058 + hop + (PI * pulse).sin() * 0.065, z);
        transform.rotation = Quat::from_rotation_y(spot.yaw + 0.18 * pulse);
        transform.scale = Vec3::splat(if prop.activity == Activity::Dog {
            1.24
        } else {
            1.0
        });
    }
    for (joint, mut transform) in &mut joints {
        let Some(spot) = slots[joint.slot].filter(|spot| spot.activity == joint.activity) else {
            continue;
        };
        let t = game.clock;
        let pulse = reaction(joint.slot, spot);
        transform.rotation = match joint.part {
            Part::Leg(leg) if spot.walking => {
                let side = if leg == 0 || leg == 3 { 1.0 } else { -1.0 };
                Quat::from_rotation_x((t * 10.0).sin() * side * 0.46)
            }
            Part::Leg(_) => Quat::IDENTITY,
            Part::Tail => {
                Quat::from_rotation_y((t * (3.0 + pulse * 11.0)).sin() * (0.23 + pulse * 0.54))
            }
            Part::Head => {
                Quat::from_rotation_z((t * 1.4).sin() * 0.12 + pulse * 0.2)
                    * Quat::from_rotation_x(pulse * -0.28 + f32::from(spot.remaining < 2.6) * 0.14)
            }
        };
    }
}
