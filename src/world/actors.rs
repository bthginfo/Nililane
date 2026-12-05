use bevy::prelude::*;

use super::{
    buildings::{CREAM, GOLD, MARBLE, OAK, TEAL},
    mesh::{Batch, shift, v},
};

/// Where Nili's arm or leg turns: shoulder or hip.
pub fn hippo_joint(side: f32, leg: bool) -> Vec3 {
    if leg {
        v(side * 0.204, 0.44, 0.0)
    } else {
        v(side * 0.405, 0.89, 0.03)
    }
}

pub fn bird() -> Mesh {
    let mut b = Batch::default();
    for sign in [-1.0, 1.0] {
        let wing = [
            v(0.0, 0.0, 0.0),
            v(0.25 * sign, 0.072, -0.13),
            v(0.49 * sign, 0.121, -0.15),
            v(0.33 * sign, -0.015, -0.21),
            v(0.13 * sign, -0.004, -0.10),
        ];
        b.face(&wing, MARBLE);
        b.face(&wing.into_iter().rev().collect::<Vec<_>>(), MARBLE);
    }
    b.mesh()
}

pub fn pack(job: crate::errands::Job) -> Mesh {
    use super::{
        buildings::{TERRACOTTA, amphora},
        upgrades::crate_box,
    };
    use crate::errands::Job;

    let mut b = Batch::default();
    let point = super::work::PACK_CENTER;
    match job {
        Job::Freight => {
            crate_box(&mut b, point, v(0.47, 0.35, 0.33), [178, 125, 76]);
            b.beam(
                point + v(-0.24, 0.18, 0.18),
                point + v(0.23, 0.18, 0.18),
                0.038,
                CREAM,
            );
        }
        Job::Water => {
            for x in [-0.15, 0.15] {
                amphora(
                    &mut b,
                    point + v(x, -0.05, 0.015),
                    0.71,
                    if x < 0.0 { TEAL } else { TERRACOTTA },
                );
            }
            b.beam(
                point + v(-0.27, 0.08, 0.0),
                point + v(0.27, 0.08, 0.0),
                0.069,
                OAK,
            );
        }
        Job::Shade => {
            let leaf = [106, 143, 82];
            for i in 0..5 {
                let x = -0.24 + i as f32 * 0.125;
                b.beam(
                    point + v(x * 0.5, -0.035, 0.04),
                    point + v(x, 0.46, 0.03),
                    0.032,
                    OAK,
                );
                b.gem(
                    point + v(x, 0.37, -0.04),
                    0.15,
                    0.21,
                    0.105,
                    x * 4.0,
                    shift(leaf, i as i16 * 6 - 11),
                );
            }
        }
        Job::Quay => {
            b.frustum(point, 0.13, 0.183, 0.34, 8, [158, 97, 62]);
            for y in [0.068, 0.24, 0.29] {
                b.frustum(point + Vec3::Y * y, 0.176, 0.178, 0.028, 8, CREAM);
            }
            for side in [-1.0, 1.0] {
                b.beam(
                    point + v(side * 0.17, -0.03, 0.03),
                    point + v(side * 0.24, 0.52, -0.04),
                    0.066,
                    [151, 87, 53],
                );
            }
        }
        Job::Welcome => {
            b.beam(
                point + v(0.27, 0.04, 0.073),
                point + v(0.28, 0.81, 0.08),
                0.041,
                OAK,
            );
            b.face(
                &[
                    point + v(0.28, 0.80, 0.08),
                    point + v(0.61, 0.67, 0.073),
                    point + v(0.28, 0.54, 0.08),
                ],
                GOLD,
            );
            b.face(
                &[
                    point + v(0.28, 0.54, 0.07),
                    point + v(0.61, 0.67, 0.063),
                    point + v(0.28, 0.80, 0.07),
                ],
                GOLD,
            );
        }
    }
    b.mesh()
}

pub fn destination() -> Mesh {
    let mut b = Batch::default();
    for i in 0..18 {
        let a = i as f32 / 18.0 * std::f32::consts::TAU;
        let p = v(a.cos() * 0.54, 0.025, a.sin() * 0.39);
        b.block(
            p,
            v(0.092, 0.027, 0.12),
            Quat::from_rotation_y(-a),
            if i % 3 == 0 { MARBLE } else { GOLD },
        );
    }
    b.gem(v(0.0, 1.56, 0.01), 0.168, 0.225, 0.124, 0.26, GOLD);
    b.gem(
        v(0.0, 1.59, 0.093),
        0.079,
        0.117,
        0.035,
        0.22,
        [64, 120, 112],
    );
    b.mesh()
}
