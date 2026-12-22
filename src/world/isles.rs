//! The islands on the horizon: soft hills with beaches, cliffs, little woods and
//! villages that fade into the sea air the further away they lie.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::campaign::{Region, harbor_stage};

use super::{
    adventure::value_noise,
    landscape::WATER_LEVEL,
    mesh::{Batch, Grain, Tint, mix, rgba, shift, v},
};

const RINGS: usize = 13;
const SPOKES: usize = 40;

/// How the hills of a region look.
struct Look {
    sand: Tint,
    grass: Tint,
    cliff: Tint,
    /// Share of the height above which snow lies.
    snow: f32,
    air: Tint,
    peaks: usize,
    trees: usize,
    leaves: Tint,
    slim: bool,
}

fn look(region: Region) -> Look {
    match region {
        Region::Greece => Look {
            sand: [240, 220, 176],
            grass: [150, 176, 112],
            cliff: [206, 186, 158],
            snow: 9.0,
            air: [140, 196, 206],
            peaks: 2,
            trees: 26,
            leaves: [92, 138, 92],
            slim: true,
        },
        Region::Rome => Look {
            sand: [232, 206, 160],
            grass: [152, 172, 100],
            cliff: [196, 164, 130],
            snow: 9.0,
            air: [148, 192, 196],
            peaks: 3,
            trees: 30,
            leaves: [84, 128, 84],
            slim: true,
        },
        Region::Japan => Look {
            sand: [230, 214, 178],
            grass: [118, 164, 116],
            cliff: [142, 146, 146],
            snow: 0.80,
            air: [146, 194, 204],
            peaks: 3,
            trees: 34,
            leaves: [82, 138, 104],
            slim: false,
        },
        Region::Nordic => Look {
            sand: [186, 184, 172],
            grass: [118, 146, 112],
            cliff: [122, 134, 146],
            snow: 0.52,
            air: [156, 188, 204],
            peaks: 3,
            trees: 30,
            leaves: [66, 112, 98],
            slim: true,
        },
        Region::Oasis => Look {
            sand: [240, 208, 150],
            grass: [226, 186, 126],
            cliff: [204, 138, 98],
            snow: 9.0,
            air: [186, 200, 196],
            peaks: 2,
            trees: 12,
            leaves: [92, 146, 92],
            slim: false,
        },
    }
}

/// One island: its outline, its peaks and the air in front of it.
struct Isle {
    at: Vec3,
    reach: Vec2,
    high: f32,
    seed: u32,
    haze: f32,
    peaks: Vec<(Vec2, f32, f32)>,
}

impl Isle {
    fn new(at: Vec3, reach: Vec2, high: f32, seed: u32, look: &Look) -> Self {
        let mut grain = Grain::new(seed.wrapping_mul(8_461) | 1);
        let peaks = (0..look.peaks)
            .map(|i| {
                let side = if look.peaks == 1 {
                    0.0
                } else {
                    i as f32 / (look.peaks - 1) as f32 * 1.1 - 0.55
                };
                (
                    Vec2::new(side + grain.span(-0.12, 0.12), grain.span(-0.24, 0.20)),
                    if i == seed as usize % look.peaks {
                        1.0
                    } else {
                        grain.span(0.45, 0.78)
                    },
                    grain.span(0.48, 0.66),
                )
            })
            .collect();
        Self {
            at,
            reach,
            high,
            seed,
            haze: ((-at.z - 11.0) / 34.0).clamp(0.05, 0.62),
            peaks,
        }
    }

    /// How far the land reaches in a direction, as a share of `reach`.
    fn edge(&self, a: f32) -> f32 {
        let dir = Vec2::from_angle(a);
        0.72 + 0.30 * value_noise(dir * 1.7 + Vec2::splat(7.0), self.seed)
            - 0.05 * (a * 5.0 + self.seed as f32).sin()
    }

    /// Height above the water for a point of the unit disc.
    fn height(&self, p: Vec2) -> f32 {
        let far = p.length();
        let hills = self
            .peaks
            .iter()
            .map(|&(at, high, wide)| {
                let t = (1.0 - p.distance(at) / wide).max(0.0);
                high * t * t * (3.0 - 2.0 * t)
            })
            .fold(0.0, |sum: f32, h| sum.max(h) + sum.min(h) * 0.30);
        let rough = value_noise(p * 5.2 + Vec2::splat(20.0), self.seed + 3) - 0.5
            + 0.5 * (value_noise(p * 11.0 + Vec2::splat(30.0), self.seed + 9) - 0.5);
        let coast = ((1.0 - far) / 0.22).clamp(0.0, 1.0);
        let shore = coast * coast * (3.0 - 2.0 * coast);
        let land = self.high * (hills * (0.86 + rough * 0.34) + 0.07 + rough * 0.05);
        // A narrow beach runs out under the water.
        -0.30 + shore * land.max(0.05) + (coast * 3.0).min(1.0) * 0.42
    }

    fn place(&self, p: Vec2) -> Vec3 {
        let edge = self.edge(p.to_angle());
        self.at
            + v(
                p.x * edge * self.reach.x,
                WATER_LEVEL + self.height(p),
                p.y * edge * self.reach.y,
            )
    }

    fn air(&self, tint: Tint, look: &Look) -> Tint {
        mix(tint, look.air, self.haze)
    }

    fn sculpt(&self, b: &mut Batch, look: &Look) {
        let spot = |ring: usize, spoke: usize| {
            let far = (ring as f32 / RINGS as f32).powf(0.82);
            Vec2::from_angle((spoke % SPOKES) as f32 / SPOKES as f32 * TAU) * far
        };
        let mut corners = Vec::new();
        for ring in 0..=RINGS {
            for spoke in 0..SPOKES {
                let p = spot(ring, spoke);
                let h = self.height(p);
                let step = 0.05;
                let rise = Vec2::new(
                    self.height(p + Vec2::X * step) - h,
                    self.height(p + Vec2::Y * step) - h,
                ) / (self.reach * step);
                let steep = ((rise.length() - 1.05) / 0.7).clamp(0.0, 1.0);
                let grain = value_noise(p * 9.0 + Vec2::splat(12.0), self.seed + 21);
                let green = shift(look.grass, ((grain - 0.5) * 34.0) as i16);
                let meadow = mix(look.sand, green, (h - 0.17) / 0.13);
                let layer = shift(look.cliff, ((h * 5.0).sin() * 9.0) as i16);
                let bare = mix(meadow, layer, steep * ((h - 0.2) / 0.3).clamp(0.0, 1.0));
                let cold = (h / self.high - look.snow + (grain - 0.5) * 0.16) / 0.10;
                let tint = mix(bare, [242, 247, 250], cold - steep * 0.5);
                corners.push((self.place(p), rgba(self.air(tint, look), 1.0)));
            }
        }
        let at = |ring: usize, spoke: usize| (ring * SPOKES + spoke % SPOKES) as u32;
        let mut triangles = Vec::new();
        for ring in 0..RINGS {
            for spoke in 0..SPOKES {
                let (a, d) = (at(ring, spoke), at(ring, spoke + 1));
                let (c, e) = (at(ring + 1, spoke), at(ring + 1, spoke + 1));
                if ring > 0 {
                    triangles.push([a, d, e]);
                }
                triangles.push([a, e, c]);
            }
        }
        b.smooth(&corners, &triangles);
    }

    fn plant(&self, b: &mut Batch, look: &Look) {
        let mut grain = Grain::new(self.seed.wrapping_mul(3_011) | 1);
        let mut left = look.trees * 5 / 2;
        for _ in 0..look.trees * 14 {
            if left == 0 {
                break;
            }
            let p = Vec2::from_angle(grain.span(0.0, TAU)) * grain.span(0.10, 0.80);
            let h = self.height(p);
            // Woods gather in patches on the lower slopes facing the harbor.
            let wood = value_noise(p * 3.4 + Vec2::splat(41.0), self.seed + 5);
            if h < 0.34 || h > self.high * look.snow.min(0.62) || wood < 0.46 || p.y < -0.35 {
                continue;
            }
            left -= 1;
            let at = self.place(p);
            let size = grain.span(0.15, 0.27);
            let tone = self.air(shift(look.leaves, grain.span(-12.0, 14.0) as i16), look);
            if look.slim {
                b.frustum(at - Vec3::Y * 0.05, size * 0.62, 0.0, size * 3.0, 7, tone);
            } else {
                // Two crowns, the upper one in the light, instead of a lone ball.
                b.gem(
                    at + Vec3::Y * size * 0.55,
                    size * 1.15,
                    size * 0.80,
                    size,
                    p.x,
                    shift(tone, -9),
                );
                b.gem(
                    at + v(size * 0.22, size * 1.15, 0.0),
                    size * 0.78,
                    size * 0.62,
                    size * 0.72,
                    p.y,
                    shift(tone, 8),
                );
            }
        }
    }

    /// A few small houses near the beach on the side facing the harbor.
    fn settle(&self, b: &mut Batch, look: &Look, region: Region) {
        let mut grain = Grain::new(self.seed.wrapping_mul(613) | 1);
        let (wall, top): (Tint, Tint) = match region {
            Region::Greece => ([250, 246, 236], [74, 140, 196]),
            Region::Rome => ([238, 212, 170], [204, 110, 78]),
            Region::Japan => ([240, 228, 200], [84, 100, 116]),
            Region::Nordic => ([176, 92, 74], [98, 92, 88]),
            Region::Oasis => ([244, 214, 166], [70, 158, 150]),
        };
        let middle = grain.span(1.2, 1.9);
        for i in 0..11 {
            // The village climbs from the beach in three uneven rows.
            let p = Vec2::from_angle(middle + (i as f32 - 5.0) * 0.105 + grain.span(-0.03, 0.03))
                * (0.80 - (i % 3) as f32 * 0.10);
            let at = self.place(p);
            let (w, h) = (grain.span(0.24, 0.38), grain.span(0.22, 0.42));
            let plaster = self.air(wall, look);
            let cover = self.air(shift(top, grain.span(-8.0, 10.0) as i16), look);
            b.slab(
                at + Vec3::Y * (h * 0.5 - 0.06),
                v(w, h + 0.12, w * 0.8),
                plaster,
            );
            // A door and a window are enough to read as a house from afar.
            let dark = mix(plaster, [64, 70, 86], 0.62);
            let front = w * 0.4 + 0.004;
            b.slab(
                at + v(-w * 0.18, 0.075, front),
                v(w * 0.20, 0.15, 0.01),
                dark,
            );
            b.slab(
                at + v(w * 0.20, h * 0.56, front),
                v(w * 0.18, w * 0.20, 0.01),
                dark,
            );
            if matches!(region, Region::Greece | Region::Oasis) {
                if i % 2 == 0 {
                    b.gem(at + Vec3::Y * h, w * 0.34, w * 0.32, w * 0.34, 0.0, cover);
                }
            } else {
                let y = at.y + h;
                let half = v(w * 0.62, 0.0, w * 0.52);
                let eave = |x: f32, z: f32| v(at.x + x * half.x, y - 0.02, at.z + z * half.z);
                let ridge = |x: f32| v(at.x + x * half.x, y + w * 0.42, at.z);
                b.face(
                    &[eave(-1.0, 1.0), eave(1.0, 1.0), ridge(1.0), ridge(-1.0)],
                    cover,
                );
                b.face(
                    &[eave(1.0, -1.0), eave(-1.0, -1.0), ridge(-1.0), ridge(1.0)],
                    cover,
                );
                b.face(&[eave(1.0, 1.0), eave(1.0, -1.0), ridge(1.0)], plaster);
                b.face(&[eave(-1.0, -1.0), eave(-1.0, 1.0), ridge(-1.0)], plaster);
            }
        }
    }
}

/// Everything on the horizon behind a harbor.
pub(super) fn horizon(b: &mut Batch, chapter: usize) {
    let region = Region::of(chapter);
    let look = look(region);
    let mut grain = Grain::new(715 + chapter as u32 * 123);
    let tall = match region {
        Region::Nordic => 1.55,
        Region::Japan => 1.25,
        Region::Oasis => 0.70,
        _ => 1.0,
    };
    let near = if region == Region::Rome { 11.0 } else { 0.0 };
    let turn = harbor_stage(chapter) as f32 * 1.7;
    for (i, (x, z, wide, high)) in [
        (-20.0, -14.2, 5.2, 2.9),
        (6.0, -17.0, 6.4, 3.8),
        (25.0, -14.5, 5.4, 3.0),
        (-9.0, -33.0, 11.0, 5.6),
        (45.0, -30.0, 12.0, 6.0),
        (-46.0, -30.0, 12.0, 5.4),
        (21.0, -43.0, 14.0, 7.4),
    ]
    .into_iter()
    .enumerate()
    {
        let at = v(
            x + (turn + i as f32 * 2.1).sin() * 2.4,
            0.0,
            z - near - grain.span(0.0, 2.0),
        );
        let reach = Vec2::new(wide * grain.span(0.95, 1.2), wide * grain.span(0.46, 0.54));
        let seed = chapter as u32 * 31 + i as u32 * 7 + 1;
        let isle = Isle::new(at, reach, high * tall, seed, &look);
        isle.sculpt(b, &look);
        isle.plant(b, &look);
        if i < 3 {
            isle.settle(b, &look, region);
        }
    }
}
