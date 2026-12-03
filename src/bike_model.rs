use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) const WHEEL_RADIUS: f32 = 0.322;
pub(super) const STEERING_PIVOT: Vec3 = Vec3::new(0.0, 0.99, -0.52);
const FRONT_AXLE: Vec3 = Vec3::new(0.0, WHEEL_RADIUS, -0.75);
const REAR_AXLE: Vec3 = Vec3::new(0.0, WHEEL_RADIUS, 0.68);
pub(super) const WHEELBASE: f32 = REAR_AXLE.z - FRONT_AXLE.z;

pub(super) fn fork_angle(speed: f32, steering: f32) -> f32 {
    // The fork has a steering lock at low speed. Limit steering authority at
    // speed so a full key press still makes a small, controllable correction.
    let yaw_rate_limit = 0.55 / (1.0 + 0.09 * speed);
    let speed_limit = (WHEELBASE * yaw_rate_limit).atan2(speed);
    -steering * 26.0_f32.to_radians().min(speed_limit)
}

pub(super) type ModelPart = (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform);
pub(super) type Wheel = (Vec3, Vec<ModelPart>);

pub(super) struct ModelParts {
    pub(super) body: Vec<ModelPart>,
    pub(super) front_end: Vec<ModelPart>,
    pub(super) front_wheel: Wheel,
    pub(super) rear_wheel: Wheel,
}

pub(super) fn build(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> ModelParts {
    let block = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let rod = meshes.add(Cylinder::new(0.5, 1.0));
    let rounded = meshes.add(Sphere::new(1.0).mesh().ico(2).expect("valid bike mesh"));
    let tire = meshes.add(Torus::new(0.224, WHEEL_RADIUS));
    let rim = meshes.add(Torus::new(0.215, 0.244));

    let maroon = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.045, 0.10),
        emissive: LinearRgba::rgb(0.010, 0.001, 0.002),
        perceptual_roughness: 0.46,
        ..default()
    });
    let rubber = materials.add(Color::srgb(0.072, 0.076, 0.083));
    let seat = materials.add(Color::srgb(0.085, 0.069, 0.062));
    let frame = materials.add(Color::srgb(0.10, 0.11, 0.12));
    let metal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.65, 0.63, 0.58),
        metallic: 0.55,
        perceptual_roughness: 0.40,
        ..default()
    });
    let tail = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.024, 0.014),
        emissive: LinearRgba::rgb(2.3, 0.055, 0.017),
        ..default()
    });
    let lens = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.80, 0.60),
        emissive: LinearRgba::rgb(0.90, 0.56, 0.24),
        ..default()
    });

    let at = |x, y, z, sx, sy, sz| Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sz));
    let wheel_rotation = Quat::from_rotation_z(FRAC_PI_2);
    let wheel_height = WHEEL_RADIUS;
    let front_z = FRONT_AXLE.z;
    let rear_z = REAR_AXLE.z;

    let [front_wheel, rear_wheel] = [FRONT_AXLE, REAR_AXLE].map(|center| {
        let z = center.z;
        let mut wheel = Vec::new();
        let mut part =
            |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, mut pose: Transform| {
                pose.translation -= center;
                wheel.push((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), pose));
            };
        part(
            &tire,
            &rubber,
            Transform::from_translation(center)
                .with_rotation(wheel_rotation)
                .with_scale(Vec3::new(1.0, 1.26, 1.0)),
        );
        part(
            &rim,
            &metal,
            Transform::from_translation(center).with_rotation(wheel_rotation),
        );
        part(
            &rod,
            &metal,
            at(0.0, wheel_height, z, 0.124, 0.18, 0.124).with_rotation(wheel_rotation),
        );

        for i in 0..10 {
            let angle = i as f32 * TAU / 10.0;
            let (sin, cos) = angle.sin_cos();
            let offset = Vec3::new(0.0, cos, sin);
            part(
                &rod,
                &metal,
                tube(center + offset * 0.052, center + offset * 0.227, 0.010),
            );
        }
        (center, wheel)
    });

    let mut body = Vec::new();
    let mut front_end = Vec::new();
    let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, pose| {
        body.push((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), pose));
    };
    let mut front_part =
        |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, mut pose: Transform| {
            pose.translation -= STEERING_PIVOT;
            front_end.push((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), pose));
        };

    // Overlapping panels follow each wheel rather than using a flat mudguard.
    for (z, from, to) in [(front_z, -58.0_f32, 59.0_f32), (rear_z, -43.0, 81.0)] {
        for i in 0..11 {
            let angle = (from + (to - from) * i as f32 / 10.0).to_radians();
            let pose = at(
                0.0,
                wheel_height + 0.354 * angle.cos(),
                z + 0.354 * angle.sin(),
                0.179,
                0.025,
                0.090,
            )
            .with_rotation(Quat::from_rotation_x(angle));
            if z == front_z {
                front_part(&block, &maroon, pose);
            } else {
                part(&block, &maroon, pose);
            }
        }
    }

    // Tank, seat, side covers, engine and cooling fins.
    part(&rounded, &maroon, at(0.0, 0.91, -0.27, 0.188, 0.154, 0.30));
    part(&rod, &metal, at(0.0, 1.064, -0.22, 0.068, 0.015, 0.068));
    part(&rounded, &seat, at(0.0, 0.91, 0.33, 0.163, 0.069, 0.38));
    part(&block, &frame, at(0.0, 0.701, 0.24, 0.27, 0.27, 0.31));
    part(&rounded, &metal, at(0.0, 0.47, 0.025, 0.178, 0.142, 0.18));
    part(&block, &frame, at(0.0, 0.655, -0.15, 0.22, 0.24, 0.22));
    for i in 0..6 {
        part(
            &block,
            &metal,
            at(0.0, 0.553 + i as f32 * 0.030, -0.15, 0.255, 0.009, 0.24),
        );
    }

    // Twin rear shocks, fork legs and frame rails.
    for side in [-1.0, 1.0] {
        let x = side * 0.098;
        front_part(
            &rod,
            &metal,
            tube(
                Vec3::new(x, 0.34, front_z),
                STEERING_PIVOT + Vec3::X * x,
                0.040,
            ),
        );
        part(
            &rod,
            &metal,
            tube(Vec3::new(x, 0.35, rear_z), Vec3::new(x, 0.86, 0.46), 0.036),
        );
        part(
            &rod,
            &frame,
            tube(Vec3::new(x, 0.37, 0.45), Vec3::new(x, 0.86, -0.49), 0.046),
        );
        front_part(
            &rod,
            &metal,
            tube(
                Vec3::new(0.0, 1.025, -0.48),
                Vec3::new(side * 0.315, 1.115, -0.36),
                0.030,
            ),
        );
        front_part(
            &rod,
            &rubber,
            tube(
                Vec3::new(side * 0.30, 1.11, -0.37),
                Vec3::new(side * 0.403, 1.128, -0.32),
                0.048,
            ),
        );
    }
    part(
        &rod,
        &metal,
        tube(
            Vec3::new(0.16, 0.37, -0.16),
            Vec3::new(0.195, 0.36, 0.56),
            0.042,
        ),
    );
    part(
        &rod,
        &metal,
        tube(
            Vec3::new(0.195, 0.36, 0.50),
            Vec3::new(0.195, 0.38, 0.94),
            0.074,
        ),
    );

    let forward_lens = Quat::from_rotation_x(FRAC_PI_2);
    part(
        &rod,
        &metal,
        at(0.0, 0.985, -0.61, 0.23, 0.145, 0.23).with_rotation(forward_lens),
    );
    part(
        &rod,
        &lens,
        at(0.0, 0.985, -0.687, 0.197, 0.018, 0.197).with_rotation(forward_lens),
    );
    part(&block, &frame, at(0.0, 0.557, 1.01, 0.19, 0.17, 0.068));
    part(&rounded, &tail, at(0.0, 0.603, 1.053, 0.087, 0.044, 0.027));
    part(&block, &metal, at(0.0, 0.495, 1.051, 0.126, 0.044, 0.008));

    ModelParts {
        body,
        front_end,
        front_wheel,
        rear_wheel,
    }
}

fn tube(from: Vec3, to: Vec3, diameter: f32) -> Transform {
    let span = to - from;
    Transform::from_translation((from + to) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, span.normalize()))
        .with_scale(Vec3::new(diameter, span.length(), diameter))
}
