mod activity;
mod activity_assets;
mod actors;
mod adventure;
pub(crate) use activity::{
    Scene as ActivityScene, animate as animate_activity, sync as activity_scene,
};
pub(crate) use adventure::{
    Scene as AdventureScene, animate as adventure_animate, fireworks as adventure_fireworks,
    fishing_visuals as adventure_fishing, logistics_visuals as adventure_logistics,
    merchant_visuals as adventure_merchant, position as adventure_position,
    sync as adventure_scene,
};
mod architecture;
mod buildings;
mod clay;
mod clothes;
pub(crate) mod coast;
mod construction;
pub(crate) mod critters;
mod encounter;
#[cfg(test)]
mod finds;
#[cfg(test)]
mod gallery;
pub(crate) mod glow;
pub(crate) use encounter::{
    Scene as EncounterScene, animate as animate_encounters, sync as encounter_scene,
};
mod isles;
mod japan;
mod landscape;
mod lanterns;
mod market_buildings;
mod mesh;
mod monuments;
pub(crate) mod motion;
mod nature;
pub(crate) mod nili;
mod nordic;
mod oasis;
mod paving;
mod pets;
pub use clothes::dress as dress_nili;
pub(crate) use motion::stop as route_position;
pub(crate) use work::animate as animate_work;
mod people;
pub(crate) mod play;
mod roman;
mod ships;
mod sky;
#[cfg(test)]
mod still_life;
#[cfg(test)]
mod studio;
pub(crate) mod surface;
pub(crate) mod trinkets;
mod upgrades;
pub(crate) mod water;
mod work;

use std::collections::HashMap;

use bevy::{
    core_pipeline::{bloom::Bloom, tonemapping::Tonemapping},
    pbr::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
    render::mesh::{MeshAabb, skinning::SkinnedMeshInverseBindposes},
    window::PrimaryWindow,
};

use crate::{
    campaign::{CHAPTERS, Region},
    errands::{Job, Stop},
    game::{Game, Panel, View},
    layout::{Layout, lot_col, lot_row},
    model::{Kind, Phase, Weather},
    save::Campaign,
};

use self::{
    buildings::GOLD,
    construction::{Assembly, Part, Parts},
    mesh::{Batch, v},
    surface::Matte,
};

pub const LOT_STEP: f32 = crate::layout::LOT_SPACING;

pub fn lot_position(lot: usize, columns: usize) -> Vec3 {
    v(
        lot_col(lot) as f32 * LOT_STEP - (columns as f32 - 1.0) * LOT_STEP * 0.5,
        0.065,
        if lot_row(lot) == 0 { -3.07 } else { 3.11 },
    )
}

#[derive(Component)]
pub struct StreetCamera;
#[derive(Component)]
pub(crate) struct Sun;
#[derive(Component)]
pub(crate) struct Island;
#[derive(Component)]
pub(crate) struct Parcels;
#[derive(Component)]
pub(crate) struct Selected;
#[derive(Component)]
pub(crate) struct Hippo;
#[derive(Component)]
pub(crate) struct JobPack(Job);
#[derive(Component)]
pub(crate) struct Destination;
#[derive(Component)]
pub(crate) struct Limb {
    side: f32,
    leg: bool,
}
#[derive(Component)]
pub(crate) struct Wave(usize);
#[derive(Component)]
pub(crate) struct Boat(usize);
#[derive(Component)]
pub(crate) struct Sail(usize);
#[derive(Component)]
pub(crate) struct Wake(usize);
#[derive(Component)]
pub(crate) struct Gangway;
#[derive(Component)]
pub(crate) struct Bird(usize);
#[derive(Component)]
pub(crate) struct TempleBell(usize);

#[derive(Resource)]
pub struct Art {
    matte: Handle<Matte>,
    /// The same surface for things that move, see [`surface::Surfaces`].
    live: Handle<Matte>,
    sea: Handle<StandardMaterial>,
    water: Handle<water::Water>,
    pub(crate) island_sea: Handle<water::Water>,
    sea_mix: Option<(Weather, Weather, f32, bool, u8)>,
    gold: Handle<StandardMaterial>,
    #[allow(clippy::type_complexity)]
    kinds: HashMap<(Region, Kind, u8), (Handle<Mesh>, f32, Vec3)>,
    work: Parts,
    hulls: [[Handle<Mesh>; 3]; Region::ALL.len()],
    sails: [[Handle<Mesh>; 3]; Region::ALL.len()],
    temple_bell: Handle<Mesh>,
    doorway: [Handle<Mesh>; Region::ALL.len()],
    lantern_material: Handle<Matte>,
    pub(crate) glow: glow::Glow,
    chapter: Option<usize>,
    world_version: Option<u32>,
}

impl Art {
    pub(crate) fn roof_height(&self, region: Region, kind: Kind, level: u8) -> f32 {
        self.kinds
            .get(&(region, kind, level))
            .map_or(2.10, |(_, height, _)| *height)
    }

    /// Where smoke leaves a building.
    pub(crate) fn vent(&self, region: Region, kind: Kind, level: u8) -> Option<Vec3> {
        self.kinds
            .get(&(region, kind, level))
            .map(|(_, _, vent)| *vent)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bind_poses: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut waters: ResMut<Assets<water::Water>>,
    mut images: ResMut<Assets<Image>>,
    mut mattes: ResMut<Assets<Matte>>,
) {
    let glow = glow::prepare(&mut meshes, &mut images, &mut materials);
    commands.insert_resource(glow.clone());
    commands
        .spawn((
            StreetCamera,
            Camera3d::default(),
            Camera {
                hdr: cfg!(not(target_os = "android")),
                ..default()
            },
            Tonemapping::AcesFitted,
            // A light haze over the far water and islands gives the scene depth.
            bevy::pbr::DistanceFog {
                color: Color::srgba(0.47, 0.69, 0.70, 0.0),
                falloff: bevy::pbr::FogFalloff::Linear {
                    start: 44.0,
                    end: 118.0,
                },
                ..default()
            },
            // ACES flattens saturated low-poly colours a little; win them back.
            bevy::render::view::ColorGrading {
                global: bevy::render::view::ColorGradingGlobal {
                    post_saturation: 1.12,
                    ..default()
                },
                ..default()
            },
            Projection::Perspective(PerspectiveProjection {
                fov: LENS,
                near: 1.0,
                far: 400.0,
                ..default()
            }),
            if cfg!(target_os = "android") {
                Msaa::Off
            } else {
                Msaa::Sample4
            },
            Transform::from_xyz(4.0, 19.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
        ))
        .insert_if(bevy::core_pipeline::fxaa::Fxaa::default(), || {
            cfg!(target_os = "android")
        })
        // Phones keep the cheaper target; there the flames glow through their halos alone.
        .insert_if(
            Bloom {
                intensity: 0.11,
                ..Bloom::NATURAL
            },
            || cfg!(not(target_os = "android")),
        );
    commands.insert_resource(DirectionalLightShadowMap {
        size: if cfg!(target_os = "android") {
            1024
        } else {
            2048
        },
    });
    commands.spawn((
        Sun,
        DirectionalLight {
            color: Color::srgb_u8(255, 234, 197),
            illuminance: 11_500.0,
            shadows_enabled: true,
            shadow_depth_bias: 0.18,
            shadow_normal_bias: 1.0,
            ..default()
        },
        shadow_range(36.0),
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, -0.58, -0.81, 0.0)),
    ));

    let surface::Surfaces {
        still: matte,
        moving: live,
        lit,
    } = surface::prepare(&mut mattes);
    let sea = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let gold = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(255, 226, 155),
        unlit: true,
        ..default()
    });
    let hulls =
        Region::ALL.map(|region| std::array::from_fn(|i| meshes.add(ships::hull(region, i))));
    let sails =
        Region::ALL.map(|region| std::array::from_fn(|i| meshes.add(ships::sail(region, i))));
    let art = Art {
        matte,
        live,
        sea,
        water: waters.add(water::Water {
            settings: water::Settings::calm(Vec3::ONE, 0.024),
        }),
        island_sea: waters.add(water::Water {
            settings: water::Settings::calm(Vec3::ONE, 0.05),
        }),
        sea_mix: None,
        gold,
        hulls,
        sails,
        temple_bell: meshes.add(japan::bell()),
        doorway: Region::ALL.map(|region| meshes.add(lanterns::doorway(region))),
        lantern_material: lit,
        kinds: HashMap::new(),
        glow: glow.clone(),
        work: Parts::prepare(&mut meshes, &mut materials),
        chapter: None,
        world_version: None,
    };
    let mut highlight = Batch::default();
    for x in [-1.41, 1.41] {
        for z in [-1.19, 1.19] {
            let p = v(x, 0.036, z);
            highlight.slab(p, v(0.38, 0.075, 0.088), GOLD);
            highlight.slab(p, v(0.077, 0.075, 0.32), GOLD);
        }
    }
    highlight.gem(v(0.0, 0.35, 1.29), 0.13, 0.17, 0.13, 0.33, GOLD);
    commands.spawn((
        Selected,
        Mesh3d(meshes.add(highlight.mesh())),
        MeshMaterial3d(art.gold.clone()),
        Transform::default(),
        Visibility::Hidden,
        bevy::pbr::NotShadowCaster,
    ));

    commands.spawn((
        Destination,
        Mesh3d(meshes.add(actors::destination())),
        MeshMaterial3d(art.gold.clone()),
        Transform::default(),
        Visibility::Hidden,
        bevy::pbr::NotShadowCaster,
    ));

    work::spawn(&mut commands, &mut meshes, &art.gold);
    commands
        .spawn((
            Hippo,
            Transform::from_scale(Vec3::splat(0.87)),
            Visibility::default(),
        ))
        .with_children(|parent| {
            nili::spawn(parent, &mut meshes, &art.live);
            for job in Job::ALL {
                parent.spawn((
                    JobPack(job),
                    Mesh3d(meshes.add(actors::pack(job))),
                    MeshMaterial3d(art.live.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    bevy::pbr::NotShadowCaster,
                ));
            }
        });
    people::stage(
        &mut commands,
        &mut meshes,
        &mut bind_poses,
        &glow,
        &art.live,
    );
    let bird = meshes.add(nature::gull());
    for i in 0..4 {
        commands.spawn((
            Bird(i),
            Mesh3d(bird.clone()),
            MeshMaterial3d(art.live.clone()),
            Transform::default(),
            bevy::pbr::NotShadowCaster,
        ));
    }
    for i in 0..3 {
        commands
            .spawn((
                Boat(i),
                Mesh3d(art.hulls[0][i].clone()),
                MeshMaterial3d(art.live.clone()),
                Transform::default(),
                bevy::pbr::NotShadowCaster,
            ))
            .with_children(|boat| {
                boat.spawn((
                    Sail(i),
                    Mesh3d(art.sails[0][i].clone()),
                    MeshMaterial3d(art.live.clone()),
                    Transform::default(),
                    bevy::pbr::NotShadowCaster,
                ));
            });
        commands.spawn((
            Wake(i),
            Mesh3d(meshes.add(ships::wake(i))),
            MeshMaterial3d(art.sea.clone()),
            Transform::default(),
            bevy::pbr::NotShadowCaster,
        ));
    }
    commands.spawn((
        Gangway,
        Mesh3d(meshes.add(ships::gangway())),
        MeshMaterial3d(art.live.clone()),
        Transform::default(),
        Visibility::Hidden,
        bevy::pbr::NotShadowCaster,
    ));
    commands.insert_resource(art);
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync(
    mut commands: Commands,
    game: Res<Game>,
    save: Res<Campaign>,
    mut art: ResMut<Art>,
    mut meshes: ResMut<Assets<Mesh>>,
    terrain: Query<Entity, With<Island>>,
    parcels: Query<Entity, With<Parcels>>,
    mut props: Query<(Option<&Boat>, Option<&Sail>, &mut Mesh3d), Or<(With<Boat>, With<Sail>)>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut waters: ResMut<Assets<water::Water>>,
    glow: Res<glow::Glow>,
) {
    let town = game.visible_town(&save);
    let ch = &CHAPTERS[town.chapter];
    let cols = ch.layout.width();
    let region = Region::of(town.chapter);
    let weather = if game.view == View::Street && game.panel != Panel::Wardrobe {
        town.sky_blend(ch)
    } else {
        (Weather::Clear, Weather::Clear, 1.0)
    };
    let night = ch.shift.night();
    // In steps, so the sea stays untouched most of the time.
    let dusk = (sunset(&game, town) * 40.0).round() as u8;
    let sea_mix = (
        weather.0,
        weather.1,
        weather.2,
        night && game.panel != Panel::Wardrobe,
        dusk,
    );
    if art.sea_mix != Some(sea_mix) {
        art.sea_mix = Some(sea_mix);
        if let Some(material) = waters.get_mut(&art.water) {
            let tint = |weather| match weather {
                Weather::Storm => v(0.56, 0.71, 0.87),
                Weather::Rain => v(0.69, 0.81, 0.90),
                Weather::Cloud => v(0.84, 0.92, 0.97),
                Weather::Wind => v(0.87, 0.96, 0.94),
                Weather::Heat => v(0.97, 1.0, 0.86),
                _ => Vec3::ONE,
            };
            let moon = if sea_mix.3 {
                v(0.27, 0.38, 0.62)
            } else {
                Vec3::ONE
            };
            let color = tint(weather.0).lerp(tint(weather.1), weather.2) * moon;
            material.settings = water::Settings::calm(color, 0.024)
                .weather(weather, if sea_mix.3 { 1.0 } else { 0.0 })
                .sunset(f32::from(dusk) / 40.0);
        }
        if let Some(material) = materials.get_mut(&art.sea) {
            material.base_color = if sea_mix.3 {
                Color::srgb(0.48, 0.62, 0.79)
            } else {
                Color::WHITE
            };
        }
    }
    if art.chapter != Some(town.chapter) {
        if art
            .chapter
            .is_none_or(|chapter| Region::of(chapter) != region)
        {
            for (boat, sail, mut mesh) in &mut props {
                if let Some(boat) = boat {
                    mesh.0 = art.hulls[region as usize][boat.0].clone();
                } else if let Some(sail) = sail {
                    mesh.0 = art.sails[region as usize][sail.0].clone();
                }
            }
        }
        for entity in &terrain {
            commands.entity(entity).despawn();
        }
        let mut root = commands.spawn((Island, Transform::default(), Visibility::default()));
        root.with_children(|parent| {
            parent.spawn((
                Mesh3d(meshes.add(mesh::bake_shade(
                    landscape::terrain(ch.layout, town.chapter),
                    0.55,
                    false,
                ))),
                MeshMaterial3d(art.matte.clone()),
            ));
            parent.spawn((
                Mesh3d(meshes.add(landscape::water(ch.layout, town.chapter))),
                MeshMaterial3d(art.water.clone()),
                bevy::pbr::NotShadowCaster,
            ));
            parent.spawn((
                Mesh3d(meshes.add(landscape::islands(town.chapter))),
                MeshMaterial3d(art.sea.clone()),
                bevy::pbr::NotShadowCaster,
            ));
            for i in 0..2 {
                parent.spawn((
                    Wave(i),
                    Mesh3d(meshes.add(landscape::foam(cols, i))),
                    MeshMaterial3d(art.sea.clone()),
                    Transform::default(),
                    bevy::pbr::NotShadowCaster,
                ));
            }
            if night {
                lanterns::place(parent, &mut meshes, &art.matte, &glow, ch.layout, region);
            }
            if region == Region::Greece {
                let bank = cols as f32 * LOT_STEP * 0.5;
                parent.spawn((
                    Mesh3d(meshes.add(mesh::bake_shade(
                        buildings::outskirts(bank, town.chapter),
                        0.6,
                        true,
                    ))),
                    MeshMaterial3d(art.matte.clone()),
                ));
            }
        });
        art.chapter = Some(town.chapter);
        art.world_version = None;
    }
    if art.world_version != Some(game.world_version) {
        for entity in &parcels {
            commands.entity(entity).despawn();
        }
        commands
            .spawn((Parcels, Transform::default(), Visibility::default()))
            .with_children(|parent| {
                for (i, building) in town.lots.iter().enumerate() {
                    let Some(building) = building else { continue };
                    let at = lot_position(i, cols);
                    let work = game.work[i].filter(|_| game.view == View::Street);
                    let kind = building.kind;
                    let prior = work.map_or(0, |site| site.from);
                    for (level, part) in [(prior, Part::Prior), (building.level, Part::Structure)] {
                        if level == 0 {
                            continue;
                        }
                        let mesh = building_mesh(&mut art, &mut meshes, region, kind, level);
                        let hidden = work.is_some() && matches!(part, Part::Structure);
                        let mut model = parent.spawn((
                            Mesh3d(mesh),
                            MeshMaterial3d(art.matte.clone()),
                            Transform::from_translation(at),
                            if hidden {
                                Visibility::Hidden
                            } else {
                                Visibility::Inherited
                            },
                        ));
                        if let Some(work) = work {
                            model.insert(Assembly { at, work, part });
                        }
                        model.with_children(|model| {
                            if night {
                                model.spawn((
                                    Mesh3d(art.doorway[region as usize].clone()),
                                    MeshMaterial3d(art.matte.clone()),
                                    Transform::from_xyz(1.14, 0.064, 1.13),
                                    bevy::pbr::NotShadowCaster,
                                ));
                                model.spawn(glow::halo(
                                    &glow,
                                    v(1.14, 0.62, 1.24),
                                    1.5,
                                    i as f32 * 2.1,
                                ));
                            }
                            if kind == Kind::Temple {
                                model.spawn((
                                    TempleBell(i),
                                    Mesh3d(art.temple_bell.clone()),
                                    MeshMaterial3d(art.matte.clone()),
                                    Transform::from_translation(japan::BELL_HOOK),
                                ));
                            }
                            // An offering at the shrine or the herald's call at the forum
                            // sends a burst of petals or ribbons over the building.
                            if matches!(kind, Kind::Shrine | Kind::Forum) {
                                for piece in 0..construction::CONFETTI {
                                    let parts = &art.work.confetti;
                                    let shade = if kind == Kind::Shrine {
                                        [0, 3, 4][piece % 3]
                                    } else {
                                        [0, 1][piece % 2]
                                    };
                                    model.spawn((
                                        CallBurst { lot: i, piece },
                                        Mesh3d(parts[shade].clone()),
                                        MeshMaterial3d(art.matte.clone()),
                                        Transform::default(),
                                        Visibility::Hidden,
                                        bevy::pbr::NotShadowCaster,
                                    ));
                                }
                            }
                        });
                    }
                    if let Some(work) = work {
                        art.work.spawn(parent, at, work, &art.matte);
                    }
                }
            });
        art.world_version = Some(game.world_version);
    }
}

fn building_mesh(
    art: &mut Art,
    meshes: &mut Assets<Mesh>,
    region: Region,
    kind: Kind,
    level: u8,
) -> Handle<Mesh> {
    art.kinds
        .entry((region, kind, level))
        .or_insert_with(|| {
            let mesh = mesh::bake_shade(model(region, kind, level), 0.72, true);
            let height = mesh
                .compute_aabb()
                .map_or(1.5, |bounds| bounds.center.y + bounds.half_extents.y);
            let vent = summit(&mesh);
            (meshes.add(mesh), height, vent)
        })
        .0
        .clone()
}

/// The middle of the highest part of a building, usually its chimney.
fn summit(mesh: &Mesh) -> Vec3 {
    let Some(points) = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|points| points.as_float3())
    else {
        return Vec3::Y * 1.5;
    };
    let top = points
        .iter()
        .copied()
        .map(Vec3::from_array)
        .reduce(|a, b| if b.y > a.y { b } else { a })
        .unwrap_or(Vec3::Y * 1.5);
    let near: Vec<_> = points
        .iter()
        .copied()
        .map(Vec3::from_array)
        .filter(|p| top.y - p.y < 0.10 && p.xz().distance(top.xz()) < 0.45)
        .collect();
    let middle = near.iter().sum::<Vec3>() / near.len().max(1) as f32;
    middle.with_y(top.y - 0.05)
}

fn model(region: Region, kind: Kind, level: u8) -> Mesh {
    match region {
        Region::Greece => buildings::model(kind, level),
        Region::Rome => roman::model(kind, level),
        Region::Japan => japan::model(kind, level),
        Region::Nordic => nordic::model(kind, level),
        Region::Oasis => oasis::model(kind, level),
    }
}

pub use construction::animate as animate_construction;
pub(crate) use construction::animate_confetti;

/// Keeps the haze in the colour of the sky behind the scene.
pub(crate) fn haze(clear: Res<ClearColor>, mut fog: Query<&mut bevy::pbr::DistanceFog>) {
    let sky = clear.0.to_srgba();
    for mut fog in &mut fog {
        let target = sky.with_alpha(0.58);
        if fog.color.to_srgba() != target {
            fog.color = target.into();
        }
    }
}

#[derive(Component)]
pub(crate) struct CallBurst {
    lot: usize,
    piece: usize,
}

pub(crate) fn animate_calls(
    game: Res<Game>,
    mut pieces: Query<(&CallBurst, &mut Transform, &mut Visibility)>,
) {
    for (burst, mut transform, mut visibility) in &mut pieces {
        let pose = game
            .bell_action
            .filter(|(lot, _)| *lot == burst.lot)
            .and_then(|(_, since)| {
                construction::confetti_pose(burst.piece, (game.clock - since - 0.25) * 0.8)
            });
        if let Some(pose) = pose {
            *transform = pose;
            transform.translation.y += 0.6;
            *visibility = Visibility::Inherited;
        } else if *visibility != Visibility::Hidden {
            *visibility = Visibility::Hidden;
        }
    }
}

pub(crate) fn animate_bells(game: Res<Game>, mut bells: Query<(&TempleBell, &mut Transform)>) {
    for (bell, mut transform) in &mut bells {
        let tilt = game
            .bell_action
            .filter(|(lot, _)| *lot == bell.0)
            .map_or(0.0, |(_, since)| {
                let elapsed = game.clock - since;
                (elapsed * 13.0).sin() * (1.0 - elapsed / 2.2).max(0.0) * 0.44
            });
        transform.rotation = Quat::from_rotation_z(tilt);
    }
}

/// The opening angle of the camera: a long lens, so the lane looks like a small model.
const LENS: f32 = 0.40;

/// How far away the camera stands to see `height` at its target.
pub(crate) fn stand_off(height: f32) -> f32 {
    height * 0.5 / (LENS * 0.5).tan()
}

/// Spends the shadow map on what is in the picture.
pub(crate) fn shadow_range(distance: f32) -> bevy::pbr::CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: 1,
        minimum_distance: distance * 0.62,
        maximum_distance: distance * 1.55,
        ..default()
    }
    .build()
}

/// Follows the camera with the shadows once it has come clearly closer or further away.
pub(crate) fn fit_shadows(
    camera: Single<&Transform, With<StreetCamera>>,
    mut suns: Query<&mut bevy::pbr::CascadeShadowConfig, With<Sun>>,
    mut fog: Query<&mut bevy::pbr::DistanceFog>,
    mut last: Local<f32>,
) {
    // Where the view meets the ground.
    let down = -camera.forward().y;
    let distance = (camera.translation.y / down.max(0.2)).clamp(6.0, 200.0);
    if (distance / last.max(0.1)).ln().abs() < 0.05 {
        return;
    }
    *last = distance;
    for mut range in &mut suns {
        *range = shadow_range(distance);
    }
    // The haze begins behind the harbor, however far away the camera stands.
    for mut fog in &mut fog {
        fog.falloff = bevy::pbr::FogFalloff::Linear {
            start: distance * 1.22,
            end: distance * 2.5,
        };
    }
}

type CameraRig<'w, 's> = Query<'w, 's, &'static mut Transform, With<StreetCamera>>;
type Extras<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        &'static mut Visibility,
        Option<&'static Gangway>,
        Option<&'static Wave>,
        Option<&'static Boat>,
        Option<&'static Bird>,
        Option<&'static Sail>,
        Option<&'static Wake>,
    ),
    Or<(
        With<Wave>,
        With<Boat>,
        With<Bird>,
        With<Sail>,
        With<Wake>,
        With<Gangway>,
    )>,
>;

pub use people::{Reactions, animate as animate_people, invite as invite_people};
pub use pets::{animate as animate_pets, setup as setup_pets};
pub use sky::{animate as animate_weather, setup as setup_weather};
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn animate(
    game: Res<Game>,
    save: Res<Campaign>,
    adventure: Res<crate::adventure::Adventure>,
    window: Single<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
    mut ambient: ResMut<AmbientLight>,
    mut background: ResMut<ClearColor>,
    mut mood: ResMut<surface::Mood>,
    mut rigs: ParamSet<(
        CameraRig,
        Query<(&mut Transform, &mut DirectionalLight), With<Sun>>,
        Query<(&mut Transform, &mut Visibility), With<Selected>>,
        Query<&mut Transform, With<Hippo>>,
        Extras,
        Query<(&mut Transform, &Limb)>,
        Query<(&mut Transform, &mut Visibility), With<Destination>>,
        Query<(&JobPack, &mut Transform, &mut Visibility)>,
    )>,
) {
    if game.view == View::Adventure && adventure.terrain.is_some() {
        return;
    }
    let town = game.visible_town(&save);
    let chapter = &CHAPTERS[town.chapter];
    let cols = chapter.layout.width();
    let quay = landscape::quay(chapter.layout);
    let t = game.clock;
    let playing = game.view == View::Street;
    let wardrobe = game.panel == Panel::Wardrobe;
    let night = chapter.shift.night() && !wardrobe;
    let showcase = v(quay + 0.08, 0.137, 4.70);
    let lives = if let Phase::Open(day) = &town.phase {
        Some(day)
    } else {
        None
    };
    let manual = lives.and_then(|day| day.manual_route());
    let clock = clock(town);
    let sunset = sunset(&game, town);
    let (from, to, alpha) = if playing && !wardrobe {
        town.sky_blend(chapter)
    } else {
        (Weather::Clear, Weather::Clear, 1.0)
    };
    let bright = from.brightness().lerp(to.brightness(), alpha);
    let swell = from.swell().lerp(to.swell(), alpha);
    let blend = 1.0 - (-5.2 * time.delta_secs()).exp();
    let round = game.round.as_ref().filter(|_| playing);
    let walker = lives.and_then(|day| day.nili).filter(|_| playing);
    {
        let mut rig = rigs.p0();
        let Ok(mut camera) = rig.single_mut() else {
            return;
        };
        let aspect = window.width() / window.height().max(1.0);
        let dims = if playing {
            (cols as f32 * LOT_STEP + 6.8) / (aspect * 0.75).max(0.75)
        } else {
            20.4
        };
        // By day the camera walks along with Nili; in a street game it comes closer still.
        let height = if wardrobe {
            4.75
        } else if let Some(round) = round {
            if round.play.standing() { 6.6 } else { 9.4 }
        } else {
            let near = if walker.is_some() { 0.69 } else { 1.0 };
            dims.max(12.9) * near / (1.0 + if playing { game.zoom } else { 0.0 })
        };
        let offset = if lives.is_some() {
            if manual.is_some() { 0.0 } else { 0.095 }
        } else if playing {
            0.12
        } else {
            -0.095
        };
        let yaw = if playing { 0.13 } else { 0.19 };
        let elevation =
            if playing && !wardrobe && matches!(chapter.region, Region::Japan | Region::Nordic) {
                1.41
            } else if playing {
                1.12
            } else {
                0.91
            };
        let look = v(yaw, elevation, 1.15).normalize();
        let right = v(look.z, 0.0, -look.x).normalize();
        let width = height * aspect;
        let pan = if playing { game.pan } else { Vec2::ZERO };
        let mut framing = width * offset + pan.x;
        if game.view == View::Title {
            framing = framing.max(ships::berth(quay).dot(right) - width * 0.32);
        } else if playing && let Some(nili) = lives.and_then(|day| day.nili) {
            let track = motion::controlled_position(nili).dot(right);
            framing = framing.clamp(track - width * 0.10, track + width * 0.28);
        } else if playing && game.zoom > 0.04 && game.pan.x.abs() < 0.12 {
            let plot = lot_position(game.selected, cols).dot(right);
            framing = framing.clamp(plot - width * 0.17, plot + width * 0.32);
        }
        let center = if manual.is_some() {
            1.12
        } else if let Some(nili) = walker {
            0.40 + nili.position[1] * 0.45
        } else {
            0.28
        };
        let target = if let (Some(round), Some(nili)) = (round, walker) {
            let stand = Vec3::new(nili.position[0], 0.0, nili.position[1]);
            let rise = if round.play.standing() { 0.9 } else { 0.55 };
            // The card hangs above, so the lane sits a little lower in the picture.
            // At the pier the water in front of Nili matters, not the lane behind.
            let z = if round.play == crate::play::Play::Fishing {
                stand.z - 0.15
            } else {
                stand.z * 0.55 - rise
            };
            right * stand.dot(right) + v(0.0, 0.38, z)
        } else if wardrobe {
            showcase + Vec3::Y * 0.71 - right * width * 0.285
        } else {
            right * framing + v(0.0, 0.38, center + pan.y)
        };
        let eye = target + look * stand_off(height);
        let blend = if camera.translation.distance(eye) > 120.0 {
            1.0
        } else {
            blend
        };
        camera.translation = camera.translation.lerp(eye, blend);
        let rotation = Transform::from_translation(eye)
            .looking_at(target, Vec3::Y)
            .rotation;
        camera.rotation = camera.rotation.slerp(rotation, blend);
    }
    if let Ok((mut transform, mut sun)) = rigs.p1().single_mut() {
        transform.rotation = Quat::from_euler(
            EulerRot::YXZ,
            -0.79 + clock * 0.64,
            -1.01 + clock * 0.39 + sunset * 0.20,
            0.0,
        );
        if night {
            let first_light = ((clock - 0.71) * 4.2).clamp(0.0, 0.67);
            sun.color = Color::srgb(0.57 + first_light * 0.33, 0.71 + first_light * 0.16, 1.0);
            sun.illuminance = (2_850.0 + first_light * 2_350.0) * (0.62 + bright * 0.38);
        } else {
            sun.color = Color::srgb(1.0, 0.94 - sunset * 0.20, 0.83 - sunset * 0.33);
            // Under clouds the sun loses more than the sky, so the shadows turn soft.
            sun.illuminance =
                (12_400.0 - sunset * 3_000.0) * bright * (1.0 - (1.0 - bright).max(0.0) * 0.9);
        }
    }
    *mood = surface::Mood {
        night: if night { 1.0 } else { 0.0 },
        sunset,
        bright,
        wind: swell,
        // In steps, so the materials stay untouched while she rests.
        reveal: walker
            .filter(|_| !wardrobe)
            .map(|nili| (motion::controlled_position(nili) * 16.0).round() / 16.0),
        stage: game
            .round
            .as_ref()
            .and_then(|round| round.stage())
            .map(|(middle, half)| Vec3::new(middle.x, half, middle.y)),
    };
    let exposure = 0.49 + bright * 0.51;
    ambient.color = if night {
        Color::srgb(0.68, 0.78, 1.0)
    } else {
        Color::srgb_u8(231, 230, 252)
    };
    let backdrop = if night {
        Color::srgb_u8(44, 63, 92)
    } else {
        Color::srgb_u8(119, 176, 178)
    };
    if background.0 != backdrop {
        background.0 = backdrop;
    }
    ambient.brightness = if night {
        360.0 * exposure
    } else {
        (640.0 - sunset * 170.0) * exposure * (1.0 + (1.0 - bright).max(0.0) * 1.1)
    };
    let cursor = if town.planning() || game.job.is_some() {
        Some(game.selected)
    } else {
        match game.nearby {
            Some(crate::game::Nearby::Building(lot)) => Some(lot),
            _ => game.destination,
        }
    };
    if let Ok((mut transform, mut visible)) = rigs.p2().single_mut() {
        *visible = Visibility::Hidden;
        if playing
            && manual.is_none()
            && !wardrobe
            && let Some(lot) = cursor
        {
            *visible = Visibility::Inherited;
            transform.translation = lot_position(lot, cols) + Vec3::Y * (t * 3.7).sin() * 0.017;
        }
    }
    let route = lives.and_then(|day| day.route_pose());
    let pending = game
        .job
        .and_then(|job| job.plan(town, chapter, game.selected).ok());
    if let Ok((mut transform, mut visible)) = rigs.p6().single_mut() {
        let pin = manual
            .map(|(route, nili)| nili.target(route))
            .or_else(|| route.map(|(route, _)| route.delivery))
            .or_else(|| pending.map(|route| route.delivery));
        if let Some(pin) = pin.filter(|_| playing && !wardrobe) {
            *visible = Visibility::Inherited;
            transform.translation = motion::stop(pin, chapter.layout);
            transform.rotation = Quat::from_rotation_y((t * 2.6).sin() * 0.24);
        } else {
            *visible = Visibility::Hidden;
        }
    }
    let pose = if wardrobe {
        work::Pose::default()
    } else if let Some((route, (stage, at))) = route {
        work::perform(route.job, stage, at)
    } else if let Some((_, since)) = game.loading_cargo
        && t - since < 1.08
    {
        work::perform(
            Job::Freight,
            crate::errands::RouteStage::Collect,
            (t - since) / 1.08,
        )
    } else if let Some((_, since)) = game.bell_action
        && t - since < 0.9
    {
        let pull = ((t - since) / 0.9 * std::f32::consts::PI).sin();
        work::Pose {
            height: pull * 0.09,
            pitch: -pull * 0.27,
            arms: [pull * 0.46, pull * 1.18],
            ..default()
        }
    } else if let Some((_, activity, since)) = game.street_action
        && t - since < 0.60
    {
        work::quick_action(activity, t - since)
    } else {
        game.delivery()
            .map_or_else(work::Pose::default, |done| work::celebrate(t - done.since))
    };
    for (pack, mut transform, mut visible) in &mut rigs.p7() {
        let next = if route.is_some_and(|(route, _)| pack.0 == route.job) && pose.carry {
            let tilt = pose.pack_tilt;
            let rotation = Quat::from_euler(EulerRot::XYZ, tilt.x, tilt.y, tilt.z);
            transform.rotation = rotation;
            transform.translation =
                pose.pack_shift + work::PACK_CENTER - rotation * work::PACK_CENTER;
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visible != next {
            *visible = next;
        }
    }
    let mut gait = 0.0;
    if let Ok(mut hippo) = rigs.p3().single_mut() {
        hippo.scale = v(
            1.0 - 0.5 * pose.stretch,
            1.0 + pose.stretch,
            1.0 - 0.5 * pose.stretch,
        ) * 0.94;
        let (home, yaw) = if wardrobe {
            (showcase, 0.24 + (t * 0.78).sin() * 0.13)
        } else if let Some(nili) = lives.and_then(|day| day.nili) {
            (motion::controlled_position(nili), nili.yaw)
        } else if playing {
            let stop = lives.map_or(Stop::Quay, |day| day.nili_at);
            (motion::stop(stop, chapter.layout) - Vec3::Y * 0.025, 0.22)
        } else {
            (v(1.4, 0.056, 0.28), 0.22)
        };
        gait = if game.walking {
            (game.walk_distance * 6.2).sin()
        } else {
            0.0
        };
        let bob = gait.abs() * 0.055 + (t * 4.1).sin() * 0.009;
        hippo.translation = home + Vec3::Y * (pose.height + bob);
        let facing = game
            .bell_action
            .filter(|(_, since)| t - since < 0.9)
            .or_else(|| game.loading_cargo.filter(|(_, since)| t - since < 1.08))
            .filter(|_| playing && !game.walking)
            .map_or(yaw, |(lot, _)| {
                let toward = lot_position(lot, cols) - home;
                toward.x.atan2(toward.z)
            });
        let rot = Quat::from_rotation_y(facing)
            * Quat::from_rotation_x(pose.pitch)
            * Quat::from_rotation_z(pose.roll + gait * 0.038);
        hippo.rotation = hippo.rotation.slerp(rot, (blend * 1.32).min(1.0));
    }
    for (mut transform, limb) in &mut rigs.p5() {
        let amount = if limb.leg { 0.40 } else { -0.34 };
        let arm = if limb.leg {
            0.0
        } else {
            pose.arms[usize::from(limb.side > 0.0)]
        };
        let spread = if limb.leg {
            0.0
        } else {
            pose.spread * limb.side
        };
        transform.rotation =
            Quat::from_rotation_x(gait * limb.side * amount + arm) * Quat::from_rotation_z(spread);
    }
    let ferry_day = match &town.phase {
        Phase::Plan => 0.0,
        Phase::Open(day) => {
            // The ferry waits at the landing until its last passenger is ashore.
            let length = chapter.day_seconds();
            let ashore = day
                .visits
                .iter()
                .filter(|visit| visit.origin == crate::model::Origin::Ferry)
                .map(|visit| visit.at / length + 0.02)
                .fold(ships::CAST_OFF, f32::max)
                .min(0.97);
            let now = day.seconds / length;
            if now <= ashore {
                now.min(ships::CAST_OFF)
            } else {
                ships::CAST_OFF + (now - ashore)
            }
        }
        Phase::Report(_) => 1.0,
    };
    let ferry = ships::ferry(quay, ferry_day, t, swell);
    for (mut transform, mut visible, gangway, wave, boat, bird, sail, wake) in &mut rigs.p4() {
        if gangway.is_some() {
            if let Some(bridge) = ferry.gangway {
                *transform = bridge;
            }
            let next = if ferry.gangway.is_some() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *visible != next {
                *visible = next;
            }
        }
        if let Some(wave) = wave {
            let a = t * (0.52 + swell * 0.54) + wave.0 as f32 * 2.4;
            transform.translation = v(
                a.sin() * (0.21 + swell * 0.28),
                landscape::WATER_LEVEL + 0.012 + wave.0 as f32 * 0.006,
                a.cos() * (0.16 + swell * 0.21),
            );
        }
        if let Some(n) = boat.map(|b| b.0).or_else(|| wake.map(|w| w.0)) {
            if n == 0 {
                if wake.is_some() {
                    *transform = ferry.wake;
                    let next = if ferry.gangway.is_some() {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                    if *visible != next {
                        *visible = next;
                    }
                } else {
                    *transform = ferry.hull;
                }
                continue;
            }
            let trade = town.voyage.filter(|_| playing && n == 1);
            let (x, z, angle) = if let Some(voyage) = trade {
                let elapsed = if voyage.departed_day == town.day {
                    lives.map_or(40.0, |day| day.seconds - voyage.departed_at)
                } else {
                    40.0
                };
                (
                    quay + 2.35 + elapsed.max(0.0) * 1.1,
                    9.11 + elapsed.max(0.0) * 0.18,
                    -0.17,
                )
            } else if n == 1 {
                let w = cols as f32 * 1.6;
                (-w * 0.58 + (t * 0.14).sin() * w * 0.44, 8.65, 0.22)
            } else {
                ((t * 0.093).sin() * 9.0, -9.36, -0.16)
            };
            let beat = t * (1.1 + swell) + n as f32 * 2.9;
            if wake.is_some() {
                transform.translation = v(x, landscape::WAKE_LEVEL, z);
                transform.rotation = Quat::from_rotation_y(angle);
                transform.scale = v(
                    0.86 + beat.sin() * 0.10 + swell * 0.32,
                    1.0,
                    0.79 + swell * 0.44,
                );
            } else {
                let dip = beat.sin() * (0.048 + swell * 0.125);
                transform.translation = v(x, -0.346 + dip, z);
                transform.rotation = Quat::from_rotation_y(angle)
                    * Quat::from_rotation_z(beat.cos() * (0.03 + swell * 0.095))
                    * Quat::from_rotation_x(beat.sin() * swell * 0.095);
                transform.scale = Vec3::splat(if n == 2 { 0.76 } else { 1.0 });
            }
        }
        if let Some(sail) = sail {
            let beat = t * (1.2 + swell * 2.2) + sail.0 as f32 * 1.3;
            transform.rotation = Quat::from_rotation_y(beat.sin() * (0.035 + swell * 0.11));
            transform.scale.z = 0.86 + swell * 0.32 + beat.sin() * 0.12;
            if sail.0 == 0 {
                let unfold = ((ferry_day - 0.39) / 0.095).clamp(0.0, 1.0);
                let billow = unfold * unfold * (3.0 - 2.0 * unfold);
                transform.scale.y = 0.22 + 0.78 * billow;
                transform.translation.y = ships::FERRY_SPAR * (1.0 - transform.scale.y);
            }
        }
        if let Some(bird) = bird {
            let a = t * 0.22 + bird.0 as f32 * 0.62;
            transform.translation = v(
                a.cos() * 7.8,
                3.71 + (a * 2.0).sin() * 0.43,
                a.sin() * 5.4 - 0.4,
            );
            transform.rotation = Quat::from_rotation_y(-a - 1.45) * Quat::from_rotation_z(-0.16);
            transform.scale = v(1.0, critters::flap(t + bird.0 as f32 * 2.3), 1.0);
        }
    }
}

pub fn pick(
    camera: &Camera,
    transform: &GlobalTransform,
    position: Vec2,
    layout: Layout,
) -> Option<usize> {
    let cols = layout.width();
    let size = camera.logical_viewport_size()?;
    if position.x > size.x * 0.75 || position.y > size.y * 0.86 {
        return None;
    }
    let radius = if cols > 4 { 47.0 } else { 62.0 } * (size.x / 1280.0).clamp(0.55, 2.5);
    layout
        .lots()
        .filter_map(|lot| {
            let point = camera
                .world_to_viewport(transform, lot_position(lot, cols) + Vec3::Y * 0.53)
                .ok()?;
            let d = position.distance(point);
            (d <= radius).then_some((lot, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(lot, _)| lot)
}

/// Time of day in a harbor, from the plan in the morning to the evening report.
fn clock(town: &crate::model::Town) -> f32 {
    match &town.phase {
        Phase::Plan => 0.09,
        Phase::Open(day) => 0.13 + (day.seconds / CHAPTERS[town.chapter].day_seconds()) * 0.74,
        Phase::Report(_) => 0.87,
    }
}

/// How far the sun has set over a harbor, 0 to 1.
fn sunset(game: &Game, town: &crate::model::Town) -> f32 {
    if game.panel == Panel::Wardrobe || CHAPTERS[town.chapter].shift.night() {
        0.0
    } else if game.view == View::Street {
        ((clock(town) - 0.61) * 3.65).clamp(0.0, 1.0)
    } else {
        0.22
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MAX_LEVEL;
    use bevy::render::mesh::VertexAttributeValues;

    #[test]
    fn every_regional_building_has_six_distinct_models_that_fit_its_plot() {
        for region in Region::ALL {
            for kind in Kind::ALL.into_iter().filter(|kind| {
                CHAPTERS
                    .iter()
                    .any(|chapter| chapter.region == region && chapter.allowed().contains(kind))
            }) {
                let mut previous = None;
                for level in 1..=MAX_LEVEL {
                    let mesh = model(region, kind, level);
                    let extent = mesh.compute_aabb().unwrap();
                    let tag = (region, kind, level);
                    assert!(
                        (extent.center.x.abs() + extent.half_extents.x) <= LOT_STEP / 2.0 + 0.05,
                        "{tag:?}"
                    );
                    assert!(
                        extent.center.z.abs() + extent.half_extents.z < 1.56,
                        "{tag:?}"
                    );
                    assert!(extent.center.y + extent.half_extents.y < 3.80, "{tag:?}");
                    let Some(VertexAttributeValues::Float32x3(vertices)) =
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                    else {
                        panic!("Missing model positions for {tag:?}");
                    };
                    assert!(vertices.iter().flatten().all(|n| n.is_finite()), "{tag:?}");
                    assert_ne!(previous.as_ref(), Some(vertices), "{tag:?}");
                    previous = Some(vertices.clone());
                }
            }
            assert!(lanterns::doorway(region).count_vertices() > 0);
        }
    }
}
