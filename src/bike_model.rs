// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use bevy::math::VectorSpace;

pub(super) const WHEEL_RADIUS: f32 = 0.322;
pub(super) const STEERING_PIVOT: Vec3 = Vec3::new(0.0, 0.99, -0.52);
pub(super) const AUX_FOG_MOUNT: Vec3 = Vec3::new(0.190, 0.845, -0.635);
pub(super) const SPEEDO_PIVOT: Vec3 = Vec3::new(0.0, 1.135, -0.515);
pub(super) const SPEEDO_TILT: f32 = 0.85;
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

pub(super) const SPEEDO_START_ANGLE: f32 = 2.25;
pub(super) const SPEEDO_SWEEP: f32 = 4.50;
pub(super) const SPEEDO_MAX_KMH: f32 = 160.0;

pub(super) fn tail_lamp_colors(ignition_on: bool, braking: bool) -> (Color, LinearRgba) {
    if !ignition_on {
        (Color::srgb(0.42, 0.025, 0.015), LinearRgba::ZERO)
    } else if braking {
        (
            Color::srgb(0.95, 0.06, 0.025),
            LinearRgba::rgb(9.5, 0.28, 0.06),
        )
    } else {
        (
            Color::srgb(0.68, 0.03, 0.015),
            LinearRgba::rgb(1.1, 0.04, 0.012),
        )
    }
}

pub(super) fn dial_colors(ignition_on: bool) -> (Color, LinearRgba) {
    if ignition_on {
        (
            Color::srgb(0.84, 0.80, 0.71),
            LinearRgba::rgb(0.16, 0.115, 0.055),
        )
    } else {
        (Color::srgb(0.76, 0.72, 0.64), LinearRgba::ZERO)
    }
}

pub(super) fn odo_digit_colors(ignition_on: bool) -> (Color, LinearRgba) {
    if ignition_on {
        (
            Color::srgb(0.92, 0.90, 0.86),
            LinearRgba::rgb(0.24, 0.20, 0.13),
        )
    } else {
        (Color::srgb(0.82, 0.80, 0.76), LinearRgba::ZERO)
    }
}

pub(super) fn neutral_telltale_colors(active: bool) -> (Color, LinearRgba) {
    if active {
        (
            Color::srgb(0.16, 0.82, 0.28),
            LinearRgba::rgb(0.18, 1.45, 0.30),
        )
    } else {
        (Color::srgb(0.09, 0.38, 0.16), LinearRgba::ZERO)
    }
}

pub(super) fn indicator_colors(lit: bool) -> (Color, LinearRgba) {
    if lit {
        (
            Color::srgb(0.95, 0.42, 0.02),
            LinearRgba::rgb(7.5, 2.2, 0.06),
        )
    } else {
        (Color::srgb(0.62, 0.24, 0.015), LinearRgba::ZERO)
    }
}

pub(super) fn telltale_colors(lit: bool) -> (Color, LinearRgba) {
    if lit {
        (
            Color::srgb(0.96, 0.56, 0.06),
            LinearRgba::rgb(2.4, 0.95, 0.06),
        )
    } else {
        (
            Color::srgb(0.32, 0.19, 0.04),
            LinearRgba::rgb(0.015, 0.008, 0.002),
        )
    }
}

pub(super) fn high_beam_telltale_colors(active: bool) -> (Color, LinearRgba) {
    if active {
        (
            Color::srgb(0.18, 0.52, 1.0),
            LinearRgba::rgb(0.28, 0.95, 2.6),
        )
    } else {
        (Color::srgb(0.09, 0.23, 0.48), LinearRgba::ZERO)
    }
}

pub(super) fn fog_lens_colors(active: bool) -> (Color, LinearRgba) {
    if active {
        (
            Color::srgb(0.98, 0.92, 0.78),
            LinearRgba::rgb(4.2, 3.4, 2.1),
        )
    } else {
        (Color::srgb(0.18, 0.18, 0.17), LinearRgba::ZERO)
    }
}

pub(super) fn fog_telltale_colors(active: bool) -> (Color, LinearRgba) {
    if active {
        (
            Color::srgb(0.14, 0.88, 0.36),
            LinearRgba::rgb(0.18, 1.8, 0.42),
        )
    } else {
        (Color::srgb(0.08, 0.34, 0.16), LinearRgba::ZERO)
    }
}

pub(super) type ModelPart = (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform);
pub(super) type Wheel = (Vec3, Vec<ModelPart>);
pub(super) type OdometerSegmentPart = (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform, usize, u8);

#[derive(Resource)]
pub(super) struct LampMaterials {
    pub(super) tail_lamp: Handle<StandardMaterial>,
    pub(super) left_indicator: Handle<StandardMaterial>,
    pub(super) right_indicator: Handle<StandardMaterial>,
    pub(super) telltale_indicator: Handle<StandardMaterial>,
    pub(super) high_beam_telltale: Handle<StandardMaterial>,
    pub(super) neutral_telltale: Handle<StandardMaterial>,
    pub(super) fog_lens: Handle<StandardMaterial>,
    pub(super) fog_telltale: Handle<StandardMaterial>,
    pub(super) dial: Handle<StandardMaterial>,
    pub(super) odo_digit: Handle<StandardMaterial>,
}

pub(super) struct ModelParts {
    pub(super) body: Vec<ModelPart>,
    pub(super) front_end: Vec<ModelPart>,
    pub(super) speedo_needle: Vec<ModelPart>,
    pub(super) odometer_segments: Vec<OdometerSegmentPart>,
    pub(super) front_wheel: Wheel,
    pub(super) rear_wheel: Wheel,
    pub(super) lamps: LampMaterials,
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
    let speedo_bezel = meshes.add(Torus::new(0.049, 0.057));
    let speedo_inner_ring = meshes.add(Torus::new(0.0475, 0.0505));
    let indicator_rib = meshes.add(Torus::new(0.019, 0.022));

    let maroon = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.045, 0.10),
        emissive: LinearRgba::rgb(0.010, 0.001, 0.002),
        metallic: 0.15,
        perceptual_roughness: 0.34,
        reflectance: 0.55,
        ..default()
    });
    let rubber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.062, 0.066, 0.072),
        perceptual_roughness: 0.88,
        reflectance: 0.08,
        ..default()
    });
    let seat = materials.add(Color::srgb(0.085, 0.069, 0.062));
    let frame = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.11, 0.12),
        perceptual_roughness: 0.62,
        ..default()
    });
    let metal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.65, 0.63, 0.58),
        metallic: 0.55,
        perceptual_roughness: 0.40,
        ..default()
    });
    let chrome = materials.add(StandardMaterial {
        base_color: Color::srgb(0.78, 0.76, 0.72),
        metallic: 0.90,
        perceptual_roughness: 0.18,
        ..default()
    });
    let (tail_base, tail_emissive) = tail_lamp_colors(false, false);
    let tail_lamp = materials.add(StandardMaterial {
        base_color: tail_base,
        emissive: tail_emissive,
        perceptual_roughness: 0.25,
        ..default()
    });
    let (ind_base, ind_emissive) = indicator_colors(false);
    let left_indicator = materials.add(StandardMaterial {
        base_color: ind_base,
        emissive: ind_emissive,
        perceptual_roughness: 0.28,
        ..default()
    });
    let right_indicator = materials.add(StandardMaterial {
        base_color: ind_base,
        emissive: ind_emissive,
        perceptual_roughness: 0.28,
        ..default()
    });
    let (tt_base, tt_emissive) = telltale_colors(false);
    let telltale_indicator = materials.add(StandardMaterial {
        base_color: tt_base,
        emissive: tt_emissive,
        perceptual_roughness: 0.45,
        ..default()
    });
    let switch_red = materials.add(Color::srgb(0.68, 0.12, 0.08));
    let lens = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.80, 0.60),
        emissive: LinearRgba::rgb(0.90, 0.56, 0.24),
        ..default()
    });
    let (dial_base, dial_emissive) = dial_colors(false);
    let dial = materials.add(StandardMaterial {
        base_color: dial_base,
        emissive: dial_emissive,
        perceptual_roughness: 0.78,
        ..default()
    });
    let dial_ink = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.10, 0.10),
        perceptual_roughness: 0.85,
        ..default()
    });
    let odo_window = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.06, 0.065),
        perceptual_roughness: 0.80,
        ..default()
    });
    let (odo_base, odo_emissive) = odo_digit_colors(false);
    let odo_digit = materials.add(StandardMaterial {
        base_color: odo_base,
        emissive: odo_emissive,
        perceptual_roughness: 0.7,
        ..default()
    });
    let (hb_base, hb_emissive) = high_beam_telltale_colors(false);
    let highbeam_blue = materials.add(StandardMaterial {
        base_color: hb_base,
        emissive: hb_emissive,
        perceptual_roughness: 0.45,
        ..default()
    });
    let (n_base, n_emissive) = neutral_telltale_colors(false);
    let neutral_green = materials.add(StandardMaterial {
        base_color: n_base,
        emissive: n_emissive,
        perceptual_roughness: 0.45,
        ..default()
    });
    let (fl_base, fl_emissive) = fog_lens_colors(false);
    let fog_lens = materials.add(StandardMaterial {
        base_color: fl_base,
        emissive: fl_emissive,
        perceptual_roughness: 0.22,
        reflectance: 0.65,
        ..default()
    });
    let (ft_base, ft_emissive) = fog_telltale_colors(false);
    let fog_telltale = materials.add(StandardMaterial {
        base_color: ft_base,
        emissive: ft_emissive,
        perceptual_roughness: 0.45,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.92, 0.90, 0.85, 0.10),
        perceptual_roughness: 0.12,
        reflectance: 0.85,
        alpha_mode: AlphaMode::Blend,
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

    // Teardrop maroon fuel tank, metallic cap, knee pads, seat, engine and cooling fins.
    part(
        &rounded,
        &maroon,
        at(0.0, 0.925, -0.29, 0.186, 0.138, 0.27),
    );
    part(
        &rounded,
        &maroon,
        at(0.0, 0.905, -0.13, 0.125, 0.105, 0.17),
    );
    for side in [-1.0_f32, 1.0] {
        part(
            &rounded,
            &maroon,
            at(side * 0.052, 0.922, -0.37, 0.145, 0.128, 0.185),
        );
        part(
            &rounded,
            &rubber,
            at(side * 0.168, 0.875, -0.21, 0.022, 0.052, 0.125)
                .with_rotation(Quat::from_rotation_y(side * 0.14)),
        );
        part(
            &block,
            &chrome,
            at(side * 0.174, 0.944, -0.28, 0.010, 0.008, 0.105)
                .with_rotation(Quat::from_rotation_y(side * 0.10)),
        );
    }
    part(&rod, &chrome, at(0.0, 1.062, -0.22, 0.072, 0.010, 0.072));
    part(&rod, &chrome, at(0.0, 1.071, -0.22, 0.058, 0.013, 0.058));
    part(&block, &frame, at(0.0, 1.079, -0.22, 0.012, 0.005, 0.022));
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

    // Twin rear shocks, fork legs, curved Bullet handlebars, grips, levers and cables.
    front_part(
        &rod,
        &chrome,
        tube(
            Vec3::new(-0.075, 1.050, -0.470),
            Vec3::new(0.075, 1.050, -0.470),
            0.026,
        ),
    );
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.098;
        front_part(
            &rod,
            &chrome,
            tube(
                Vec3::new(x, 0.34, front_z),
                STEERING_PIVOT + Vec3::X * x,
                0.040,
            ),
        );
        front_part(
            &rod,
            &chrome,
            tube(
                Vec3::new(side * 0.052, 0.995, -0.505),
                Vec3::new(side * 0.055, 1.048, -0.472),
                0.024,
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

        let bar_points = [
            Vec3::new(side * 0.075, 1.050, -0.470),
            Vec3::new(side * 0.155, 1.085, -0.445),
            Vec3::new(side * 0.245, 1.112, -0.395),
            Vec3::new(side * 0.305, 1.118, -0.365),
        ];
        for segment in bar_points.windows(2) {
            front_part(&rod, &chrome, tube(segment[0], segment[1], 0.025));
            front_part(
                &rounded,
                &chrome,
                Transform::from_translation(segment[0]).with_scale(Vec3::splat(0.0125)),
            );
        }

        // Ribbed rubber grip + flange + chrome bar-end.
        let grip_start = Vec3::new(side * 0.305, 1.118, -0.365);
        let grip_end = Vec3::new(side * 0.402, 1.124, -0.322);
        front_part(&rod, &rubber, tube(grip_start, grip_end, 0.035));
        front_part(
            &rod,
            &rubber,
            tube(grip_start, grip_start.lerp(grip_end, 0.08), 0.047),
        );
        for rib in 1..=6 {
            let t = 0.18 + rib as f32 * 0.12;
            front_part(
                &rod,
                &rubber,
                tube(
                    grip_start.lerp(grip_end, t),
                    grip_start.lerp(grip_end, t + 0.045),
                    0.040,
                ),
            );
        }
        front_part(
            &rod,
            &chrome,
            tube(
                grip_end,
                Vec3::new(side * 0.410, 1.1245, -0.3185),
                0.037,
            ),
        );

        // Switch housing & button detail.
        front_part(
            &block,
            &frame,
            at(side * 0.278, 1.115, -0.378, 0.044, 0.042, 0.046),
        );
        front_part(
            &block,
            if side < 0.0 { &chrome } else { &switch_red },
            at(side * 0.278, 1.119, -0.353, 0.010, 0.010, 0.006),
        );

        // Clutch (left) and front brake (right) lever + perch.
        front_part(
            &block,
            &frame,
            at(side * 0.258, 1.113, -0.394, 0.022, 0.022, 0.026),
        );
        let lever_points = [
            Vec3::new(side * 0.260, 1.110, -0.408),
            Vec3::new(side * 0.322, 1.112, -0.402),
            Vec3::new(side * 0.382, 1.116, -0.368),
        ];
        for segment in lever_points.windows(2) {
            front_part(&rod, &chrome, tube(segment[0], segment[1], 0.010));
        }
        front_part(
            &rounded,
            &chrome,
            Transform::from_translation(lever_points[2]).with_scale(Vec3::splat(0.010)),
        );

        // Control cable routing down into the steering head.
        let cable_points = [
            Vec3::new(side * 0.258, 1.106, -0.405),
            Vec3::new(side * 0.165, 1.070, -0.485),
            Vec3::new(side * 0.095, 1.015, -0.535),
            Vec3::new(side * 0.065, 0.900, -0.560),
        ];
        for segment in cable_points.windows(2) {
            front_part(&rod, &rubber, tube(segment[0], segment[1], 0.008));
        }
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
    // Rear fender bracket, rectangular tail/brake lamp with rounded corners, and number plate.
    part(&block, &frame, at(0.0, 0.557, 1.01, 0.19, 0.17, 0.068));
    part(&block, &frame, at(0.0, 0.598, 1.036, 0.092, 0.050, 0.030));
    for cx in [-0.041_f32, 0.041] {
        for cy in [0.578_f32, 0.618] {
            part(
                &rounded,
                &frame,
                at(cx, cy, 1.038, 0.008, 0.008, 0.014),
            );
        }
    }
    part(&block, &chrome, at(0.0, 0.598, 1.050, 0.094, 0.052, 0.006));
    part(&block, &tail_lamp, at(0.0, 0.598, 1.056, 0.080, 0.040, 0.012));
    part(&rounded, &tail_lamp, at(0.0, 0.598, 1.058, 0.038, 0.019, 0.009));
    part(&block, &metal, at(0.0, 0.495, 1.051, 0.126, 0.044, 0.008));

    // Four classic round amber turn indicators (front near headlamp, rear near tail lamp).
    let mut spawn_indicator = |is_front: bool, side: f32, mat: &Handle<StandardMaterial>| {
        let (stalk_inner, head_center, dir) = if is_front {
            (
                Vec3::new(side * 0.115, 0.960, -0.595),
                Vec3::new(side * 0.205, 0.960, -0.595),
                -1.0_f32,
            )
        } else {
            (
                Vec3::new(side * 0.095, 0.598, 1.012),
                Vec3::new(side * 0.185, 0.598, 1.012),
                1.0_f32,
            )
        };
        let mut emit = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, mut pose: Transform| {
            if is_front {
                pose.translation -= STEERING_PIVOT;
                front_end.push((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), pose));
            } else {
                body.push((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), pose));
            }
        };
        emit(&rod, &frame, tube(stalk_inner, head_center, 0.016));
        emit(
            &rod,
            &frame,
            Transform::from_translation(head_center + Vec3::Z * (dir * 0.006))
                .with_rotation(forward_lens)
                .with_scale(Vec3::new(0.048, 0.042, 0.048)),
        );
        emit(
            &rounded,
            &frame,
            Transform::from_translation(head_center - Vec3::Z * (dir * 0.014))
                .with_scale(Vec3::new(0.023, 0.023, 0.018)),
        );
        emit(
            &indicator_rib,
            &chrome,
            Transform::from_translation(head_center + Vec3::Z * (dir * 0.026))
                .with_rotation(forward_lens),
        );
        emit(
            &rounded,
            mat,
            Transform::from_translation(head_center + Vec3::Z * (dir * 0.030))
                .with_scale(Vec3::new(0.022, 0.022, 0.018)),
        );
        emit(
            &indicator_rib,
            mat,
            Transform::from_translation(head_center + Vec3::Z * (dir * 0.038))
                .with_rotation(forward_lens)
                .with_scale(Vec3::splat(0.84)),
        );
    };
    spawn_indicator(true, -1.0, &left_indicator);
    spawn_indicator(true, 1.0, &right_indicator);
    spawn_indicator(false, -1.0, &left_indicator);
    spawn_indicator(false, 1.0, &right_indicator);

    // Compact aftermarket 2x2 LED auxiliary fog lamps mounted symmetrically below the front indicators.
    for side in [-1.0_f32, 1.0] {
        let mount = Vec3::new(side * AUX_FOG_MOUNT.x, AUX_FOG_MOUNT.y, AUX_FOG_MOUNT.z);
        let stalk_start = Vec3::new(side * 0.105, 0.865, -0.595);
        let stalk_end = Vec3::new(mount.x, 0.865, mount.z);
        let mut emit_front = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, mut pose: Transform| {
            pose.translation -= STEERING_PIVOT;
            front_end.push((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), pose));
        };
        emit_front(&rod, &metal, tube(stalk_start, stalk_end, 0.011));
        emit_front(
            &block,
            &metal,
            at(mount.x, 0.855, mount.z, 0.014, 0.026, 0.014),
        );
        // Rounded-square black housing.
        emit_front(
            &block,
            &frame,
            at(mount.x, mount.y, mount.z, 0.056, 0.056, 0.044),
        );
        for cx in [-0.024_f32, 0.024] {
            for cy in [-0.024_f32, 0.024] {
                emit_front(
                    &rod,
                    &frame,
                    Transform::from_translation(mount + Vec3::new(cx, cy, 0.0))
                        .with_rotation(forward_lens)
                        .with_scale(Vec3::new(0.014, 0.044, 0.014)),
                );
            }
        }
        // 2x2 circular LED lens elements on the front face.
        for dx in [-0.013_f32, 0.013] {
            for dy in [-0.013_f32, 0.013] {
                emit_front(
                    &rod,
                    &fog_lens,
                    Transform::from_translation(mount + Vec3::new(dx, dy, -0.022))
                        .with_rotation(forward_lens)
                        .with_scale(Vec3::new(0.019, 0.006, 0.019)),
                );
            }
        }
    }

    // Vintage Royal Enfield Bullet analogue speedometer (0-160 km/h, odometer, 3 telltales).
    let speedo_tilt = Quat::from_rotation_x(SPEEDO_TILT);
    let mut speedo_part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, local: Transform| {
        let mut pose = Transform::from_translation(SPEEDO_PIVOT).with_rotation(speedo_tilt) * local;
        pose.translation -= STEERING_PIVOT;
        front_end.push((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), pose));
    };
    speedo_part(&rod, &frame, at(0.0, -0.004, 0.0, 0.108, 0.030, 0.108));
    speedo_part(&speedo_bezel, &chrome, Transform::from_xyz(0.0, 0.013, 0.0));
    speedo_part(&speedo_inner_ring, &frame, Transform::from_xyz(0.0, 0.0138, 0.0));
    speedo_part(&rod, &dial, at(0.0, 0.011, 0.0, 0.096, 0.004, 0.096));

    // Segmented outer speed scale + major (0..160 by 20) and intermediate (10..150) tick marks.
    for step in 0..=16 {
        let angle = SPEEDO_START_ANGLE - step as f32 / 16.0 * SPEEDO_SWEEP;
        let major = step % 2 == 0;
        let (width, length, radial) = if major {
            (0.0020, 0.0075, -0.0405)
        } else {
            (0.0012, 0.0045, -0.0418)
        };
        let tick_pose = Transform::from_rotation(Quat::from_rotation_y(angle))
            * at(0.0, 0.0133, radial, width, 0.0010, length);
        speedo_part(&block, &dial_ink, tick_pose);

        if step < 16 {
            let mid_angle = SPEEDO_START_ANGLE - (step as f32 + 0.5) / 16.0 * SPEEDO_SWEEP;
            let arc_pose = Transform::from_rotation(Quat::from_rotation_y(mid_angle))
                * at(0.0, 0.0132, -0.0442, 0.0085, 0.0008, 0.0012);
            speedo_part(&block, &dial_ink, arc_pose);
        }
    }

    // Numeric markings (0, 20, 40, 60, 80, 100, 120, 140, 160).
    for (step, label) in ["0", "20", "40", "60", "80", "100", "120", "140", "160"]
        .into_iter()
        .enumerate()
    {
        let angle = SPEEDO_START_ANGLE - step as f32 / 8.0 * SPEEDO_SWEEP;
        let center = Quat::from_rotation_y(angle) * Vec3::new(0.0, 0.0135, -0.0295);
        let spacing = 0.0038;
        let start_x = -0.5 * (label.len() as f32 - 1.0) * spacing;
        for (i, ch) in label.bytes().enumerate() {
            let x = center.x + start_x + i as f32 * spacing;
            for seg in digit_segments(ch - b'0', 0.0011, 0.0019, 0.00072) {
                speedo_part(
                    &block,
                    &dial_ink,
                    at(
                        x + seg.offset.x,
                        center.y,
                        center.z + seg.offset.y,
                        seg.size.x,
                        0.0009,
                        seg.size.y,
                    ),
                );
            }
        }
    }

    // Mechanical odometer window in the upper-middle dial (000.0 km).
    speedo_part(&block, &frame, at(0.0, 0.0132, -0.0135, 0.029, 0.0012, 0.0085));
    speedo_part(&block, &odo_window, at(0.0, 0.0135, -0.0135, 0.026, 0.0012, 0.0066));
    speedo_part(&block, &odo_digit, at(0.0053, 0.0143, -0.0114, 0.0009, 0.0008, 0.0009));

    let mut odometer_segments = Vec::new();
    let odo_x = [-0.0088_f32, -0.0032, 0.0024, 0.0086];
    for (place, x) in odo_x.into_iter().enumerate() {
        for (bit, seg) in digit_segments_with_bits(8, 0.0013, 0.0021, 0.00075) {
            odometer_segments.push((
                Mesh3d(block.clone()),
                MeshMaterial3d(odo_digit.clone()),
                at(x + seg.offset.x, 0.0143, -0.0135 + seg.offset.y, seg.size.x, 0.0008, seg.size.y),
                place,
                bit,
            ));
        }
    }

    // Three bottom warning lamps: left blue headlamp, centre green N, right amber turn telltale.
    for (x, mat) in [
        (-0.0165_f32, &highbeam_blue),
        (0.0, &neutral_green),
        (0.0165, &telltale_indicator),
    ] {
        speedo_part(&rod, &frame, at(x, 0.0132, 0.0215, 0.0112, 0.0012, 0.0112));
        speedo_part(&rod, mat, at(x, 0.0136, 0.0215, 0.0088, 0.0012, 0.0088));
    }
    // Left blue headlamp symbol.
    speedo_part(&block, &dial, at(-0.0155, 0.0143, 0.0215, 0.0026, 0.0006, 0.0032));
    speedo_part(&block, &dial, at(-0.0185, 0.0143, 0.0205, 0.0020, 0.0006, 0.0006));
    speedo_part(&block, &dial, at(-0.0185, 0.0143, 0.0225, 0.0020, 0.0006, 0.0006));
    // Centre green N symbol.
    speedo_part(&block, &dial, at(-0.0014, 0.0143, 0.0215, 0.0007, 0.0006, 0.0042));
    speedo_part(&block, &dial, at(0.0014, 0.0143, 0.0215, 0.0007, 0.0006, 0.0042));
    speedo_part(
        &block,
        &dial,
        at(0.0, 0.0143, 0.0215, 0.0007, 0.0006, 0.0046)
            .with_rotation(Quat::from_rotation_y(0.58)),
    );
    // Right amber opposing arrow symbol (< >).
    for dir in [-1.0_f32, 1.0] {
        speedo_part(
            &block,
            &dial_ink,
            at(0.0165 + dir * 0.0019, 0.0143, 0.0207, 0.0024, 0.0006, 0.0007)
                .with_rotation(Quat::from_rotation_y(dir * 0.55)),
        );
        speedo_part(
            &block,
            &dial_ink,
            at(0.0165 + dir * 0.0019, 0.0143, 0.0223, 0.0024, 0.0006, 0.0007)
                .with_rotation(Quat::from_rotation_y(-dir * 0.55)),
        );
    }

    // Green fog-light telltale to the upper-left of the bottom warning row.
    speedo_part(&rod, &frame, at(-0.027, 0.0132, 0.0160, 0.0095, 0.0012, 0.0095));
    speedo_part(&rod, &fog_telltale, at(-0.027, 0.0136, 0.0160, 0.0074, 0.0012, 0.0074));
    speedo_part(&block, &dial, at(-0.0263, 0.0143, 0.0160, 0.0022, 0.0006, 0.0026));
    speedo_part(&block, &dial, at(-0.0286, 0.0143, 0.0160, 0.0014, 0.0006, 0.0022));

    // Instrument glass cover over the dial, odometer, and needle.
    speedo_part(&rod, &glass, at(0.0, 0.0195, 0.0, 0.098, 0.0014, 0.098));

    let speedo_needle = vec![
        (
            Mesh3d(block.clone()),
            MeshMaterial3d(dial_ink.clone()),
            at(0.0, 0.0156, -0.0175, 0.0018, 0.0012, 0.037),
        ),
        (
            Mesh3d(block),
            MeshMaterial3d(dial_ink),
            at(0.0, 0.0156, 0.0055, 0.0032, 0.0012, 0.011),
        ),
        (
            Mesh3d(rod.clone()),
            MeshMaterial3d(frame),
            at(0.0, 0.0160, 0.0, 0.013, 0.0035, 0.013),
        ),
        (
            Mesh3d(rod),
            MeshMaterial3d(chrome),
            at(0.0, 0.0176, 0.0, 0.0055, 0.0020, 0.0055),
        ),
    ];

    ModelParts {
        body,
        front_end,
        speedo_needle,
        odometer_segments,
        front_wheel,
        rear_wheel,
        lamps: LampMaterials {
            tail_lamp,
            left_indicator,
            right_indicator,
            telltale_indicator,
            high_beam_telltale: highbeam_blue,
            neutral_telltale: neutral_green,
            fog_lens,
            fog_telltale,
            dial,
            odo_digit,
        },
    }
}

fn tube(from: Vec3, to: Vec3, diameter: f32) -> Transform {
    let span = to - from;
    Transform::from_translation((from + to) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, span.normalize()))
        .with_scale(Vec3::new(diameter, span.length(), diameter))
}

struct Segment {
    offset: Vec2,
    size: Vec2,
}

pub(super) fn digit_mask(digit: u8) -> u8 {
    // 7-segment bitmask: bit 0=top, 1=upper-right, 2=lower-right, 3=bottom,
    // 4=lower-left, 5=upper-left, 6=middle.
    const MASKS: [u8; 10] = [
        0b0111111, // 0
        0b0000110, // 1
        0b1011011, // 2
        0b1001111, // 3
        0b1100110, // 4
        0b1101101, // 5
        0b1111101, // 6
        0b0000111, // 7
        0b1111111, // 8
        0b1101111, // 9
    ];
    MASKS.get(digit as usize).copied().unwrap_or(0)
}

fn digit_segments(digit: u8, w: f32, h: f32, t: f32) -> Vec<Segment> {
    digit_segments_with_bits(digit, w, h, t)
        .into_iter()
        .map(|(_, seg)| seg)
        .collect()
}

fn digit_segments_with_bits(digit: u8, w: f32, h: f32, t: f32) -> Vec<(u8, Segment)> {
    let mask = digit_mask(digit);
    let mut segments = Vec::new();
    let specs = [
        (0, Vec2::new(0.0, -h), Vec2::new(w * 2.0 + t, t)),
        (1, Vec2::new(w, -h * 0.5), Vec2::new(t, h + t)),
        (2, Vec2::new(w, h * 0.5), Vec2::new(t, h + t)),
        (3, Vec2::new(0.0, h), Vec2::new(w * 2.0 + t, t)),
        (4, Vec2::new(-w, h * 0.5), Vec2::new(t, h + t)),
        (5, Vec2::new(-w, -h * 0.5), Vec2::new(t, h + t)),
        (6, Vec2::new(0.0, 0.0), Vec2::new(w * 2.0 + t, t)),
    ];
    for (bit, offset, size) in specs {
        if mask & (1 << bit) != 0 {
            segments.push((bit, Segment { offset, size }));
        }
    }
    segments
}
