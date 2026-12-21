//! The painted surface every model shares: Bevy's standard lighting plus sky and
//! ground light, a soft rim, grain, cloud shadows, wind and windows lit at night.

use bevy::{
    gltf::GltfMaterialName,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderRef},
};

pub(crate) const SHADER: &str = "embedded://shaders/surface.wgsl";

/// The material of all solid things in the world.
pub(crate) type Matte = ExtendedMaterial<StandardMaterial, Surface>;

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(crate) struct Surface {
    #[uniform(100)]
    settings: Settings,
}

impl MaterialExtension for Surface {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

use uniform::Settings;

// The `ShaderType` derive emits per-field layout checks that rustc reports as unused.
#[allow(dead_code)]
mod uniform {
    use bevy::{prelude::*, render::render_resource::ShaderType};

    #[derive(Clone, Copy, Debug, ShaderType, PartialEq)]
    pub(crate) struct Settings {
        /// Tint of the ambient light from above; alpha is the night, 0 to 1.
        pub(crate) sky: Vec4,
        /// Tint of the ambient light from below; alpha is the wind strength.
        pub(crate) ground: Vec4,
        /// Colour of the rim light; alpha is the depth of the cloud shadows.
        pub(crate) rim: Vec4,
        /// Painted grain, share of the cloud shadows; the rest is unused.
        pub(crate) detail: Vec4,
    }
}

/// Time of day and weather as the surfaces see them. Whoever moves the sun sets it.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mood {
    pub(crate) night: f32,
    pub(crate) sunset: f32,
    /// How bright the weather is, from about 0.5 in a storm to 1.
    pub(crate) bright: f32,
    pub(crate) wind: f32,
}

impl Default for Mood {
    fn default() -> Self {
        Self {
            night: 0.0,
            sunset: 0.0,
            bright: 1.0,
            wind: 0.4,
        }
    }
}

impl Mood {
    fn settings(self, detail: Vec4) -> Settings {
        let day_sky = Vec3::new(0.92, 1.12, 1.42);
        let day_ground = Vec3::new(1.02, 0.80, 0.62);
        let dusk_sky = Vec3::new(1.05, 0.92, 1.38);
        let dusk_ground = Vec3::new(1.10, 0.66, 0.52);
        let night_sky = Vec3::new(0.86, 1.08, 1.46);
        let night_ground = Vec3::new(0.66, 0.62, 0.86);
        let sky = day_sky
            .lerp(dusk_sky, self.sunset)
            .lerp(night_sky, self.night);
        let ground = day_ground
            .lerp(dusk_ground, self.sunset)
            .lerp(night_ground, self.night);
        let rim = Vec3::new(1.0, 0.95, 0.82)
            .lerp(Vec3::new(1.25, 0.78, 0.50), self.sunset)
            .lerp(Vec3::new(0.34, 0.50, 0.82), self.night)
            * 0.25
            * (0.4 + self.bright * 0.6);
        // Clouds only throw visible shadows while the sun is out.
        let clouds = (1.0 - self.night) * ((self.bright - 0.55) / 0.35).clamp(0.0, 1.0) * 0.80;
        Settings {
            sky: sky.extend(self.night),
            ground: ground.extend(0.45 + self.wind * 1.6),
            rim: rim.extend(clouds),
            detail,
        }
    }
}

/// `still` paints a grain that sticks to the world, `moving` leaves it out because it
/// would swim across people, boats and animals.
#[derive(Resource, Clone)]
pub(crate) struct Surfaces {
    pub(crate) still: Handle<Matte>,
    pub(crate) moving: Handle<Matte>,
    /// Shows its colours unshaded, for signs that glow as a whole.
    pub(crate) lit: Handle<Matte>,
}

const STILL: Vec4 = Vec4::new(1.0, 1.0, 0.0, 0.0);
const MOVING: Vec4 = Vec4::new(0.0, 1.0, 0.0, 0.0);

fn coat(base: StandardMaterial, detail: Vec4) -> Matte {
    Matte {
        base,
        extension: Surface {
            settings: Mood::default().settings(detail),
        },
    }
}

pub(crate) fn prepare(materials: &mut Assets<Matte>) -> Surfaces {
    let base = StandardMaterial {
        perceptual_roughness: 0.88,
        reflectance: 0.32,
        ..default()
    };
    Surfaces {
        still: materials.add(coat(base.clone(), STILL)),
        moving: materials.add(coat(base.clone(), MOVING)),
        lit: materials.add(coat(
            StandardMaterial {
                unlit: true,
                ..base
            },
            MOVING,
        )),
    }
}

/// Hands the time of day to every painted material, only when it changed visibly.
pub(crate) fn shade(
    mood: Res<Mood>,
    mut last: Local<Option<Mood>>,
    mut materials: ResMut<Assets<Matte>>,
    mut fresh: EventReader<AssetEvent<Matte>>,
) {
    let added = fresh
        .read()
        .any(|event| matches!(event, AssetEvent::Added { .. }));
    let near = |a: f32, b: f32| (a - b).abs() < 0.004;
    if !added
        && last.is_some_and(|last| {
            near(last.night, mood.night)
                && near(last.sunset, mood.sunset)
                && near(last.bright, mood.bright)
                && near(last.wind, mood.wind)
        })
    {
        return;
    }
    *last = Some(*mood);
    for (_, material) in materials.iter_mut() {
        let detail = material.extension.settings.detail;
        material.extension.settings = mood.settings(detail);
    }
}

/// Gives models loaded from files the same painted surface as everything else.
#[allow(clippy::type_complexity)]
pub(crate) fn adopt(
    mut commands: Commands,
    loaded: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>),
        (With<GltfMaterialName>, Without<MeshMaterial3d<Matte>>),
    >,
    standard: Res<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<Matte>>,
    mut known: Local<std::collections::HashMap<AssetId<StandardMaterial>, Handle<Matte>>>,
) {
    for (entity, material) in &loaded {
        let Some(base) = standard.get(&material.0) else {
            continue;
        };
        let handle = known
            .entry(material.0.id())
            .or_insert_with(|| materials.add(coat(base.clone(), MOVING)))
            .clone();
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(handle));
    }
}

pub(crate) fn plugin() -> MaterialPlugin<Matte> {
    MaterialPlugin::<Matte>::default()
}
