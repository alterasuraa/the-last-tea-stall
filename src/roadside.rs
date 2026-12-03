use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use super::{ROAD_END, track};

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ground = materials.add(Color::srgb(0.075, 0.090, 0.074));
    let road_samples = (0..=(-ROAD_END / 20.0).ceil() as usize)
        .map(|i| track::position(Vec3::new(0.0, 0.0, -20.0 * i as f32)));
    let (min, max) = road_samples.fold((Vec3::ZERO, Vec3::ZERO), |(min, max), position| {
        (min.min(position), max.max(position))
    });
    let size = max - min;
    let center = (min + max) * 0.5;
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(size.x + 360.0, 0.1, size.z + 240.0))),
        MeshMaterial3d(ground),
        Transform::from_xyz(center.x, -0.12, center.z),
    ));

    let column = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    spawn_palms(&mut commands, &mut meshes, &mut materials);

    let pole = materials.add(Color::srgb(0.20, 0.20, 0.17));
    let bulb = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.77, 0.45),
        emissive: LinearRgba::rgb(1.9, 1.05, 0.38),
        ..default()
    });

    for (i, distance) in [
        62.0, 144.0, 305.0, 515.0, 596.0, 765.0, 907.0, 1_035.0, 1_223.0, 1_415.0, 1_501.0,
        1_654.0, 1_872.0, 2_029.0, 2_188.0, 2_381.0, 2_531.0, 2_805.0, 2_990.0, 3_204.0, 3_324.0,
        3_519.0, 3_667.0, 3_748.0,
    ]
    .into_iter()
    .enumerate()
    {
        let z = -distance;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let x = side * 5.6;
        let head_x = side * 4.25;
        for (center, size, material) in [
            (Vec3::new(x, 2.2, z), Vec3::new(0.16, 4.54, 0.16), &pole),
            (
                Vec3::new(side * 4.97, 4.42, z),
                Vec3::new(1.45, 0.10, 0.10),
                &pole,
            ),
            (
                Vec3::new(head_x, 4.39, z),
                Vec3::new(0.40, 0.15, 0.28),
                &pole,
            ),
            (
                Vec3::new(head_x, 4.30, z),
                Vec3::new(0.31, 0.05, 0.20),
                &bulb,
            ),
        ] {
            commands.spawn((
                Mesh3d(column.clone()),
                MeshMaterial3d(material.clone()),
                super::track::place(Transform::from_translation(center).with_scale(size)),
            ));
        }

        commands.spawn((
            SpotLight {
                color: Color::srgb(1.0, 0.78, 0.49),
                intensity: 5_000.0,
                range: 16.0,
                inner_angle: 0.36,
                outer_angle: 0.79,
                ..default()
            },
            Transform::from_translation(super::track::position(Vec3::new(head_x, 4.26, z)))
                .looking_at(
                    super::track::position(Vec3::new(side * 1.5, 0.0, z)),
                    Vec3::Z,
                ),
        ));
    }
}

fn spawn_palms(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let trunk = meshes.add(Cylinder::new(0.5, 1.0));
    let frond = meshes.add(palm_frond());
    let bark = materials.add(Color::srgb(0.24, 0.19, 0.14));
    let foliage = materials.add(StandardMaterial {
        base_color: Color::srgb(0.13, 0.24, 0.13),
        emissive: LinearRgba::rgb(0.006, 0.017, 0.008),
        perceptual_roughness: 0.88,
        double_sided: true,
        cull_mode: None,
        ..default()
    });

    // The first two palms frame the road, with a few uneven groups farther on.
    let palms: [(f32, f32, f32); 12] = [
        (-6.4, 24.0, 12.0),
        (7.0, 32.0, 15.0),
        (-8.3, 45.0, 16.5),
        (6.6, 102.0, 14.5),
        (9.4, 116.0, 18.0),
        (-6.6, 132.0, 13.5),
        (-7.1, 206.0, 16.0),
        (-9.5, 219.0, 19.0),
        (6.5, 232.0, 14.0),
        (7.2, 315.0, 17.5),
        (-6.4, 352.0, 13.5),
        (-8.1, 366.0, 16.0),
    ];

    let groves = [
        460.0, 928.0, 1_385.0, 1_808.0, 2_263.0, 2_730.0, 3_222.0, 3_610.0,
    ];
    let extra = groves
        .into_iter()
        .enumerate()
        .flat_map(|(group, distance)| {
            let side = if group % 2 == 0 { -1.0 } else { 1.0 };
            [
                (side * 6.8, distance, 14.0),
                (side * 10.7, distance + 11.0, 18.0),
                (-side * 7.4, distance + 34.0, 15.5),
            ]
        });
    for (i, (x, distance, height)) in palms.into_iter().chain(extra).enumerate() {
        if distance > -ROAD_END - 48.0 {
            continue;
        }

        let base = Vec3::new(x, -0.07, -distance);
        let lean = Vec3::new(-x.signum() * (1.65 + (i % 3) as f32 * 0.38), 0.0, 0.8);
        let mut start = base;
        for segment in 0..6 {
            let progress = (segment + 1) as f32 / 6.0;
            let end = base + Vec3::Y * height * progress + lean * progress * progress;
            let direction = end - start;
            let width = 0.52 - 0.25 * progress;
            commands.spawn((
                Mesh3d(trunk.clone()),
                MeshMaterial3d(bark.clone()),
                Transform::from_translation(super::track::position((start + end) * 0.5))
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, direction.normalize()))
                    .with_scale(Vec3::new(width, direction.length() + 0.05, width)),
            ));
            start = end;
        }

        for leaf in 0..9 {
            let yaw = leaf as f32 * std::f32::consts::TAU / 9.0 + i as f32 * 1.62;
            let spread = 0.90 + ((leaf + i * 3) % 5) as f32 * 0.08;
            let lift = if leaf % 3 == 0 { -0.38 } else { 0.06 };
            commands.spawn((
                Mesh3d(frond.clone()),
                MeshMaterial3d(foliage.clone()),
                Transform::from_translation(super::track::position(start))
                    .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(lift))
                    .with_scale(Vec3::new(spread, spread, spread)),
            ));
        }
    }
}

fn palm_frond() -> Mesh {
    let spine = |t: f32| Vec3::new(0.0, 2.6 * t - 4.5 * t * t, 5.0 * t);
    let mut vertices = Vec::<[f32; 3]>::new();

    for leaf in 0..12 {
        let t = leaf as f32 / 12.0;
        let next = (leaf + 1) as f32 / 12.0;
        let a = spine(t);
        let b = spine(next);
        let rib = Vec3::X * (0.072 - t * 0.06);
        vertices.extend([a - rib, b, a + rib, a + rib, b, b + rib].map(|vertex| vertex.to_array()));

        let width = 1.05 * (std::f32::consts::PI * (0.12 + t * 0.88)).sin();
        for side in [-1.0, 1.0] {
            let tip =
                spine((t + 0.15).min(1.03)) + Vec3::new(side * width, -0.12 - width * 0.24, 0.0);
            let root = spine(t + 0.025);
            let keel = root.lerp(tip, 0.46) + Vec3::Y * 0.045;
            vertices.extend([a, keel, root, root, keel, tip].map(|vertex| vertex.to_array()));
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
    .with_computed_flat_normals()
}
