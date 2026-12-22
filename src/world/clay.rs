//! Soft sculpting: eggs and limbs that melt into each other like clay and come out as one
//! seamless skin. Nili, the animals and the clouds are made of it.

use bevy::prelude::*;

use super::mesh::{Batch, Finish, Tint};

#[derive(Clone, Copy)]
enum Shape {
    Egg {
        center: Vec3,
        radii: Vec3,
        turn: Quat,
    },
    Limb {
        a: Vec3,
        b: Vec3,
        start: f32,
        end: f32,
    },
}

impl Shape {
    /// Signed distance, close enough to exact near the surface.
    fn distance(self, p: Vec3) -> f32 {
        match self {
            Self::Egg {
                center,
                radii,
                turn,
            } => {
                let q = turn.inverse() * (p - center);
                let scaled = (q / radii).length();
                let slope = (q / (radii * radii)).length();
                if slope < 1e-5 {
                    return -radii.min_element();
                }
                scaled * (scaled - 1.0) / slope
            }
            Self::Limb { a, b, start, end } => {
                let line = b - a;
                let t = ((p - a).dot(line) / line.length_squared().max(1e-6)).clamp(0.0, 1.0);
                p.distance(a + line * t) - start.lerp(end, t)
            }
        }
    }

    fn bounds(self) -> (Vec3, Vec3) {
        match self {
            Self::Egg { center, radii, .. } => {
                let r = Vec3::splat(radii.max_element());
                (center - r, center + r)
            }
            Self::Limb { a, b, start, end } => {
                let r = Vec3::splat(start.max(end));
                (a.min(b) - r, a.max(b) + r)
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Part {
    shape: Shape,
    tint: Tint,
    /// How far the seam to the rest of the clay flows out.
    melt: f32,
    carve: bool,
}

/// Colour rubbed onto the finished skin, without changing its shape.
#[derive(Clone, Copy)]
struct Blush {
    center: Vec3,
    radii: Vec3,
    tint: Tint,
    strength: f32,
}

#[derive(Default)]
pub(crate) struct Clay {
    parts: Vec<Part>,
    blushes: Vec<Blush>,
}

impl Clay {
    pub(crate) fn egg(&mut self, center: Vec3, radii: Vec3, melt: f32, tint: Tint) -> &mut Self {
        self.turned_egg(center, radii, Quat::IDENTITY, melt, tint)
    }

    pub(crate) fn turned_egg(
        &mut self,
        center: Vec3,
        radii: Vec3,
        turn: Quat,
        melt: f32,
        tint: Tint,
    ) -> &mut Self {
        self.parts.push(Part {
            shape: Shape::Egg {
                center,
                radii,
                turn,
            },
            tint,
            melt,
            carve: false,
        });
        self
    }

    /// A rounded stick between two points with its own thickness at each end.
    pub(crate) fn limb(
        &mut self,
        a: Vec3,
        b: Vec3,
        (start, end): (f32, f32),
        melt: f32,
        tint: Tint,
    ) -> &mut Self {
        self.parts.push(Part {
            shape: Shape::Limb { a, b, start, end },
            tint,
            melt,
            carve: false,
        });
        self
    }

    /// Turns the part added last into a tool that presses into the clay.
    pub(crate) fn carve(&mut self) -> &mut Self {
        if let Some(part) = self.parts.last_mut() {
            part.carve = true;
        }
        self
    }

    pub(crate) fn blush(
        &mut self,
        center: Vec3,
        radii: Vec3,
        strength: f32,
        tint: Tint,
    ) -> &mut Self {
        self.blushes.push(Blush {
            center,
            radii,
            tint,
            strength,
        });
        self
    }

    fn field(&self, p: Vec3) -> f32 {
        let mut distance = 1e3_f32;
        for part in &self.parts {
            let d = part.shape.distance(p);
            let k = part.melt.max(1e-4);
            if part.carve {
                let h = (0.5 - 0.5 * (distance + d) / k).clamp(0.0, 1.0);
                distance = distance.lerp(-d, h) + k * h * (1.0 - h);
            } else {
                let h = (0.5 + 0.5 * (distance - d) / k).clamp(0.0, 1.0);
                distance = distance.lerp(d, h) - k * h * (1.0 - h);
            }
        }
        distance
    }

    /// The spot on the finished skin next to `p`, lifted by `above`.
    pub(crate) fn settle(&self, mut p: Vec3, above: f32) -> Vec3 {
        for _ in 0..12 {
            p -= self.slope(p, 0.004) * (self.field(p) - above) * 0.9;
        }
        p
    }

    fn slope(&self, p: Vec3, step: f32) -> Vec3 {
        let along = |axis: Vec3| self.field(p + axis * step) - self.field(p - axis * step);
        Vec3::new(along(Vec3::X), along(Vec3::Y), along(Vec3::Z)).normalize_or(Vec3::Y)
    }

    fn colour(&self, p: Vec3) -> Vec3 {
        let mut nearest = f32::MAX;
        for part in &self.parts {
            nearest = nearest.min(part.shape.distance(p).abs());
        }
        let mut sum = Vec3::ZERO;
        let mut weight = 0.0;
        for part in &self.parts {
            let away = part.shape.distance(p).abs() - nearest;
            // Narrow enough to keep a face readable, wide enough to show no edge.
            let w = (-away / (part.melt * 0.22).max(0.004)).exp();
            sum += Vec3::from_array(part.tint.map(f32::from)) * w;
            weight += w;
        }
        let mut colour = sum / weight.max(1e-6);
        for spot in &self.blushes {
            let away = ((p - spot.center) / spot.radii).length();
            let cover = 1.0 - ((away - 0.55) / 0.45).clamp(0.0, 1.0);
            let cover = cover * cover * (3.0 - 2.0 * cover) * spot.strength;
            colour = colour.lerp(Vec3::from_array(spot.tint.map(f32::from)), cover);
        }
        colour
    }

    /// Adds the finished skin to `batch`. `cell` is the size of its facets.
    pub(crate) fn fire(&self, batch: &mut Batch, cell: f32) {
        self.fire_with(batch, cell, |_, colour| colour);
    }

    /// As [`Self::fire`], with a last touch on every point's colour (0 to 255).
    pub(crate) fn fire_with(
        &self,
        batch: &mut Batch,
        cell: f32,
        touch: impl Fn(Vec3, Vec3) -> Vec3,
    ) {
        let solid = self.parts.iter().filter(|part| !part.carve);
        let (low, high) = solid
            .map(|part| {
                let (low, high) = part.shape.bounds();
                (low - part.melt * 0.3, high + part.melt * 0.3)
            })
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
            .unwrap_or_default();
        let margin = Vec3::splat(cell * 1.6);
        let origin = low - margin;
        let size = ((high - low + margin * 2.0) / cell).ceil().as_uvec3() + UVec3::ONE;
        let at = |x: u32, y: u32, z: u32| ((z * size.y + y) * size.x + x) as usize;
        let mut field = Vec::with_capacity((size.x * size.y * size.z) as usize);
        for z in 0..size.z {
            for y in 0..size.y {
                for x in 0..size.x {
                    field.push(self.field(origin + UVec3::new(x, y, z).as_vec3() * cell));
                }
            }
        }
        // Surface nets: one point in every cell the skin passes through.
        const NONE: u32 = u32::MAX;
        let mut points = vec![NONE; field.len()];
        let first = batch.vertices() as u32;
        let mut count = 0;
        for z in 0..size.z - 1 {
            for y in 0..size.y - 1 {
                for x in 0..size.x - 1 {
                    let corner = |i: u32| field[at(x + (i & 1), y + (i >> 1 & 1), z + (i >> 2))];
                    let inside = (0..8).filter(|&i| corner(i) < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let mut sum = Vec3::ZERO;
                    let mut edges = 0.0;
                    for i in 0..8_u32 {
                        for axis in 0..3 {
                            let j = i | 1 << axis;
                            let (a, b) = (corner(i), corner(j));
                            if i == j || (a < 0.0) == (b < 0.0) {
                                continue;
                            }
                            let mut p =
                                Vec3::new((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32);
                            p[axis] += a / (a - b);
                            sum += p;
                            edges += 1.0;
                        }
                    }
                    let mut p = origin + (UVec3::new(x, y, z).as_vec3() + sum / edges) * cell;
                    // One step onto the true surface, then the light it gets there.
                    let normal = self.slope(p, cell * 0.35);
                    p -= normal * self.field(p).clamp(-cell * 0.5, cell * 0.5);
                    let normal = self.slope(p, cell * 0.35);
                    let mut open = 1.0;
                    for (reach, share) in [(1.5, 0.30), (4.0, 0.34)] {
                        let reach = reach * cell.max(0.02);
                        let room = self.field(p + normal * reach) / reach;
                        open -= (1.0 - room.clamp(0.0, 1.0)) * share;
                    }
                    let colour = touch(p, self.colour(p)) * open.clamp(0.45, 1.0);
                    batch.point(p, normal, colour / 255.0);
                    points[at(x, y, z)] = first + count;
                    count += 1;
                }
            }
        }
        for z in 1..size.z - 1 {
            for y in 1..size.y - 1 {
                for x in 1..size.x - 1 {
                    let here = field[at(x, y, z)] < 0.0;
                    let edges = [
                        (at(x + 1, y, z), [(0, 0), (1, 0), (1, 1), (0, 1)], 0),
                        (at(x, y + 1, z), [(0, 0), (1, 0), (1, 1), (0, 1)], 1),
                        (at(x, y, z + 1), [(0, 0), (1, 0), (1, 1), (0, 1)], 2),
                    ];
                    for (next, ring, axis) in edges {
                        if here == (field[next] < 0.0) {
                            continue;
                        }
                        let quad = ring.map(|(u, w)| match axis {
                            0 => points[at(x, y - u, z - w)],
                            1 => points[at(x - w, y, z - u)],
                            _ => points[at(x - u, y - w, z)],
                        });
                        if quad.contains(&NONE) {
                            continue;
                        }
                        batch.patch(quad, here);
                    }
                }
            }
        }
    }

    pub(crate) fn mesh(&self, cell: f32, finish: Finish) -> Mesh {
        let mut batch = Batch::default();
        batch.with(finish, |batch| self.fire(batch, cell));
        batch.mesh()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

    #[test]
    fn clay_melts_into_one_closed_skin_that_faces_outward() {
        let mut clay = Clay::default();
        clay.egg(Vec3::ZERO, Vec3::new(0.4, 0.3, 0.3), 0.1, [200, 100, 100])
            .limb(Vec3::ZERO, Vec3::Y * 0.6, (0.12, 0.08), 0.1, [90, 90, 200])
            .egg(Vec3::Z * 0.3, Vec3::splat(0.08), 0.02, [10, 10, 10])
            .carve();
        let mesh = clay.mesh(0.04, Finish::Matte);
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no points");
        };
        let indices: Vec<usize> = mesh.indices().unwrap().iter().collect();
        let mut edges = std::collections::HashMap::new();
        let mut volume = 0.0;
        for triangle in indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(points[triangle[i]]));
            volume += a.dot(b.cross(c)) / 6.0;
            for i in 0..3 {
                let (p, q) = (triangle[i], triangle[(i + 1) % 3]);
                *edges.entry((p.min(q), p.max(q))).or_insert(0) += 1;
            }
        }
        // An ellipsoid of these radii alone holds 0.151.
        assert!((0.14..0.20).contains(&volume), "{volume}");
        assert!(edges.values().all(|&n| n == 2));
    }
}
