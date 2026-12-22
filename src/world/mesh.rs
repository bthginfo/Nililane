use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
};

pub type Tint = [u8; 3];

/// What the surface shader does with a face. It travels in the vertex alpha, which the
/// opaque materials do not use for anything else.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Finish {
    #[default]
    Matte,
    /// Leaves and grass; the amount is how far the wind may push them, 0 to 1.
    Sway(f32),
    /// Window panes that light up in the evening.
    Window,
    /// Flames and lamps that always shine.
    Flame,
    /// Soft hide and fur that let a little light through.
    Skin,
    /// Wet or polished things that mirror the light, such as eyes.
    Gloss,
    /// Lawn, soil and sand: the shader draws blades, flowers and pebbles into it.
    Ground,
}

impl Finish {
    /// Must match `finish` in `assets/shaders/surface.wgsl`.
    pub(super) fn alpha(self) -> f32 {
        match self {
            Self::Matte => 1.0,
            Self::Sway(amount) => 0.95 - amount.clamp(0.0, 1.0) * 0.40,
            Self::Window => 0.25,
            Self::Flame => 0.0,
            Self::Skin => 0.99,
            Self::Gloss => 0.98,
            Self::Ground => 0.9625,
        }
    }
}

#[derive(Default)]
pub struct Batch {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
    finish: Finish,
}

/// Panels longer than this get extra vertices, so baked shade can follow them.
const PANEL: f32 = 0.52;

impl Batch {
    fn paint(&self, tint: Tint) -> [f32; 4] {
        let [r, g, b] = tint;
        let mut color = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
        color[3] = self.finish.alpha();
        color
    }

    fn push(&mut self, position: Vec3, normal: Vec3, color: [f32; 4]) -> u32 {
        self.positions.push(position.to_array());
        self.normals.push(normal.to_array());
        self.colors.push(color);
        self.positions.len() as u32 - 1
    }

    /// Everything drawn inside `draw` gets the given finish.
    pub fn with(&mut self, finish: Finish, draw: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.finish, finish);
        draw(self);
        self.finish = before;
    }

    pub fn face(&mut self, vertices: &[Vec3], tint: Tint) {
        let color = self.paint(tint);
        let offset = self.positions.len() as u32;
        let norm = (vertices[1] - vertices[0])
            .cross(vertices[2] - vertices[0])
            .normalize_or_zero();
        for vertex in vertices {
            self.push(*vertex, norm, color);
        }
        for i in 1..vertices.len() as u32 - 1 {
            self.indices.extend([offset, offset + i, offset + i + 1]);
        }
    }

    /// A soft surface from shared corners: its normals flow from triangle to triangle.
    pub fn smooth(&mut self, corners: &[(Vec3, [f32; 4])], triangles: &[[u32; 3]]) {
        let mut normals = vec![Vec3::ZERO; corners.len()];
        for triangle in triangles {
            let [a, b, c] = triangle.map(|i| corners[i as usize].0);
            let normal = (b - a).cross(c - a);
            for &i in triangle {
                normals[i as usize] += normal;
            }
        }
        let first = self.positions.len() as u32;
        for ((point, color), normal) in corners.iter().zip(normals) {
            self.push(*point, normal.normalize_or(Vec3::Y), *color);
        }
        self.indices
            .extend(triangles.iter().flatten().map(|i| first + i));
    }

    /// A single point of a sculpted skin; `colour` is sRGB from 0 to 1.
    pub(super) fn point(&mut self, position: Vec3, normal: Vec3, colour: Vec3) {
        let colour = colour.clamp(Vec3::ZERO, Vec3::ONE);
        let mut paint = Color::srgb(colour.x, colour.y, colour.z)
            .to_linear()
            .to_f32_array();
        paint[3] = self.finish.alpha();
        self.push(position, normal, paint);
    }

    /// A facet between four points already in the batch.
    pub(super) fn patch(&mut self, corners: [u32; 4], forward: bool) {
        self.quad(corners, forward);
    }

    /// Adds everything from `other`, moved to `place`.
    pub fn stamp(&mut self, other: Self, place: Transform) {
        let first = self.positions.len() as u32;
        let turn = place.rotation;
        self.positions.extend(
            other
                .positions
                .iter()
                .map(|p| place.transform_point(Vec3::from_array(*p)).to_array()),
        );
        self.normals.extend(other.normals.iter().map(|n| {
            (turn * (Vec3::from_array(*n) / place.scale))
                .normalize_or(Vec3::Y)
                .to_array()
        }));
        self.colors.extend(other.colors);
        self.indices.extend(other.indices.iter().map(|i| first + i));
    }

    /// A flat, soft strip of cloth or leather. Every step names a spot and the way it faces.
    pub fn ribbon(&mut self, line: &[(Vec3, Vec3)], width: f32, tint: Tint) {
        let last = line.len() - 1;
        let color = self.paint(tint);
        let edge = self.paint(shift(tint, -22));
        let mut corners = Vec::with_capacity(line.len() * 4);
        for (i, &(p, out)) in line.iter().enumerate() {
            let along = line[(i + 1).min(last)].0 - line[i.saturating_sub(1)].0;
            let across = out.cross(along).normalize_or(Vec3::X) * width * 0.5;
            let out = out.normalize_or(Vec3::Z);
            corners.push((p - across - out * width * 0.10, edge));
            corners.push((p - across * 0.82 + out * width * 0.06, color));
            corners.push((p + across * 0.82 + out * width * 0.06, color));
            corners.push((p + across - out * width * 0.10, edge));
        }
        let mut triangles = Vec::new();
        for i in 0..last as u32 {
            for j in 0..3 {
                let a = i * 4 + j;
                triangles.extend([[a, a + 5, a + 1], [a, a + 4, a + 5]]);
            }
        }
        self.smooth(&corners, &triangles);
    }

    /// A pointed leaf with a middle rib, coloured on both sides.
    pub fn leaf(&mut self, root: Vec3, tip: Vec3, out: Vec3, width: f32, tint: Tint) {
        let side = (tip - root).cross(out).normalize_or(Vec3::X) * width * 0.5;
        let out = out.normalize_or(Vec3::Y) * width * 0.22;
        let bulge = root.lerp(tip, 0.42);
        let (left, right, rib) = (bulge - side - out, bulge + side - out, bulge + out * 0.4);
        let dark = shift(tint, -16);
        for (a, b, c, tone) in [
            (root, rib, left, tint),
            (rib, tip, left, tint),
            (root, right, rib, dark),
            (right, tip, rib, dark),
        ] {
            self.face(&[a, b, c], tone);
            self.face(&[a, c, b], shift(tone, -20));
        }
    }

    /// A round, seamless rope along `line`. A line that ends where it began is closed.
    pub fn cord(&mut self, line: &[Vec3], radius: f32, tint: Tint) {
        const SIDES: u32 = 8;
        let last = line.len() - 1;
        let closed = line[0].distance(line[last]) < 1e-4;
        let color = self.paint(tint);
        let first = self.positions.len() as u32;
        let mut across = Vec3::ZERO;
        for (i, &p) in line.iter().enumerate() {
            let before = if i > 0 {
                line[i - 1]
            } else if closed {
                line[last - 1]
            } else {
                p
            };
            let after = if i < last {
                line[i + 1]
            } else if closed {
                line[1]
            } else {
                p
            };
            let along = (after - before).normalize_or(Vec3::Y);
            // Carry the frame along, so the rope does not twist.
            across = if i == 0 {
                along.any_orthonormal_vector()
            } else {
                (across - along * across.dot(along)).normalize_or(along.any_orthonormal_vector())
            };
            let other = along.cross(across);
            for side in 0..SIDES {
                let a = side as f32 / SIDES as f32 * std::f32::consts::TAU;
                let out = across * a.cos() + other * a.sin();
                self.push(p + out * radius, out, color);
            }
        }
        for i in 0..last as u32 {
            for side in 0..SIDES {
                let next = (side + 1) % SIDES;
                let ring = first + i * SIDES;
                self.quad(
                    [
                        ring + side,
                        ring + next,
                        ring + SIDES + next,
                        ring + SIDES + side,
                    ],
                    true,
                );
            }
        }
        if !closed {
            for (p, out, ring, forward) in [
                (line[0], line[0] - line[1], first, false),
                (
                    line[last],
                    line[last] - line[last - 1],
                    first + last as u32 * SIDES,
                    true,
                ),
            ] {
                let out = out.normalize_or(Vec3::Y);
                let tip = self.push(p + out * radius * 0.7, out, color);
                for side in 0..SIDES {
                    let next = (side + 1) % SIDES;
                    if forward {
                        self.indices.extend([ring + side, ring + next, tip]);
                    } else {
                        self.indices.extend([ring + next, ring + side, tip]);
                    }
                }
            }
        }
    }

    /// Soft cloth around an upright body: `rings` are height, half width and half depth
    /// from the hem up, `folds` how many pleats and how deep. The colour depends on how
    /// far up (0 to 1) and around (in turns) a spot is.
    pub fn drape(
        &mut self,
        center: Vec3,
        rings: &[(f32, f32, f32)],
        (pleats, depth): (f32, f32),
        colour: impl Fn(f32, f32) -> Tint,
    ) {
        self.drape_with((44, 5), center, rings, (pleats, depth), colour);
    }

    /// The same cloth with a chosen number of points around and per ring.
    pub fn drape_with(
        &mut self,
        (around, steps): (usize, usize),
        center: Vec3,
        rings: &[(f32, f32, f32)],
        (pleats, depth): (f32, f32),
        colour: impl Fn(f32, f32) -> Tint,
    ) {
        use std::f32::consts::TAU;
        let rows = (rings.len() - 1) * steps;
        let at = |row: f32| {
            let i = (row.floor() as usize).min(rings.len() - 2);
            let t = row - i as f32;
            let (a, b) = (rings[i], rings[i + 1]);
            let before = rings[i.saturating_sub(1)];
            let after = rings[(i + 2).min(rings.len() - 1)];
            let curve = |p: f32, a: f32, b: f32, q: f32| {
                let (m, n) = ((b - p) * 0.5, (q - a) * 0.5);
                let (t2, t3) = (t * t, t * t * t);
                a * (2.0 * t3 - 3.0 * t2 + 1.0)
                    + m * (t3 - 2.0 * t2 + t)
                    + b * (3.0 * t2 - 2.0 * t3)
                    + n * (t3 - t2)
            };
            v(
                curve(before.1, a.1, b.1, after.1),
                a.0 + (b.0 - a.0) * t,
                curve(before.2, a.2, b.2, after.2),
            )
        };
        let mut corners = Vec::with_capacity((rows + 1) * (around + 1) + around + 1);
        for row in 0..=rows {
            let up = row as f32 / rows as f32;
            let ring = at(row as f32 / steps as f32);
            for i in 0..=around {
                let turn = (i % around) as f32 / around as f32;
                let a = turn * TAU;
                // Pleats hang deepest at the hem and vanish at the neck.
                let fold = (a * pleats).cos() + 0.4 * (a * (pleats * 1.7).round() + 1.0).sin();
                let out = 1.0 + fold * depth * (1.0 - up).powf(0.7) / ring.x.max(0.1);
                let p = center + v(a.cos() * ring.x * out, ring.y, a.sin() * ring.z * out);
                let dark = (fold.min(0.0) * 16.0 * (1.0 - up)) as i16;
                corners.push((p, self.paint(shift(colour(up, turn), dark))));
            }
        }
        // The hem turns inward, so nobody looks through the cloth from below.
        for i in 0..=around {
            let (p, _) = corners[i];
            let inner = center + (p - center) * v(0.86, 1.0, 0.86) + Vec3::Y * 0.03;
            corners.push((inner, self.paint(shift(colour(0.0, 0.0), -60))));
        }
        let wide = around as u32 + 1;
        let mut triangles = Vec::new();
        for row in 0..rows as u32 {
            for i in 0..around as u32 {
                let a = row * wide + i;
                triangles.extend([[a, a + wide, a + wide + 1], [a, a + wide + 1, a + 1]]);
            }
        }
        let inside = (rows as u32 + 1) * wide;
        for i in 0..around as u32 {
            let (a, b) = (inside + i, i);
            triangles.extend([[a, b, b + 1], [a, b + 1, a + 1]]);
        }
        let first = self.positions.len();
        self.smooth(&corners, &triangles);
        // Close the seam where the cloth meets itself.
        for row in 0..=rows {
            let (a, b) = (
                first + row * (around + 1),
                first + row * (around + 1) + around,
            );
            let normal = (Vec3::from_array(self.normals[a]) + Vec3::from_array(self.normals[b]))
                .normalize_or(Vec3::Y)
                .to_array();
            self.normals[a] = normal;
            self.normals[b] = normal;
        }
    }

    pub fn vertices(&self) -> usize {
        self.positions.len()
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    pub fn slab(&mut self, origin: Vec3, size: Vec3, tint: Tint) {
        self.block(origin, size, Quat::IDENTITY, tint);
    }

    /// A box with rounded edges. The bevels reuse the corners of the six faces, so the
    /// edges catch the light without costing any more vertices than a hard box.
    pub fn block(&mut self, origin: Vec3, size: Vec3, tilt: Quat, tint: Tint) {
        let half = (size * 0.5).abs();
        let bevel = (half.min_element() * 0.42).min(0.026);
        let inner = half - Vec3::splat(bevel);
        let color = self.paint(tint);
        // Corner index of every face, by the sign bits x, y, z of the corner.
        let mut corners = [[0_u32; 3]; 8];
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        for axis in 0..3 {
            let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
            for positive in [false, true] {
                let sign = if positive { 1.0 } else { -1.0 };
                let normal = tilt * (axes[axis] * sign);
                let cells = |length: f32, across: f32| {
                    if length > PANEL * 1.4 && across > 0.24 {
                        ((length / PANEL).round() as u32).clamp(1, 7)
                    } else {
                        1
                    }
                };
                let (nu, nw) = (cells(size[u], size[w]), cells(size[w], size[u]));
                let first = self.positions.len() as u32;
                for j in 0..=nw {
                    for i in 0..=nu {
                        let mut p = Vec3::ZERO;
                        p[axis] = half[axis] * sign;
                        p[u] = inner[u] * (i as f32 / nu as f32 * 2.0 - 1.0);
                        p[w] = inner[w] * (j as f32 / nw as f32 * 2.0 - 1.0);
                        self.push(origin + tilt * p, normal, color);
                    }
                }
                let at = |i: u32, j: u32| first + j * (nu + 1) + i;
                for j in 0..nw {
                    for i in 0..nu {
                        let quad = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                        self.quad(quad, positive);
                    }
                }
                for (i, bit_u) in [(0, 0), (nu, 1 << u)] {
                    for (j, bit_w) in [(0, 0), (nw, 1 << w)] {
                        let corner = bit_u | bit_w | usize::from(positive) << axis;
                        corners[corner][axis] = at(i, j);
                    }
                }
            }
        }
        if bevel < 0.004 {
            // Too thin to see a bevel; close the hairline gaps with the face corners.
            for (corner, indices) in corners.iter().enumerate() {
                let sign = |bit: usize| if corner >> bit & 1 == 1 { 1.0 } else { -1.0 };
                let point = origin + tilt * (half * v(sign(0), sign(1), sign(2)));
                for &index in indices {
                    self.positions[index as usize] = point.to_array();
                }
            }
            return;
        }
        for along in 0..3 {
            let (a, c) = ((along + 1) % 3, (along + 2) % 3);
            for side_a in 0..2_usize {
                for side_c in 0..2_usize {
                    let low = side_a << a | side_c << c;
                    let high = low | 1 << along;
                    let quad = [
                        corners[low][a],
                        corners[high][a],
                        corners[high][c],
                        corners[low][c],
                    ];
                    self.quad(quad, side_a != side_c);
                }
            }
        }
        for (corner, [x, y, z]) in corners.into_iter().enumerate() {
            if corner.count_ones() % 2 == 1 {
                self.indices.extend([x, y, z]);
            } else {
                self.indices.extend([x, z, y]);
            }
        }
    }

    fn quad(&mut self, [a, b, c, d]: [u32; 4], forward: bool) {
        if forward {
            self.indices.extend([a, b, c, a, c, d]);
        } else {
            self.indices.extend([a, c, b, a, d, c]);
        }
    }

    pub fn beam(&mut self, a: Vec3, b: Vec3, width: f32, tint: Tint) {
        let d = b - a;
        self.block(
            (a + b) * 0.5,
            Vec3::new(width, d.length(), width),
            Quat::from_rotation_arc(Vec3::Y, d.normalize_or_zero()),
            tint,
        );
    }

    /// A turned shape: smooth and round from seven sides on, faceted below that.
    pub fn frustum(&mut self, p: Vec3, base: f32, ring: f32, h: f32, sides: usize, tint: Tint) {
        let color = self.paint(tint);
        let round = sides >= 7;
        let sides = match base.max(ring) {
            _ if !round => sides,
            r if r > 0.26 => sides.max(18),
            r if r > 0.10 => sides.max(12),
            _ => sides,
        };
        let spoke = |i: usize| {
            let a = (i as f32 / sides as f32) * std::f32::consts::TAU;
            v(a.cos(), 0.0, a.sin())
        };
        let lean = base - ring;
        if !round {
            for i in 0..sides {
                let (s, e) = (spoke(i), spoke(i + 1));
                self.face(
                    &[
                        p + s * base,
                        p + s * ring + Vec3::Y * h,
                        p + e * ring + Vec3::Y * h,
                        p + e * base,
                    ],
                    tint,
                );
            }
            if ring > 0.001 {
                let top: Vec<_> = (0..sides)
                    .rev()
                    .map(|i| p + spoke(i) * ring + Vec3::Y * h)
                    .collect();
                self.face(&top, tint);
            }
            return;
        }
        let bevel = if ring > 0.02 {
            (ring * 0.22).min(h * 0.32).min(0.022)
        } else {
            0.0
        };
        let n = sides as u32;
        let first = self.positions.len() as u32;
        for i in 0..sides {
            let normal = (spoke(i) * h + Vec3::Y * lean).normalize_or(Vec3::Y);
            self.push(p + spoke(i) * base, normal, color);
        }
        let shoulder = ring + lean * (bevel / h.max(0.001));
        for i in 0..sides {
            let normal = (spoke(i) * h + Vec3::Y * lean).normalize_or(Vec3::Y);
            self.push(
                p + spoke(i) * shoulder + Vec3::Y * (h - bevel),
                normal,
                color,
            );
        }
        for i in 0..n {
            let next = (i + 1) % n;
            let quad = [first + i, first + n + i, first + n + next, first + next];
            self.quad(quad, true);
        }
        if ring > 0.001 {
            let cap = self.positions.len() as u32;
            for i in 0..sides {
                self.push(p + spoke(i) * (ring - bevel) + Vec3::Y * h, Vec3::Y, color);
            }
            for i in 0..n {
                let next = (i + 1) % n;
                self.quad([first + n + i, cap + i, cap + next, first + n + next], true);
            }
            for i in 1..n - 1 {
                self.indices.extend([cap, cap + i + 1, cap + i]);
            }
        }
    }

    /// A smooth, slightly shaded egg: the rounded building block for food, fur and pots.
    pub fn gem(&mut self, p: Vec3, width: f32, height: f32, depth: f32, spin: f32, tint: Tint) {
        let size = width.max(height).max(depth);
        let (segments, rings) = match size {
            s if s < 0.055 => (6, 2),
            s if s < 0.13 => (8, 3),
            s if s < 0.34 => (11, 5),
            _ => (14, 6),
        };
        let radii = v(width, height, depth) * 0.96;
        self.ball(p, radii, spin, segments, rings, |_, up| {
            shift(tint, (up * 11.0) as i16)
        });
    }

    fn ball(
        &mut self,
        p: Vec3,
        radii: Vec3,
        spin: f32,
        segments: u32,
        rings: u32,
        tint: impl Fn(Vec3, f32) -> Tint,
    ) {
        // The outline is turned by `spin` while the radii stay on the axes, as every
        // caller expects from an upright, axis-aligned shape.
        let dot = |batch: &mut Self, direction: Vec3| {
            let color = batch.paint(tint(direction, direction.y));
            let normal = (direction / radii.max(Vec3::splat(0.001))).normalize_or(Vec3::Y);
            batch.push(p + direction * radii, normal, color)
        };
        let bottom = dot(self, Vec3::NEG_Y);
        for ring in 1..=rings {
            let a = (ring as f32 / (rings + 1) as f32 - 0.5) * std::f32::consts::PI;
            for i in 0..segments {
                let turn = i as f32 / segments as f32 * std::f32::consts::TAU + spin;
                dot(self, v(turn.cos() * a.cos(), a.sin(), turn.sin() * a.cos()));
            }
        }
        let top = dot(self, Vec3::Y);
        let at = |ring: u32, i: u32| bottom + 1 + ring * segments + i % segments;
        for i in 0..segments {
            self.indices.extend([bottom, at(0, i), at(0, i + 1)]);
            for ring in 0..rings - 1 {
                let quad = [
                    at(ring, i),
                    at(ring + 1, i),
                    at(ring + 1, i + 1),
                    at(ring, i + 1),
                ];
                self.quad(quad, true);
            }
            self.indices
                .extend([at(rings - 1, i), top, at(rings - 1, i + 1)]);
        }
    }

    /// A turned body with a flowing outline of (height, radius) steps, such as domes
    /// and jars. The normals follow the outline, so no rings show.
    pub fn lathe(
        &mut self,
        p: Vec3,
        outline: &[(f32, f32)],
        sides: u32,
        tint: impl Fn(f32) -> Tint,
    ) {
        let first = self.positions.len() as u32;
        let height = outline.last().map_or(1.0, |(y, _)| *y).max(0.001);
        for (i, &(y, r)) in outline.iter().enumerate() {
            let (y0, r0) = outline[i.saturating_sub(1)];
            let (y1, r1) = outline[(i + 1).min(outline.len() - 1)];
            let color = self.paint(tint(y / height));
            for side in 0..sides {
                let a = side as f32 / sides as f32 * std::f32::consts::TAU;
                let spoke = v(a.cos(), 0.0, a.sin());
                let normal = (spoke * (y1 - y0) + Vec3::Y * (r0 - r1)).normalize_or(Vec3::Y);
                self.push(p + spoke * r + Vec3::Y * y, normal, color);
            }
        }
        for ring in 0..outline.len() as u32 - 1 {
            for side in 0..sides {
                let next = (side + 1) % sides;
                let at = |ring: u32, side: u32| first + ring * sides + side;
                self.quad(
                    [
                        at(ring, side),
                        at(ring + 1, side),
                        at(ring + 1, next),
                        at(ring, next),
                    ],
                    true,
                );
            }
        }
        if let Some(&(y, r)) = outline.last()
            && r > 0.004
        {
            let color = self.paint(tint(1.0));
            let cap = self.positions.len() as u32;
            for side in 0..sides {
                let a = side as f32 / sides as f32 * std::f32::consts::TAU;
                self.push(p + v(a.cos() * r, y, a.sin() * r), Vec3::Y, color);
            }
            for i in 1..sides - 1 {
                self.indices.extend([cap, cap + i + 1, cap + i]);
            }
        }
    }

    /// A column shaft whose flutes are painted into it.
    pub fn fluted(&mut self, p: Vec3, base: f32, top: f32, h: f32, tint: Tint) {
        const POINTS: u32 = 24;
        let first = self.positions.len() as u32;
        for (y, r) in [(0.0, base), (h, top)] {
            for i in 0..POINTS {
                let a = i as f32 / POINTS as f32 * std::f32::consts::TAU;
                let ridge = i % 2 == 0;
                let spoke = v(a.cos(), 0.0, a.sin());
                let color = self.paint(shift(tint, if ridge { 5 } else { -30 }));
                let r = if ridge { r } else { r * 0.90 };
                self.push(p + spoke * r + Vec3::Y * y, spoke, color);
            }
        }
        for i in 0..POINTS {
            let next = (i + 1) % POINTS;
            self.quad(
                [
                    first + i,
                    first + POINTS + i,
                    first + POINTS + next,
                    first + next,
                ],
                true,
            );
        }
    }

    /// One layer of fir branches: a jagged, drooping skirt that is dark underneath and
    /// brightens towards the tips.
    pub fn tier(&mut self, p: Vec3, radius: f32, h: f32, spin: f32, tint: Tint) {
        let points: u32 = if radius < 0.16 { 7 } else { 9 };
        let count = points * 2;
        let sway = (radius * 0.55).clamp(0.05, 0.4);
        self.with(Finish::Sway(sway), |b| {
            let spoke = |i: u32| {
                let a = i as f32 / count as f32 * std::f32::consts::TAU + spin;
                v(a.cos(), 0.0, a.sin())
            };
            let slope = |s: Vec3| (s * h + Vec3::Y * radius * 1.25).normalize_or(Vec3::Y);
            let top = b.paint(shift(tint, 12));
            let apex = b.push(p + Vec3::Y * h, Vec3::Y, top);
            let middle = b.positions.len() as u32;
            for i in 0..count {
                let tip = i % 2 == 0;
                let color = b.paint(shift(tint, if tip { 4 } else { -14 }));
                let reach = radius * if tip { 0.47 } else { 0.38 };
                b.push(
                    p + spoke(i) * reach + Vec3::Y * h * 0.40,
                    slope(spoke(i)),
                    color,
                );
            }
            let rim = b.positions.len() as u32;
            for i in 0..count {
                let tip = i % 2 == 0;
                let uneven = if i % 4 == 0 { 1.0 } else { 0.90 };
                let color = b.paint(shift(tint, if tip { 20 } else { -24 }));
                let (reach, y) = if tip {
                    (radius * uneven, -0.06)
                } else {
                    (radius * 0.68, 0.10)
                };
                b.push(
                    p + spoke(i) * reach + Vec3::Y * h * y,
                    slope(spoke(i)),
                    color,
                );
            }
            let dark = b.paint(shift(tint, -44));
            let under = b.push(p + Vec3::Y * h * 0.16, Vec3::NEG_Y, dark);
            let below = b.positions.len() as u32;
            for i in 0..count {
                let point = Vec3::from_array(b.positions[(rim + i) as usize]);
                b.push(point, Vec3::NEG_Y, dark);
            }
            for i in 0..count {
                let next = (i + 1) % count;
                b.indices.extend([middle + i, apex, middle + next]);
                b.quad([rim + i, middle + i, middle + next, rim + next], true);
                b.indices.extend([under, below + i, below + next]);
            }
        });
    }

    /// A chiselled boulder with flat facets and uneven sides.
    pub fn rock(&mut self, p: Vec3, width: f32, height: f32, depth: f32, spin: f32, tint: Tint) {
        let mut grain =
            Grain::new((p.x * 733.0 + p.z * 1931.0 + width * 5051.0 + spin * 97.0).to_bits() | 1);
        const SIDES: usize = 8;
        let levels = [(-0.72, 0.80), (-0.12, 1.0), (0.46, 0.80), (0.84, 0.42)];
        let mut rows = [[Vec3::ZERO; SIDES]; 4];
        for (row, (y, r)) in rows.iter_mut().zip(levels) {
            for (i, point) in row.iter_mut().enumerate() {
                let a = i as f32 / SIDES as f32 * std::f32::consts::TAU + spin;
                let r = r * grain.span(0.84, 1.04);
                let y = y + grain.span(-0.10, 0.10);
                *point = p + v(a.cos() * width * r, y * height, a.sin() * depth * r);
            }
        }
        let top = p + v(
            width * grain.span(-0.12, 0.12),
            height,
            depth * grain.span(-0.12, 0.12),
        );
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            for (row, shade) in [(0, -11), (1, 0), (2, 9)] {
                let (low, high) = (rows[row], rows[row + 1]);
                let shade = shade + grain.span(-5.0, 5.0) as i16;
                self.face(&[low[i], high[i], low[j]], shift(tint, shade));
                self.face(&[low[j], high[i], high[j]], shift(tint, shade + 4));
            }
            self.face(&[rows[3][i], top, rows[3][j]], shift(tint, 14));
        }
    }

    /// A tuft of foliage: a dark core wrapped in loose leaves that all share the round
    /// light of the crown, so the tree reads soft and full instead of like a ball.
    pub fn leaves(&mut self, p: Vec3, width: f32, height: f32, depth: f32, spin: f32, tint: Tint) {
        let radii = v(width, height, depth);
        let size = radii.max_element();
        let sway = (size * 1.1).clamp(0.12, 0.62);
        self.with(Finish::Sway(sway), |b| {
            let (segments, rings) = if size < 0.2 { (7, 3) } else { (10, 4) };
            b.ball(p, radii * 0.80, spin, segments, rings, |_, up| {
                shift(tint, (up * 17.0) as i16 - 17)
            });
            let count = ((size * 74.0) as usize).clamp(12, 40);
            let mut grain = Grain::new((spin.to_bits() ^ (p.x * 517.0 + p.y * 89.0).to_bits()) | 1);
            for i in 0..count {
                // Even spiral over the crown; the shaded underside needs fewer leaves.
                let up = 1.0 - (i as f32 + 0.5) / count as f32 * 1.62;
                let a = i as f32 * 2.399_963 + spin;
                let flat = (1.0 - up * up).max(0.0).sqrt();
                let out = v(a.cos() * flat, up, a.sin() * flat);
                let normal = (out / radii).normalize_or(Vec3::Y);
                let along = normal.any_orthonormal_vector();
                let turn = Quat::from_axis_angle(normal, grain.span(0.0, std::f32::consts::TAU));
                let along = turn * along;
                let side = normal.cross(along);
                let center = p + out * radii * grain.span(0.80, 0.90);
                let reach = size * grain.span(0.25, 0.37);
                let lift = normal * reach * 0.42;
                let light = (up * 15.0 + grain.span(-10.0, 13.0)) as i16;
                let color = b.paint(shift(tint, light));
                let dark = b.paint(shift(tint, light - 15));
                let soft = |d: Vec3| (normal * 1.5 + d).normalize();
                let tail = b.push(center - along * reach * 0.75, soft(-along * 0.3), dark);
                let left = b.push(center + side * reach * 0.52 + lift * 0.5, soft(side), color);
                let tip = b.push(center + along * reach + lift, soft(along), color);
                let right = b.push(
                    center - side * reach * 0.52 + lift * 0.5,
                    soft(-side),
                    color,
                );
                // `side` is normal x along, so this order faces outward.
                b.indices.extend([tail, tip, left, tail, right, tip]);
            }
        });
    }
}

/// Bakes soft ambient shade into the vertex colours: corners, eaves and the foot of a
/// wall get darker because less sky reaches them. The mesh is entered into a coarse
/// grid and every vertex looks around in a dozen directions. `ground` adds the floor
/// at y = 0 as another thing that takes light away.
pub fn bake_shade(mut mesh: Mesh, strength: f32, ground: bool) -> Mesh {
    let (Some(VertexAttributeValues::Float32x3(positions)), Some(Indices::U32(indices))) =
        (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.indices())
    else {
        return mesh;
    };
    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        return mesh;
    };
    let points: Vec<Vec3> = positions.iter().map(|&p| Vec3::from_array(p)).collect();
    if points.is_empty() {
        return mesh;
    }
    let low = points.iter().copied().reduce(Vec3::min).unwrap();
    let high = points.iter().copied().reduce(Vec3::max).unwrap();
    let span = high - low;
    let cell = (span.max_element() / 150.0).max(0.062);
    let size = ((span / cell).ceil().as_uvec3() + UVec3::splat(3)).min(UVec3::splat(200));
    let index = |p: Vec3| {
        let q = ((p - low) / cell + Vec3::ONE).floor();
        let inside = q.cmpge(Vec3::ZERO).all() && q.cmplt(size.as_vec3()).all();
        inside.then(|| {
            let q = q.as_uvec3();
            (q.x + size.x * (q.y + size.y * q.z)) as usize
        })
    };
    let mut solid = vec![false; (size.x * size.y * size.z) as usize];
    for triangle in indices.chunks_exact(3) {
        let [a, b, c] = [triangle[0], triangle[1], triangle[2]].map(|i| points[i as usize]);
        let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
        let steps = ((longest / (cell * 0.8)).ceil() as u32).clamp(1, 220);
        for i in 0..=steps {
            for j in 0..=steps - i {
                let (s, t) = (i as f32 / steps as f32, j as f32 / steps as f32);
                if let Some(at) = index(a + (b - a) * s + (c - a) * t) {
                    solid[at] = true;
                }
            }
        }
    }
    const RAYS: usize = 14;
    let directions: [Vec3; RAYS] = std::array::from_fn(|i| {
        let y = 1.0 - (i as f32 + 0.5) / RAYS as f32 * 2.0;
        let a = i as f32 * 2.399_963;
        let r = (1.0 - y * y).sqrt();
        v(a.cos() * r, y, a.sin() * r)
    });
    let light: Vec<f32> = points
        .iter()
        .zip(normals)
        .map(|(&p, &normal)| {
            let normal = Vec3::from_array(normal);
            let start = p + normal * cell * 1.75;
            let (mut blocked, mut total) = (0.0, 0.0);
            for direction in directions {
                let facing = direction.dot(normal);
                if facing < 0.12 {
                    continue;
                }
                total += facing;
                for step in 0..5 {
                    let reach = cell * (0.6 + step as f32 * 1.55);
                    let q = start + direction * reach;
                    let hit = (ground && q.y < -0.01) || index(q).is_some_and(|at| solid[at]);
                    if hit {
                        blocked += facing * (1.0 - step as f32 * 0.15);
                        break;
                    }
                }
            }
            1.0 - strength * blocked / f32::max(total, 0.001)
        })
        .collect();
    if let Some(VertexAttributeValues::Float32x4(colors)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for (color, light) in colors.iter_mut().zip(light) {
            // Shade is never plain grey: it keeps a little more blue than red.
            color[0] *= light;
            color[1] *= light.powf(0.93);
            color[2] *= light.powf(0.82);
        }
    }
    mesh
}

/// A vertex colour with a free alpha, which the sea uses for the distance to the shore.
pub fn rgba(tint: Tint, alpha: f32) -> [f32; 4] {
    let [r, g, b] = tint;
    let mut color = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
    color[3] = alpha;
    color
}

pub fn mix(a: Tint, b: Tint, t: f32) -> Tint {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8)
}

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub fn shift(tint: Tint, brightness: i16) -> Tint {
    tint.map(|c| (i16::from(c) + brightness).clamp(0, 255) as u8)
}

pub struct Grain(u32);

impl Grain {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    pub fn get(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn span(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangles(mesh: &Mesh) -> Vec<([Vec3; 3], [Vec3; 3])> {
        let read = |attribute| match mesh.attribute(attribute) {
            Some(VertexAttributeValues::Float32x3(values)) => values
                .iter()
                .map(|&n| Vec3::from_array(n))
                .collect::<Vec<_>>(),
            _ => panic!("missing attribute"),
        };
        let points = read(Mesh::ATTRIBUTE_POSITION);
        let normals = read(Mesh::ATTRIBUTE_NORMAL);
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("missing indices");
        };
        indices
            .chunks_exact(3)
            .map(|t| {
                let at = |i: usize| t[i] as usize;
                (
                    [points[at(0)], points[at(1)], points[at(2)]],
                    [normals[at(0)], normals[at(1)], normals[at(2)]],
                )
            })
            .collect()
    }

    /// Back faces are culled, so a wrongly wound triangle would be a hole in the model.
    #[test]
    fn every_shape_faces_outward() {
        const TINT: Tint = [180, 140, 90];
        type Draw = fn(&mut Batch);
        let shapes: [(&str, Draw); 12] = [
            ("block", |b| {
                b.slab(v(1.0, 2.0, 3.0), v(1.0, 0.6, 0.4), TINT)
            }),
            ("panel", |b| {
                b.block(
                    Vec3::ZERO,
                    v(2.6, 1.9, 0.5),
                    Quat::from_euler(EulerRot::YXZ, 0.4, 0.8, 0.2),
                    TINT,
                )
            }),
            ("thin", |b| {
                b.beam(Vec3::ZERO, v(0.3, 1.0, 0.2), 0.012, TINT)
            }),
            ("prism", |b| b.frustum(Vec3::ZERO, 0.3, 0.2, 0.5, 5, TINT)),
            ("barrel", |b| b.frustum(Vec3::ZERO, 0.3, 0.2, 0.5, 9, TINT)),
            ("cone", |b| b.frustum(Vec3::ZERO, 0.3, 0.0, 0.5, 9, TINT)),
            ("gem", |b| b.gem(Vec3::ZERO, 0.4, 0.3, 0.2, 0.7, TINT)),
            ("rock", |b| b.rock(Vec3::ZERO, 0.7, 0.4, 0.6, 0.7, TINT)),
            ("leaves", |b| b.leaves(Vec3::ZERO, 0.5, 0.4, 0.5, 0.7, TINT)),
            ("tier", |b| b.tier(Vec3::ZERO, 0.6, 0.8, 0.2, TINT)),
            ("fluted", |b| b.fluted(Vec3::ZERO, 0.2, 0.18, 1.2, TINT)),
            ("lathe", |b| {
                b.lathe(
                    Vec3::ZERO,
                    &[(0.0, 0.2), (0.2, 0.5), (0.5, 0.3), (0.6, 0.02)],
                    12,
                    |_| TINT,
                )
            }),
        ];
        for (name, draw) in shapes {
            let mut batch = Batch::default();
            draw(&mut batch);
            let mesh = bake_shade(batch.mesh(), 0.7, false);
            let mut seen = 0;
            for (points, normals) in triangles(&mesh) {
                let facing = (points[1] - points[0]).cross(points[2] - points[0]);
                if facing.length() < 1e-7 {
                    continue;
                }
                seen += 1;
                let smooth = normals.iter().copied().sum::<Vec3>();
                assert!(
                    facing.normalize().dot(smooth.normalize()) > 0.0,
                    "{name}: {points:?} faces {facing:?} but shades as {smooth:?}"
                );
            }
            assert!(seen > 0, "{name}");
        }
    }

    #[test]
    fn finishes_survive_the_trip_through_the_vertex_alpha() {
        let alpha: Vec<f32> = [
            Finish::Matte,
            Finish::Sway(0.02),
            Finish::Sway(1.0),
            Finish::Window,
            Finish::Flame,
        ]
        .map(Finish::alpha)
        .to_vec();
        // The shader tells them apart at 0.97, 0.45 and 0.12.
        assert!(alpha[0] > 0.97);
        assert!((0.45..0.97).contains(&alpha[1]) && (0.45..0.97).contains(&alpha[2]));
        assert!((0.12..0.45).contains(&alpha[3]));
        assert!(alpha[4] < 0.12);
    }
}
