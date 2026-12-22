//! Small things that reward playing along: tips in the street, treasure chests on the
//! islands, the glint of a golden moment and the dust under running feet.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{pbr::NotShadowCaster, prelude::*};

use super::{
    glow::{self, Glow, Halo},
    mesh::{Batch, Tint, bake_shade, v},
};
use crate::{
    adventure::{Adventure, Terrain},
    game::{Game, Panel, View},
    model::Phase,
    save::Campaign,
    tips::{COIN_CATCH, COIN_HOP, COIN_LIFE, COINS, Coin},
};

const PUFFS: usize = 10;
const PUFF_LIFE: f32 = 0.55;

#[derive(Component)]
pub(crate) struct CoinModel(usize);

#[derive(Component)]
pub(crate) struct Puff {
    slot: usize,
    age: f32,
}

/// The small lantern Nili carries through the night.
#[derive(Component)]
pub(crate) struct Lantern;

/// The glint over the resource while the golden moment lasts.
#[derive(Component)]
pub(crate) struct Glint;

#[derive(Component)]
pub(crate) struct Lid(usize);

#[derive(Component)]
pub(crate) struct ChestGlow(usize);

/// A buried treasure: a mound that shows once Nili is near, and what was in it.
#[derive(Component)]
pub(crate) enum Buried {
    Mound(usize),
    Hoard(usize),
    /// The bottle on the beach, until Nili picks it up.
    Bottle,
}

pub(crate) fn setup(
    mut commands: Commands,
    glow: Res<Glow>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let coin = meshes.add(coin());
    let metal = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.80, 0.34),
        metallic: 0.25,
        perceptual_roughness: 0.32,
        reflectance: 0.8,
        emissive: LinearRgba::rgb(0.42, 0.22, 0.03),
        ..default()
    });
    for slot in 0..COINS {
        commands.spawn((
            CoinModel(slot),
            Mesh3d(coin.clone()),
            MeshMaterial3d(metal.clone()),
            Transform::default(),
            Visibility::Hidden,
        ));
    }
    let puff = meshes.add(puff());
    let dust = materials.add(StandardMaterial {
        base_color: Color::srgba(0.93, 0.87, 0.74, 0.62),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        ..default()
    });
    for slot in 0..PUFFS {
        commands.spawn((
            Puff {
                slot,
                age: PUFF_LIFE,
            },
            Mesh3d(puff.clone()),
            MeshMaterial3d(dust.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
    commands
        .spawn(glow::halo(&glow, Vec3::ZERO, 2.6, 0.0))
        .insert((Glint, Visibility::Hidden));
    commands.spawn((
        Lantern,
        PointLight {
            color: Color::srgb(1.0, 0.82, 0.58),
            intensity: 0.0,
            range: 5.5,
            shadows_enabled: false,
            ..default()
        },
        Transform::default(),
    ));
}

/// Keeps the lantern in front of Nili; it fades in with the dusk.
pub(crate) fn animate_lantern(
    game: Res<Game>,
    mood: Res<super::surface::Mood>,
    nili: Query<&Transform, (With<super::Hippo>, Without<Lantern>)>,
    mut lantern: Query<(&mut PointLight, &mut Transform), With<Lantern>>,
) {
    let (Ok(nili), Ok((mut light, mut transform))) = (nili.single(), lantern.single_mut()) else {
        return;
    };
    let playing = matches!(game.view, View::Street | View::Adventure);
    let night = if playing && game.panel != Panel::Wardrobe {
        mood.night
    } else {
        0.0
    };
    light.intensity = 34_000.0 * night;
    transform.translation = nili.translation + v(0.35, 1.5, 1.25);
}

/// A thick coin with a raised rim and a small sail as its mark, standing upright.
fn coin() -> Mesh {
    const GOLD: Tint = [255, 255, 255];
    const DEEP: Tint = [214, 176, 128];
    let mut mesh = Batch::default();
    let turned = |x: f32, y: f32| v(x, y, 0.0);
    // Turned on the lathe lying down, then set upright by the caller's rotation.
    mesh.lathe(
        Vec3::ZERO,
        &[
            (-0.022, 0.0),
            (-0.022, 0.112),
            (-0.034, 0.124),
            (-0.034, 0.156),
            (-0.018, 0.168),
            (0.018, 0.168),
            (0.034, 0.156),
            (0.034, 0.124),
            (0.022, 0.112),
            (0.022, 0.0),
        ],
        20,
        |_| GOLD,
    );
    for side in [-1.0, 1.0] {
        mesh.gem(turned(0.0, side * 0.022), 0.052, 0.014, 0.074, 0.0, DEEP);
    }
    mesh.mesh()
}

fn puff() -> Mesh {
    const DUST: Tint = [255, 255, 255];
    let mut mesh = Batch::default();
    mesh.gem(Vec3::ZERO, 0.10, 0.075, 0.10, 0.0, DUST);
    mesh.gem(v(0.08, 0.012, 0.03), 0.062, 0.05, 0.062, 0.4, DUST);
    mesh.gem(v(-0.05, 0.02, -0.06), 0.066, 0.05, 0.066, 0.9, DUST);
    mesh.mesh()
}

const OAK: Tint = [150, 98, 58];
const DARK_OAK: Tint = [112, 71, 44];
const BRASS: Tint = [226, 178, 88];

/// The chest without its lid, filled to the brim. The front looks along +z.
pub(super) fn chest() -> Mesh {
    let mut mesh = Batch::default();
    mesh.slab(v(0.0, 0.05, 0.0), v(0.92, 0.09, 0.62), DARK_OAK);
    mesh.slab(v(0.0, 0.25, 0.0), v(0.86, 0.36, 0.56), OAK);
    for x in [-0.32, 0.32] {
        mesh.slab(v(x, 0.25, 0.0), v(0.09, 0.40, 0.60), BRASS);
    }
    mesh.slab(v(0.0, 0.42, 0.0), v(0.90, 0.06, 0.60), DARK_OAK);
    for (n, (x, z)) in [
        (-0.24, 0.05),
        (-0.06, -0.09),
        (0.12, 0.08),
        (0.26, -0.06),
        (0.0, 0.14),
        (-0.15, -0.12),
    ]
    .into_iter()
    .enumerate()
    {
        mesh.gem(v(x, 0.45, z), 0.13, 0.06, 0.12, n as f32, [255, 206, 92]);
    }
    bake_shade(mesh.mesh(), 0.6, true)
}

/// The rounded lid, hinged at its rear edge.
fn lid() -> Mesh {
    let mut mesh = Batch::default();
    const STEPS: usize = 5;
    for step in 0..STEPS {
        let angle = (step as f32 + 0.5) / STEPS as f32 * PI;
        mesh.block(
            v(0.0, angle.sin() * 0.22, 0.30 + angle.cos() * 0.26),
            v(0.90, 0.055, 0.205),
            Quat::from_rotation_x(FRAC_PI_2 - angle),
            if step % 2 == 0 { OAK } else { DARK_OAK },
        );
        for x in [-0.32, 0.32] {
            mesh.block(
                v(x, angle.sin() * 0.235, 0.30 + angle.cos() * 0.275),
                v(0.09, 0.055, 0.215),
                Quat::from_rotation_x(FRAC_PI_2 - angle),
                BRASS,
            );
        }
    }
    for x in [-0.42, 0.42] {
        mesh.slab(v(x, 0.075, 0.30), v(0.05, 0.15, 0.50), DARK_OAK);
        mesh.slab(v(x, 0.16, 0.30), v(0.05, 0.10, 0.34), DARK_OAK);
    }
    mesh.slab(v(0.0, 0.0, 0.60), v(0.16, 0.18, 0.05), BRASS);
    bake_shade(mesh.mesh(), 0.4, false)
}

/// Places the treasure chests of an island below its ground entity.
pub(super) fn hide_chests(
    root: &mut ChildSpawnerCommands,
    terrain: &Terrain,
    glow: &Glow,
    meshes: &mut Assets<Mesh>,
    material: &Handle<super::surface::Matte>,
) {
    let mound = meshes.add(super::play::model(crate::play::Thing::Mound));
    let hoard = meshes.add(super::play::model(crate::play::Thing::Treasure));
    for (index, &at) in terrain.buried.iter().enumerate() {
        let place = super::adventure::position(terrain, at) - super::adventure::ORIGIN;
        for (part, mesh, size) in [
            (Buried::Mound(index), &mound, 1.5),
            (Buried::Hoard(index), &hoard, 1.7),
        ] {
            root.spawn((
                part,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(place).with_scale(Vec3::splat(size)),
                Visibility::Hidden,
            ));
        }
    }
    let place = |at| super::adventure::position(terrain, at) - super::adventure::ORIGIN;
    root.spawn((
        Mesh3d(meshes.add(cairn())),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(place(terrain.lookout)),
        Visibility::Inherited,
    ));
    root.spawn((
        Buried::Bottle,
        Mesh3d(meshes.add(bottle())),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(place(terrain.bottle)).with_scale(Vec3::splat(1.7)),
        Visibility::Hidden,
    ))
    .with_children(|bottle| {
        bottle.spawn(glow::halo(glow, v(0.0, 0.35, 0.0), 1.7, 0.8));
    });
    let body = meshes.add(chest());
    let cover = meshes.add(lid());
    for (index, &at) in terrain.chests.iter().enumerate() {
        // Turned a little away from the camera, each one differently.
        let yaw = 0.25 + (index as f32 * 1.7).sin() * 0.45;
        root.spawn((
            Mesh3d(body.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(
                super::adventure::position(terrain, at) - super::adventure::ORIGIN,
            )
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(Vec3::splat(1.12)),
            Visibility::Inherited,
        ))
        .with_children(|chest| {
            chest.spawn((
                Lid(index),
                Mesh3d(cover.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(0.0, 0.45, -0.30),
            ));
            chest
                .spawn(glow::halo(glow, v(0.0, 0.55, 0.1), 2.2, index as f32))
                .insert(ChestGlow(index));
        });
    }
}

/// Stacked stones and a pennant on the summit.
fn cairn() -> Mesh {
    let mut b = Batch::default();
    for (i, (width, tint)) in [
        (0.42, [156, 150, 146]),
        (0.33, [178, 170, 160]),
        (0.25, [142, 138, 140]),
        (0.17, [190, 182, 170]),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 0.10 + i as f32 * 0.17;
        b.gem(
            v(0.0, y, 0.0),
            width,
            0.13,
            width * 0.86,
            i as f32 * 1.1,
            tint,
        );
    }
    b.beam(v(0.0, 0.6, 0.0), v(0.03, 1.95, 0.0), 0.045, [128, 86, 58]);
    b.gem(v(0.03, 1.98, 0.0), 0.06, 0.06, 0.06, 0.0, [250, 206, 92]);
    for (from, to, tint) in [
        (0.0_f32, 0.28_f32, [226, 92, 72]),
        (0.28, 0.54, [250, 238, 212]),
        (0.54, 0.80, [226, 92, 72]),
    ] {
        let half = |x: f32| 0.20 * (1.0 - x / 0.86);
        let wave = |x: f32| (x * 7.0).sin() * 0.05;
        let quad = [
            v(0.05 + from, 1.70 - half(from), wave(from)),
            v(0.05 + to, 1.70 - half(to), wave(to)),
            v(0.05 + to, 1.70 + half(to), wave(to)),
            v(0.05 + from, 1.70 + half(from), wave(from)),
        ];
        b.face(&quad, tint);
        let back: Vec<Vec3> = quad.iter().rev().copied().collect();
        b.face(&back, tint);
    }
    b.mesh()
}

/// A green bottle with a rolled letter, half sunk into the sand.
fn bottle() -> Mesh {
    let mut b = Batch::default();
    let lean = Quat::from_rotation_z(-1.05) * Quat::from_rotation_y(0.4);
    let at = |along: f32| v(-0.10, 0.10, 0.0) + lean * v(0.0, along, 0.0);
    let glass = [92, 178, 150];
    b.beam(at(-0.12), at(0.30), 0.21, glass);
    b.beam(at(0.30), at(0.40), 0.15, [112, 196, 168]);
    b.beam(at(0.38), at(0.56), 0.085, glass);
    b.beam(at(0.55), at(0.64), 0.07, [196, 150, 98]);
    b.beam(
        at(0.0) + Vec3::Y * 0.085,
        at(0.26) + Vec3::Y * 0.085,
        0.09,
        [252, 238, 204],
    );
    b.beam(
        at(0.12) + Vec3::Y * 0.09,
        at(0.16) + Vec3::Y * 0.09,
        0.098,
        [214, 76, 66],
    );
    b.mesh()
}

/// Where a coin is drawn and how large.
fn coin_pose(coin: &Coin, slot: usize, clock: f32, nili: Vec3) -> Option<(Vec3, f32)> {
    let rest = v(coin.at.x, 0.40, coin.at.y);
    if let Some(time) = coin.caught {
        let t = (time / COIN_CATCH).min(1.0);
        let up = v(nili.x, nili.y + 1.15, nili.z);
        return Some((
            rest.lerp(up, t * t) + Vec3::Y * (t * PI).sin() * 0.3,
            1.5 - 1.2 * t * t,
        ));
    }
    if coin.age < COIN_HOP {
        let t = coin.age / COIN_HOP;
        let from = v(coin.from.x, 0.55, coin.from.y);
        return Some((
            from.lerp(rest, t) + Vec3::Y * (t * PI).sin() * 0.55,
            0.4 + 1.1 * t,
        ));
    }
    // The last seconds blink as a reminder.
    if !coin.stays && coin.age > COIN_LIFE - 3.5 && (coin.age * 9.0).sin() < -0.35 {
        return None;
    }
    let bob = (clock * 3.0 + slot as f32 * 1.3).sin() * 0.035;
    Some((
        rest + Vec3::Y * bob,
        match coin.value {
            0 | 1 => 1.5,
            2 => 1.75,
            _ => 2.0,
        },
    ))
}

pub(crate) fn animate_coins(
    game: Res<Game>,
    save: Res<Campaign>,
    mut models: Query<(&CoinModel, &mut Transform, &mut Visibility)>,
) {
    let nili = save.active_town().and_then(|town| match &town.phase {
        Phase::Open(day) => day.nili.map(super::motion::controlled_position),
        _ => None,
    });
    for (model, mut transform, mut shown) in &mut models {
        let pose = game
            .tips
            .coins
            .get(model.0)
            .filter(|_| game.view == View::Street && game.panel != Panel::Wardrobe)
            .zip(nili)
            .and_then(|(coin, nili)| coin_pose(coin, model.0, game.clock, nili));
        let Some((at, size)) = pose else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        *transform = Transform::from_translation(at)
            .with_rotation(
                Quat::from_rotation_y(game.clock * 2.6 + model.0 as f32 * 0.9)
                    * Quat::from_rotation_x(FRAC_PI_2),
            )
            .with_scale(Vec3::splat(size));
        shown.set_if_neq(Visibility::Inherited);
    }
}

/// Dust under Nili's feet at a full run, in the street and on the islands.
pub(crate) fn animate_dust(
    game: Res<Game>,
    adventure: Res<Adventure>,
    time: Res<Time>,
    nili: Query<&Transform, (With<super::Hippo>, Without<Puff>)>,
    mut puffs: Query<(&mut Puff, &mut Transform, &mut Visibility)>,
    mut state: Local<(f32, usize)>,
) {
    let dt = time.delta_secs();
    let moving = match game.view {
        View::Street => game.walking,
        View::Adventure => adventure.moved,
        _ => false,
    };
    state.0 -= dt;
    let start = (moving && game.stride.swing() > 0.55 && state.0 <= 0.0)
        .then(|| nili.single().ok())
        .flatten();
    if start.is_some() {
        state.0 = 0.085;
        state.1 = (state.1 + 1) % PUFFS;
    }
    for (mut puff, mut transform, mut shown) in &mut puffs {
        puff.age += dt;
        if let Some(nili) = start
            && puff.slot == state.1
        {
            puff.age = 0.0;
            let side = if state.1.is_multiple_of(2) {
                0.13
            } else {
                -0.13
            };
            transform.translation = nili.translation + nili.rotation * v(side, 0.07, -0.26);
            transform.rotation = Quat::from_rotation_y(state.1 as f32 * 1.9);
        }
        let life = puff.age / PUFF_LIFE;
        if life >= 1.0 {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        }
        transform.translation.y += dt * 0.34;
        transform.scale = Vec3::splat((life * PI).sin().max(0.05) * (0.75 + life * 0.6));
        shown.set_if_neq(Visibility::Inherited);
    }
}

/// The mound gives itself away when Nili is close; dug up, the hoard springs open.
pub(crate) fn animate_buried(
    adventure: Res<Adventure>,
    time: Res<Time>,
    mut parts: Query<(&Buried, &mut Transform, &mut Visibility)>,
) {
    for (part, mut transform, mut shown) in &mut parts {
        let (Buried::Mound(id) | Buried::Hoard(id)) = *part else {
            let waits = adventure.active().is_some_and(|island| !island.bottle);
            shown.set_if_neq(if waits {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            continue;
        };
        let Some((open, gap)) = adventure.digging(id) else {
            continue;
        };
        let visible = match part {
            Buried::Mound(_) => !open && gap < 4.2,
            _ => open,
        };
        let full = if matches!(part, Buried::Mound(_)) {
            1.5
        } else {
            1.7
        };
        if visible {
            if *shown == Visibility::Hidden {
                transform.scale = Vec3::splat(0.2);
            }
            let ease = 1.0 - (-9.0 * time.delta_secs()).exp();
            let size = transform.scale.x + (full - transform.scale.x) * ease;
            if (size - transform.scale.x).abs() > 0.0005 {
                transform.scale = Vec3::splat(size);
            }
        }
        shown.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[allow(clippy::type_complexity)]
pub(crate) fn animate_treasure(
    game: Res<Game>,
    adventure: Res<Adventure>,
    time: Res<Time>,
    mut lids: Query<(&Lid, &mut Transform), Without<Glint>>,
    mut glows: Query<(&ChestGlow, &mut Halo), Without<Glint>>,
    mut glint: Query<(&mut Halo, &mut Transform, &mut Visibility), With<Glint>>,
) {
    let scene = adventure
        .terrain
        .as_ref()
        .zip(adventure.active())
        .filter(|_| game.view == View::Adventure);
    if let Ok((mut halo, mut transform, mut shown)) = glint.single_mut() {
        let golden = scene.and_then(|(terrain, _)| {
            let harvest = adventure.harvesting.filter(|harvest| harvest.golden())?;
            let away = (harvest.progress() - harvest.gold).abs() / harvest.margin();
            Some((terrain.deposits[harvest.site].at, terrain, 1.0 - 0.5 * away))
        });
        if let Some((at, terrain, strength)) = golden {
            transform.translation = super::adventure::position(terrain, at) + Vec3::Y * 0.9;
            halo.strength = strength;
            shown.set_if_neq(Visibility::Inherited);
        } else {
            shown.set_if_neq(Visibility::Hidden);
        }
    }
    let Some((terrain, island)) = scene else {
        return;
    };
    let found = |index: usize| island.chests & 1 << index != 0;
    let swing = 1.0 - (-7.0 * time.delta_secs()).exp();
    for (lid, mut transform) in &mut lids {
        let open = Quat::from_rotation_x(if found(lid.0) { -1.85 } else { 0.0 });
        if transform.rotation.angle_between(open) > 0.002 {
            transform.rotation = transform.rotation.slerp(open, swing);
        }
    }
    let here = Vec2::from_array(island.position);
    for (glow, mut halo) in &mut glows {
        let Some(at) = terrain.chests.get(glow.0) else {
            continue;
        };
        // Closed chests twinkle, brighter as Nili comes near.
        let near = (1.0 - at.distance(here) / 16.0).clamp(0.0, 1.0);
        let twinkle = 0.62 + 0.38 * (game.clock * 2.4 + glow.0 as f32 * TAU / 5.0).sin();
        halo.strength = if found(glow.0) {
            0.0
        } else {
            // From the summit every chest shines brightly.
            (0.28 + 0.72 * near.max(f32::from(adventure.vista > 0.0))) * twinkle
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coin_hops_out_waits_blinks_and_flies_to_nili() {
        let mut coin = Coin {
            at: Vec2::new(1.0, 0.5),
            from: Vec2::new(1.0, 1.9),
            age: 0.0,
            value: 1,
            stays: false,
            caught: None,
        };
        let nili = v(2.0, 0.0, 0.0);
        let (start, _) = coin_pose(&coin, 0, 0.0, nili).unwrap();
        assert!((start.z - 1.9).abs() < 0.01);
        coin.age = 2.0;
        let (rest, size) = coin_pose(&coin, 0, 0.0, nili).unwrap();
        assert!(rest.xz().distance(coin.at) < 0.01 && size == 1.5);
        let hidden = (0..100)
            .filter(|n| {
                coin.age = COIN_LIFE - 3.0 + *n as f32 * 0.03;
                coin_pose(&coin, 0, 0.0, nili).is_none()
            })
            .count();
        assert!((15..60).contains(&hidden), "{hidden}");
        coin.caught = Some(COIN_CATCH);
        let (end, _) = coin_pose(&coin, 0, 0.0, nili).unwrap();
        assert!(end.xz().distance(nili.xz()) < 0.01);
    }
}
