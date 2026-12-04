// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::track;

// Gaps leave the shops, shelter, bridge, and the final approach with their own silhouettes.
const AVENUES: [(f32, f32); 8] = [
    (172.0, 410.0),
    (466.0, 692.0),
    (883.0, 1_114.0),
    (1_256.0, 1_390.0),
    (1_734.0, 2_120.0),
    (2_382.0, 2_640.0),
    (2_979.0, 3_236.0),
    (3_538.0, 3_668.0),
];

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let bark_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.98,
        reflectance: 0.18,
        ..default()
    });
    let leaf_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::rgb(0.0015, 0.0030, 0.0012),
        perceptual_roughness: 0.93,
        reflectance: 0.18,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let soil_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 1.0,
        reflectance: 0.15,
        ..default()
    });

    let mut rng = StdRng::seed_from_u64(629_204);
    let variants: Vec<_> = (0..6)
        .map(|_| {
            let (bark, leaves) = tree_meshes(&mut rng);
            (meshes.add(bark), meshes.add(leaves))
        })
        .collect();

    for (start, end) in AVENUES {
        commands.spawn((
            Name::new("Earthen verge"),
            Mesh3d(meshes.add(verges(start, end))),
            MeshMaterial3d(soil_material.clone()),
            Transform::default(),
        ));
        for side in [-1.0_f32, 1.0] {
            let mut distance = start + rng.random_range(0.0..10.0);
            while distance < end {
                let (bark, leaves) = &variants[rng.random_range(0..variants.len())];
                let x = side * rng.random_range(6.55..8.6);
                // Models reach along +X. Turn each toward the road with a slightly different angle.
                let yaw = if side < 0.0 {
                    0.0
                } else {
                    std::f32::consts::PI
                };
                let yaw = yaw + rng.random_range(-0.48..0.48);
                let scale = Vec3::new(
                    rng.random_range(0.91..1.20),
                    rng.random_range(0.82..1.23),
                    rng.random_range(0.90..1.24),
                );
                let pose = track::place(
                    Transform::from_xyz(x, -0.09, -distance)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(scale),
                );
                commands.spawn((
                    Name::new("Village tree trunk"),
                    Mesh3d(bark.clone()),
                    MeshMaterial3d(bark_material.clone()),
                    pose,
                ));
                commands.spawn((
                    Name::new("Village tree canopy"),
                    Mesh3d(leaves.clone()),
                    MeshMaterial3d(leaf_material.clone()),
                    pose,
                ));
                distance += rng.random_range(11.0..23.0);
            }
        }
    }
}

fn tree_meshes(rng: &mut StdRng) -> (Mesh, Mesh) {
    let mut bark = ColoredMesh::default();
    let mut leaves = ColoredMesh::default();
    let root = Vec3::new(-0.16, -0.30, 0.0);
    let joint = Vec3::new(0.12, 3.1, rng.random_range(-0.45..0.45));
    let fork = Vec3::new(0.58, 5.15, joint.z + 0.35);
    bark.branch(root, joint, 0.58, 0.39);
    bark.branch(joint, fork, 0.42, 0.26);

    for (index, horizontal, rise) in [
        (0, Vec3::new(6.7, 0.0, 1.5), 3.1),
        (1, Vec3::new(4.2, 0.0, -3.6), 4.2),
        (2, Vec3::new(-2.4, 0.0, -1.5), 5.4),
        (3, Vec3::new(-3.1, 0.0, 2.7), 3.8),
        (4, Vec3::new(0.1, 0.0, 4.9), 3.9),
    ] {
        let start = if index % 2 == 0 { joint } else { fork };
        let tip = start + horizontal * rng.random_range(0.86..1.17) + Vec3::Y * rise;
        let elbow = start.lerp(tip, 0.53) + Vec3::Y * 0.68;
        bark.branch(start, elbow, 0.31, 0.17);
        bark.branch(elbow, tip, 0.19, 0.055);
        for side in [-1.0, 1.0] {
            let twig = elbow.lerp(tip, 0.61) + Vec3::new(0.15, 1.35, side * 1.87);
            bark.branch(elbow, twig, 0.13, 0.034);
            leaves.crown(twig + Vec3::Y * 0.53, Vec3::new(1.9, 1.16, 1.98), rng);
        }
        leaves.crown(tip + Vec3::Y * 0.57, Vec3::new(2.35, 1.3, 2.25), rng);
    }
    (bark.finish(), leaves.finish())
}

fn verges(start: f32, end: f32) -> Mesh {
    let mut verge = ColoredMesh::default();
    let segments = ((end - start) / 3.0).ceil() as usize;
    for side in [-1.0_f32, 1.0] {
        let row = |index: usize| {
            let z = (start + index as f32 * 3.0).min(end);
            let t = (z - start).min(end - z).min(12.0) / 12.0;
            let width = (4.8 + (z * 0.26 + side).sin() * 0.71) * t;
            let point = |offset| track::position(Vec3::new(side * offset, -0.026, -z));
            [point(3.98), point(3.98 + width * 0.56), point(3.98 + width)]
        };
        for index in 0..segments {
            let a = row(index);
            let b = row(index + 1);
            let warm = Color::srgb(0.156, 0.095, 0.053);
            let edge = crate::NIGHT_COLOR;
            for strip in 0..2 {
                let [c0, c1] = if strip == 0 {
                    [warm, warm]
                } else {
                    [warm, edge]
                };
                let first = [(a[strip], c0), (a[strip + 1], c1), (b[strip], c0)];
                let second = [(a[strip + 1], c1), (b[strip + 1], c1), (b[strip], c0)];
                for [a, b, c] in [first, second] {
                    if a.0 == b.0 || b.0 == c.0 {
                        continue;
                    }
                    if side > 0.0 {
                        verge.triangle([a, b, c]);
                    } else {
                        verge.triangle([a, c, b]);
                    }
                }
            }
        }
    }
    verge.finish()
}

#[derive(Default)]
struct ColoredMesh {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

impl ColoredMesh {
    fn triangle(&mut self, vertices: [(Vec3, Color); 3]) {
        for (position, color) in vertices {
            let color = color.to_linear();
            self.positions.push(position.to_array());
            self.colors.push([color.red, color.green, color.blue, 1.0]);
        }
    }

    fn branch(&mut self, from: Vec3, to: Vec3, base: f32, tip: f32) {
        const SIDES: usize = 10;
        let rotation = Quat::from_rotation_arc(Vec3::Y, (to - from).normalize());
        let radial = |side: usize| {
            let (sin, cos) = (side as f32 * std::f32::consts::TAU / SIDES as f32).sin_cos();
            rotation * Vec3::new(cos, 0.0, sin) * (1.0 + 0.11 * (side % 3) as f32)
        };
        for side in 0..SIDES {
            let a = radial(side);
            let b = radial((side + 1) % SIDES);
            let shade = [0.20, 0.26, 0.165, 0.24][side % 4];
            let color = Color::srgb(shade, shade * 0.68, shade * 0.44);
            self.triangle([
                (from + base * a, color),
                (to + tip * a, color),
                (from + base * b, color),
            ]);
            self.triangle([
                (from + base * b, color),
                (to + tip * a, color),
                (to + tip * b, color),
            ]);
        }
    }

    fn crown(&mut self, center: Vec3, radii: Vec3, rng: &mut StdRng) {
        const SIDES: usize = 12;
        const BANDS: usize = 6;
        let color =
            |variation: f32| Color::srgb(0.15 * variation, 0.25 * variation, 0.092 * variation);
        let mut rings = [[Vec3::ZERO; SIDES]; BANDS - 1];
        for (band, ring) in rings.iter_mut().enumerate() {
            let polar = (band + 1) as f32 * std::f32::consts::PI / BANDS as f32;
            let (latitude, vertical) = polar.sin_cos();
            for (side, point) in ring.iter_mut().enumerate() {
                let yaw =
                    (side as f32 + (band % 2) as f32 * 0.5) * std::f32::consts::TAU / SIDES as f32;
                let (sin, cos) = yaw.sin_cos();
                let ripple = rng.random_range(0.83..1.19);
                *point =
                    center + Vec3::new(cos * latitude, vertical, sin * latitude) * radii * ripple;
            }
        }
        for side in 0..SIDES {
            let next = (side + 1) % SIDES;
            let points = [
                [center + Vec3::Y * radii.y, rings[0][next], rings[0][side]],
                [
                    center - Vec3::Y * radii.y,
                    rings[BANDS - 2][side],
                    rings[BANDS - 2][next],
                ],
            ];
            for corners in points {
                self.triangle(corners.map(|point| (point, color(1.0))));
            }
            for band in 0..BANDS - 2 {
                let [a, b, c, d] = [
                    rings[band][side],
                    rings[band][next],
                    rings[band + 1][side],
                    rings[band + 1][next],
                ];
                let shade = color(rng.random_range(0.72..1.22));
                self.triangle([(a, shade), (b, shade), (c, shade)]);
                self.triangle([(b, shade), (d, shade), (c, shade)]);

                // Overlapping leaf sprays break up the crown's outline from the road.
                let outer = (a + b + c + d) * 0.25;
                for _ in 0..4 {
                    let anchor = outer.lerp(a, rng.random_range(0.0..1.0));
                    let radial = (anchor - center).normalize();
                    let axis = radial.cross(Vec3::Y).normalize_or_zero();
                    let tip = anchor + radial * rng.random_range(0.21..0.46)
                        - Vec3::Y * rng.random_range(0.02..0.28);
                    let width = axis * rng.random_range(0.10..0.20);
                    let shade = color(rng.random_range(0.80..1.30));
                    self.triangle([
                        (anchor - width, shade),
                        (anchor + width, shade),
                        (tip, shade),
                    ]);
                }
            }
        }
    }

    fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_computed_flat_normals()
    }
}
