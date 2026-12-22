//! Soft light halos for flames and lit doorways at night.
//!
//! The halos are camera-facing quads with a radial gradient that add their light
//! on top of the scene. They need no HDR target or bloom pass, so they look the
//! same on desktop, tablets and phones.

use bevy::{
    asset::RenderAssetUsages,
    pbr::NotShadowCaster,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::StreetCamera;

#[derive(Resource, Clone)]
pub(crate) struct Glow {
    pub(crate) quad: Handle<Mesh>,
    pub(crate) warm: Handle<StandardMaterial>,
    pub(crate) firefly: Handle<StandardMaterial>,
    /// Soft clouds of smoke, from fresh and dense to almost gone.
    pub(crate) smoke: [Handle<StandardMaterial>; SMOKE],
    /// A soft dark spot under feet and wheels, lying flat on the ground.
    pub(crate) spot: Handle<Mesh>,
    /// Lamplight on the ground.
    pub(crate) pool: Handle<StandardMaterial>,
    pub(crate) shade: Handle<StandardMaterial>,
}

/// Steps in which smoke thins out.
pub(crate) const SMOKE: usize = 6;

/// A quad that always turns to the camera, rolled by an angle.
#[derive(Component, Default)]
pub(crate) struct Facing(pub(crate) f32);

#[derive(Component)]
pub(crate) struct Halo {
    pub(crate) size: f32,
    pub(crate) phase: f32,
    /// 0 hides the halo, 1 shows it at full size.
    pub(crate) strength: f32,
}

impl Halo {
    pub(crate) fn new(size: f32, phase: f32) -> Self {
        Self {
            size,
            phase,
            strength: 1.0,
        }
    }
}

pub(crate) fn prepare(
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Glow {
    const SIZE: u32 = 64;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / SIZE as f32 * 2.0 - Vec2::ONE;
            let r = d.length().min(1.0);
            // A bright core that falls off softly towards the rim.
            let core = (1.0 - r).powi(3);
            let falloff = (1.0 - r * r).max(0.0).powi(2) * 0.55 + core * 0.45;
            pixels.extend_from_slice(&[255, 255, 255, (falloff * 255.0) as u8]);
        }
    }
    let image = Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    let texture = images.add(image);
    let cloud = images.add(cloud());
    let glow = |color: Color| StandardMaterial {
        base_color: color,
        base_color_texture: Some(texture.clone()),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        fog_enabled: false,
        ..default()
    };
    Glow {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        warm: materials.add(glow(Color::srgba(1.0, 0.70, 0.36, 0.62))),
        firefly: materials.add(glow(Color::srgba(0.82, 1.0, 0.46, 0.95))),
        smoke: std::array::from_fn(|step| {
            let left = 1.0 - step as f32 / SMOKE as f32;
            materials.add(StandardMaterial {
                base_color: Color::srgba(0.97, 0.95, 0.92, 0.62 * left.powf(1.3)),
                base_color_texture: Some(cloud.clone()),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 1.0,
                reflectance: 0.0,
                fog_enabled: false,
                ..default()
            })
        }),
        spot: meshes.add(
            Mesh::from(Rectangle::new(1.0, 1.0))
                .rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        ),
        pool: materials.add(glow(Color::srgba(1.0, 0.56, 0.22, 0.34))),
        shade: materials.add(StandardMaterial {
            base_color: Color::srgba(0.12, 0.07, 0.16, 0.78),
            base_color_texture: Some(texture.clone()),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            fog_enabled: false,
            ..default()
        }),
    }
}

/// A billowing cloud: several soft balls, lighter at the top.
fn cloud() -> Image {
    const SIZE: u32 = 96;
    const BALLS: [(f32, f32, f32); 6] = [
        (0.0, 0.10, 0.52),
        (-0.34, 0.02, 0.36),
        (0.36, 0.06, 0.38),
        (-0.14, -0.32, 0.38),
        (0.20, -0.28, 0.36),
        (0.02, 0.38, 0.34),
    ];
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / SIZE as f32 * 2.0 - Vec2::ONE;
            let thick: f32 = BALLS
                .iter()
                .map(|&(cx, cy, r)| {
                    let t = (1.0 - p.distance_squared(Vec2::new(cx, cy)) / (r * r)).max(0.0);
                    t.sqrt() * 0.75
                })
                .sum();
            let alpha = 1.0 - (-thick * 1.7).exp();
            let light = (0.90 - p.y * 0.12 + thick * 0.05).clamp(0.6, 1.0) * 255.0;
            pixels.extend_from_slice(&[
                light as u8,
                light as u8,
                light as u8,
                (alpha * 255.0) as u8,
            ]);
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The soft shadow under somebody, a child of the figure it belongs to.
pub(crate) fn footing(glow: &Glow, size: Vec2, height: f32) -> impl Bundle + use<> {
    (
        Mesh3d(glow.spot.clone()),
        MeshMaterial3d(glow.shade.clone()),
        Transform::from_xyz(0.0, height, 0.0).with_scale(Vec3::new(size.x, 1.0, size.y)),
        NotShadowCaster,
    )
}

pub(crate) fn halo(glow: &Glow, at: Vec3, size: f32, phase: f32) -> impl Bundle {
    (
        Halo::new(size, phase),
        Mesh3d(glow.quad.clone()),
        MeshMaterial3d(glow.warm.clone()),
        Transform::from_translation(at).with_scale(Vec3::splat(size)),
        NotShadowCaster,
    )
}

/// Turns every halo towards the camera and lets the flames breathe a little.
pub(crate) fn animate(
    time: Res<Time>,
    camera: Query<&GlobalTransform, With<StreetCamera>>,
    parents: Query<&GlobalTransform, (Without<Halo>, Without<Facing>)>,
    mut halos: Query<(&Halo, &mut Transform, Option<&ChildOf>)>,
    mut clouds: Query<(&Facing, &mut Transform, Option<&ChildOf>), Without<Halo>>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let facing = camera.compute_transform().rotation;
    let t = time.elapsed_secs();
    for (roll, mut transform, parent) in &mut clouds {
        if transform.scale == Vec3::ZERO {
            continue;
        }
        let parent_rotation = parent
            .and_then(|parent| parents.get(parent.parent()).ok())
            .map_or(Quat::IDENTITY, |global| global.compute_transform().rotation);
        transform.rotation = parent_rotation.inverse() * facing * Quat::from_rotation_z(roll.0);
    }
    for (halo, mut transform, parent) in &mut halos {
        let parent_rotation = parent
            .and_then(|parent| parents.get(parent.parent()).ok())
            .map_or(Quat::IDENTITY, |global| global.compute_transform().rotation);
        transform.rotation = parent_rotation.inverse() * facing;
        let flicker =
            1.0 + (t * 3.1 + halo.phase).sin() * 0.045 + (t * 7.3 + halo.phase * 1.7).sin() * 0.025;
        transform.scale = Vec3::splat(halo.size * flicker * halo.strength.clamp(0.0, 1.0));
    }
}
