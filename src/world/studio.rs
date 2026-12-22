//! The photo studio: renders the game's own models without a window. It exists only in
//! test builds, for close inspection and for the pictures in `assets/ui`:
//! `NILILANE_STUDIO=/tmp/x NILILANE_STUDIO_SET=nili cargo test studio -- --ignored`
//! writes one PAM file with transparency per picture.

use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use bevy::{
    pbr::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
    render::{
        RenderPlugin,
        camera::{RenderTarget, ScalingMode},
        mesh::VertexAttributeValues,
        render_asset::RenderAssetUsages,
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::ExitCondition,
    winit::WinitPlugin,
};

use super::{
    surface::{self, Mood},
    water::{Settings, Water},
};

pub(super) struct Shot {
    pub name: String,
    pub parts: Vec<(Mesh, Transform)>,
    /// Water surfaces, drawn with the game's own sea.
    pub sea: Vec<(Mesh, Transform)>,
    /// Far islands that show their colours unshaded.
    pub far: Vec<(Mesh, Transform)>,
    pub sky: Color,
    /// Turn and height of the camera in radians.
    pub view: (f32, f32),
    pub size: (u32, u32),
    /// Air around the subject; 1.0 fills the picture.
    pub zoom: f32,
    pub mood: Mood,
    /// Height and centre of the visible part, instead of fitting everything.
    pub frame: Option<(f32, Vec3)>,
}

impl Shot {
    pub(super) fn new(name: impl Into<String>, parts: Vec<(Mesh, Transform)>) -> Self {
        Self {
            name: name.into(),
            parts,
            sea: Vec::new(),
            far: Vec::new(),
            sky: Color::NONE,
            view: (0.55, 0.42),
            size: (384, 384),
            zoom: 1.08,
            mood: Mood {
                wind: 0.0,
                bright: 1.0,
                ..default()
            },
            frame: None,
        }
    }

    pub(super) fn from(mut self, yaw: f32, pitch: f32) -> Self {
        self.view = (yaw, pitch);
        self
    }

    pub(super) fn sized(mut self, wide: u32, high: u32) -> Self {
        self.size = (wide, high);
        self
    }
}

#[derive(Component)]
struct Prop;

/// Photographs every subject and writes it to `dir`.
pub(super) fn develop(dir: PathBuf, shots: Vec<Shot>) {
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                close_when_requested: false,
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<bevy::audio::AudioPlugin>()
            .disable::<bevy::log::LogPlugin>(),
        super::water::plugin(),
        surface::plugin(),
    ));
    crate::embed_assets(&app);
    app.init_resource::<Mood>()
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .add_systems(Update, surface::shade);
    app.finish();
    app.cleanup();
    let world = app.world_mut();
    let coat = world
        .resource_scope(|_, mut mattes: Mut<Assets<surface::Matte>>| surface::prepare(&mut mattes))
        .moving;
    let plain = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            unlit: true,
            ..default()
        });
    let sun = world
        .spawn((
            DirectionalLight {
                color: Color::srgb_u8(255, 238, 208),
                illuminance: 10_500.0,
                shadows_enabled: true,
                shadow_depth_bias: 0.10,
                shadow_normal_bias: 1.0,
                ..default()
            },
            Transform::default(),
        ))
        .id();
    let mut shots = VecDeque::from(shots);
    while let Some(shot) = shots.pop_front() {
        let world = app.world_mut();
        world.insert_resource(shot.mood);
        let night = shot.mood.night;
        let day = Vec3::new(1.0, 0.94, 0.80);
        let light = day.lerp(Vec3::new(0.62, 0.74, 1.0), night);
        world.insert_resource(AmbientLight {
            color: Color::srgb(1.0 - night * 0.32, 1.0 - night * 0.22, 1.0),
            brightness: 420.0 - night * 60.0,
            ..default()
        });
        if let Some(mut lamp) = world.get_mut::<DirectionalLight>(sun) {
            lamp.color = Color::srgb(light.x, light.y, light.z);
            lamp.illuminance = 10_500.0 - night * 7_600.0;
        }
        let (wide, high) = shot.size;
        let mut film = Image::new_fill(
            Extent3d {
                width: wide,
                height: high,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0, 0, 0, 0],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        film.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING
            | TextureUsages::COPY_DST
            | TextureUsages::COPY_SRC
            | TextureUsages::RENDER_ATTACHMENT;
        let film = world.resource_mut::<Assets<Image>>().add(film);
        let (yaw, pitch) = shot.view;
        let turn = Quat::from_euler(EulerRot::YXZ, yaw, -pitch, 0.0);
        let (mut low, mut most) = (Vec3::MAX, Vec3::MIN);
        for (mesh, place) in &shot.parts {
            let Some(VertexAttributeValues::Float32x3(points)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                continue;
            };
            for point in points {
                let p = turn.inverse() * place.transform_point(Vec3::from_array(*point));
                low = low.min(p);
                most = most.max(p);
            }
        }
        let aspect = wide as f32 / high as f32;
        let span = most - low;
        let (height, center) = match shot.frame {
            Some((height, center)) => (height, turn.inverse() * center),
            None => (span.y.max(span.x / aspect) * shot.zoom, (most + low) * 0.5),
        };
        let depth = span.z.max(1.0);
        let eye = turn * Vec3::new(center.x, center.y, most.z + 4.0);
        let light = Quat::from_euler(EulerRot::YXZ, yaw - 0.75, -0.95, 0.0);
        world.entity_mut(sun).insert((
            Transform::from_rotation(light),
            CascadeShadowConfigBuilder {
                num_cascades: 1,
                minimum_distance: 0.1,
                maximum_distance: depth + 9.0,
                ..default()
            }
            .build(),
        ));
        world.spawn((
            Prop,
            Camera3d::default(),
            Camera {
                target: RenderTarget::Image(film.clone().into()),
                clear_color: ClearColorConfig::Custom(shot.sky),
                ..default()
            },
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::FixedVertical {
                    viewport_height: height,
                },
                near: 0.05,
                far: depth + 9.0,
                ..OrthographicProjection::default_3d()
            }),
            bevy::core_pipeline::tonemapping::Tonemapping::AcesFitted,
            Msaa::Sample4,
            Transform::from_translation(eye).with_rotation(turn),
        ));
        for (mesh, place) in shot.parts {
            let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
            world.spawn((Prop, Mesh3d(mesh), MeshMaterial3d(coat.clone()), place));
        }
        for (mesh, place) in shot.far {
            let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
            world.spawn((Prop, Mesh3d(mesh), MeshMaterial3d(plain.clone()), place));
        }
        for (mesh, place) in shot.sea {
            let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
            let clear = crate::model::Weather::Clear;
            let settings = Settings::calm(Vec3::ONE, 0.03);
            let water = world.resource_mut::<Assets<Water>>().add(Water {
                settings: settings.weather((clear, clear, 1.0), night),
            });
            world.spawn((
                Prop,
                Mesh3d(mesh),
                MeshMaterial3d(water),
                place,
                bevy::pbr::NotShadowCaster,
            ));
        }
        for _ in 0..3 {
            app.update();
        }
        let done = Arc::new(Mutex::new(false));
        let flag = done.clone();
        let path = dir.join(format!("{}.pam", shot.name));
        app.world_mut().spawn(Screenshot::image(film)).observe(
            move |picture: Trigger<ScreenshotCaptured>| {
                let image = &picture.event().0;
                let mut file = format!(
                    "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
                    image.width(),
                    image.height()
                )
                .into_bytes();
                file.extend(image.data.as_ref().unwrap());
                std::fs::write(&path, file).unwrap();
                *flag.lock().unwrap() = true;
            },
        );
        for _ in 0..200 {
            app.update();
            if *done.lock().unwrap() {
                break;
            }
        }
        assert!(*done.lock().unwrap(), "{} was not developed", shot.name);
        let world = app.world_mut();
        let props: Vec<Entity> = world
            .query_filtered::<Entity, With<Prop>>()
            .iter(world)
            .collect();
        for prop in props {
            world.despawn(prop);
        }
    }
}

#[test]
#[ignore]
fn studio() {
    let Some(dir) = std::env::var_os("NILILANE_STUDIO") else {
        return;
    };
    let set = std::env::var("NILILANE_STUDIO_SET").unwrap_or_default();
    let mut shots = Vec::new();
    for name in set.split(',') {
        shots.extend(super::gallery::shots(name));
    }
    develop(dir.into(), shots);
}
