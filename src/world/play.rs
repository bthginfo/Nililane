//! What lies, stands and flutters about in the lane during a street game, and the finds
//! for Nili's album.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use super::{
    clay::Clay,
    glow::{self, Glow},
    mesh::{Batch, Finish, Tint, bake_shade, mix, shift, v},
};
use crate::{
    campaign::CHAPTERS,
    game::{Game, Panel, View},
    play::{self, Play, Thing},
    save::Campaign,
};

const POOL: usize = 24;
pub(super) const BRASS: Tint = [226, 178, 88];
pub(super) const OAK: Tint = [156, 104, 62];
const WICKER: Tint = [204, 156, 96];
const EARTH: Tint = [166, 118, 78];
pub(super) const RED: Tint = [222, 84, 66];
pub(super) const CREAM: Tint = [250, 240, 216];

#[derive(Component)]
pub(crate) struct Prop(usize);

#[derive(Component)]
pub(crate) struct Ground(usize);

/// The light that marks where a game waits or which flag is next.
#[derive(Component)]
pub(crate) struct Beacon;

#[derive(Component)]
pub(crate) struct Rod;

#[derive(Resource)]
pub(crate) struct Toys {
    models: Vec<(Thing, Handle<Mesh>)>,
    flying: Handle<Mesh>,
    waiting: Vec<Handle<Mesh>>,
}

pub(super) const THINGS: [Thing; 17] = [
    Thing::Gull,
    Thing::Basket,
    Thing::OpenBasket,
    Thing::Child,
    Thing::Mound,
    Thing::Hole,
    Thing::Treasure,
    Thing::Flag,
    Thing::NextFlag,
    Thing::Fruit,
    Thing::GoldFruit,
    Thing::Rotten,
    Thing::Hen,
    Thing::Pen,
    Thing::Float,
    Thing::Fish,
    Thing::Drum,
];

pub(crate) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    art: Res<super::Art>,
    glow: Res<Glow>,
) {
    let first = meshes.add(model(Thing::Gull));
    for slot in 0..POOL {
        commands.spawn((
            Prop(slot),
            Mesh3d(first.clone()),
            MeshMaterial3d(art.live.clone()),
            Transform::default(),
            Visibility::Hidden,
        ));
        commands
            .spawn(glow::footing(&glow, Vec2::ONE, 0.0))
            .insert((Ground(slot), Visibility::Hidden));
    }
    commands
        .spawn(glow::halo(&glow, Vec3::ZERO, 2.2, 0.0))
        .insert((Beacon, Visibility::Hidden));
    commands.spawn((
        Rod,
        Mesh3d(meshes.add(rod())),
        MeshMaterial3d(art.live.clone()),
        Transform::default(),
        Visibility::Hidden,
    ));
    commands.insert_resource(Toys {
        models: THINGS
            .into_iter()
            .map(|thing| (thing, meshes.add(model(thing))))
            .collect(),
        flying: meshes.add(super::nature::gull()),
        waiting: Play::ALL
            .into_iter()
            .map(|play| meshes.add(stand(play)))
            .collect(),
    });
}

type Props<'w, 's> = Query<
    'w,
    's,
    (
        &'static Prop,
        &'static mut Mesh3d,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (Without<Ground>, Without<Beacon>, Without<Rod>),
>;
type Spots<'w, 's, T, U, V> = Query<
    'w,
    's,
    (&'static T, &'static mut Transform, &'static mut Visibility),
    (Without<Prop>, Without<U>, Without<V>),
>;

pub(crate) fn animate(
    game: Res<Game>,
    save: Res<Campaign>,
    toys: Res<Toys>,
    mut props: Props,
    mut grounds: Spots<Ground, Beacon, Rod>,
    mut beacon: Spots<Beacon, Ground, Rod>,
    mut rod: Spots<Rod, Ground, Beacon>,
) {
    let t = game.clock;
    let town = save
        .active_town()
        .filter(|_| game.view == View::Street && game.panel != Panel::Wardrobe);
    let show = |visible: &mut Mut<Visibility>, on: bool| {
        let next = if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visible.set_if_neq(next);
    };
    let round = game.round.as_ref().filter(|_| town.is_some());
    let offer = town
        .filter(|_| round.is_none())
        .and_then(|town| play::offer(town, &CHAPTERS[town.chapter]));
    for (prop, mut mesh, mut transform, mut visible) in &mut props {
        if let Some(offer) = offer.filter(|_| prop.0 == 0) {
            // The sign of a game that waits for Nili.
            mesh.set_if_neq(Mesh3d(toys.waiting[offer.play as usize].clone()));
            let pier = if offer.play == Play::Fishing {
                0.08
            } else {
                0.0
            };
            let side = if offer.play == Play::Fishing {
                0.28
            } else {
                0.55
            };
            *transform = Transform::from_xyz(offer.at.x + side, 0.06 + pier, offer.at.y - 0.15)
                .with_rotation(Quat::from_rotation_z((t * 2.1).sin() * 0.03))
                .with_scale(Vec3::splat(1.0 + (t * 3.2).sin() * 0.02));
            show(&mut visible, true);
            continue;
        }
        let Some(bit) = round.and_then(|round| round.bits.get(prop.0)) else {
            show(&mut visible, false);
            continue;
        };
        let flies = bit.thing == Thing::Gull && (bit.done || bit.height > 0.05);
        let model = if flies {
            &toys.flying
        } else {
            &toys.models[bit.thing as usize].1
        };
        if mesh.0 != *model {
            mesh.0 = model.clone();
        }
        let mut place = Transform::from_xyz(bit.at.x, 0.06 + bit.height, bit.at.y)
            .with_rotation(Quat::from_rotation_y(bit.yaw));
        let pop = 1.0 + 0.35 * (1.0 - bit.age / 0.35).clamp(0.0, 1.0);
        match bit.thing {
            Thing::Gull if flies => {
                place.scale = v(1.5, 1.5 + (t * 24.0).sin() * 1.4, 1.5);
                place.rotate_local_x(if bit.done { -0.5 } else { 0.4 });
            }
            // Pecks at the loot.
            Thing::Gull => {
                place.scale = Vec3::splat(1.15);
                place.rotate_local_x((t * 9.0 + bit.yaw).sin().max(0.0) * 0.42);
            }
            Thing::Child => {
                let hop = (bit.age * 8.0).sin().abs() * 0.24 * (1.0 - bit.age / 1.8).max(0.0);
                place.translation.y += hop + 0.02;
                place.scale = Vec3::splat(pop);
            }
            Thing::Treasure => {
                place.translation.y += (bit.age * 3.0).min(1.0) * 0.12;
                place.scale = Vec3::splat(pop);
            }
            Thing::Hole => place.scale = v(1.0, 1.0, 1.0),
            Thing::NextFlag => {
                place.scale = Vec3::splat(1.12 + (t * 6.0).sin() * 0.06);
                place.rotation = Quat::from_rotation_z((t * 5.0).sin() * 0.06);
            }
            Thing::Flag if bit.done => place.scale = v(1.0, 0.30, 1.0),
            Thing::Flag => {
                place.rotation = Quat::from_rotation_z((t * 3.0 + bit.at.x).sin() * 0.05)
            }
            Thing::Fruit | Thing::GoldFruit | Thing::Rotten if bit.done => {
                // Caught ones vanish, missed ones lie squashed.
                let gone = if bit.age > 5.0 { 0.0 } else { 1.0 };
                place.scale = v(1.35, 0.35, 1.35) * gone;
            }
            Thing::Fruit | Thing::GoldFruit | Thing::Rotten => {
                place.rotate_local_x(bit.age * 2.0);
            }
            Thing::Hen => {
                place.scale = Vec3::splat(1.1);
                if bit.done {
                    place.rotate_local_x((t * 7.0 + bit.yaw).sin().max(0.0) * 0.5);
                }
            }
            Thing::Fish => {
                place.scale = Vec3::splat(bit.size);
                place.rotate_local_z((t * 26.0).sin() * 0.25);
            }
            Thing::Drum => {
                place.scale = v(1.0, 1.0 - (t * 7.5).sin().max(0.0) * 0.06, 1.0);
            }
            _ => {}
        }
        *transform = place;
        show(&mut visible, true);
    }
    for (ground, mut transform, mut visible) in &mut grounds {
        // Shadows tell where something is about to come down.
        let bit = round
            .and_then(|round| round.bits.get(ground.0))
            .filter(|bit| {
                !bit.done
                    && matches!(
                        bit.thing,
                        Thing::Gull
                            | Thing::Fruit
                            | Thing::GoldFruit
                            | Thing::Rotten
                            | Thing::Hen
                            | Thing::Child
                    )
            });
        if let Some(bit) = bit {
            let near = (1.0 - bit.height / 6.0).clamp(0.15, 1.0);
            let falls = !matches!(bit.thing, Thing::Gull | Thing::Hen | Thing::Child);
            let size = if falls { 0.35 + near * 0.75 } else { 0.62 };
            *transform =
                Transform::from_xyz(bit.at.x, 0.075, bit.at.y).with_scale(v(size, 1.0, size * 0.9));
        }
        show(&mut visible, bit.is_some());
    }
    if let Ok((_, mut transform, mut visible)) = beacon.single_mut() {
        let at = round
            .and_then(|round| {
                round
                    .bits
                    .iter()
                    .find(|bit| matches!(bit.thing, Thing::NextFlag | Thing::Treasure))
                    .map(|bit| bit.at)
            })
            .or(offer.map(|offer| offer.at));
        if let Some(at) = at {
            transform.translation = v(at.x, 0.55, at.y);
        }
        show(&mut visible, at.is_some());
    }
    if let Ok((_, mut transform, mut visible)) = rod.single_mut() {
        let fishing = round.filter(|round| round.play == Play::Fishing);
        if let Some(round) = fishing
            && let Some(float) = round.bits.first()
        {
            // Bends over the water, jerks back with the catch.
            let pull = if round.busy() {
                -0.7
            } else {
                (t * 1.7).sin() * 0.03
            };
            let hand = float.at - Vec2::new(0.9, 1.3) + Vec2::new(0.30, 0.25);
            *transform = Transform::from_xyz(hand.x, 0.62, hand.y)
                .with_rotation(Quat::from_rotation_y(0.62) * Quat::from_rotation_x(0.75 + pull));
        }
        show(&mut visible, fishing.is_some());
    }
}

pub(super) fn clay(b: &mut Batch, cell: f32, form: impl FnOnce(&mut Clay)) {
    let mut lump = Clay::default();
    form(&mut lump);
    lump.fire(b, cell);
}

/// A bamboo rod pointing up, held at its lower end.
fn rod() -> Mesh {
    let mut b = Batch::default();
    b.cord(
        &[
            Vec3::ZERO,
            v(0.0, 0.5, 0.0),
            v(0.0, 1.0, 0.05),
            v(0.0, 1.45, 0.17),
        ],
        0.017,
        [206, 166, 96],
    );
    b.frustum(v(0.0, -0.05, 0.0), 0.028, 0.024, 0.24, 8, [128, 78, 48]);
    b.cord(
        &[v(0.0, 1.45, 0.17), v(0.0, 1.30, 0.62), v(0.0, 0.86, 1.18)],
        0.004,
        CREAM,
    );
    b.mesh()
}

fn basket(b: &mut Batch, open: bool) {
    b.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.0),
            (0.0, 0.27),
            (0.10, 0.33),
            (0.30, 0.37),
            (0.46, 0.36),
            (0.46, 0.31),
            (0.12, 0.27),
            (0.10, 0.0),
        ],
        18,
        |y| shift(WICKER, ((y * 61.0).sin() * 16.0) as i16),
    );
    for y in [0.08, 0.20, 0.32, 0.44] {
        let radius = 0.335 + y * 0.09;
        let line: Vec<Vec3> = (0..=18)
            .map(|n| {
                let a = n as f32 / 18.0 * TAU;
                v(
                    a.cos() * radius,
                    y + (a * 9.0).sin() * 0.008,
                    a.sin() * radius,
                )
            })
            .collect();
        b.cord(&line, 0.020, shift(WICKER, if y > 0.4 { -34 } else { 16 }));
    }
    let lid = |b: &mut Batch| {
        b.lathe(
            Vec3::ZERO,
            &[
                (0.0, 0.40),
                (0.05, 0.38),
                (0.12, 0.24),
                (0.15, 0.06),
                (0.21, 0.05),
                (0.23, 0.0),
            ],
            18,
            |y| shift(WICKER, ((y * 90.0).sin() * 14.0) as i16 - 10),
        );
    };
    let mut top = Batch::default();
    lid(&mut top);
    let place = if open {
        Transform::from_xyz(-0.44, 0.22, -0.06).with_rotation(Quat::from_rotation_z(1.25))
    } else {
        Transform::from_xyz(0.0, 0.46, 0.0)
    };
    b.stamp(top, place);
}

fn child(b: &mut Batch) {
    let skin: Tint = [240, 190, 154];
    let hair: Tint = [116, 70, 46];
    clay(b, 0.026, |c| {
        c.egg(
            v(0.0, 0.24, 0.0),
            v(0.125, 0.17, 0.105),
            0.03,
            [92, 158, 206],
        )
        .limb(
            v(-0.055, 0.12, 0.0),
            v(-0.06, 0.02, 0.02),
            (0.042, 0.045),
            0.02,
            skin,
        )
        .limb(
            v(0.055, 0.12, 0.0),
            v(0.06, 0.02, 0.02),
            (0.042, 0.045),
            0.02,
            skin,
        )
        .limb(
            v(-0.10, 0.32, 0.0),
            v(-0.23, 0.50, 0.03),
            (0.034, 0.038),
            0.03,
            skin,
        )
        .limb(
            v(0.10, 0.32, 0.0),
            v(0.23, 0.50, 0.03),
            (0.034, 0.038),
            0.03,
            skin,
        )
        .egg(v(0.0, 0.53, 0.0), v(0.150, 0.145, 0.140), 0.02, skin)
        .egg(v(0.0, 0.60, -0.035), v(0.160, 0.105, 0.135), 0.015, hair)
        .egg(v(0.03, 0.70, -0.02), v(0.055, 0.045, 0.05), 0.03, hair)
        .blush(
            v(-0.085, 0.50, 0.12),
            v(0.045, 0.035, 0.05),
            0.7,
            [240, 130, 116],
        )
        .blush(
            v(0.085, 0.50, 0.12),
            v(0.045, 0.035, 0.05),
            0.7,
            [240, 130, 116],
        );
    });
    for side in [-1.0, 1.0] {
        b.gem(
            v(side * 0.052, 0.545, 0.136),
            0.017,
            0.024,
            0.012,
            0.0,
            [52, 36, 40],
        );
    }
    b.gem(
        v(0.0, 0.478, 0.132),
        0.030,
        0.014,
        0.012,
        0.0,
        [186, 76, 74],
    );
}

fn hen(b: &mut Batch) {
    let feather: Tint = [246, 226, 190];
    let wing: Tint = [214, 150, 92];
    clay(b, 0.026, |c| {
        c.egg(v(0.0, 0.21, -0.01), v(0.125, 0.115, 0.165), 0.05, feather)
            .egg(v(0.0, 0.31, -0.16), v(0.035, 0.105, 0.06), 0.05, wing)
            .limb(
                v(0.0, 0.25, 0.09),
                v(0.0, 0.38, 0.13),
                (0.070, 0.052),
                0.05,
                feather,
            )
            .egg(v(0.0, 0.41, 0.135), v(0.058, 0.056, 0.060), 0.03, feather)
            .egg(v(-0.115, 0.22, -0.02), v(0.030, 0.070, 0.105), 0.02, wing)
            .egg(v(0.115, 0.22, -0.02), v(0.030, 0.070, 0.105), 0.02, wing);
    });
    for (n, z) in [0.165, 0.135, 0.105].into_iter().enumerate() {
        b.gem(
            v(0.0, 0.478 - n as f32 * 0.004, z),
            0.014,
            0.030,
            0.022,
            0.0,
            RED,
        );
    }
    b.gem(v(0.0, 0.355, 0.185), 0.014, 0.026, 0.014, 0.0, RED);
    b.gem(
        v(0.0, 0.405, 0.205),
        0.018,
        0.015,
        0.032,
        0.0,
        [240, 170, 62],
    );
    for side in [-1.0, 1.0] {
        b.gem(
            v(side * 0.050, 0.425, 0.158),
            0.010,
            0.013,
            0.010,
            0.0,
            [40, 32, 36],
        );
        b.beam(
            v(side * 0.05, 0.13, 0.0),
            v(side * 0.05, 0.0, 0.02),
            0.018,
            [236, 160, 62],
        );
        b.slab(
            v(side * 0.05, 0.008, 0.045),
            v(0.055, 0.014, 0.075),
            [236, 160, 62],
        );
    }
}

fn gull(b: &mut Batch) {
    let white: Tint = [252, 249, 242];
    let grey: Tint = [156, 172, 188];
    clay(b, 0.024, |c| {
        c.egg(v(0.0, 0.22, 0.0), v(0.090, 0.090, 0.170), 0.05, white)
            .limb(
                v(0.0, 0.25, 0.10),
                v(0.0, 0.37, 0.15),
                (0.066, 0.050),
                0.05,
                white,
            )
            .egg(v(0.0, 0.40, 0.155), v(0.058, 0.055, 0.064), 0.03, white)
            .egg(
                v(-0.078, 0.245, -0.055),
                v(0.028, 0.062, 0.165),
                0.015,
                grey,
            )
            .egg(v(0.078, 0.245, -0.055), v(0.028, 0.062, 0.165), 0.015, grey)
            .egg(
                v(0.0, 0.235, -0.215),
                v(0.035, 0.020, 0.070),
                0.02,
                [62, 66, 80],
            );
    });
    b.gem(
        v(0.0, 0.392, 0.235),
        0.017,
        0.016,
        0.045,
        0.0,
        [244, 172, 58],
    );
    for side in [-1.0, 1.0] {
        b.gem(
            v(side * 0.047, 0.415, 0.182),
            0.010,
            0.012,
            0.010,
            0.0,
            [36, 32, 40],
        );
        b.beam(
            v(side * 0.035, 0.15, 0.0),
            v(side * 0.035, 0.0, 0.01),
            0.016,
            [240, 150, 70],
        );
        b.slab(
            v(side * 0.035, 0.006, 0.035),
            v(0.050, 0.012, 0.070),
            [240, 150, 70],
        );
    }
    // The loot at its feet.
    let mut loot = Batch::default();
    fish(
        &mut loot,
        [150, 184, 204],
        [240, 240, 232],
        [110, 140, 168],
        0,
    );
    b.stamp(
        loot,
        Transform::from_xyz(0.0, 0.035, 0.32)
            .with_rotation(Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2))
            .with_scale(Vec3::splat(0.62)),
    );
}

/// A fish swimming along +x, upright.
pub(super) fn fish(b: &mut Batch, back: Tint, belly: Tint, fin: Tint, spots: usize) {
    b.with(Finish::Gloss, |b| {
        clay(b, 0.022, |c| {
            c.egg(v(0.0, 0.0, 0.0), v(0.215, 0.105, 0.062), 0.02, back)
                .egg(v(0.01, -0.030, 0.0), v(0.175, 0.080, 0.060), 0.03, belly)
                .egg(
                    v(0.150, 0.0, 0.0),
                    v(0.075, 0.070, 0.052),
                    0.03,
                    mix(back, belly, 0.3),
                );
            for n in 0..spots {
                let x = 0.08 - n as f32 * 0.075;
                c.blush(
                    v(x, 0.045 - (n % 2) as f32 * 0.035, 0.0),
                    v(0.032, 0.05, 0.09),
                    1.0,
                    fin,
                );
            }
        });
    });
    for side in [-1.0, 1.0] {
        let tail = [
            v(-0.185, 0.0, side * 0.006),
            v(-0.325, 0.115, side * 0.004),
            v(-0.285, 0.0, side * 0.004),
            v(-0.325, -0.115, side * 0.004),
        ];
        let crest = [
            v(0.075, 0.090, side * 0.004),
            v(-0.010, 0.165, side * 0.003),
            v(-0.120, 0.120, side * 0.003),
            v(-0.110, 0.070, side * 0.004),
        ];
        for shape in [tail, crest] {
            let mut shape = shape.to_vec();
            if side < 0.0 {
                shape.reverse();
            }
            b.face(&[shape[0], shape[1], shape[2]], fin);
            b.face(&[shape[0], shape[2], shape[3]], fin);
        }
        b.gem(
            v(0.155, 0.022, side * 0.047),
            0.020,
            0.020,
            0.010,
            0.0,
            [250, 250, 244],
        );
        b.gem(
            v(0.160, 0.022, side * 0.054),
            0.011,
            0.012,
            0.008,
            0.0,
            [34, 30, 40],
        );
    }
}

fn flag(b: &mut Batch, cloth: Tint) {
    b.frustum(Vec3::ZERO, 0.12, 0.08, 0.07, 10, [170, 164, 152]);
    b.beam(v(0.0, 0.05, 0.0), v(0.0, 1.12, 0.0), 0.045, OAK);
    b.gem(v(0.0, 1.15, 0.0), 0.045, 0.045, 0.045, 0.0, BRASS);
    b.with(Finish::Sway(0.6), |b| {
        for step in 0..4 {
            let (x0, x1) = (step as f32 * 0.13, (step + 1) as f32 * 0.13);
            let wave = |x: f32| (x * 11.0).sin() * 0.03;
            let high = |x: f32| 0.17 * (1.0 - x / 0.60);
            let quad = [
                v(x0, 0.92 - high(x0), wave(x0)),
                v(x1, 0.92 - high(x1), wave(x1)),
                v(x1, 0.92 + high(x1), wave(x1)),
                v(x0, 0.92 + high(x0), wave(x0)),
            ];
            let back: Vec<Vec3> = quad.iter().rev().copied().collect();
            b.face(&quad, shift(cloth, if step % 2 == 0 { 0 } else { 14 }));
            b.face(&back, shift(cloth, -12));
        }
    });
}

fn fruit(b: &mut Batch, skin: Tint, blush: Tint, rotten: bool) {
    b.with(Finish::Gloss, |b| {
        clay(b, 0.024, |c| {
            c.egg(Vec3::ZERO, v(0.155, 0.150, 0.155), 0.03, skin)
                .egg(v(0.0, 0.155, 0.0), v(0.045, 0.05, 0.045), 0.05, skin)
                .carve()
                .blush(v(0.10, 0.04, 0.10), v(0.11, 0.12, 0.11), 0.8, blush);
            if rotten {
                c.blush(
                    v(-0.09, -0.04, 0.10),
                    v(0.07, 0.07, 0.07),
                    1.0,
                    [74, 58, 44],
                )
                .blush(
                    v(0.05, 0.05, -0.12),
                    v(0.08, 0.06, 0.07),
                    1.0,
                    [70, 54, 42],
                );
            }
        });
    });
    b.beam(v(0.0, 0.10, 0.0), v(0.02, 0.23, 0.0), 0.020, [104, 72, 46]);
    if !rotten {
        b.leaf(
            v(0.01, 0.18, 0.0),
            v(0.16, 0.24, 0.02),
            v(0.0, 1.0, 0.0),
            0.055,
            [112, 170, 78],
        );
    }
}

pub(super) fn model(thing: Thing) -> Mesh {
    let mut b = Batch::default();
    match thing {
        Thing::Gull => gull(&mut b),
        Thing::Basket => basket(&mut b, false),
        Thing::OpenBasket => basket(&mut b, true),
        Thing::Child => child(&mut b),
        Thing::Mound => {
            clay(&mut b, 0.05, |c| {
                c.egg(v(0.0, 0.0, 0.0), v(0.36, 0.17, 0.32), 0.05, EARTH)
                    .egg(
                        v(0.12, 0.08, 0.07),
                        v(0.17, 0.11, 0.15),
                        0.07,
                        shift(EARTH, 14),
                    )
                    .egg(
                        v(-0.15, 0.05, -0.06),
                        v(0.16, 0.10, 0.15),
                        0.07,
                        shift(EARTH, -12),
                    );
            });
            for (x, z) in [(0.30, 0.14), (-0.28, 0.17), (0.05, -0.30)] {
                b.gem(v(x, 0.03, z), 0.055, 0.04, 0.05, x * 9.0, shift(EARTH, -24));
            }
        }
        Thing::Hole => {
            b.lathe(
                Vec3::ZERO,
                &[
                    (0.004, 0.44),
                    (0.055, 0.38),
                    (0.075, 0.32),
                    (0.020, 0.26),
                    (0.012, 0.0),
                ],
                20,
                |y| {
                    if (0.9..2.0).contains(&y) {
                        shift(EARTH, -70)
                    } else {
                        shift(EARTH, 8)
                    }
                },
            );
        }
        Thing::Treasure => {
            b.slab(v(0.0, 0.16, 0.0), v(0.50, 0.26, 0.34), OAK);
            for x in [-0.18, 0.18] {
                b.slab(v(x, 0.17, 0.0), v(0.06, 0.29, 0.37), BRASS);
            }
            b.with(Finish::Gloss, |b| {
                for n in 0..11 {
                    let a = n as f32 * 2.4;
                    let r = 0.05 + n as f32 * 0.012;
                    let tint = [
                        [255, 208, 92],
                        [255, 208, 92],
                        [98, 190, 214],
                        [232, 96, 110],
                    ][n % 4];
                    b.gem(
                        v(a.cos() * r * 1.4, 0.32, a.sin() * r),
                        0.065,
                        0.045,
                        0.06,
                        a,
                        tint,
                    );
                }
            });
            b.block(
                v(0.0, 0.42, -0.24),
                v(0.52, 0.10, 0.36),
                Quat::from_rotation_x(-1.05),
                shift(OAK, -14),
            );
        }
        Thing::Flag => flag(&mut b, [104, 170, 204]),
        Thing::NextFlag => flag(&mut b, RED),
        Thing::Fruit => fruit(&mut b, [236, 128, 62], [226, 74, 58], false),
        Thing::GoldFruit => b.with(Finish::Flame, |b| {
            clay(b, 0.024, |c| {
                c.egg(Vec3::ZERO, v(0.17, 0.165, 0.17), 0.03, [255, 212, 84]);
            });
        }),
        Thing::Rotten => fruit(&mut b, [122, 104, 66], [96, 90, 54], true),
        Thing::Hen => hen(&mut b),
        Thing::Pen => {
            // A ring of straw with corn inside.
            let ring: Vec<Vec3> = (0..=40)
                .map(|n| {
                    let a = n as f32 / 40.0 * TAU;
                    v(a.cos() * 1.12, 0.05, a.sin() * 1.02)
                })
                .collect();
            b.cord(&ring, 0.062, [232, 196, 110]);
            for n in 0..34 {
                let a = n as f32 / 34.0 * TAU;
                let p = v(a.cos() * 1.12, 0.09, a.sin() * 1.02);
                let lean = v((a * 5.0).sin() * 0.12, 0.05, (a * 7.0).cos() * 0.12);
                b.beam(p - lean, p + lean, 0.016, [246, 218, 140]);
            }
            for n in 0..26 {
                let a = n as f32 * 2.399;
                let r = (n as f32 / 26.0).sqrt() * 0.75;
                b.gem(
                    v(a.cos() * r, 0.022, a.sin() * r),
                    0.024,
                    0.016,
                    0.02,
                    a,
                    [250, 204, 84],
                );
            }
        }
        Thing::Float => {
            b.with(Finish::Gloss, |b| {
                b.lathe(
                    Vec3::ZERO,
                    &[
                        (-0.10, 0.0),
                        (-0.07, 0.055),
                        (0.0, 0.085),
                        (0.06, 0.06),
                        (0.10, 0.02),
                        (0.20, 0.012),
                        (0.21, 0.0),
                    ],
                    14,
                    |y| if y > 0.01 { RED } else { CREAM },
                );
            });
        }
        Thing::Fish => fish(&mut b, [96, 168, 196], [250, 238, 206], [240, 150, 74], 0),
        Thing::Drum => drum(&mut b),
    }
    if matches!(thing, Thing::GoldFruit | Thing::Hole | Thing::Pen) {
        return b.mesh();
    }
    bake_shade(b.mesh(), 0.45, false)
}

/// What stands in the lane while a game waits: a small still life that shows what it is.
pub(super) fn stand(play: Play) -> Mesh {
    let mut b = Batch::default();
    let put = |b: &mut Batch, form: &dyn Fn(&mut Batch), place: Transform| {
        let mut part = Batch::default();
        form(&mut part);
        b.stamp(part, place);
    };
    let at = |x: f32, y: f32, z: f32, size: f32| {
        Transform::from_xyz(x, y, z).with_scale(Vec3::splat(size))
    };
    match play {
        Play::Fishing => {
            bucket(&mut b);
            put(
                &mut b,
                &|b| fish(b, [96, 168, 196], [250, 238, 206], [240, 150, 74], 0),
                at(0.0, 0.34, 0.0, 0.75).with_rotation(Quat::from_rotation_z(1.2)),
            );
        }
        Play::Gulls => put(&mut b, &gull, at(0.0, 0.0, 0.0, 1.3)),
        Play::Hide => {
            put(&mut b, &|b| basket(b, true), at(0.0, 0.0, 0.0, 0.9));
            put(&mut b, &child, at(0.0, 0.10, 0.0, 0.9));
        }
        Play::Dig => {
            put(&mut b, &mound, at(0.0, 0.0, 0.0, 0.9));
            put(
                &mut b,
                &shovel,
                at(0.05, 0.05, 0.0, 1.0).with_rotation(Quat::from_rotation_z(-0.2)),
            );
        }
        Play::Race => {
            put(&mut b, &|b| flag(b, RED), at(0.0, 0.0, 0.0, 1.0));
        }
        Play::Dance => {
            put(&mut b, &drum, at(0.0, 0.0, 0.0, 1.1));
        }
        Play::Orchard => {
            put(&mut b, &|b| basket(b, true), at(0.0, 0.0, 0.0, 0.8));
            for (x, z, tint) in [
                (-0.10, 0.05, [236, 128, 62]),
                (0.12, 0.03, [226, 84, 62]),
                (0.0, -0.12, [244, 176, 74]),
            ] {
                put(
                    &mut b,
                    &|b| fruit(b, tint, RED, false),
                    at(x, 0.40, z, 0.75),
                );
            }
        }
        Play::Hens => put(&mut b, &hen, at(0.0, 0.0, 0.0, 1.35)),
    }
    bake_shade(b.mesh(), 0.4, false)
}

fn mound(b: &mut Batch) {
    clay(b, 0.05, |c| {
        c.egg(v(0.0, 0.0, 0.0), v(0.36, 0.17, 0.32), 0.05, EARTH);
    });
}

fn drum(b: &mut Batch) {
    b.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.17),
            (0.06, 0.21),
            (0.20, 0.235),
            (0.34, 0.21),
            (0.40, 0.19),
        ],
        18,
        |_| RED,
    );
    b.frustum(v(0.0, 0.39, 0.0), 0.20, 0.195, 0.03, 18, CREAM);
    for side in [-1.0, 1.0] {
        b.beam(
            v(side * 0.22, 0.46, 0.10),
            v(side * -0.04, 0.44, -0.05),
            0.03,
            OAK,
        );
        b.gem(
            v(side * -0.05, 0.445, -0.06),
            0.035,
            0.032,
            0.035,
            0.0,
            CREAM,
        );
    }
}

fn shovel(b: &mut Batch) {
    b.beam(v(0.0, 0.20, 0.0), v(0.0, 0.95, 0.0), 0.045, OAK);
    b.beam(
        v(-0.10, 0.96, 0.0),
        v(0.10, 0.96, 0.0),
        0.05,
        shift(OAK, -20),
    );
    b.with(Finish::Gloss, |b| {
        b.slab(v(0.0, 0.14, 0.0), v(0.21, 0.26, 0.03), [176, 188, 196]);
    });
}

fn bucket(b: &mut Batch) {
    b.lathe(
        Vec3::ZERO,
        &[
            (0.0, 0.0),
            (0.0, 0.17),
            (0.32, 0.23),
            (0.34, 0.23),
            (0.34, 0.20),
            (0.26, 0.19),
            (0.26, 0.0),
        ],
        18,
        |y| {
            if y > 0.25 && y < 0.27 {
                [96, 170, 190]
            } else {
                shift(OAK, 18)
            }
        },
    );
    for y in [0.07, 0.25] {
        let ring: Vec<Vec3> = (0..=20)
            .map(|n| {
                let a = n as f32 / 20.0 * TAU;
                let r = 0.18 + y * 0.18;
                v(a.cos() * r, y, a.sin() * r)
            })
            .collect();
        b.cord(&ring, 0.014, [120, 122, 128]);
    }
}
