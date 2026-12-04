// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::{
    asset::RenderAssetUsages,
    audio::{SpatialAudioSink, SpatialScale, Volume},
    light::NotShadowCaster,
    mesh::PrimitiveTopology,
    prelude::*,
};
use rand::{Rng, SeedableRng, rngs::StdRng};

use super::{Bike, ROAD_END, ride_fx, track, weather::Weather};

const BAY_START: f32 = ROAD_END + 34.0;
const BAY_END: f32 = ROAD_END + 4.0;
const BAY_EDGE: f32 = 6.8;
const STALL_Z: f32 = ROAD_END + 17.0;
const TEA_BASE: Vec3 = Vec3::new(7.61, 1.15, STALL_Z + 0.38);
const TEA_HEIGHT: f32 = 0.27;
const PARKED_EYE: Vec3 = Vec3::new(5.16, 1.78, STALL_Z + 1.47);

pub(super) fn parked_camera() -> Transform {
    Transform::from_translation(track::position(PARKED_EYE)).looking_at(
        track::position(Vec3::new(7.61, 1.65, STALL_Z + 0.30)),
        Vec3::Y,
    )
}

pub(super) fn tea_focus_distance(camera: &Transform) -> f32 {
    let glass = track::position(TEA_BASE + Vec3::Y * (TEA_HEIGHT * 0.5));
    (glass - camera.translation).dot(*camera.forward())
}

#[derive(Resource, Default)]
pub(super) struct Arrival {
    stopped_for: f32,
    pub(super) finished: bool,
}

impl Arrival {
    pub(super) fn update(&mut self, position: Vec3, speed: f32, dt: f32) {
        let in_bay =
            (3.8..=BAY_EDGE).contains(&position.x) && (BAY_END..=BAY_START).contains(&position.z);

        if in_bay && speed <= 0.4 {
            self.stopped_for += dt;
            self.finished = self.stopped_for >= 0.6;
        } else {
            self.stopped_for = 0.0;
        }
    }
}

pub(super) fn right_edge(z: f32) -> f32 {
    if z <= BAY_START + 2.0 { BAY_EDGE } else { 3.5 }
}

#[derive(Component)]
pub(super) struct StallHint;

#[derive(Component)]
pub(super) struct RoofRain;

#[derive(Component)]
pub(super) struct Steam {
    offset: f32,
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let gravel = materials.add(Color::srgb(0.27, 0.25, 0.22));
    let wood = materials.add(Color::srgb(0.32, 0.17, 0.08));
    let tin = materials.add(Color::srgb(0.31, 0.34, 0.36));
    let paint = materials.add(Color::srgb(0.70, 0.57, 0.35));
    let bulb = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.79, 0.38),
        emissive: LinearRgba::rgb(5.0, 2.5, 0.55),
        ..default()
    });

    let mut block = |size: Vec3, pose: Transform, material: &Handle<StandardMaterial>| {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(material.clone()),
            super::track::place(pose),
        ));
    };

    // A paved bay continuous with the road's right edge at x = 4.
    block(
        Vec3::new(3.6, 0.10, 39.0),
        Transform::from_xyz(5.8, -0.05, ROAD_END + 17.5),
        &gravel,
    );
    for i in 0..6 {
        block(
            Vec3::new(0.10, 0.02, 1.25),
            Transform::from_xyz(7.15, 0.01, BAY_START - 4.0 * i as f32),
            &paint,
        );
    }

    // The stall opens toward the road.
    block(
        Vec3::new(3.15, 0.16, 4.0),
        Transform::from_xyz(9.0, 0.08, STALL_Z),
        &wood,
    );
    block(
        Vec3::new(0.14, 2.6, 4.0),
        Transform::from_xyz(10.5, 1.38, STALL_Z),
        &wood,
    );
    for z in [STALL_Z - 1.9, STALL_Z + 1.9] {
        block(
            Vec3::new(0.14, 2.6, 0.14),
            Transform::from_xyz(7.55, 1.38, z),
            &wood,
        );
    }
    block(
        Vec3::new(0.58, 0.92, 3.8),
        Transform::from_xyz(7.76, 0.60, STALL_Z),
        &wood,
    );
    block(
        Vec3::new(0.74, 0.10, 4.0),
        Transform::from_xyz(7.76, 1.10, STALL_Z),
        &paint,
    );

    // Two sloped tin panels meet at the roof ridge.
    for side in [-1.0_f32, 1.0] {
        block(
            Vec3::new(1.9, 0.10, 4.65),
            Transform::from_xyz(9.0 + side * 0.89, 2.85, STALL_Z)
                .with_rotation(Quat::from_rotation_z(-side * 0.19)),
            &tin,
        );
    }

    block(
        Vec3::new(0.18, 0.12, 0.18),
        Transform::from_xyz(7.45, 2.42, STALL_Z),
        &bulb,
    );

    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.73, 0.36),
            intensity: 16_000.0,
            range: 22.0,
            ..default()
        },
        super::track::place(Transform::from_xyz(7.22, 2.38, STALL_Z)),
    ));

    commands.spawn((
        StallHint,
        Text::new(""),
        TextFont::from_font_size(23.0),
        TextColor(Color::srgb(1.0, 0.85, 0.58)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(24.0),
            left: Val::Px(24.0),
            ..default()
        },
    ));

    set_out_tea(&mut commands, &mut meshes, &mut materials);
    commands.spawn((
        RoofRain,
        AudioPlayer::new(audio.add(roof_rain())),
        PlaybackSettings::LOOP
            .with_volume(Volume::Linear(0.0))
            .with_spatial(true)
            .with_spatial_scale(SpatialScale::new(0.08)),
        Transform::from_translation(track::position(Vec3::new(6.8, 2.5, STALL_Z))),
    ));
}

fn set_out_tea(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let amber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.24, 0.085),
        emissive: LinearRgba::rgb(0.035, 0.012, 0.003),
        perceptual_roughness: 0.38,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.93, 0.86, 0.68, 0.24),
        perceptual_roughness: 0.22,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let rim = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.80, 0.62),
        emissive: LinearRgba::rgb(0.048, 0.035, 0.018),
        perceptual_roughness: 0.22,
        ..default()
    });
    for (mesh, material, height) in [
        (meshes.add(Cylinder::new(0.099, 0.19)), amber, 0.117),
        (
            meshes.add(Cylinder::new(0.111, TEA_HEIGHT)),
            glass,
            TEA_HEIGHT / 2.0,
        ),
        (
            meshes.add(Torus::new(0.104, 0.116)),
            rim.clone(),
            TEA_HEIGHT,
        ),
        (meshes.add(Cylinder::new(0.107, 0.025)), rim, 0.013),
    ] {
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(track::position(TEA_BASE + Vec3::Y * height)),
        ));
    }

    let shape = meshes.add(steam_mesh());
    for i in 0..8 {
        commands.spawn((
            Steam {
                offset: i as f32 / 8.0,
            },
            Mesh3d(shape.clone()),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(0.88, 0.81, 0.68, 0.0),
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                unlit: true,
                ..default()
            })),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
}

fn steam_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for i in 0..12 {
        let rim = |index: i32| {
            let angle = index as f32 * std::f32::consts::TAU / 12.0;
            [angle.cos(), angle.sin(), 0.0]
        };
        positions.extend([[0.0; 3], rim(i), rim(i + 1)]);
        colors.extend([[1.0; 4], [1.0, 1.0, 1.0, 0.0], [1.0, 1.0, 1.0, 0.0]]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 0.0, 1.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

pub(super) fn update_arrival(
    time: Res<Time>,
    arrival: Res<Arrival>,
    weather: Res<Weather>,
    mut age: Local<f32>,
    mut roof: Query<&mut SpatialAudioSink, With<RoofRain>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut steam: Query<(
        &Steam,
        &mut Transform,
        &mut Visibility,
        &MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let dt = time.delta_secs().min(0.05);
    *age = if arrival.finished { *age + dt } else { 0.0 };
    if let Ok(mut sink) = roof.single_mut() {
        sink.set_volume(Volume::Linear(
            0.38 * weather.rain() * (*age / 1.1).min(1.0),
        ));
    }

    let eye = track::position(PARKED_EYE);
    for (puff, mut pose, mut visibility, material) in &mut steam {
        if !arrival.finished {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }

        let phase = (*age / 2.6 + puff.offset).fract();
        let curl = (*age * 1.35 + puff.offset * 13.0).sin() * (0.018 + phase * 0.11);
        let offset = Vec3::new(curl * 0.55, TEA_HEIGHT + 0.015 + phase * 0.69, curl);
        *pose = Transform::from_translation(track::position(TEA_BASE + offset))
            .looking_at(eye, Vec3::Y)
            .with_scale(Vec3::new(0.048 + 0.095 * phase, 0.085 + 0.11 * phase, 1.0));
        *visibility = Visibility::Inherited;
        if let Some(mut material) = materials.get_mut(&material.0) {
            let envelope = (phase * std::f32::consts::PI).sin();
            material.base_color = Color::srgba(0.88, 0.81, 0.68, 0.19 * envelope);
        }
    }
}

fn roof_rain() -> AudioSource {
    let rate = ride_fx::SAMPLE_RATE;
    let count = rate * 22;
    let mut rng = StdRng::seed_from_u64(61);
    let mut taps = vec![0.0; count as usize];
    for _ in 0..225 {
        let start = rng.random_range(0..count) as usize;
        let strength = rng.random_range(0.065_f32..0.31).powf(1.25);
        let resonance = rng.random_range(260.0_f32..740.0);
        let damping = rng.random_range(165.0_f32..510.0);
        let mut fast = 0.0;
        let mut slow = 0.0;
        for i in 0..rate / 23 {
            let t = i as f32 / rate as f32;
            let noise = rng.random_range(-1.0_f32..1.0);
            fast += (noise - fast) * 0.47;
            slow += (noise - slow) * 0.09;
            let splash = (fast - slow) * (-damping * t).exp();
            let ring = (std::f32::consts::TAU * resonance * t).sin() * (-115.0 * t).exp();
            let attack = (t * 4000.0).min(1.0);
            let tail = ((1.0 / 23.0 - t) * 300.0).min(1.0);
            taps[(start + i as usize) % count as usize] +=
                strength * attack * tail * (splash + 0.20 * ring);
        }
    }
    ride_fx::make_wav(count, |i| taps[i as usize])
}

pub(super) fn update_hint(
    arrival: Res<Arrival>,
    bike: Query<(&Bike, &Transform)>,
    mut hints: Query<&mut Text, With<StallHint>>,
) {
    let (Ok((bike, pose)), Ok(mut hint)) = (bike.single(), hints.single_mut()) else {
        return;
    };
    let z = pose.translation.z;
    let message = if arrival.finished {
        "Last Tea Stall\nR to ride again"
    } else if z < BAY_END {
        "You passed the stall.  •  R to ride again"
    } else if z <= BAY_START + 18.0 {
        "Pull into the lit bay on the right.  •  S to brake"
    } else if z <= BAY_START + 65.0 {
        "Tea stall ahead"
    } else if !bike.ignition_on() {
        "Press I to switch on ignition"
    } else if bike.power == super::PowerState::IgnitionOnEngineOff {
        "Press Enter to start engine"
    } else {
        ""
    };

    if hint.0 != message {
        hint.0 = message.to_owned();
    }
}
