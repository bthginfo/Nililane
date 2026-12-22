use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{
    cosmetics::{Category, Cosmetic},
    save::Campaign,
};

use super::{
    buildings::{CREAM, GOLD},
    mesh::{Batch, Finish, Tint, shift, v},
    surface::Matte,
};

#[derive(Component)]
pub struct Costume(Cosmetic);

/// Hangs one piece of the wardrobe on Nili; it stays hidden until it is worn.
pub(super) fn hang(
    parent: &mut ChildSpawnerCommands,
    item: Cosmetic,
    meshes: &mut Assets<Mesh>,
    material: &Handle<Matte>,
    at: Vec3,
) {
    parent.spawn((
        Costume(item),
        Mesh3d(meshes.add(model(item))),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(at),
        Visibility::Hidden,
    ));
}

pub fn dress(
    save: Res<Campaign>,
    game: Res<crate::game::Game>,
    mut clothes: Query<(&Costume, &mut Visibility)>,
) {
    for (item, mut visible) in &mut clothes {
        let next = if game.wears(&save, item.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if next != *visible {
            *visible = next;
        }
    }
}

pub(super) fn model(item: Cosmetic) -> Mesh {
    let mut fabric = Batch::default();
    if let Some((base, trim)) = collection_colors(item) {
        expedition(&mut fabric, item, base, trim);
        return fabric.mesh();
    }
    match item {
        Cosmetic::Sea => garment(&mut fabric, [53, 127, 155], [193, 224, 210], false),
        Cosmetic::Saffron => garment(&mut fabric, [213, 146, 66], [241, 201, 117], false),
        Cosmetic::Toga => garment(&mut fabric, [165, 78, 121], [241, 213, 178], true),
        Cosmetic::Olive => garment(&mut fabric, [105, 139, 71], [215, 199, 125], false),
        Cosmetic::Linen => garment(&mut fabric, [235, 220, 177], [139, 63, 84], true),
        Cosmetic::Coral => garment(&mut fabric, [207, 105, 104], [249, 191, 137], true),
        Cosmetic::Night => garment(&mut fabric, [47, 59, 114], [155, 179, 211], false),
        Cosmetic::Mosaic => garment(&mut fabric, [61, 144, 135], [235, 166, 95], true),
        Cosmetic::IndigoKosode => kosode(&mut fabric, [64, 93, 153], [177, 212, 222], false),
        Cosmetic::AutumnKosode => kosode(&mut fabric, [184, 87, 59], [235, 170, 96], false),
        Cosmetic::Haori => kosode(&mut fabric, [104, 67, 134], [249, 182, 112], true),
        Cosmetic::LapisRobe => {
            garment(&mut fabric, [52, 127, 145], [226, 171, 88], true);
            fabric_pin(
                &mut fabric,
                v(0.18, 0.98, 0.445),
                [223, 173, 86],
                [133, 67, 102],
            );
        }
        Cosmetic::DuneWrap => {
            let at = v(0.0, 1.55, -0.099);
            fabric.gem(
                at + Vec3::Y * 0.10,
                0.425,
                0.205,
                0.367,
                0.07,
                [232, 208, 165],
            );
            fabric.frustum(at + Vec3::Y * 0.02, 0.431, 0.416, 0.055, 16, [53, 103, 119]);
            for side in [-1.0, 1.0] {
                fabric.beam(
                    at + v(side * 0.365, 0.042, 0.15),
                    at + v(side * 0.365, -0.24, 0.049),
                    0.100,
                    [216, 184, 138],
                );
                fabric.beam(
                    at + v(side * 0.365, -0.22, 0.049),
                    at + v(side * 0.282, -0.40, 0.017),
                    0.073,
                    [236, 203, 154],
                );
            }
        }
        Cosmetic::FjordTunic => wool_coat(&mut fabric, [70, 118, 142], [195, 177, 127], false),
        Cosmetic::DyedCloak => wool_coat(&mut fabric, [162, 83, 62], [239, 172, 101], true),
        Cosmetic::WinterCoat => wool_coat(&mut fabric, [86, 116, 100], [221, 211, 179], true),
        Cosmetic::WoolHood => {
            let at = v(0.0, 1.535, -0.188);
            fabric.gem(at, 0.414, 0.403, 0.258, 0.45, [111, 99, 135]);
            fabric.gem(
                at + v(0.0, -0.185, -0.037),
                0.334,
                0.268,
                0.260,
                0.24,
                [124, 112, 147],
            );
            for side in [-1.0, 1.0] {
                fabric.beam(
                    at + v(side * 0.23, 0.226, 0.225),
                    at + v(side * 0.383, -0.187, 0.24),
                    0.057,
                    [205, 187, 162],
                );
                fabric.beam(
                    at + v(side * 0.379, -0.177, 0.25),
                    at + v(side * 0.18, -0.451, 0.321),
                    0.046,
                    [205, 187, 162],
                );
            }
        }
        Cosmetic::SailorsCap => {
            let at = v(0.0, 1.569, -0.038);
            fabric.frustum(at, 0.382, 0.394, 0.077, 14, [168, 126, 83]);
            fabric.frustum(
                at + Vec3::Y * 0.077,
                0.394,
                0.264,
                0.137,
                14,
                [78, 113, 143],
            );
            fabric.frustum(
                at + Vec3::Y * 0.213,
                0.264,
                0.079,
                0.072,
                14,
                [111, 146, 170],
            );
            for i in 0..14 {
                let a = i as f32 * TAU / 14.0;
                let r = v(a.cos(), 0.0, a.sin());
                fabric.beam(
                    at + r * 0.385 + Vec3::Y * 0.079,
                    at + r * 0.264 + Vec3::Y * 0.213,
                    0.029,
                    [104, 141, 171],
                );
            }
        }
        Cosmetic::BraidBand => {
            let tones: [Tint; 3] = [[190, 92, 66], [226, 176, 100], [244, 216, 168]];
            for (n, tone) in tones.into_iter().enumerate() {
                let strand: Vec<Vec3> = (0..=96)
                    .map(|i| {
                        let turn = (i % 96) as f32 / 96.0;
                        let wave = turn * TAU * 16.0 + n as f32 * TAU / 3.0;
                        crown_spot(turn, wave.sin() * 0.026, 0.016 + (wave * 2.0).cos() * 0.008).0
                    })
                    .collect();
                fabric.cord(&strand, 0.019, tone);
            }
        }
        Cosmetic::Kasa | Cosmetic::PilgrimHat => {
            let pilgrim = item == Cosmetic::PilgrimHat;
            let origin = v(0.0, 1.61, 0.007);
            let radius = if pilgrim { 0.61 } else { 0.49 };
            let straw = if pilgrim {
                [175, 125, 74]
            } else {
                [221, 180, 113]
            };
            fabric.frustum(origin, radius, radius - 0.018, 0.052, 18, shift(straw, -17));
            fabric.frustum(
                origin + Vec3::Y * 0.052,
                radius - 0.018,
                0.056,
                0.31,
                18,
                straw,
            );
            for i in 0..18 {
                let theta = i as f32 * TAU / 18.0;
                let r = v(theta.cos(), 0.0, theta.sin());
                fabric.beam(
                    origin + r * radius + Vec3::Y * 0.054,
                    origin + r * 0.049 + Vec3::Y * 0.363,
                    0.019,
                    shift(straw, 18),
                );
            }
            if pilgrim {
                fabric.slab(v(0.0, 1.54, -0.40), v(0.47, 0.24, 0.027), [64, 91, 144]);
                for x in [-0.42, 0.42] {
                    fabric.beam(
                        v(x, 1.63, 0.14),
                        v(x * 0.7, 1.37, 0.21),
                        0.026,
                        [215, 202, 152],
                    );
                }
            }
        }
        Cosmetic::Kanzashi => {
            fabric.beam(v(0.16, 1.54, -0.06), v(0.48, 1.78, -0.047), 0.048, GOLD);
            for i in 0..7 {
                let a = i as f32 * TAU / 7.0;
                fabric.gem(
                    v(0.418 + a.cos() * 0.072, 1.739 + a.sin() * 0.074, -0.045),
                    0.043,
                    0.051,
                    0.041,
                    a,
                    if i % 2 == 0 {
                        [228, 116, 141]
                    } else {
                        [252, 175, 175]
                    },
                );
            }
            fabric.gem(v(0.42, 1.74, -0.012), 0.051, 0.049, 0.027, 0.09, GOLD);
            for x in [0.38, 0.45] {
                fabric.beam(v(x, 1.724, -0.048), v(x + 0.055, 1.496, -0.02), 0.017, GOLD);
                fabric.gem(
                    v(x + 0.055, 1.49, -0.02),
                    0.032,
                    0.048,
                    0.026,
                    0.5,
                    [186, 102, 138],
                );
            }
        }
        Cosmetic::Straw => hat(&mut fabric, [203, 155, 85], [55, 119, 121], true),
        Cosmetic::Souwester => souwester(&mut fabric),
        Cosmetic::Petasos => hat(&mut fabric, [164, 72, 64], [232, 188, 127], false),
        Cosmetic::Sunbonnet => hat(&mut fabric, [229, 194, 124], [203, 105, 123], true),
        Cosmetic::Indigo => {
            let p = v(0.0, 1.58, -0.055);
            fabric.frustum(p, 0.36, 0.38, 0.065, 12, [55, 68, 131]);
            fabric.frustum(p + Vec3::Y * 0.065, 0.38, 0.19, 0.18, 12, [84, 105, 174]);
            fabric.frustum(p + Vec3::Y * 0.245, 0.19, 0.05, 0.073, 12, [100, 127, 189]);
            fabric.block(
                v(0.0, 1.602, 0.32),
                v(0.47, 0.044, 0.30),
                Quat::from_rotation_x(0.17),
                [50, 62, 119],
            );
        }
        Cosmetic::Diadem | Cosmetic::Headband => {
            if item == Cosmetic::Diadem {
                fabric.with(Finish::Gloss, |b| {
                    b.cord(&crown_ring(0.0, 0.004), 0.016, GOLD);
                    b.cord(&crown_ring(0.034, 0.002), 0.009, shift(GOLD, 14));
                    for (turn, size) in [(0.25, 0.044), (0.19, 0.026), (0.31, 0.026)] {
                        let (at, _) = crown_spot(turn, 0.044, 0.014);
                        b.gem(at, size, size * 1.15, 0.022, 0.0, GOLD);
                        b.gem(
                            at + v(0.0, 0.0, 0.016),
                            size * 0.62,
                            size * 0.76,
                            0.018,
                            0.0,
                            [68, 172, 166],
                        );
                    }
                });
            } else {
                let band: Vec<_> = (0..=40)
                    .map(|i| crown_spot(1.0 - i as f32 / 40.0, 0.0, 0.012))
                    .collect();
                fabric.ribbon(&band, 0.075, [226, 110, 112]);
                let (at, _) = crown_spot(0.15, 0.012, 0.030);
                for side in [-1.0, 1.0] {
                    fabric.gem(
                        at + v(side * 0.050, 0.014, -side * 0.022),
                        0.056,
                        0.042,
                        0.026,
                        0.4,
                        [240, 134, 132],
                    );
                }
                fabric.gem(at, 0.026, 0.028, 0.026, 0.0, [206, 92, 100]);
            }
        }
        Cosmetic::Laurel | Cosmetic::Wreath => {
            let flowers = item == Cosmetic::Wreath;
            wreath(
                &mut fabric,
                [104, 168, 88],
                [196, 150, 82],
                |b, i, at, out| {
                    if flowers && i % 2 == 0 {
                        let petals = [[244, 150, 160], [250, 212, 128], [170, 156, 232]];
                        blossom(b, at + out * 0.030, out, 0.040, petals[i / 2 % 3]);
                    }
                },
            );
        }
        _ => accessory(&mut fabric, item),
    }
    fabric.mesh()
}

fn collection_colors(item: Cosmetic) -> Option<(Tint, Tint)> {
    use Cosmetic::*;
    Some(match item {
        AegeanChiton => ([64, 138, 153], [230, 194, 136]),
        OlivePeplos => ([142, 155, 89], [230, 202, 137]),
        MyrtleCrown => ([96, 148, 119], [240, 216, 163]),
        FoldedPetasos => ([93, 127, 165], [224, 184, 124]),
        ShellPin => ([237, 205, 185], [130, 180, 183]),
        MulberryToga => ([155, 85, 117], [245, 212, 170]),
        MosaicTunic => ([212, 163, 91], [66, 132, 123]),
        RedPileus => ([169, 88, 81], [242, 194, 140]),
        GoldLaurel => ([203, 156, 80], [249, 223, 142]),
        SignetCord => ([206, 150, 87], [174, 103, 92]),
        SakuraKosode => ([180, 105, 135], [248, 201, 173]),
        MinoCape => ([171, 132, 86], [239, 211, 151]),
        RiverKasa => ([128, 148, 117], [190, 216, 174]),
        CranePin => ([241, 219, 176], [182, 123, 98]),
        RicePouch => ([86, 120, 144], [223, 166, 118]),
        SeaCloak => ([81, 117, 134], [214, 190, 154]),
        TabletDress => ([125, 82, 95], [227, 180, 134]),
        FurCap => ([155, 112, 84], [229, 194, 161]),
        KnitBand => ([121, 108, 157], [224, 184, 137]),
        KnotPendant => ([209, 174, 113], [91, 138, 136]),
        OasisCaftan => ([54, 138, 129], [241, 192, 114]),
        MoonSilk => ([120, 99, 143], [233, 204, 152]),
        StarTurban => ([68, 91, 148], [243, 204, 119]),
        CaravanVeil => ([202, 130, 93], [249, 223, 172]),
        RoseFlask => ([180, 117, 145], [232, 189, 121]),
        _ => return None,
    })
}

fn accessory(b: &mut Batch, item: Cosmetic) {
    match item {
        Cosmetic::Satchel | Cosmetic::Basket => {
            let strap = [139, 88, 59];
            b.beam(v(-0.30, 0.915, 0.29), v(0.37, 0.62, 0.347), 0.042, strap);
            b.beam(v(-0.30, 0.915, -0.28), v(0.36, 0.61, -0.338), 0.042, strap);
            if item == Cosmetic::Satchel {
                b.block(
                    v(0.396, 0.60, 0.19),
                    v(0.26, 0.273, 0.26),
                    Quat::from_rotation_z(0.19),
                    strap,
                );
                b.slab(v(0.397, 0.69, 0.254), v(0.27, 0.096, 0.181), [174, 119, 73]);
                b.gem(v(0.401, 0.64, 0.333), 0.044, 0.047, 0.025, 0.5, GOLD);
            } else {
                let at = v(0.404, 0.432, 0.192);
                for i in 0..5 {
                    let side = i as f32 * 0.012;
                    b.frustum(
                        at + Vec3::Y * (i as f32 * 0.040),
                        0.094 + side,
                        0.103 + side,
                        0.041,
                        12,
                        shift([191, 137, 78], i as i16 * 5 - 8),
                    );
                }
                b.gem(
                    at + v(0.02, 0.194, 0.03),
                    0.13,
                    0.069,
                    0.10,
                    0.1,
                    [115, 159, 80],
                );
            }
        }
        Cosmetic::Shell | Cosmetic::Pearls | Cosmetic::Amulet => {
            let bead = if item == Cosmetic::Pearls {
                [251, 230, 198]
            } else {
                [181, 120, 70]
            };
            for i in 0..13 {
                let x = (i as f32 - 6.0) / 6.0;
                b.gem(
                    v(x * 0.329, 0.855 + x * x * 0.161, 0.391 - x * x * 0.131),
                    0.022,
                    0.025,
                    0.023,
                    i as f32,
                    shift(bead, i % 4 * 6),
                );
            }
            let color = if item == Cosmetic::Amulet {
                [222, 144, 66]
            } else {
                [236, 184, 148]
            };
            b.gem(v(0.0, 0.786, 0.408), 0.071, 0.078, 0.032, 0.38, color);
            if item == Cosmetic::Shell {
                for x in [-0.042, 0.0, 0.042] {
                    b.beam(v(0.0, 0.814, 0.438), v(x, 0.736, 0.435), 0.013, CREAM);
                }
            }
        }
        Cosmetic::Brooch => {
            b.gem(v(0.28, 0.92, 0.323), 0.092, 0.086, 0.036, 0.23, GOLD);
            b.gem(
                v(0.28, 0.922, 0.350),
                0.063,
                0.058,
                0.038,
                0.31,
                [80, 168, 133],
            );
        }
        Cosmetic::Scarf => super::nili::scarf(b, [214, 82, 108]),
        Cosmetic::Belt => {
            girdle(b, 0.60, 0.066, 0.018, [190, 138, 71]);
            girdle(b, 0.60, 0.018, 0.028, [226, 178, 104]);
            let (buckle, _) = on_robe(0.24, 0.60, 0.034);
            b.with(Finish::Gloss, |b| {
                b.gem(buckle, 0.066, 0.052, 0.024, 0.0, GOLD)
            });
        }
        Cosmetic::Obi => {
            girdle(b, 0.67, 0.150, 0.014, [181, 77, 110]);
            for y in [0.605, 0.735] {
                girdle(b, y, 0.030, 0.026, [234, 164, 97]);
            }
            for x in [-0.13, 0.13] {
                b.block(
                    v(x, 0.69, -0.432),
                    v(0.267, 0.177, 0.115),
                    Quat::from_rotation_z(-x * 2.5),
                    [194, 102, 137],
                );
            }
            b.gem(
                v(0.0, 0.684, -0.487),
                0.101,
                0.087,
                0.048,
                0.4,
                [226, 152, 162],
            );
        }
        Cosmetic::Inro => {
            b.beam(
                v(0.41, 0.83, 0.055),
                v(0.49, 0.59, 0.16),
                0.032,
                [205, 168, 110],
            );
            b.gem(v(0.463, 0.743, 0.105), 0.052, 0.048, 0.046, 0.1, GOLD);
            for n in 0..4 {
                b.slab(
                    v(0.50, 0.44 + n as f32 * 0.054, 0.17),
                    v(0.106, 0.048, 0.143),
                    [91, 59, 60],
                );
                b.slab(
                    v(0.556, 0.449 + n as f32 * 0.054, 0.171),
                    v(0.013, 0.022, 0.103),
                    [209, 149, 71],
                );
            }
            b.gem(
                v(0.551, 0.533, 0.241),
                0.035,
                0.057,
                0.019,
                0.3,
                [234, 173, 84],
            );
        }
        Cosmetic::GlassPendant => {
            let at = v(0.0, 0.94, 0.447);
            for side in [-1.0, 1.0] {
                b.beam(v(side * 0.34, 1.21, 0.26), at, 0.028, [172, 122, 71]);
            }
            b.gem(
                at + v(0.0, -0.081, 0.030),
                0.113,
                0.132,
                0.052,
                0.22,
                [218, 167, 78],
            );
            b.gem(
                at + v(0.0, -0.081, 0.074),
                0.082,
                0.101,
                0.038,
                0.45,
                [74, 164, 164],
            );
        }
        Cosmetic::AmberBrooch => {
            let at = v(-0.35, 0.894, 0.298);
            fabric_pin(b, at, [222, 168, 91], [207, 114, 63]);
            for (i, x) in [-0.052, 0.052].into_iter().enumerate() {
                b.beam(
                    at + v(x, -0.03, -0.003),
                    at + v(x + 0.025, -0.153 - 0.028 * i as f32, -0.013),
                    0.018,
                    GOLD,
                );
            }
        }
        Cosmetic::WovenBag => {
            b.beam(
                v(0.28, 0.94, 0.266),
                v(-0.44, 0.60, 0.255),
                0.047,
                [174, 130, 81],
            );
            b.block(
                v(-0.46, 0.56, 0.198),
                v(0.23, 0.25, 0.126),
                Quat::from_rotation_z(0.20),
                [77, 123, 132],
            );
            for n in 0..6 {
                let y = 0.465 + n as f32 * 0.035;
                b.beam(
                    v(-0.57 - n as f32 * 0.005, y - 0.020, 0.265),
                    v(-0.36 - n as f32 * 0.005, y + 0.019, 0.265),
                    0.019,
                    if n % 3 == 0 {
                        [225, 188, 123]
                    } else {
                        [163, 126, 106]
                    },
                );
            }
            fabric_pin(b, v(-0.463, 0.626, 0.275), GOLD, [154, 82, 79]);
        }
        _ => unreachable!("only accessories use these meshes"),
    }
}

fn fabric_pin(b: &mut Batch, at: Vec3, outer: Tint, inner: Tint) {
    b.gem(at, 0.102, 0.092, 0.031, 0.12, outer);
    b.gem(at + v(0.0, 0.0, 0.029), 0.055, 0.055, 0.021, 0.35, inner);
}

/// Height, half width and half depth of a robe that hangs loosely over Nili.
const ROBE: [(f32, f32, f32); 6] = [
    (0.415, 0.462, 0.410),
    (0.50, 0.464, 0.415),
    (0.64, 0.460, 0.412),
    (0.80, 0.440, 0.390),
    (0.93, 0.408, 0.355),
    (1.015, 0.340, 0.292),
];
const HANG: Vec3 = Vec3::new(0.0, 0.0, -0.020);

/// A spot on the robe and the way it faces; `turn` runs from her left over the front.
fn on_robe(turn: f32, y: f32, lift: f32) -> (Vec3, Vec3) {
    let i = (1..ROBE.len() - 1)
        .find(|&i| y < ROBE[i].0)
        .unwrap_or(ROBE.len() - 1);
    let (a, b) = (ROBE[i - 1], ROBE[i]);
    let t = ((y - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let angle = turn * TAU;
    let (w, d) = (a.1 + (b.1 - a.1) * t + lift, a.2 + (b.2 - a.2) * t + lift);
    let p = HANG + v(angle.cos() * w, y, angle.sin() * d);
    let slope = (a.1 - b.1) / (b.0 - a.0);
    (
        p,
        v(angle.cos() / w, slope / w, angle.sin() / d).normalize(),
    )
}

fn girdle(b: &mut Batch, y: f32, width: f32, lift: f32, tint: Tint) {
    let line: Vec<_> = (0..=40)
        .map(|i| on_robe(1.0 - i as f32 / 40.0, y, lift))
        .collect();
    b.ribbon(&line, width, tint);
}

fn robe(b: &mut Batch, cloth: Tint, trim: Tint, pleats: (f32, f32)) {
    b.drape(HANG, &ROBE, pleats, |up, _| {
        if up < 0.075 {
            trim
        } else if up < 0.105 {
            shift(cloth, -20)
        } else if up > 0.94 {
            shift(trim, -6)
        } else {
            cloth
        }
    });
}

/// How the arms of a garment are cut.
#[derive(Clone, Copy)]
enum Sleeve {
    Short,
    Wide,
    Snug,
}

/// The sleeve over one arm, around the joint of that arm; it swings along.
pub(super) fn sleeve(item: Cosmetic, side: f32) -> Option<Mesh> {
    use Cosmetic::*;
    let (cut, cloth, trim) = match item {
        _ if item.category() != Category::Garment => return None,
        Sea => (Sleeve::Short, [53, 127, 155], [193, 224, 210]),
        Saffron => (Sleeve::Short, [213, 146, 66], [241, 201, 117]),
        Toga => (Sleeve::Short, [165, 78, 121], [241, 213, 178]),
        Olive => (Sleeve::Short, [105, 139, 71], [215, 199, 125]),
        Linen => (Sleeve::Short, [235, 220, 177], [139, 63, 84]),
        Coral => (Sleeve::Short, [207, 105, 104], [249, 191, 137]),
        Night => (Sleeve::Short, [47, 59, 114], [155, 179, 211]),
        Mosaic => (Sleeve::Short, [61, 144, 135], [235, 166, 95]),
        IndigoKosode => (Sleeve::Wide, [64, 93, 153], [177, 212, 222]),
        AutumnKosode => (Sleeve::Wide, [184, 87, 59], [235, 170, 96]),
        Haori => (Sleeve::Wide, [104, 67, 134], [249, 182, 112]),
        LapisRobe => (Sleeve::Wide, [52, 127, 145], [226, 171, 88]),
        FjordTunic => (Sleeve::Snug, [70, 118, 142], [195, 177, 127]),
        DyedCloak => (Sleeve::Snug, [162, 83, 62], [239, 172, 101]),
        WinterCoat => (Sleeve::Snug, [86, 116, 100], [221, 211, 179]),
        _ => {
            let (cloth, trim) = collection_colors(item)?;
            let cut = match item {
                SakuraKosode | OasisCaftan | MoonSilk => Sleeve::Wide,
                SeaCloak | TabletDress => Sleeve::Snug,
                _ => Sleeve::Short,
            };
            (cut, cloth, trim)
        }
    };
    let (long, hem, middle, pleats) = match cut {
        Sleeve::Short => (0.155, 0.158, 0.146, (5.0, 0.010)),
        Sleeve::Wide => (0.235, 0.205, 0.170, (3.0, 0.008)),
        Sleeve::Snug => (0.225, 0.132, 0.134, (4.0, 0.004)),
    };
    let mut cloth_batch = Batch::default();
    cloth_batch.drape(
        Vec3::ZERO,
        &[
            (-long, hem, hem),
            (-long * 0.45, middle, middle),
            (0.02, 0.132, 0.130),
            (0.085, 0.088, 0.088),
            (0.115, 0.020, 0.020),
        ],
        pleats,
        |up, _| {
            if up < 0.12 { trim } else { shift(cloth, 6) }
        },
    );
    if matches!(cut, Sleeve::Snug) {
        // A thick, soft cuff.
        let ring: Vec<Vec3> = (0..=16)
            .map(|i| {
                let a = i as f32 / 16.0 * TAU;
                v(a.cos() * 0.122, -long, a.sin() * 0.122)
            })
            .collect();
        cloth_batch.cord(&ring, 0.032, trim);
    }
    let shoulder = v(side * 0.330, 0.895, 0.0) - super::nili::shoulder(side);
    let along = v(side * 0.120, -0.205, 0.045).normalize();
    let mut batch = Batch::default();
    batch.stamp(
        cloth_batch,
        Transform::from_translation(shoulder)
            .with_rotation(Quat::from_rotation_arc(Vec3::NEG_Y, along)),
    );
    Some(batch.mesh())
}

/// Hangs the matching sleeves of every garment on an arm.
pub(super) fn sleeves(
    arm: &mut ChildSpawnerCommands,
    side: f32,
    meshes: &mut Assets<Mesh>,
    material: &Handle<Matte>,
) {
    for item in Cosmetic::ALL {
        if let Some(mesh) = sleeve(item, side) {
            arm.spawn((
                Costume(item),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
            ));
        }
    }
}

fn wool_coat(b: &mut Batch, color: Tint, trim: Tint, cloak: bool) {
    robe(b, color, trim, (7.0, 0.010));
    // A thick collar and a buttoned front.
    let collar: Vec<Vec3> = (0..=28)
        .map(|i| {
            let a = i as f32 / 28.0 * TAU;
            v(
                a.cos() * 0.350,
                0.985 - 0.022 * a.sin(),
                a.sin() * 0.305 - 0.012,
            )
        })
        .collect();
    b.cord(&collar, 0.064, trim);
    let front: Vec<_> = (0..=8)
        .map(|i| on_robe(0.25, 0.44 + i as f32 * 0.062, 0.006))
        .collect();
    b.ribbon(&front, 0.085, shift(trim, -14));
    for i in 0..4 {
        let (p, _) = on_robe(0.25, 0.52 + i as f32 * 0.115, 0.020);
        b.with(Finish::Gloss, |b| {
            b.gem(p, 0.024, 0.024, 0.014, 0.0, [146, 92, 56]);
        });
    }
    if cloak {
        // The cape falls over the back, wider towards the hem.
        let mut corners = Vec::new();
        let mut triangles = Vec::new();
        const ROWS: u32 = 8;
        const STEPS: u32 = 20;
        for row in 0..=ROWS {
            let down = row as f32 / ROWS as f32;
            for i in 0..=STEPS {
                let across = i as f32 / STEPS as f32;
                let turn = 0.53 + across * 0.44;
                let fold = (across * TAU * 4.5).cos();
                let (p, out) = on_robe(turn, 0.975 - down * 0.60, 0.030 + down * 0.085);
                let p = p + out * fold * 0.018 * down;
                let rim = row == ROWS || i == 0 || i == STEPS;
                let tone = if rim {
                    trim
                } else {
                    shift(color, (fold * 9.0) as i16 - 12)
                };
                corners.push((p, super::mesh::rgba(tone, 1.0)));
            }
        }
        for row in 0..ROWS {
            for i in 0..STEPS {
                let a = row * (STEPS + 1) + i;
                let c = a + STEPS + 1;
                triangles.extend([[a, a + 1, c + 1], [a, c + 1, c]]);
            }
        }
        b.smooth(&corners, &triangles);
        for triangle in &mut triangles {
            triangle.swap(1, 2);
        }
        b.smooth(&corners, &triangles);
        for side in [-1.0, 1.0] {
            fabric_pin(b, v(side * 0.262, 0.935, 0.262), GOLD, [179, 120, 69]);
        }
    }
}

fn kosode(b: &mut Batch, cloth: Tint, trim: Tint, formal: bool) {
    robe(b, cloth, trim, (5.0, 0.006));
    // The collar crosses in front, left over right.
    for (side, tone, lift) in [(1.0, shift(trim, -18), 0.004), (-1.0, trim, 0.014)] {
        let line: Vec<_> = (0..=10)
            .map(|i| {
                let t = i as f32 / 10.0;
                let turn = 0.25 - side * (0.115 - t * 0.215);
                on_robe(turn, 0.995 - t * 0.40, lift)
            })
            .collect();
        b.ribbon(&line, 0.070, tone);
    }
    let sash = if formal {
        shift(trim, -26)
    } else {
        shift(cloth, -34)
    };
    girdle(b, 0.605, 0.125, 0.012, sash);
    girdle(b, 0.605, 0.030, 0.026, trim);
    for (turn, y) in [
        (0.13, 0.49),
        (0.20, 0.735),
        (0.34, 0.50),
        (0.40, 0.72),
        (0.06, 0.74),
        (0.58, 0.52),
        (0.72, 0.76),
        (0.88, 0.50),
    ] {
        let (at, out) = on_robe(turn, y, 0.010);
        blossom(b, at, out, 0.036, trim);
    }
}

/// Five petals flat on the cloth.
fn blossom(b: &mut Batch, at: Vec3, out: Vec3, size: f32, tint: Tint) {
    let turn = Quat::from_rotation_arc(Vec3::Z, out.normalize_or(Vec3::Z));
    let mut flower = Batch::default();
    for i in 0..5 {
        let a = i as f32 * TAU / 5.0;
        let d = v(a.cos(), a.sin(), 0.0);
        flower.gem(d * size, size * 0.62, size * 0.62, size * 0.18, 0.0, tint);
    }
    flower.gem(Vec3::ZERO, size * 0.42, size * 0.42, size * 0.30, 0.0, GOLD);
    b.stamp(flower, Transform::from_translation(at).with_rotation(turn));
}

fn garment(m: &mut Batch, color: Tint, edge: Tint, mantle: bool) {
    robe(m, color, edge, (9.0, 0.016));
    if mantle {
        // A long cloth over one shoulder, around the hip and across the back.
        for (step, tone) in [(0.0, 0), (0.055, -14), (0.110, 8)] {
            let line: Vec<_> = (0..=34)
                .map(|i| {
                    let t = i as f32 / 34.0;
                    let y = 0.985 - step - 0.36 * (t * std::f32::consts::PI).sin();
                    on_robe(0.36 - t, y, 0.016 + 0.012 * (1.0 - step * 6.0))
                })
                .collect();
            m.ribbon(&line, 0.078, shift(edge, tone));
        }
    } else {
        girdle(m, 0.62, 0.048, 0.014, edge);
        let (knot, _) = on_robe(0.29, 0.62, 0.026);
        m.gem(knot, 0.034, 0.030, 0.022, 0.0, shift(edge, 8));
        for (dx, long) in [(-0.022, 0.13), (0.020, 0.10)] {
            m.ribbon(
                &[
                    (knot, Vec3::Z),
                    (knot + v(dx * 0.7, -long * 0.5, 0.014), Vec3::Z),
                    (knot + v(dx * 1.4, -long, 0.018), Vec3::Z),
                ],
                0.036,
                shift(edge, -10),
            );
        }
    }
    let (pin, _) = on_robe(0.375, 0.935, 0.020);
    m.gem(pin, 0.055, 0.052, 0.028, 0.4, GOLD);
    m.gem(
        pin + v(-0.012, 0.0, 0.022),
        0.030,
        0.030,
        0.014,
        0.4,
        if mantle { edge } else { CREAM },
    );
}

/// A spot on the band around Nili's crown, in front of the ears.
fn crown_spot(turn: f32, up: f32, lift: f32) -> (Vec3, Vec3) {
    let a = turn * TAU;
    let out = v(a.cos(), 0.42, a.sin() * 0.98).normalize();
    let p = v(
        a.cos() * 0.300,
        1.530 - 0.010 * a.sin() + up,
        a.sin() * 0.262 + 0.040,
    );
    (p + out * lift - v(out.x, 0.0, out.z) * up * 0.8, out)
}

fn crown_ring(up: f32, lift: f32) -> Vec<Vec3> {
    (0..=36)
        .map(|i| crown_spot((i % 36) as f32 / 36.0, up, lift).0)
        .collect()
}

/// Two rows of leaves on a twig around the crown, with room for blossoms.
fn wreath(
    b: &mut Batch,
    leaf: Tint,
    twig: Tint,
    mut extra: impl FnMut(&mut Batch, usize, Vec3, Vec3),
) {
    b.cord(&crown_ring(0.0, 0.008), 0.014, twig);
    for i in 0..26_usize {
        let turn = i as f32 / 26.0;
        // The leaves meet over the forehead.
        let ahead = if (0.25..0.75).contains(&turn) {
            -1.0
        } else {
            1.0
        };
        let (at, out) = crown_spot(turn, 0.0, 0.010);
        for (row, up) in [(0, 0.052_f32), (1, -0.034)] {
            let (tip, _) = crown_spot(turn + ahead * 0.040, up, 0.040);
            let tone = shift(leaf, ((i * 7 + row * 5) % 4) as i16 * 9 - 14);
            b.leaf(at, tip, out, 0.058, tone);
        }
        extra(b, i, at, out);
    }
}

/// A round hat from its outline: height above `at` and radius, from the brim up.
fn round_hat(b: &mut Batch, at: Vec3, outline: &[(f32, f32)], colour: impl Fn(f32) -> Tint) {
    b.lathe(at, outline, 28, colour);
}

/// A yellow oilskin hat whose brim reaches far down the neck.
fn souwester(m: &mut Batch) {
    let oil: Tint = [250, 200, 52];
    let at = v(0.0, 1.565, -0.020);
    m.with(Finish::Gloss, |m| {
        // The brim is short in front and long behind.
        let (steps, rings) = (36, 4);
        let rim = |n: usize, ring: usize| {
            let a = n as f32 / steps as f32 * TAU;
            let back = (0.5 - 0.5 * a.sin()).powi(2);
            let out = ring as f32 / rings as f32;
            let radius = 0.300 + out * (0.115 + 0.125 * back);
            let drop = out * out * (0.045 + 0.135 * back);
            at + v(a.cos() * radius, 0.045 - drop, a.sin() * radius)
        };
        for n in 0..steps {
            for ring in 0..rings {
                let quad = [
                    rim(n, ring),
                    rim(n + 1, ring),
                    rim(n + 1, ring + 1),
                    rim(n, ring + 1),
                ];
                let under: Vec<Vec3> = quad.iter().rev().copied().collect();
                m.face(&quad, shift(oil, -34));
                m.face(&under, shift(oil, if ring + 1 == rings { 12 } else { 0 }));
            }
        }
        round_hat(
            m,
            at,
            &[
                (0.035, 0.310),
                (0.110, 0.305),
                (0.195, 0.265),
                (0.262, 0.180),
                (0.292, 0.080),
                (0.298, 0.0),
            ],
            |_| oil,
        );
        // Seams from the crown down to the brim.
        for n in 0..6 {
            let a = n as f32 / 6.0 * TAU + 0.26;
            let seam: Vec<Vec3> = [
                (0.050, 0.311),
                (0.115, 0.305),
                (0.198, 0.264),
                (0.264, 0.178),
                (0.294, 0.078),
            ]
            .into_iter()
            .map(|(y, r)| at + v(a.cos() * r, y + 0.003, a.sin() * r))
            .collect();
            m.cord(&seam, 0.0065, shift(oil, -44));
        }
        m.gem(
            at + v(0.0, 0.300, 0.0),
            0.030,
            0.016,
            0.030,
            0.0,
            shift(oil, -30),
        );
    });
}

fn hat(m: &mut Batch, color: Tint, band: Tint, straw: bool) {
    let at = v(0.02, 1.575, -0.010);
    let brim = if straw { 0.485 } else { 0.430 };
    round_hat(
        m,
        at,
        &[
            (0.030, 0.0),
            (0.010, brim * 0.80),
            (-0.012, brim),
            (0.012, brim + 0.006),
            (0.048, brim * 0.80),
            (0.070, 0.3185),
        ],
        |t| shift(color, if t < 0.5 { -22 } else { 4 }),
    );
    round_hat(
        m,
        at,
        &[(0.055, 0.324), (0.090, 0.3185), (0.135, 0.304)],
        |_| band,
    );
    round_hat(
        m,
        at,
        &[
            (0.130, 0.300),
            (0.200, 0.280),
            (0.262, 0.220),
            (0.296, 0.120),
            (0.304, 0.010),
        ],
        |t| shift(color, 4 + (t * 12.0) as i16),
    );
    let bow = at + v(0.205, 0.100, 0.246);
    for side in [-1.0, 1.0] {
        m.gem(
            bow + v(side * 0.044, 0.006, -side * 0.030),
            0.050,
            0.036,
            0.026,
            0.7,
            shift(band, 12),
        );
    }
    m.gem(bow, 0.024, 0.026, 0.024, 0.4, GOLD);
}

fn expedition(b: &mut Batch, item: Cosmetic, base: Tint, trim: Tint) {
    use Cosmetic::*;
    let front = v(0.0, 0.72, 0.397);
    let cap = v(0.0, 1.58, -0.06);
    match item {
        AegeanChiton | OlivePeplos | MulberryToga | MosaicTunic | OasisCaftan | MoonSilk => {
            garment(
                b,
                base,
                trim,
                matches!(item, OlivePeplos | MulberryToga | MoonSilk),
            );
            match item {
                AegeanChiton | MosaicTunic => {
                    for i in 0..8 {
                        let a = i as f32 / 8.0 * std::f32::consts::PI;
                        let p = v(a.cos() * 0.406, 0.524, a.sin() * 0.384);
                        b.gem(p, 0.029, 0.026, 0.018, a, trim);
                    }
                    fabric_pin(b, front + v(0.125, -0.13, -0.005), trim, base);
                }
                OlivePeplos => {
                    b.face(
                        &[
                            v(-0.25, 0.81, 0.344),
                            v(0.24, 0.72, 0.333),
                            v(0.29, 0.55, 0.310),
                            v(-0.18, 0.60, 0.368),
                        ],
                        shift(base, 19),
                    );
                    for i in 0..5 {
                        let x = i as f32 * 0.091 - 0.19;
                        b.gem(
                            v(x, 0.622 - x * 0.13, 0.377),
                            0.032,
                            0.044,
                            0.012,
                            0.2,
                            trim,
                        );
                    }
                }
                MulberryToga => {
                    b.beam(v(-0.32, 0.934, 0.275), v(0.39, 0.77, 0.332), 0.076, trim);
                    b.beam(v(0.39, 0.77, 0.332), v(0.39, 0.51, 0.277), 0.072, trim);
                    fabric_pin(b, front + v(-0.25, 0.17, -0.06), trim, shift(base, -19));
                }
                OasisCaftan => {
                    for side in [-1.0, 1.0] {
                        b.beam(
                            front + v(side * 0.07, 0.14, -0.067),
                            front + v(side * 0.11, -0.25, -0.022),
                            0.032,
                            trim,
                        );
                        for row in 0..3 {
                            b.gem(
                                front + v(side * 0.144, row as f32 * 0.08 - 0.16, -0.02),
                                0.029,
                                0.042,
                                0.018,
                                0.4,
                                trim,
                            );
                        }
                    }
                }
                MoonSilk => {
                    for (x, y) in [(-0.19, 0.65), (0.19, 0.56), (0.29, 0.76)] {
                        b.gem(
                            v(x, y, 0.384 - x.abs() * 0.16),
                            0.040,
                            0.033,
                            0.017,
                            0.3,
                            trim,
                        );
                        b.gem(
                            v(x + 0.016, y + 0.013, 0.393 - x.abs() * 0.16),
                            0.035,
                            0.024,
                            0.014,
                            0.5,
                            base,
                        );
                    }
                }
                _ => {}
            }
        }
        SakuraKosode => {
            kosode(b, base, trim, true);
            for (x, y, z) in [
                (-0.34, 0.81, 0.28),
                (0.19, 0.639, 0.36),
                (0.34, 0.61, 0.256),
            ] {
                for petal in 0..5 {
                    let a = petal as f32 * TAU / 5.0;
                    b.gem(
                        v(x + a.cos() * 0.039, y + a.sin() * 0.039, z),
                        0.029,
                        0.032,
                        0.019,
                        a,
                        trim,
                    );
                }
            }
        }
        MinoCape => {
            kosode(b, shift(base, -21), trim, false);
            for row in 0..3 {
                for i in 0..13 {
                    let a = (i as f32 / 12.0 + 0.5) * std::f32::consts::PI;
                    let y = 0.96 - row as f32 * 0.108;
                    let r = 0.34 + row as f32 * 0.046;
                    let top = v(r * a.sin(), y, r * a.cos() - 0.11);
                    let bottom = top + v(a.sin() * 0.09, -0.156, a.cos() * 0.104);
                    b.beam(top, bottom, 0.04, shift(base, (i % 5) as i16 * 9 - 14));
                    b.beam(top.midpoint(bottom), bottom, 0.025, trim);
                }
            }
        }
        SeaCloak | TabletDress => {
            wool_coat(b, base, trim, item == SeaCloak);
            for i in 0..6 {
                let x = i as f32 * 0.087 - 0.216;
                let z = 0.413 - x.abs() * 0.27;
                if item == SeaCloak {
                    b.gem(
                        v(x, 0.915, z - 0.079),
                        0.071,
                        0.067,
                        0.055,
                        0.36 * i as f32,
                        trim,
                    );
                } else {
                    b.block(
                        v(x, 0.626, z),
                        v(0.05, 0.05, 0.02),
                        Quat::from_rotation_z(0.75),
                        trim,
                    );
                    b.beam(v(x, 0.75, z), v(x, 0.67, z), 0.01, shift(trim, 16));
                }
            }
        }
        MyrtleCrown | GoldLaurel => {
            wreath(b, base, trim, |b, i, at, out| {
                if item == MyrtleCrown {
                    if i % 2 == 0 {
                        blossom(b, at + out * 0.028, out, 0.028, trim);
                    }
                } else if i % 3 == 0 {
                    b.with(Finish::Gloss, |b| {
                        b.gem(at + out * 0.034, 0.022, 0.022, 0.022, 0.0, trim);
                    });
                }
            });
        }
        KnitBand => {
            for (n, dy) in [-0.030_f32, 0.0, 0.030].into_iter().enumerate() {
                b.cord(
                    &crown_ring(dy, 0.010),
                    0.026,
                    if n == 1 { trim } else { shift(base, 10) },
                );
            }
            let (at, out) = crown_spot(0.23, 0.0, 0.040);
            blossom(b, at, out, 0.040, trim);
        }
        FoldedPetasos | RiverKasa => {
            let wide = item == RiverKasa;
            b.frustum(cap, 0.474, 0.485, 0.039, 12, shift(base, -12));
            b.frustum(
                cap + Vec3::Y * 0.04,
                0.485,
                if wide { 0.115 } else { 0.279 },
                0.142,
                12,
                base,
            );
            b.frustum(
                cap + Vec3::Y * 0.18,
                if wide { 0.115 } else { 0.279 },
                0.089,
                0.031,
                12,
                trim,
            );
            for i in 0..12 {
                let d = Vec2::from_angle(i as f32 * TAU / 12.0);
                b.beam(
                    cap + v(d.x * 0.456, 0.057, d.y * 0.456),
                    cap + v(d.x * 0.18, 0.16, d.y * 0.18),
                    0.012,
                    shift(trim, -15),
                );
            }
            if !wide {
                b.block(
                    cap + v(0.36, 0.096, 0.05),
                    v(0.15, 0.14, 0.38),
                    Quat::from_rotation_z(-0.51),
                    trim,
                );
            }
        }
        RedPileus => {
            b.frustum(cap, 0.364, 0.351, 0.061, 14, trim);
            b.frustum(cap + Vec3::Y * 0.054, 0.351, 0.18, 0.199, 14, base);
            b.gem(
                cap + v(0.037, 0.22, -0.026),
                0.153,
                0.117,
                0.152,
                0.31,
                shift(base, 10),
            );
        }
        CranePin => {
            let tip = cap + v(0.35, 0.13, 0.09);
            b.beam(
                tip - v(0.01, 0.304, 0.01),
                tip + v(-0.09, 0.06, 0.0),
                0.025,
                trim,
            );
            b.gem(tip, 0.102, 0.041, 0.08, 0.36, base);
            b.beam(tip, tip + v(-0.079, 0.081, -0.01), 0.026, base);
            b.beam(
                tip + v(-0.079, 0.081, -0.01),
                tip + v(-0.109, 0.072, 0.032),
                0.015,
                trim,
            );
            for side in [-1.0, 1.0] {
                b.face(
                    &[
                        tip,
                        tip + v(0.129, 0.047, side * 0.094),
                        tip + v(0.084, -0.071, side * 0.12),
                    ],
                    shift(base, 11),
                );
                b.beam(
                    tip + v(0.072, -0.05, side * 0.09),
                    tip + v(0.121, 0.039, side * 0.079),
                    0.012,
                    trim,
                );
            }
        }
        FurCap => {
            b.frustum(cap, 0.401, 0.399, 0.087, 13, trim);
            b.gem(cap + Vec3::Y * 0.131, 0.359, 0.163, 0.339, 0.60, base);
            for side in [-1.0, 1.0] {
                b.gem(
                    cap + v(side * 0.36, -0.065, 0.034),
                    0.077,
                    0.152,
                    0.104,
                    0.2,
                    trim,
                );
                b.beam(
                    cap + v(side * 0.363, -0.141, 0.072),
                    cap + v(side * 0.353, -0.245, 0.089),
                    0.026,
                    base,
                );
            }
        }
        StarTurban | CaravanVeil => {
            b.gem(cap + Vec3::Y * 0.095, 0.405, 0.192, 0.366, 0.25, base);
            for i in 0..16 {
                let angle = i as f32 * TAU / 16.0;
                let p = cap
                    + v(
                        angle.cos() * 0.361,
                        0.004 + angle.sin() * 0.04,
                        angle.sin() * 0.343,
                    );
                b.block(
                    p,
                    v(0.136, 0.048, 0.053),
                    Quat::from_rotation_y(-angle) * Quat::from_rotation_z(0.52),
                    shift(base, (i % 4) as i16 * 10),
                );
            }
            if item == StarTurban {
                fabric_pin(b, cap + v(0.016, 0.126, 0.371), trim, [109, 165, 171]);
                b.beam(
                    cap + v(0.014, 0.15, 0.343),
                    cap + v(0.12, 0.33, 0.246),
                    0.049,
                    trim,
                );
            } else {
                for side in [-1.0, 1.0] {
                    let edge = cap + v(side * 0.35, -0.035, 0.14);
                    b.face(
                        &[
                            edge,
                            cap + v(side * 0.28, 0.058, -0.21),
                            cap + v(side * 0.39, -0.377, -0.175),
                            cap + v(side * 0.34, -0.249, 0.225),
                        ],
                        trim,
                    );
                    b.beam(edge, cap + v(side * 0.34, -0.249, 0.225), 0.029, base);
                }
            }
        }
        ShellPin | SignetCord | RicePouch | KnotPendant | RoseFlask => {
            collection_accessory(b, item, base, trim);
        }
        _ => {}
    }
}

fn collection_accessory(b: &mut Batch, item: Cosmetic, base: Tint, trim: Tint) {
    use Cosmetic::*;
    let center = v(0.042, 0.737, 0.415);
    if matches!(item, RicePouch | RoseFlask) {
        let at = v(0.392, 0.60, 0.235);
        b.beam(
            v(-0.292, 0.934, 0.267),
            at + v(-0.032, 0.10, 0.074),
            0.027,
            trim,
        );
        b.beam(v(-0.287, 0.94, -0.236), v(0.36, 0.608, -0.302), 0.027, base);
        if item == RicePouch {
            b.gem(at, 0.136, 0.133, 0.124, 0.29, base);
            b.beam(
                at + v(-0.087, 0.087, 0.071),
                at + v(0.084, 0.069, 0.078),
                0.039,
                trim,
            );
            for y in [0.55, 0.58, 0.61] {
                b.beam(v(0.372, y, 0.344), v(0.413, y - 0.009, 0.345), 0.007, trim);
            }
        } else {
            b.gem(at, 0.098, 0.145, 0.089, 0.31, base);
            b.frustum(at + Vec3::Y * 0.095, 0.042, 0.042, 0.047, 10, trim);
            b.gem(at + v(0.0, 0.0, 0.089), 0.038, 0.052, 0.017, 0.32, trim);
        }
    } else if item == ShellPin {
        let at = v(-0.259, 0.847, 0.32);
        b.gem(at, 0.089, 0.074, 0.038, 0.31, trim);
        for i in 0..5 {
            let a = i as f32 / 4.0 * std::f32::consts::PI;
            b.beam(
                at + v(0.0, -0.016, 0.039),
                at + v(a.cos() * 0.081, a.sin() * 0.064, 0.031),
                0.019,
                base,
            );
        }
    } else {
        b.beam(v(-0.21, 0.937, 0.29), center, 0.018, trim);
        b.beam(v(0.25, 0.937, 0.288), center, 0.018, trim);
        if item == SignetCord {
            fabric_pin(b, center, base, trim);
            b.block(
                center + Vec3::Z * 0.027,
                v(0.035, 0.035, 0.025),
                Quat::from_rotation_z(0.65),
                shift(base, 18),
            );
        } else {
            for i in 0..3 {
                let a = i as f32 * TAU / 3.0;
                let at = center + v(a.cos() * 0.035, a.sin() * 0.041 - 0.01, 0.011);
                b.gem(at, 0.044, 0.046, 0.022, a, base);
                b.gem(at + Vec3::Z * 0.019, 0.019, 0.028, 0.012, a, trim);
            }
        }
    }
}
