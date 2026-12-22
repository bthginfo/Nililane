use bevy::{
    pbr::NotShadowCaster,
    prelude::*,
    render::mesh::{
        VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
};

use crate::{
    campaign::{CHAPTERS, Region},
    game::{Game, View},
    layout::Layout,
    model::{Age, Miss, Origin, Phase, Service, Verdict, Visit},
    save::Campaign,
};

use super::{
    buildings::{CREAM, GOLD, OAK},
    clay::Clay,
    mesh::{Batch, Finish, Tint, shift, v},
    motion::{self, Motion, Path},
    surface::Matte,
};

const STYLES: usize = 24;
const RESIDENTS: usize = 72;
const BONES: usize = 9;
const HIP: f32 = 0.405;
const THIGH: f32 = 0.207;
const SHIN: f32 = 0.182;
const ANKLE: f32 = 0.046;

#[derive(Component)]
pub struct Joint;

#[derive(Component)]
pub struct Resident(usize);

pub const REACTION_TIME: f32 = 3.8;

pub struct Reaction {
    pub guest: usize,
    pub head: Vec3,
    pub verdict: Verdict,
    pub seconds: f32,
}

#[derive(Resource, Default)]
pub struct Reactions(pub Vec<Reaction>);

struct Outfit {
    mesh: Handle<Mesh>,
    bind: Handle<SkinnedMeshInverseBindposes>,
    rest: [Vec3; BONES],
    age: Age,
}

#[derive(Resource)]
pub struct Cast {
    /// The figures of each region; empty until somebody travels there.
    clothes: [Vec<Outfit>; Region::ALL.len()],
}

impl Cast {
    fn look(&self, region: Region, style: usize) -> &Outfit {
        let here = &self.clothes[region as usize];
        // Greece is always there, so nobody is ever missing.
        &(if here.is_empty() {
            &self.clothes[Region::Greece as usize]
        } else {
            here
        })[style]
    }

    fn sew(
        &mut self,
        region: Region,
        meshes: &mut Assets<Mesh>,
        binds: &mut Assets<SkinnedMeshInverseBindposes>,
    ) {
        if !self.clothes[region as usize].is_empty() {
            return;
        }
        // Sculpting is slow work, so a few hands share it.
        const HANDS: usize = 4;
        let sculpted: Vec<_> = std::thread::scope(|scope| {
            let hands: Vec<_> = (0..HANDS)
                .map(|hand| {
                    scope.spawn(move || {
                        let share = STYLES / HANDS;
                        (hand * share..(hand + 1) * share)
                            .map(|index| outfit(index, region))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            hands
                .into_iter()
                .flat_map(|hand| hand.join().unwrap())
                .collect()
        });
        self.clothes[region as usize] = sculpted
            .into_iter()
            .enumerate()
            .map(|(index, (mesh, rest))| Outfit {
                mesh: meshes.add(mesh),
                bind: binds.add(SkinnedMeshInverseBindposes::from(
                    rest.iter()
                        .map(|p| Mat4::from_translation(-*p))
                        .collect::<Vec<_>>(),
                )),
                rest,
                age: Age::ALL[index / 8],
            })
            .collect();
    }
}

/// Sculpts the people of the region that is about to be shown.
pub fn invite(
    game: Res<Game>,
    save: Res<Campaign>,
    adventure: Res<crate::adventure::Adventure>,
    mut cast: ResMut<Cast>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    let town = Region::of(game.visible_town(&save).chapter);
    let island = adventure.terrain.as_ref().map(|t| t.level.region);
    for region in [Some(town), island].into_iter().flatten() {
        if cast.clothes[region as usize].is_empty() {
            cast.sew(region, &mut meshes, &mut binds);
        }
    }
}

/// The little crown that floats over the guest of honour.
#[derive(Component)]
pub struct Crown;

pub fn stage(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    bind_poses: &mut Assets<SkinnedMeshInverseBindposes>,
    materials: &mut Assets<StandardMaterial>,
    matte: &Handle<Matte>,
) {
    let mut cast = Cast { clothes: default() };
    cast.sew(Region::Greece, meshes, bind_poses);
    commands.spawn((
        Crown,
        Mesh3d(meshes.add(crown())),
        MeshMaterial3d(matte.clone()),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
    ));
    let shadow = meshes.add(Ellipse::new(0.21, 0.15));
    let shade = materials.add(StandardMaterial {
        base_color: Color::srgba(0.19, 0.12, 0.09, 0.30),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for i in 0..RESIDENTS {
        let look = cast.look(Region::Greece, i % STYLES);
        let actor = commands
            .spawn((
                Resident(i),
                Mesh3d(look.mesh.clone()),
                MeshMaterial3d(matte.clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id();
        let joints = look
            .rest
            .iter()
            .map(|&at| {
                commands
                    .spawn((Joint, ChildOf(actor), Transform::from_translation(at)))
                    .id()
            })
            .collect();
        commands.entity(actor).insert(SkinnedMesh {
            inverse_bindposes: look.bind.clone(),
            joints,
        });
        commands.spawn((
            ChildOf(actor),
            Mesh3d(shadow.clone()),
            MeshMaterial3d(shade.clone()),
            Transform::from_xyz(0.0, -0.016, 0.014)
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            NotShadowCaster,
        ));
    }
    commands.insert_resource(cast);
}

#[derive(Component)]
pub(crate) struct WorkerJoint;

pub(super) fn worker_rig(parent: &mut EntityCommands, cast: &Cast, index: usize, region: Region) {
    let look = cast.look(region, 8 + index % 8);
    let mut joints = Vec::with_capacity(BONES);
    parent.with_children(|root| {
        joints.extend(look.rest.iter().map(|&at| {
            root.spawn((WorkerJoint, Transform::from_translation(at)))
                .id()
        }));
    });
    parent.insert((
        Mesh3d(look.mesh.clone()),
        SkinnedMesh {
            inverse_bindposes: look.bind.clone(),
            joints,
        },
        NotShadowCaster,
    ));
}

pub(super) fn worker_pose(
    cast: &Cast,
    index: usize,
    region: Region,
    stride: f32,
    moving: f32,
    seconds: f32,
    busy: bool,
) -> [Transform; BONES] {
    let look = cast.look(region, 8 + index % 8);
    let mut joints = pose(look, stride, moving, seconds.sin(), None);
    if busy {
        let swing = (seconds * 4.6).sin() * 0.42;
        joints[5].rotation *= Quat::from_rotation_x(-0.88 + swing);
        joints[1].rotation *= Quat::from_rotation_x(-0.56 - swing * 0.35);
        joints[0].rotation *= Quat::from_rotation_x(0.14 + swing * 0.09);
    }
    joints
}

#[derive(Clone, Copy)]
pub(super) enum StationGesture {
    Lift,
    Pour,
    Saw,
    Tend,
    Wheel,
    Bow,
    Write,
    Weave,
    Seated(f32),
}

pub(super) fn station_pose(
    cast: &Cast,
    index: usize,
    region: Region,
    gesture: StationGesture,
    seconds: f32,
) -> [Transform; BONES] {
    let look = cast.look(region, 8 + index % 8);
    let mut body = pose(look, 0.0, 0.0, (seconds * 1.4).sin(), None);
    let (lean, left, right, reach) = match gesture {
        StationGesture::Saw => {
            let beat = (seconds * 7.1).sin();
            (
                0.16 + beat * 0.06,
                -1.17 - beat * 0.18,
                -0.94 - beat * 0.37,
                0.22,
            )
        }
        StationGesture::Pour => {
            let beat = (seconds * 2.7).sin();
            (
                0.09 + beat * 0.08,
                -0.59 - beat * 0.24,
                -1.19 - beat * 0.41,
                0.10,
            )
        }
        StationGesture::Wheel => {
            let beat = (seconds * 3.9).sin();
            (
                0.28 + beat * 0.04,
                -0.98 - beat * 0.09,
                -1.01 + beat * 0.13,
                0.09,
            )
        }
        StationGesture::Tend => {
            let beat = (seconds * 5.3).sin();
            (
                0.12 + beat * 0.08,
                -0.53 - beat * 0.17,
                -0.96 - beat * 0.51,
                0.16,
            )
        }
        StationGesture::Bow => {
            let beat = (seconds * 1.7).sin().max(0.0);
            (beat * 0.33, -0.86 - beat * 0.26, -0.86 - beat * 0.26, 0.11)
        }
        StationGesture::Write => {
            let beat = (seconds * 4.9).sin();
            (0.26, -0.84, -1.14 + beat * 0.11, 0.065)
        }
        StationGesture::Weave => {
            let beat = (seconds * 3.7).sin();
            (0.13, -1.26 + beat * 0.32, -1.26 - beat * 0.32, 0.23)
        }
        StationGesture::Lift => {
            let beat = (seconds * 2.2).sin();
            (
                0.09 + beat * 0.055,
                -0.76 - beat * 0.22,
                -0.91 - beat * 0.26,
                0.12,
            )
        }
        StationGesture::Seated(seat) => {
            let meal = ((seconds * 1.9).sin() * 0.5 + 0.5).powi(4);
            body[0].translation.y += seat + 0.019 - HIP;
            for arm in [1, 5] {
                let hip = v(look.rest[arm + 1].x, seat + 0.014, 0.004);
                let knee = hip + v(0.0, -0.012, THIGH * 0.99);
                let foot = v(hip.x, ANKLE, knee.z + 0.039);
                body[arm + 1] = Transform::from_translation(hip).with_rotation(
                    Quat::from_rotation_arc(Vec3::NEG_Y, (knee - hip).normalize()),
                );
                body[arm + 2] = Transform::from_translation(knee).with_rotation(
                    Quat::from_rotation_arc(Vec3::NEG_Y, (foot - knee).normalize()),
                );
                body[arm + 3] = Transform::from_translation(foot);
            }
            (0.16 - 0.085 * meal, -0.74, -0.82 - 0.88 * meal, 0.075)
        }
    };
    body[0].rotation = Quat::from_rotation_x(lean);
    for (id, pitch, side) in [(1, left, 1.0), (5, right, -1.0)] {
        body[id].translation =
            body[0].rotation * (look.rest[id] - look.rest[0]) + body[0].translation;
        body[id].rotation =
            body[0].rotation * Quat::from_rotation_z(reach * side) * Quat::from_rotation_x(pitch);
    }
    body
}

fn outfit(index: usize, region: Region) -> (Mesh, [Vec3; BONES]) {
    let style = index % 8;
    let age = Age::ALL[index / 8];
    let roman = region == Region::Rome;
    let japan = region == Region::Japan;
    let nordic = region == Region::Nordic;
    let oasis = region == Region::Oasis;
    let cloth = if oasis {
        [
            [55, 116, 125],
            [183, 113, 64],
            [139, 75, 106],
            [188, 146, 100],
            [81, 105, 133],
            [95, 127, 95],
            [186, 95, 73],
            [104, 80, 133],
        ][style]
    } else if nordic {
        [
            [132, 77, 63],
            [67, 110, 139],
            [137, 131, 87],
            [76, 103, 95],
            [154, 103, 68],
            [163, 123, 112],
            [96, 95, 132],
            [151, 82, 74],
        ][style]
    } else if japan {
        [
            [66, 93, 146],
            [166, 79, 86],
            [212, 169, 96],
            [79, 131, 114],
            [157, 106, 152],
            [93, 105, 141],
            [174, 114, 75],
            [98, 142, 94],
        ][style]
    } else if roman {
        [
            [198, 162, 124],
            [167, 57, 65],
            [67, 112, 110],
            [116, 137, 88],
            [139, 88, 125],
            [62, 100, 138],
            [191, 133, 65],
            [141, 80, 54],
        ][style]
    } else {
        [
            [47, 122, 137],
            [191, 104, 86],
            [192, 143, 74],
            [78, 107, 151],
            [151, 96, 144],
            [100, 129, 71],
            [214, 147, 78],
            [56, 119, 110],
        ][style]
    };
    let skin = [
        [233, 179, 137],
        [183, 119, 84],
        [240, 197, 155],
        [158, 106, 79],
        [204, 145, 102],
        [122, 83, 65],
    ][(index * 7 + index / 3) % 6];
    let hair = if age == Age::Senior {
        [[186, 175, 158], [157, 151, 141], [211, 202, 178]][style % 3]
    } else if japan || oasis {
        [[48, 40, 37], [66, 49, 42], [42, 37, 35], [78, 56, 43]][style % 4]
    } else {
        [
            [73, 48, 36],
            [123, 75, 46],
            [46, 35, 29],
            [83, 54, 41],
            [168, 109, 61],
            [164, 151, 132],
        ][(index * 3 + index / 2) % 6]
    };
    let width = 0.148 + (index % 5) as f32 * 0.013 - 0.020 * f32::from(age == Age::Child);
    let delicate = matches!(style, 1 | 4 | 7);
    let hem = if oasis {
        0.185
    } else if delicate {
        0.162
    } else {
        0.259
    } + (index % 3) as f32 * 0.012;
    let belt = if oasis {
        [
            [227, 196, 147],
            [182, 108, 66],
            [212, 175, 99],
            [121, 62, 83],
        ][style % 4]
    } else if japan {
        [
            [195, 147, 79],
            [88, 119, 123],
            [205, 186, 150],
            [146, 78, 90],
        ][style % 4]
    } else if roman {
        [157, 62, 48]
    } else {
        shift(cloth, -29)
    };
    let mantle = if roman && matches!(style, 1 | 3 | 5 | 7) {
        [236, 216, 182]
    } else {
        shift(cloth, 36)
    };
    let mut b = Batch::default();
    let mut end = [0; BONES];
    let mut joint = [Vec3::ZERO; BONES];
    joint[0] = v(0.0, HIP, 0.0);
    let hemline = |up: f32, _: f32| {
        if up < 0.10 { mantle } else { cloth }
    };
    let folds = if nordic || japan { 0.005 } else { 0.011 };
    drape(
        &mut b,
        &[
            (hem, width * 1.18, 0.142),
            (0.44, width * 0.93, 0.118),
            (0.555, width * 1.06, 0.124),
            (0.628, width * 0.92, 0.106),
            (0.672, width * 0.46, 0.068),
        ],
        folds,
        hemline,
    );
    let sash = |b: &mut Batch, y: f32, thick: f32, tint: Tint| {
        b.cord(&around(y, width * 0.95, 0.121), thick, tint);
    };
    if japan {
        for (y, tone) in [(0.438, -8), (0.462, 6), (0.486, -8)] {
            sash(&mut b, y, 0.0165, shift(belt, tone));
        }
        // The bow of the obi rests on the back.
        clay(&mut b, Finish::Matte, 0.020, |c| {
            c.limb(
                v(0.0, 0.47, -0.14),
                v(-0.074, 0.485, -0.150),
                (0.018, 0.036),
                0.02,
                belt,
            )
            .limb(
                v(0.0, 0.47, -0.14),
                v(0.074, 0.485, -0.150),
                (0.018, 0.036),
                0.02,
                belt,
            )
            .egg(
                v(0.0, 0.468, -0.150),
                v(0.022, 0.026, 0.022),
                0.01,
                shift(belt, 24),
            );
        });
        // Kosode lapels cross above the obi.
        for (side, tint, lift) in [(-1.0_f32, CREAM, 0.0), (1.0, mantle, 0.006)] {
            b.cord(
                &[
                    v(-side * 0.052, 0.690, 0.030),
                    v(-side * 0.046, 0.655, 0.078 + lift),
                    v(0.0, 0.590, 0.122 + lift),
                    v(side * 0.046, 0.505, 0.128 + lift),
                ],
                0.0155,
                tint,
            );
        }
        if !matches!(style, 0 | 3 | 5) {
            for (x, y) in [(-0.068, 0.30), (0.066, 0.25), (0.093, 0.36), (-0.02, 0.24)] {
                if y < hem + 0.02 {
                    continue;
                }
                b.gem(
                    v(x, y, 0.137),
                    0.021,
                    0.021,
                    0.008,
                    x * 18.0,
                    shift(mantle, 20),
                );
            }
        }
    } else {
        sash(&mut b, 0.462, 0.0155, belt);
        b.with(Finish::Gloss, |b| {
            b.gem(v(0.0, 0.462, 0.133), 0.024, 0.024, 0.013, 0.18, GOLD);
        });
    }
    if nordic {
        let wool = shift(cloth, -22);
        // A fur collar over the shoulders.
        clay(&mut b, Finish::Matte, 0.024, |c| {
            for i in 0..9 {
                let a = i as f32 / 9.0 * std::f32::consts::TAU;
                c.egg(
                    v(a.sin() * width * 0.72, 0.640, a.cos() * 0.080),
                    v(0.044, 0.030, 0.040),
                    0.016,
                    [226, 208, 178],
                );
            }
        });
        if matches!(style, 0 | 2 | 3 | 7) {
            clay(&mut b, Finish::Matte, 0.026, |c| {
                c.limb(
                    v(-0.06, 0.60, -0.112),
                    v(-0.09, 0.25, -0.158),
                    (0.048, 0.054),
                    0.06,
                    wool,
                )
                .limb(
                    v(0.06, 0.60, -0.112),
                    v(0.09, 0.25, -0.158),
                    (0.048, 0.054),
                    0.06,
                    wool,
                )
                .limb(
                    v(0.0, 0.60, -0.120),
                    v(0.0, 0.25, -0.170),
                    (0.050, 0.056),
                    0.06,
                    wool,
                );
            });
        }
        b.with(Finish::Gloss, |b| {
            for side in [-1.0, 1.0] {
                b.gem(
                    v(side * width * 0.46, 0.596, 0.126),
                    0.022,
                    0.026,
                    0.012,
                    side,
                    GOLD,
                );
            }
        });
    } else if roman || (!japan && matches!(style, 0 | 1 | 4 | 7)) {
        // A stole from the left shoulder around the right hip.
        let line: Vec<(Vec3, Vec3)> = (0..=28)
            .map(|i| {
                let a = i as f32 / 28.0 * std::f32::consts::TAU;
                let high = 0.5 - 0.5 * a.cos();
                let y = 0.640 - high * 0.215;
                let slim = 1.0 - ((y - 0.52) / 0.13).max(0.0) * 0.22;
                let out = v(-a.cos(), 0.0, a.sin());
                (
                    v(
                        -a.cos() * (width * 1.07 * slim + 0.012),
                        y,
                        a.sin() * (0.127 * slim + 0.014),
                    ),
                    out,
                )
            })
            .collect();
        for (lower, tone) in [(0.0, 0), (0.028, -14)] {
            let fold: Vec<Vec3> = line
                .iter()
                .map(|(p, out)| *p - Vec3::Y * lower + *out * lower * 0.12)
                .collect();
            b.cord(&fold, 0.021, shift(mantle, tone));
        }
        b.with(Finish::Gloss, |b| {
            b.gem(
                v(-width * 0.80, 0.646, 0.070),
                0.023,
                0.023,
                0.015,
                0.2,
                GOLD,
            );
        });
    }
    head(&mut b, index, region, skin, hair, cloth);
    if (japan && matches!(style, 2 | 6))
        || (!japan && (age == Age::Child || matches!(style, 0 | 2 | 6)))
    {
        // A little bag for the road.
        let leather = if style == 2 { CREAM } else { shift(OAK, 34) };
        b.cord(
            &[
                v(width * 0.62, 0.652, 0.070),
                v(width * 0.24, 0.575, 0.137),
                v(-width * 0.50, 0.452, 0.142),
                v(-width * 0.96, 0.405, 0.100),
            ],
            0.0095,
            OAK,
        );
        clay(&mut b, Finish::Matte, 0.022, |c| {
            c.egg(
                v(-width * 1.02, 0.360, 0.118),
                v(0.058, 0.058, 0.036),
                0.02,
                leather,
            )
            .egg(
                v(-width * 1.02, 0.384, 0.130),
                v(0.056, 0.034, 0.034),
                0.01,
                shift(leather, -26),
            );
        });
        b.gem(
            v(-width * 1.02, 0.366, 0.164),
            0.013,
            0.013,
            0.008,
            0.1,
            GOLD,
        );
    }
    end[0] = b.vertices();

    for (side_index, side) in [-1.0, 1.0].into_iter().enumerate() {
        let base = 1 + side_index * 4;
        let shoulder = v(side * width * 1.06, 0.590, 0.013);
        let elbow = shoulder + v(side * 0.022, -0.130, 0.012);
        let wrist = shoulder + v(side * 0.022, -0.226, 0.048);
        let hand = shoulder + v(side * 0.020, -0.262, 0.062);
        let long = nordic || japan;
        clay(&mut b, Finish::Skin, 0.021, |c| {
            c.limb(elbow, wrist, (0.036, 0.029), 0.02, skin)
                .egg(hand, v(0.034, 0.042, 0.036), 0.022, skin)
                .limb(
                    hand + v(-side * 0.014, 0.010, 0.012),
                    hand + v(-side * 0.022, -0.010, 0.038),
                    (0.015, 0.012),
                    0.010,
                    skin,
                );
            if !long {
                c.limb(shoulder - Vec3::Y * 0.02, elbow, (0.044, 0.037), 0.02, skin);
            }
        });
        let sleeve = if side < 0.0 && roman { mantle } else { cloth };
        clay(&mut b, Finish::Matte, 0.024, |c| {
            c.egg(
                shoulder - v(side * 0.012, 0.014, 0.0),
                v(0.064, 0.064, 0.066),
                0.03,
                sleeve,
            );
            if nordic {
                c.limb(
                    shoulder,
                    wrist + v(0.0, 0.034, -0.012),
                    (0.058, 0.046),
                    0.03,
                    sleeve,
                );
            } else if japan {
                // Wide sleeves hang down at the wrist.
                c.limb(
                    shoulder,
                    elbow + v(0.0, -0.034, 0.012),
                    (0.058, 0.062),
                    0.03,
                    sleeve,
                )
                .limb(
                    elbow + v(0.0, -0.030, -0.012),
                    elbow + v(side * 0.004, -0.086, -0.022),
                    (0.050, 0.044),
                    0.03,
                    shift(sleeve, 10),
                );
            } else {
                c.limb(
                    shoulder,
                    shoulder.lerp(elbow, 0.66),
                    (0.060, 0.056),
                    0.03,
                    sleeve,
                )
                .blush(
                    shoulder.lerp(elbow, 1.18),
                    v(0.09, 0.030, 0.09),
                    0.9,
                    mantle,
                );
            }
        });
        if nordic {
            b.gem(
                wrist + v(0.0, 0.026, -0.006),
                0.050,
                0.020,
                0.048,
                0.0,
                mantle,
            );
        }
        if delicate {
            b.with(Finish::Gloss, |b| {
                b.gem(
                    wrist + v(0.0, 0.004, -0.002),
                    0.035,
                    0.012,
                    0.035,
                    0.30,
                    GOLD,
                );
            });
        }
        joint[base] = shoulder;
        end[base] = b.vertices();

        let x = side * width * 0.51;
        let hip = v(x, HIP, 0.0);
        let knee = hip - Vec3::Y * THIGH;
        let shin = knee - Vec3::Y * SHIN;
        let hose = if nordic { shift(cloth, -46) } else { skin };
        let coat = if nordic { Finish::Matte } else { Finish::Skin };
        clay(&mut b, coat, 0.026, |c| {
            c.limb(hip - Vec3::Y * 0.02, knee, (0.062, 0.049), 0.02, hose);
        });
        joint[base + 1] = hip;
        end[base + 1] = b.vertices();

        clay(&mut b, coat, 0.024, |c| {
            c.limb(knee, shin + Vec3::Y * 0.012, (0.049, 0.036), 0.02, hose)
                .egg(
                    knee - v(0.0, 0.066, 0.010),
                    v(0.043, 0.060, 0.043),
                    0.03,
                    hose,
                );
        });
        joint[base + 2] = knee;
        end[base + 2] = b.vertices();

        if nordic {
            // Soft leather boots with a woollen rim.
            clay(&mut b, Finish::Matte, 0.024, |c| {
                c.egg(
                    shin + v(0.0, -0.010, 0.036),
                    v(0.050, 0.034, 0.086),
                    0.03,
                    OAK,
                )
                .limb(shin, shin + Vec3::Y * 0.052, (0.046, 0.050), 0.03, OAK);
            });
            b.gem(
                shin + v(0.0, 0.064, 0.0),
                0.056,
                0.020,
                0.056,
                0.0,
                [226, 208, 178],
            );
        } else {
            clay(&mut b, Finish::Skin, 0.022, |c| {
                c.egg(
                    shin + v(0.0, -0.004, 0.034),
                    v(0.040, 0.029, 0.072),
                    0.03,
                    skin,
                )
                .egg(shin + Vec3::Y * 0.010, v(0.036, 0.034, 0.036), 0.03, skin);
            });
            clay(&mut b, Finish::Matte, 0.022, |c| {
                c.egg(
                    shin + v(0.0, -0.032, 0.036),
                    v(0.050, 0.015, 0.088),
                    0.01,
                    OAK,
                );
            });
            for z in [0.030, 0.066] {
                b.cord(
                    &[
                        shin + v(-0.043, -0.020, z),
                        shin + v(-0.026, 0.020, z),
                        shin + v(0.0, 0.031 - z * 0.12, z),
                        shin + v(0.026, 0.020, z),
                        shin + v(0.043, -0.020, z),
                    ],
                    0.0085,
                    shift(OAK, 26),
                );
            }
        }
        joint[base + 3] = shin;
        end[base + 3] = b.vertices();
    }

    let mut indices = vec![[0_u16; 4]; b.vertices()];
    let mut begin = 0;
    for (bone, end) in end.into_iter().enumerate() {
        indices[begin..end].fill([bone as u16, 0, 0, 0]);
        begin = end;
    }
    let weights = vec![[1.0_f32, 0.0, 0.0, 0.0]; indices.len()];
    let mesh = b
        .mesh()
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(indices),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
    (mesh, joint)
}

/// Someone at rest, for the photo studio.
#[cfg(test)]
pub(super) fn figure(index: usize, region: Region) -> Mesh {
    let mut mesh = outfit(index, region).0;
    mesh.remove_attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
    mesh.remove_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
    mesh
}

fn head(b: &mut Batch, index: usize, region: Region, skin: Tint, hair: Tint, cloth: Tint) {
    let age = Age::ALL[index / 8];
    let child = age == Age::Child;
    let w = 0.143 + (index % 4) as f32 * 0.006 + 0.014 * f32::from(child);
    let style = index % 8;
    let warm = |tint: Tint, red: i16| {
        [
            shift(tint, red)[0],
            shift(tint, -12)[1],
            shift(tint, -14)[2],
        ]
    };
    let mut skull = Clay::default();
    skull
        .limb(
            v(0.0, 0.640, 0.0),
            v(0.0, 0.720, 0.0),
            (0.050, 0.050),
            0.03,
            skin,
        )
        .egg(v(0.0, 0.828, 0.0), v(w, 0.134, 0.132), 0.03, skin)
        // Round cheeks and a soft chin.
        .egg(
            v(-w * 0.44, 0.772, 0.052),
            v(0.070, 0.056, 0.064),
            0.05,
            skin,
        )
        .egg(
            v(w * 0.44, 0.772, 0.052),
            v(0.070, 0.056, 0.064),
            0.05,
            skin,
        )
        .egg(v(0.0, 0.734, 0.060), v(0.050, 0.034, 0.046), 0.05, skin)
        .egg(
            v(0.0, 0.792, 0.138),
            v(0.023, 0.021, 0.024),
            0.018,
            shift(skin, 4),
        )
        .blush(
            v(0.0, 0.790, 0.158),
            v(0.030, 0.026, 0.026),
            0.4,
            warm(skin, 14),
        );
    for side in [-1.0, 1.0] {
        skull
            .egg(
                v(side * (w + 0.002), 0.800, -0.006),
                v(0.022, 0.034, 0.026),
                0.012,
                skin,
            )
            .blush(
                v(side * w * 0.60, 0.768, 0.104),
                v(0.046, 0.032, 0.046),
                0.65,
                warm(skin, 20),
            );
    }
    b.with(Finish::Skin, |b| skull.fire(b, 0.0205));

    // The hair is one piece with the face cut out of it.
    let bald = age == Age::Senior && matches!(style, 3 | 5);
    let long = matches!(style, 1 | 4 | 7);
    clay(b, Finish::Matte, 0.0225, |c| {
        c.egg(
            v(0.0, 0.852, -0.022),
            v(w + 0.017, 0.134, 0.138),
            0.02,
            hair,
        )
        .egg(
            v(0.0, 0.790, -0.070),
            v(w + 0.008, 0.100, 0.088),
            0.04,
            hair,
        );
        if long {
            c.egg(
                v(0.0, 0.725, -0.092),
                v(w * 0.82, 0.092, 0.062),
                0.05,
                shift(hair, -6),
            );
        }
        c.egg(
            v(0.0, 0.774, 0.130),
            v(w * 0.96, 0.112, 0.120),
            0.02,
            shift(hair, -16),
        )
        .carve();
        if bald {
            c.egg(v(0.0, 0.960, 0.02), v(w * 0.86, 0.110, 0.130), 0.02, hair)
                .carve();
        } else {
            // A fringe swept to one side.
            let sweep = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
            for (x, y, r) in [
                (-0.62, 0.888, 0.036),
                (-0.18, 0.902, 0.042),
                (0.30, 0.898, 0.040),
                (0.68, 0.880, 0.034),
            ] {
                let at = v(sweep * x * w, y, (1.0 - x * x * 0.62_f32).sqrt() * 0.114);
                c.egg(
                    at,
                    v(0.050, r, 0.030),
                    0.022,
                    shift(hair, (x * 14.0) as i16),
                );
            }
        }
        for side in [-1.0, 1.0] {
            c.limb(
                v(side * (w + 0.002), 0.862, 0.030),
                v(side * (w - 0.002), if long { 0.742 } else { 0.812 }, 0.020),
                (0.028, 0.018),
                0.02,
                shift(hair, 5),
            );
        }
    });
    hairdo(b, style, region, age, w, hair, cloth);

    for side in [-1.0, 1.0] {
        let eye = skull.settle(v(side * w * 0.40, 0.812, 0.140), -0.006);
        let mut ball = Clay::default();
        ball.egg(eye, v(0.0185, 0.0265, 0.0150), 0.004, [48, 32, 36]);
        b.with(Finish::Gloss, |b| ball.fire(b, 0.0088));
        let glint = ball.settle(eye + v(-0.006, 0.010, 0.02), 0.001);
        b.with(Finish::Flame, |b| {
            b.gem(glint, 0.0066, 0.0074, 0.004, 0.0, [255, 252, 246])
        });
        let brow: Vec<Vec3> = [-0.022, 0.0, 0.022]
            .iter()
            .map(|x| {
                let rise = 0.862 - x * x * 9.0 - side * x * 0.10;
                skull.settle(v(side * w * 0.40 + x, rise, 0.140), 0.003)
            })
            .collect();
        b.cord(&brow, 0.0068, shift(hair, -10));
        if long {
            let lash = eye + v(side * 0.015, 0.012, 0.004);
            b.cord(
                &[lash, lash + v(side * 0.013, 0.010, -0.004)],
                0.0040,
                [48, 32, 36],
            );
            b.with(Finish::Gloss, |b| {
                b.gem(
                    v(side * (w + 0.013), 0.755, 0.004),
                    0.013,
                    0.019,
                    0.013,
                    0.2,
                    GOLD,
                );
            });
        }
    }
    let smile: Vec<Vec3> = (0..=6)
        .map(|i| {
            let t = i as f32 / 3.0 - 1.0;
            skull.settle(v(t * 0.031, 0.740 + t * t * 0.021, 0.130), 0.001)
        })
        .collect();
    b.cord(&smile, 0.0056, [124, 58, 50]);
    if matches!(style, 3 | 5) && !child {
        // A full beard leaves room for the smile.
        clay(b, Finish::Matte, 0.0215, |c| {
            c.egg(
                v(0.0, 0.724, 0.074),
                v(w * 0.70, 0.070, 0.074),
                0.02,
                shift(hair, 4),
            );
            for side in [-1.0, 1.0] {
                c.limb(
                    v(side * w * 0.66, 0.740, 0.074),
                    v(side * (w - 0.004), 0.812, 0.030),
                    (0.034, 0.022),
                    0.03,
                    hair,
                );
            }
            c.egg(
                v(0.0, 0.768, 0.150),
                v(0.060, 0.034, 0.052),
                0.012,
                shift(hair, -10),
            )
            .carve();
        });
        for side in [-1.0, 1.0] {
            b.cord(
                &[
                    v(0.0, 0.770, 0.155),
                    v(side * 0.026, 0.768, 0.150),
                    v(side * 0.052, 0.756, 0.134),
                ],
                0.0105,
                shift(hair, 10),
            );
        }
    }
}

fn crown() -> Mesh {
    let mut b = Batch::default();
    b.gem(v(0.0, 0.03, 0.0), 0.100, 0.085, 0.100, 0.0, [206, 62, 82]);
    b.with(Finish::Gloss, |b| {
        for (y, thick) in [(0.0, 0.020), (0.055, 0.013)] {
            b.cord(&band(y, 0.115, 0.115, 0.0), thick, GOLD);
        }
        for i in 0..5 {
            let a = i as f32 / 5.0 * std::f32::consts::TAU;
            let at = |a: f32, y: f32| v(a.sin() * 0.115, y, a.cos() * 0.115);
            let (l, r, tip) = (at(a - 0.42, 0.0), at(a + 0.42, 0.0), at(a, 0.150));
            b.face(&[l, r, tip], GOLD);
            b.face(&[r, l, tip], shift(GOLD, -30));
            b.gem(tip, 0.022, 0.022, 0.022, 0.0, [255, 236, 170]);
            b.gem(at(a, 0.030) * 1.06, 0.017, 0.020, 0.017, 0.0, [222, 82, 96]);
        }
    });
    b.mesh()
}

/// Hats, scarves, buns and curls on top of the plain hair.
fn hairdo(b: &mut Batch, style: usize, region: Region, age: Age, w: f32, hair: Tint, cloth: Tint) {
    let bun = |b: &mut Batch, at: Vec3, size: f32| {
        clay(b, Finish::Matte, 0.0225, |c| {
            c.egg(at, v(size, size * 0.92, size), 0.01, hair);
        });
    };
    match style {
        0 | 2 | 5 if region == Region::Oasis => {
            let scarf = if style == 2 {
                [236, 216, 178]
            } else {
                shift(cloth, 24)
            };
            clay(b, Finish::Matte, 0.0245, |c| {
                c.egg(
                    v(0.0, 0.868, -0.022),
                    v(w + 0.030, 0.136, 0.150),
                    0.02,
                    scarf,
                )
                .egg(
                    v(0.0, 0.760, -0.085),
                    v(w + 0.026, 0.120, 0.082),
                    0.06,
                    scarf,
                )
                .egg(
                    v(0.0, 0.765, 0.150),
                    v(w * 1.02, 0.126, 0.140),
                    0.02,
                    shift(scarf, -20),
                )
                .carve();
            });
            b.cord(
                &band(0.908, w + 0.022, 0.140, -0.020),
                0.0135,
                shift(cloth, -34),
            );
        }
        3 | 6 if region == Region::Oasis => {
            for (i, (y, r)) in [(0.905, 0.020), (0.934, 0.016), (0.962, 0.002)]
                .into_iter()
                .enumerate()
            {
                b.cord(
                    &band(y, w + r, 0.128 + r * 0.7, -0.020),
                    0.026,
                    shift(cloth, [22, 6, 18][i]),
                );
            }
            b.gem(
                v(0.0, 0.968, -0.020),
                w * 0.92,
                0.050,
                0.114,
                0.0,
                shift(cloth, 10),
            );
            b.with(Finish::Gloss, |b| {
                b.gem(v(0.0, 0.938, 0.140), 0.021, 0.027, 0.014, 0.0, GOLD);
            });
        }
        0 | 3 | 7 if region == Region::Nordic => {
            let wool = shift(cloth, -8);
            clay(b, Finish::Matte, 0.0245, |c| {
                c.egg(
                    v(0.0, 0.862, -0.028),
                    v(w + 0.036, 0.152, 0.152),
                    0.02,
                    wool,
                )
                .egg(
                    v(0.0, 0.742, -0.055),
                    v(w + 0.014, 0.090, 0.105),
                    0.06,
                    wool,
                )
                .limb(
                    v(0.0, 0.950, -0.10),
                    v(0.0, 0.925, -0.215),
                    (0.060, 0.018),
                    0.05,
                    wool,
                )
                .egg(
                    v(0.0, 0.795, 0.150),
                    v(w * 1.00, 0.136, 0.150),
                    0.02,
                    shift(wool, 40),
                )
                .carve();
            });
        }
        2 | 4 if region == Region::Nordic => {
            clay(b, Finish::Matte, 0.0235, |c| {
                c.egg(
                    v(0.0, 0.905, -0.016),
                    v(w + 0.022, 0.118, 0.142),
                    0.02,
                    cloth,
                )
                .egg(
                    v(0.0, 1.030, -0.022),
                    v(0.036, 0.036, 0.036),
                    0.01,
                    [240, 226, 200],
                )
                .egg(v(0.0, 0.775, 0.060), v(w * 1.4, 0.118, 0.26), 0.01, cloth)
                .carve();
            });
            b.cord(
                &band(0.902, w + 0.016, 0.136, -0.016),
                0.024,
                shift(cloth, 34),
            );
        }
        2 | 7 if region == Region::Japan => {
            b.lathe(
                v(0.0, 0.900, -0.005),
                &[
                    (0.0, 0.246),
                    (0.012, 0.250),
                    (0.060, 0.170),
                    (0.118, 0.070),
                    (0.142, 0.0),
                ],
                26,
                |t| {
                    if (t * 7.0).fract() < 0.22 {
                        [196, 156, 96]
                    } else {
                        [234, 204, 142]
                    }
                },
            );
            b.lathe(
                v(0.0, 0.900, -0.005),
                &[(0.0, 0.0), (0.0, 0.246)],
                26,
                |_| [150, 112, 70],
            );
            for side in [-1.0, 1.0] {
                b.cord(
                    &[
                        v(side * (w + 0.014), 0.900, 0.030),
                        v(side * (w - 0.010), 0.780, 0.066),
                        v(0.0, 0.698, 0.092),
                    ],
                    0.0070,
                    cloth,
                );
            }
        }
        4 if region == Region::Japan => {
            bun(b, v(0.0, 0.998, -0.050), 0.060);
            b.cord(
                &[v(-0.095, 0.985, -0.050), v(0.115, 1.030, -0.050)],
                0.0085,
                GOLD,
            );
            for i in 0..5 {
                let a = i as f32 / 5.0 * std::f32::consts::TAU;
                let at = v(0.120 + a.cos() * 0.020, 0.952 + a.sin() * 0.020, 0.028);
                b.gem(at, 0.015, 0.015, 0.010, a, [246, 166, 178]);
            }
            b.gem(v(0.120, 0.952, 0.038), 0.010, 0.010, 0.008, 0.0, GOLD);
        }
        1 | 6 => {
            bun(b, v(0.0, 0.930, -0.150), 0.062);
            b.cord(
                &band(0.930, (w + 0.017) * 0.80, 0.111, -0.022),
                0.0115,
                cloth,
            );
        }
        2 if region == Region::Greece => {
            b.lathe(
                v(0.0, 0.900, -0.010),
                &[
                    (0.0, 0.226),
                    (0.012, 0.230),
                    (0.026, 0.160),
                    (0.060, 0.142),
                    (0.096, 0.112),
                    (0.116, 0.0),
                ],
                26,
                |_| [240, 208, 142],
            );
            b.lathe(
                v(0.0, 0.900, -0.010),
                &[(0.0, 0.0), (0.0, 0.226)],
                26,
                |_| [176, 140, 88],
            );
            b.cord(&band(0.930, 0.158, 0.158, -0.010), 0.0125, cloth);
        }
        3 | 5 if age != Age::Child => {}
        _ => {
            // Curls all over the crown.
            clay(b, Finish::Matte, 0.0235, |c| {
                for i in 0..13 {
                    let a = i as f32 * 2.4;
                    let up = 0.30 + 0.68 * (i as f32 / 12.0);
                    let r = (1.0 - up * up).sqrt();
                    c.egg(
                        v(
                            a.cos() * r * (w + 0.010),
                            0.860 + up * 0.122,
                            a.sin() * r * 0.126 - 0.026,
                        ),
                        v(0.043, 0.040, 0.043),
                        0.012,
                        shift(hair, (i % 4) as i16 * 5 - 5),
                    );
                }
            });
        }
    }
    if region == Region::Rome && matches!(style, 0 | 4) {
        // A laurel wreath.
        for i in 0..14 {
            let a = (i as f32 + 0.5) / 14.0 * std::f32::consts::TAU;
            let at = |a: f32, wide: f32| {
                v(
                    a.sin() * (w + wide),
                    0.918,
                    a.cos() * (0.122 + wide) - 0.020,
                )
            };
            let along = if a < std::f32::consts::PI {
                -0.30
            } else {
                0.30
            };
            b.leaf(
                at(a, 0.020),
                at(a + along, 0.036) + Vec3::Y * 0.028,
                v(a.sin(), 0.4, a.cos()),
                0.034,
                [120, 156, 82],
            );
        }
    }
}

fn clay(b: &mut Batch, finish: Finish, cell: f32, form: impl FnOnce(&mut Clay)) {
    let mut lump = Clay::default();
    form(&mut lump);
    b.with(finish, |b| lump.fire(b, cell));
}

/// A closed line around the body.
fn around(y: f32, wide: f32, deep: f32) -> Vec<Vec3> {
    band(y, wide, deep, 0.0)
}

fn band(y: f32, wide: f32, deep: f32, back: f32) -> Vec<Vec3> {
    (0..=20)
        .map(|i| {
            let a = (i % 20) as f32 / 20.0 * std::f32::consts::TAU;
            v(a.cos() * wide, y, a.sin() * deep + back)
        })
        .collect()
}

/// A lighter relative of [`Batch::drape`] for the many people in the street.
fn drape(b: &mut Batch, rings: &[(f32, f32, f32)], folds: f32, colour: impl Fn(f32, f32) -> Tint) {
    b.drape_with((26, 3), Vec3::ZERO, rings, (8.0, folds), colour);
}

fn pose(
    outfit: &Outfit,
    distance: f32,
    movement: f32,
    idle: f32,
    reaction: Option<(Verdict, f32, bool)>,
) -> [Transform; BONES] {
    let mut joints = outfit.rest.map(Transform::from_translation);
    let stride = match outfit.age {
        Age::Child => 0.46,
        Age::Adult => 0.56,
        Age::Senior => 0.49,
    };
    let cycle = distance / stride;
    let beat = cycle * std::f32::consts::TAU;
    let spring = if outfit.age == Age::Child {
        0.029
    } else {
        0.018
    };
    let bob = (spring * (beat * 2.0).cos().abs() - 0.007) * movement;
    joints[0].translation.y += bob + 0.004 * idle;
    let gesture = reaction.map_or(0.0, |(verdict, age, _)| {
        let strength = if verdict == Verdict::Pleased {
            1.0
        } else {
            -1.0
        };
        let progress = (age / 1.28).clamp(0.0, 1.0);
        (progress * std::f32::consts::PI).sin() * strength
    });
    let prayer = reaction.map_or(0.0, |(_, seconds, prays)| {
        let bow = (seconds / 1.76).clamp(0.0, 1.0) * std::f32::consts::PI;
        f32::from(prays) * bow.sin().max(0.0)
    });
    joints[0].rotation = Quat::from_rotation_z(beat.sin() * 0.037 * movement)
        * Quat::from_rotation_x(
            gesture * 0.11 + prayer * 0.46 + 0.10 * f32::from(outfit.age == Age::Senior),
        );
    for (side, offset) in [0.0, 0.5].into_iter().enumerate() {
        let phase = (cycle + offset).rem_euclid(1.0);
        let base = 1 + side * 4;
        let shoulder = outfit.rest[base];
        joints[base].translation =
            joints[0].rotation * (shoulder - outfit.rest[0]) + joints[0].translation;
        let swing = -0.33 * (phase * std::f32::consts::TAU).cos() * movement - 0.06;
        let hand = if prayer > 0.003 {
            -0.98 * prayer
        } else if side == 1 {
            -0.72 * gesture.max(0.0)
        } else {
            0.0
        };
        let shrug = (gesture.min(0.0) * 0.22 + prayer * 0.57) * (1.0 - 2.0 * side as f32);
        joints[base].rotation = Quat::from_rotation_z(shrug) * Quat::from_rotation_x(swing + hand);

        let hip = outfit.rest[base + 1] + v(0.0, bob, 0.0);
        let (z, y, pivot) = if phase < 0.60 {
            ((0.30 - phase) * stride, 0.0, 0.0)
        } else {
            let swing = (phase - 0.60) / 0.40;
            let lift = (swing * std::f32::consts::PI).sin();
            (
                -0.168 + 0.336 * (swing * swing * (3.0 - 2.0 * swing)),
                lift * 0.093,
                0.22 * lift,
            )
        };
        let desired = v(hip.x, ANKLE + y * movement, z * movement);
        let delta = (desired - hip).clamp_length_max(THIGH + SHIN - 0.001);
        let reach = delta.length().max(0.01);
        let axis = delta / reach;
        let along = (THIGH * THIGH - SHIN * SHIN + reach * reach) / (2.0 * reach);
        let knee = hip
            + axis * along
            + v(0.0, axis.z, -axis.y) * (THIGH * THIGH - along * along).max(0.0).sqrt();
        let foot = hip + delta;
        joints[base + 1] = Transform::from_translation(hip).with_rotation(Quat::from_rotation_arc(
            Vec3::NEG_Y,
            (knee - hip).normalize(),
        ));
        joints[base + 2] = Transform::from_translation(knee).with_rotation(
            Quat::from_rotation_arc(Vec3::NEG_Y, (foot - knee).normalize()),
        );
        joints[base + 3] = Transform::from_translation(foot)
            .with_rotation(Quat::from_rotation_x(pivot * movement));
    }
    joints
}

struct Walk {
    motion: Motion,
    reacting_for: Option<f32>,
    effort: f32,
}

fn visit_walk(visit: &Visit, index: usize, seconds: f32, layout: Layout) -> Option<Walk> {
    let age = seconds - visit.at;
    if !(-5.9..15.0).contains(&age) {
        return None;
    }
    let lane = [-0.70, -0.31, 0.12, 0.58][index % 4];
    let companion = visit.guided_to;
    let mut origin = match visit.origin {
        Origin::Home(lot) => motion::entrance(usize::from(lot), layout),
        Origin::Ferry => motion::stop(crate::errands::Stop::Pier, layout),
    } + Vec3::X * ((index % 3) as f32 - 1.0) * 0.16;
    if let Some(lot) = companion {
        let target = motion::entrance(usize::from(lot), layout);
        if age < 0.0 {
            return (age >= -1.85).then(|| Walk {
                motion: Motion::still(
                    target + v((index % 2) as f32 * 0.33 - 0.21, 0.0, 0.16),
                    0.23,
                    0.0,
                ),
                reacting_for: None,
                effort: 0.0,
            });
        }
        origin = motion::stop(crate::errands::Stop::Pier, layout);
    }
    let entry = v(origin.x, 0.071, lane);
    let approach = Path::direct(origin, entry);
    let pre = (approach.length() / 1.23).clamp(0.55, 5.7);
    if age < 0.0 {
        return (age >= -pre).then(|| Walk {
            motion: approach.sample(age + pre, pre, index as f32 * 0.127),
            reacting_for: None,
            effort: ((age + pre) * 5.0).clamp(0.0, 1.0),
        });
    }

    let declined_at = match visit.miss {
        Some(Miss::Price | Miss::Empty) => visit.declined_at,
        _ => None,
    };
    let goal = if let Some(lot) = visit.shop.or(companion).or(declined_at) {
        motion::entrance(usize::from(lot), layout)
    } else {
        let x = origin.x - origin.x.signum() * (1.0 + (index % 4) as f32 * 0.37);
        v(x, 0.072, lane + if lane >= 0.0 { 0.17 } else { -0.13 })
    };
    let towards = if companion.is_some() {
        Path::direct(goal, goal)
    } else {
        Path::road(entry, goal, lane)
    };
    let length = towards.length();
    let start = approach.length() + index as f32 * 0.127;
    let travel = if companion.is_some() {
        0.0
    } else {
        (length / 1.71).max(0.32)
    };
    let entering_yaw = approach.sample(pre, pre, 0.0).yaw;
    if age < travel {
        let mut step = towards.sample(age, travel, start);
        step.yaw = motion::turn(entering_yaw, step.yaw, age * 4.0);
        return Some(Walk {
            motion: step,
            reacting_for: None,
            effort: 1.0,
        });
    }
    let pause = 1.62;
    let exit = Path::road(goal, origin, lane);
    let wait = age - travel;
    let stop = towards.sample(travel, travel, start);
    let reacting_for = (wait < REACTION_TIME).then_some(wait);
    if wait < pause {
        let turn = (wait - 0.43).max(0.0) / (pause - 0.43);
        let yaw = motion::turn(stop.yaw, exit.sample(0.0, 1.0, 0.0).yaw, turn);
        return Some(Walk {
            motion: Motion::still(goal, yaw, stop.distance),
            reacting_for,
            effort: (1.0 - wait * 4.0).max(0.0),
        });
    }
    let going = wait - pause;
    let duration = (exit.length() / 1.85).max(0.55);
    (going < duration).then(|| Walk {
        motion: exit.sample(going, duration, stop.distance),
        reacting_for,
        effort: (going * 4.0).min((duration - going) * 5.0).clamp(0.0, 1.0),
    })
}

type Residents<'w, 's> = Query<
    'w,
    's,
    (
        &'static Resident,
        &'static mut Transform,
        &'static mut Visibility,
        &'static mut Mesh3d,
        &'static mut SkinnedMesh,
    ),
    Without<Joint>,
>;

type CrownOnly = (With<Crown>, Without<Resident>, Without<Joint>);

#[allow(clippy::type_complexity)]
pub fn animate(
    game: Res<Game>,
    save: Res<Campaign>,
    cast: Res<Cast>,
    mut residents: Residents,
    mut joints: Query<&mut Transform, With<Joint>>,
    mut reactions: ResMut<Reactions>,
    crown: Single<(&mut Transform, &mut Visibility), CrownOnly>,
) {
    let (mut crown, mut crowned) = crown.into_inner();
    let mut honoured = None;
    let town = game.visible_town(&save);
    let region = Region::of(town.chapter);
    let layout = CHAPTERS[town.chapter].layout;
    let mut active = Vec::with_capacity(RESIDENTS);
    reactions.0.clear();
    if let Phase::Open(day) = &town.phase {
        if let Some((route, _)) = day.route_pose().filter(|(route, (stage, phase))| {
            use crate::errands::RouteStage::*;
            route.job == crate::errands::Job::Welcome
                && (matches!(stage, Carry | Deliver) || *stage == Collect && *phase > 0.17)
        }) {
            let path = motion::delivery_path(route, layout);
            for n in 0..2 {
                let offset = 0.40 + n as f32 * 0.30;
                let motion = if let Some((_, nili)) = day.manual_route() {
                    let yaw = nili.yaw;
                    let rotation = Quat::from_rotation_y(yaw);
                    let at = motion::controlled_position(nili)
                        + rotation * v(-0.32 + n as f32 * 0.53, 0.0, -0.59 - n as f32 * 0.29);
                    let at = motion::ground(at, layout);
                    let follower = crate::errands::NiliControl {
                        position: at.to_array(),
                        ..nili
                    };
                    Motion {
                        at: motion::controlled_position(follower),
                        yaw,
                        distance: game.walk_distance + offset,
                        moving: game.walking,
                    }
                } else {
                    let mut motion = path.sample(
                        day.seconds - route.depart_at - offset,
                        route.arrival - route.depart_at,
                        0.0,
                    );
                    motion.at += v(-0.24 + n as f32 * 0.37, 0.0, 0.09);
                    motion
                };
                let effort = f32::from(motion.moving);
                active.push((
                    day.visits.len() + n,
                    Walk {
                        motion,
                        reacting_for: None,
                        effort,
                    },
                ));
            }
        }
        for (i, visit) in day.visits.iter().enumerate() {
            if active.len() == RESIDENTS {
                break;
            }
            if let Some(walk) = visit_walk(visit, i, day.seconds, layout) {
                if let (Some(seconds), Some(verdict)) = (walk.reacting_for, visit.verdict()) {
                    let height = 1.09 * person_scale(visit.age(i), i);
                    reactions.0.push(Reaction {
                        guest: i,
                        head: walk.motion.at + Vec3::Y * height,
                        verdict,
                        seconds,
                    });
                }
                active.push((i, walk));
            }
        }
    } else {
        let playing = game.view == View::Street;
        let town_width = (layout.width() as f32 - 1.0) * super::LOT_STEP * 0.5;
        for i in 0..if playing { 5 } else { 10 } {
            let phase = game.clock * 0.22 + i as f32 * 1.71;
            let speed = phase.cos();
            let x = phase.sin() * town_width;
            let at = v(x, 0.074, [-0.66, -0.28, 0.19, 0.61][i % 4]);
            let walk = Motion {
                at,
                yaw: speed.atan2((phase * 0.9).sin() * 0.42),
                distance: x + town_width,
                moving: true,
            };
            active.push((
                i,
                Walk {
                    motion: walk,
                    reacting_for: None,
                    effort: speed.abs().min(1.0),
                },
            ));
        }
    }
    let star = crate::tips::honoured(town);
    for (actor, mut transform, mut visible, mut mesh, mut skin) in &mut residents {
        let Some((i, walk)) = active.get(actor.0) else {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
            continue;
        };
        *visible = Visibility::Inherited;
        let age = town.guest_history().get(*i).map_or_else(
            || Age::guest(*i).on_island(town.chapter),
            |visit| visit.age(*i),
        );
        let style = age as usize * 8 + (i * 7 + town.chapter / 3) % 8;
        let look = cast.look(region, style);
        if mesh.0 != look.mesh {
            mesh.0 = look.mesh.clone();
            skin.inverse_bindposes = look.bind.clone();
        }
        transform.translation = walk.motion.at;
        transform.rotation = Quat::from_rotation_y(walk.motion.yaw);
        transform.scale = Vec3::splat(person_scale(age, *i));
        if star == Some(*i) {
            honoured = Some(walk.motion.at + Vec3::Y * 1.24 * person_scale(age, *i));
        }
        let reaction = walk.reacting_for.and_then(|age| {
            let visit = town.guest_history().get(*i)?;
            visit.verdict().map(|verdict| {
                (
                    verdict,
                    age,
                    verdict == Verdict::Pleased && visit.wants == Service::Prayer,
                )
            })
        });
        let pose = pose(
            look,
            walk.motion.distance,
            walk.effort,
            (game.clock * 2.3 + *i as f32).sin(),
            reaction,
        );
        for (&joint, placed) in skin.joints.iter().zip(pose) {
            if let Ok(mut transform) = joints.get_mut(joint) {
                *transform = placed;
            }
        }
    }
    let next = if let Some(at) = honoured {
        crown.translation = at + Vec3::Y * (game.clock * 2.4).sin() * 0.035;
        // Leaning back shows its points to the high camera.
        crown.rotation =
            Quat::from_rotation_x(-0.75) * Quat::from_rotation_y((game.clock * 1.6).sin() * 0.5);
        // Large enough to find in the crowd from the high camera.
        crown.scale = Vec3::splat(2.3 + (game.clock * 4.8).sin() * 0.12);
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *crowned != next {
        *crowned = next;
    }
}

fn person_scale(age: Age, index: usize) -> f32 {
    let base = match age {
        Age::Child => 0.73,
        Age::Adult => 1.01,
        Age::Senior => 0.94,
    };
    base + (index % 4) as f32 * 0.034
}
