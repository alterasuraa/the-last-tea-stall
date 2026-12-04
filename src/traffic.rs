// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::audio::{AudioSource, SpatialScale, Volume};
use bevy::prelude::*;
use rand::Rng;

use super::{Bike, ROAD_END, menu::Menu, stall::Arrival, track};

const LORRY_RUNNING_01: &[u8] = include_bytes!("../assets/audio/traffic/lorry_running_01.wav");
const LORRY_RUNNING_02: &[u8] = include_bytes!("../assets/audio/traffic/lorry_running_02.wav");
const LORRY_RUNNING_03: &[u8] = include_bytes!("../assets/audio/traffic/lorry_running_03.wav");
const LORRY_IDLE_01: &[u8] = include_bytes!("../assets/audio/traffic/lorry_idle_01.wav");

const LORRY_ENGINE_LOCAL_POS: Vec3 = Vec3::new(0.0, 1.0, -2.2);
const LORRY_SPATIAL_SCALE: f32 = 0.008;
const LORRY_AUDIO_MAX_DIST: f32 = 100.0;
const LORRY_IDLE_CROSSFADE_SECS: f32 = 0.45;
const LORRY_GAIN_SMOOTH_RATE: f32 = 10.0;
const LORRY_IDLE_SUBDUE: f32 = 0.72;
const LORRY_DESPAWN_FADE_START: f32 = 62.0;

const ONCOMING_LANE_X: f32 = 1.75;
const SPAWN_AHEAD_DISTANCE: f32 = 225.0;
const DESPAWN_BEHIND_DISTANCE: f32 = 75.0;
const MAX_ACTIVE_LORRIES: usize = 1;
const STATIONARY_SPEED_THRESHOLD: f32 = 0.5;

const LORRY_SPEED_RANGE_KMH: (f32, f32) = (40.0, 60.0);
const KMH_PER_MPS: f32 = 3.6;

const ENCOUNTER_RANGE: (f32, f32) = (420.0, 3_320.0);
const ENCOUNTER_MIN_SPACING: f32 = 520.0;
const ENCOUNTER_COUNT_RANGE: (usize, usize) = (2, 4);

const LORRY_HEADLIGHT_COLOR: Color = Color::srgb(1.0, 0.84, 0.60);
const LORRY_HEADLIGHT_EMISSIVE: LinearRgba = LinearRgba::rgb(250.0, 230.0, 190.0);
const LORRY_HEADLIGHT_INTENSITY: f32 = 1_650_000.0;
const LORRY_HEADLIGHT_RANGE: f32 = 48.0;
const LORRY_HEADLIGHT_INNER: f32 = 0.075;
const LORRY_HEADLIGHT_OUTER: f32 = 0.175;
const LORRY_HEADLIGHT_TARGET: Vec3 = Vec3::new(0.0, 0.20, -28.0);

const LORRY_HALF_WIDTH: f32 = 1.08;
const LORRY_HALF_LENGTH: f32 = 3.25;
const BIKE_HALF_WIDTH: f32 = 0.36;
const BIKE_HALF_LENGTH: f32 = 1.05;
const COMBINED_HALF_W: f32 = LORRY_HALF_WIDTH + BIKE_HALF_WIDTH;
const COMBINED_HALF_L: f32 = LORRY_HALF_LENGTH + BIKE_HALF_LENGTH;
const CONTACT_GAP: f32 = 0.22;
const CLEARANCE_MARGIN: f32 = 0.28;
const ESCAPE_STEER_SPEED: f32 = 2.0;
const COLLISION_SUBSTEPS: usize = 8;

#[derive(Component)]
pub(super) struct OncomingLorry {
    road_z: f32,
    speed_mps: f32,
    blocked: bool,
    side_contacted: bool,
    #[cfg_attr(not(test), allow(dead_code))]
    running_idx: usize,
    idle_blend: f32,
    smoothed_gain: f32,
    running_audio: Entity,
    idle_audio: Entity,
}

fn smoothstep01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn lorry_distance_gain(distance: f32) -> f32 {
    if distance >= LORRY_AUDIO_MAX_DIST {
        return 0.0;
    }
    const KNOTS: [(f32, f32); 6] = [
        (0.0, 0.18),
        (10.0, 0.120),
        (25.0, 0.060),
        (50.0, 0.020),
        (75.0, 0.005),
        (100.0, 0.0),
    ];
    let d = distance.max(0.0);
    for w in KNOTS.windows(2) {
        let (d0, g0) = w[0];
        let (d1, g1) = w[1];
        if d <= d1 {
            let t = smoothstep01((d - d0) / (d1 - d0));
            return g0 + (g1 - g0) * t;
        }
    }
    0.0
}

impl OncomingLorry {
    fn update_audio(&mut self, distance: f32, behind_distance: f32, dt: f32) -> (f32, f32) {
        let mut target_gain = lorry_distance_gain(distance);
        if behind_distance > LORRY_DESPAWN_FADE_START {
            let fade_span = (DESPAWN_BEHIND_DISTANCE - LORRY_DESPAWN_FADE_START).max(1.0);
            let fade = 1.0 - smoothstep01((behind_distance - LORRY_DESPAWN_FADE_START) / fade_span);
            target_gain *= fade;
        }
        let alpha = 1.0 - (-LORRY_GAIN_SMOOTH_RATE * dt.max(0.0)).exp();
        self.smoothed_gain += (target_gain - self.smoothed_gain) * alpha;
        if self.smoothed_gain < 1e-5 && target_gain == 0.0 {
            self.smoothed_gain = 0.0;
        }

        let target_blend = if self.blocked { 1.0 } else { 0.0 };
        let blend_step = dt.max(0.0) / LORRY_IDLE_CROSSFADE_SECS;
        if self.idle_blend < target_blend {
            self.idle_blend = (self.idle_blend + blend_step).min(1.0);
        } else if self.idle_blend > target_blend {
            self.idle_blend = (self.idle_blend - blend_step).max(0.0);
        }

        let running_gain = self.smoothed_gain * (1.0 - self.idle_blend);
        let idle_gain = self.smoothed_gain * self.idle_blend * LORRY_IDLE_SUBDUE;
        (running_gain, idle_gain)
    }
}

#[derive(Clone)]
struct LorryPart {
    mesh: Mesh3d,
    material: MeshMaterial3d<StandardMaterial>,
    transform: Transform,
}

#[derive(Resource)]
pub(super) struct LorryAssets {
    shared_parts: Vec<LorryPart>,
    cab_shell: Mesh3d,
    cab_transform: Transform,
    cab_materials: [Handle<StandardMaterial>; 4],
    running_engines: [Handle<AudioSource>; 3],
    idle_engine: Handle<AudioSource>,
}

#[derive(Clone, Copy, Debug)]
struct Encounter {
    trigger_distance: f32,
    consumed: bool,
}

#[derive(Default)]
pub(super) struct TrafficState {
    encounters: Vec<Encounter>,
    next_cab: usize,
    prev_bike_pos: Option<Vec3>,
    initialized: bool,
}

impl TrafficState {
    fn ensure_init(&mut self) {
        if !self.initialized {
            let mut rng = rand::rng();
            self.encounters = build_encounters(&mut rng);
            self.next_cab = rng.random_range(0..4);
            self.initialized = true;
        }
    }
}

fn build_encounters(rng: &mut impl Rng) -> Vec<Encounter> {
    let count = rng.random_range(ENCOUNTER_COUNT_RANGE.0..=ENCOUNTER_COUNT_RANGE.1);
    let span = ENCOUNTER_RANGE.1 - ENCOUNTER_RANGE.0;
    let slack = (span - ENCOUNTER_MIN_SPACING * (count.saturating_sub(1)) as f32).max(0.0);
    let mut offsets: Vec<f32> = (0..count).map(|_| rng.random_range(0.0..=slack)).collect();
    offsets.sort_by(f32::total_cmp);
    offsets
        .into_iter()
        .enumerate()
        .map(|(i, offset)| Encounter {
            trigger_distance: ENCOUNTER_RANGE.0 + offset + i as f32 * ENCOUNTER_MIN_SPACING,
            consumed: false,
        })
        .collect()
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let cyl = meshes.add(Cylinder::new(0.5, 1.0));

    let chassis = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.08, 0.09),
        perceptual_roughness: 0.85,
        ..default()
    });
    let rubber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.06, 0.065),
        perceptual_roughness: 0.90,
        ..default()
    });
    let hub = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.24, 0.25),
        metallic: 0.35,
        perceptual_roughness: 0.55,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.07, 0.09),
        perceptual_roughness: 0.18,
        reflectance: 0.70,
        ..default()
    });
    let grille = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.11, 0.12),
        metallic: 0.25,
        perceptual_roughness: 0.65,
        ..default()
    });
    let cargo_panel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.17, 0.14),
        perceptual_roughness: 0.86,
        ..default()
    });
    let tarp = materials.add(StandardMaterial {
        base_color: Color::srgb(0.09, 0.11, 0.10),
        perceptual_roughness: 0.92,
        ..default()
    });
    let headlamp_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.96, 0.88),
        emissive: LORRY_HEADLIGHT_EMISSIVE,
        ..default()
    });
    let amber_marker = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.52, 0.06),
        emissive: LinearRgba::rgb(2.2, 0.9, 0.08),
        ..default()
    });
    let tail_lamp = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.08, 0.04),
        emissive: LinearRgba::rgb(3.2, 0.12, 0.03),
        ..default()
    });
    let reflector = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.08),
        emissive: LinearRgba::rgb(0.25, 0.06, 0.02),
        ..default()
    });

    let cab_materials = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.36, 0.12, 0.12),
            perceptual_roughness: 0.65,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.15, 0.23, 0.28),
            perceptual_roughness: 0.68,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.24, 0.17),
            perceptual_roughness: 0.70,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.30, 0.13),
            perceptual_roughness: 0.68,
            ..default()
        }),
    ];

    let at = |x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32| {
        Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sz))
    };
    let wheel_rot = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);

    let mut shared_parts = Vec::new();
    let mut push = |mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, transform: Transform| {
        shared_parts.push(LorryPart {
            mesh: Mesh3d(mesh.clone()),
            material: MeshMaterial3d(mat.clone()),
            transform,
        });
    };

    push(&cube, &chassis, at(0.0, 0.62, 0.10, 1.45, 0.22, 5.80));
    push(&cube, &chassis, at(0.0, 0.66, -3.22, 2.16, 0.24, 0.14));

    push(&cube, &glass, at(0.0, 1.98, -3.16, 1.82, 0.70, 0.04));
    push(&cube, &grille, at(0.0, 1.24, -3.17, 1.28, 0.46, 0.04));
    for side in [-1.0_f32, 1.0] {
        push(&cube, &chassis, at(side * 1.13, 1.92, -2.92, 0.06, 0.24, 0.05));
        push(&cube, &chassis, at(side * 1.06, 1.94, -2.92, 0.16, 0.03, 0.03));
        push(
            &cube,
            &headlamp_material,
            at(side * 0.72, 1.02, -3.18, 0.22, 0.14, 0.04),
        );
        push(
            &cube,
            &amber_marker,
            at(side * 0.94, 1.02, -3.17, 0.10, 0.10, 0.04),
        );
        push(
            &cube,
            &amber_marker,
            at(side * 0.75, 2.58, -3.05, 0.09, 0.06, 0.06),
        );
        push(&cube, &tail_lamp, at(side * 0.82, 0.92, 3.28, 0.24, 0.11, 0.04));
        push(&cube, &reflector, at(side * 0.52, 0.86, 3.27, 0.22, 0.06, 0.03));
    }

    push(&cube, &cargo_panel, at(0.0, 1.24, 0.90, 2.16, 0.78, 4.65));
    push(&cube, &tarp, at(0.0, 2.20, 0.90, 2.08, 1.16, 4.55));
    push(
        &cyl,
        &tarp,
        Transform::from_xyz(0.0, 2.78, 0.90)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(1.50, 4.52, 0.34)),
    );

    for z in [-2.05_f32, 1.75] {
        for side in [-1.0_f32, 1.0] {
            push(
                &cyl,
                &rubber,
                Transform::from_xyz(side * 0.92, 0.48, z)
                    .with_rotation(wheel_rot)
                    .with_scale(Vec3::new(0.96, 0.26, 0.96)),
            );
            push(
                &cyl,
                &hub,
                Transform::from_xyz(side * 0.94, 0.48, z)
                    .with_rotation(wheel_rot)
                    .with_scale(Vec3::new(0.52, 0.27, 0.52)),
            );
        }
    }

    let running_engines = [
        audio.add(AudioSource {
            bytes: LORRY_RUNNING_01.into(),
        }),
        audio.add(AudioSource {
            bytes: LORRY_RUNNING_02.into(),
        }),
        audio.add(AudioSource {
            bytes: LORRY_RUNNING_03.into(),
        }),
    ];
    let idle_engine = audio.add(AudioSource {
        bytes: LORRY_IDLE_01.into(),
    });

    commands.insert_resource(LorryAssets {
        shared_parts,
        cab_shell: Mesh3d(cube),
        cab_transform: at(0.0, 1.66, -2.35, 2.08, 1.80, 1.60),
        cab_materials,
        running_engines,
        idle_engine,
    });
}

fn lorry_transform(road_z: f32) -> Transform {
    track::place(
        Transform::from_xyz(ONCOMING_LANE_X, 0.0, road_z)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CollisionKind {
    None,
    Side,
    HeadOn,
}

fn is_path_clear(bike_pos: Vec3, lorry_z: f32) -> bool {
    (bike_pos.x - ONCOMING_LANE_X).abs() > COMBINED_HALF_W + CLEARANCE_MARGIN
        || (bike_pos.z - lorry_z).abs() > COMBINED_HALF_L + 1.2
}

fn resolve_swept_collision(
    prev_bike: Vec3,
    bike_pose: &mut Transform,
    bike_speed: &mut f32,
    bike_heading: &mut f32,
    steer_input: f32,
    dt: f32,
    prev_lorry_z: f32,
    lorry: &mut OncomingLorry,
) -> (CollisionKind, bool) {
    if lorry.blocked {
        if is_path_clear(bike_pose.translation, lorry.road_z) {
            lorry.blocked = false;
            lorry.side_contacted = false;
            return (CollisionKind::None, false);
        }

        if steer_input.abs() > 0.0 {
            bike_pose.translation.x = (bike_pose.translation.x
                + steer_input * ESCAPE_STEER_SPEED * dt)
                .clamp(super::LEFT_EDGE, 3.5);
            *bike_heading = (*bike_heading - steer_input * 0.65 * dt) % std::f32::consts::TAU;
        }

        let dz = bike_pose.translation.z - lorry.road_z;
        let dir_z = if dz >= 0.0 { 1.0 } else { -1.0 };
        let min_z = lorry.road_z + dir_z * (COMBINED_HALF_L + CONTACT_GAP);
        if (dir_z > 0.0 && bike_pose.translation.z < min_z)
            || (dir_z < 0.0 && bike_pose.translation.z > min_z)
        {
            bike_pose.translation.z = min_z;
            *bike_speed = 0.0;
        }
        return (CollisionKind::HeadOn, false);
    }

    let curr_bike = bike_pose.translation;
    let curr_lorry_z = lorry.road_z;

    for step in 1..=COLLISION_SUBSTEPS {
        let t = step as f32 / COLLISION_SUBSTEPS as f32;
        let bx = prev_bike.x + (curr_bike.x - prev_bike.x) * t;
        let bz = prev_bike.z + (curr_bike.z - prev_bike.z) * t;
        let lz = prev_lorry_z + (curr_lorry_z - prev_lorry_z) * t;

        let dx = bx - ONCOMING_LANE_X;
        let dz = bz - lz;
        let pen_x = COMBINED_HALF_W - dx.abs();
        let pen_z = COMBINED_HALF_L - dz.abs();

        if pen_x > 0.0 && pen_z > 0.0 {
            if pen_x < pen_z {
                let sign = if dx <= 0.0 { -1.0 } else { 1.0 };
                bike_pose.translation.x =
                    (ONCOMING_LANE_X + sign * (COMBINED_HALF_W + 0.10)).clamp(super::LEFT_EDGE, 3.5);
                let new_impact = !lorry.side_contacted;
                if new_impact {
                    *bike_speed *= 0.68;
                    lorry.side_contacted = true;
                }
                return (CollisionKind::Side, new_impact);
            } else {
                *bike_speed = 0.0;
                lorry.blocked = true;
                lorry.road_z = prev_lorry_z;
                let dir_z = if dz >= 0.0 { 1.0 } else { -1.0 };
                bike_pose.translation.z = prev_lorry_z + dir_z * (COMBINED_HALF_L + CONTACT_GAP);
                return (CollisionKind::HeadOn, true);
            }
        }
    }

    lorry.side_contacted = false;
    (CollisionKind::None, false)
}

fn spawn_lorry(
    commands: &mut Commands,
    assets: &LorryAssets,
    cab_idx: usize,
    #[cfg_attr(not(test), allow(dead_code))]
    running_idx: usize,
    road_z: f32,
    speed_mps: f32,
) {
    let cab_mat = assets.cab_materials[cab_idx % assets.cab_materials.len()].clone();
    let chosen_running = running_idx % assets.running_engines.len();
    let spatial_settings = PlaybackSettings::LOOP
        .with_volume(Volume::Linear(0.0))
        .with_spatial(true)
        .with_spatial_scale(SpatialScale::new(LORRY_SPATIAL_SCALE));

    let running_audio = commands
        .spawn((
            AudioPlayer::new(assets.running_engines[chosen_running].clone()),
            spatial_settings,
            Transform::from_translation(LORRY_ENGINE_LOCAL_POS),
        ))
        .id();
    let idle_audio = commands
        .spawn((
            AudioPlayer::new(assets.idle_engine.clone()),
            spatial_settings,
            Transform::from_translation(LORRY_ENGINE_LOCAL_POS),
        ))
        .id();

    commands
        .spawn((
            OncomingLorry {
                road_z,
                speed_mps,
                blocked: false,
                side_contacted: false,
                running_idx: chosen_running,
                idle_blend: 0.0,
                smoothed_gain: 0.0,
                running_audio,
                idle_audio,
            },
            lorry_transform(road_z),
            Visibility::default(),
        ))
        .add_children(&[running_audio, idle_audio])
        .with_children(|parent| {
            parent.spawn((
                assets.cab_shell.clone(),
                MeshMaterial3d(cab_mat),
                assets.cab_transform,
            ));
            for part in &assets.shared_parts {
                parent.spawn((part.mesh.clone(), part.material.clone(), part.transform));
            }
            for side in [-1.0_f32, 1.0] {
                parent.spawn((
                    SpotLight {
                        color: LORRY_HEADLIGHT_COLOR,
                        intensity: LORRY_HEADLIGHT_INTENSITY,
                        range: LORRY_HEADLIGHT_RANGE,
                        inner_angle: LORRY_HEADLIGHT_INNER,
                        outer_angle: LORRY_HEADLIGHT_OUTER,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(side * 0.72, 1.02, -3.22)
                        .looking_at(LORRY_HEADLIGHT_TARGET, Vec3::Y),
                ));
            }
        });
}

pub(super) fn update(
    mut commands: Commands,
    menu_res: Res<Menu>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    arrival: Res<Arrival>,
    assets: Res<LorryAssets>,
    mut bikes: Query<(&mut Bike, &mut Transform)>,
    mut lorries: Query<(Entity, &mut OncomingLorry, &mut Transform), Without<Bike>>,
    mut audio_sinks: Query<&mut SpatialAudioSink>,
    mut state: Local<TrafficState>,
) {
    state.ensure_init();
    let restarting = keys.just_pressed(KeyCode::KeyR) || menu_res.restart;
    if restarting {
        for (entity, _, _) in &lorries {
            commands.entity(entity).despawn();
        }
        *state = TrafficState::default();
        state.ensure_init();
        return;
    }

    let Ok((mut bike, mut bike_pose)) = bikes.single_mut() else {
        return;
    };
    let bike = &mut *bike;

    let dt = time.delta_secs().min(0.05);
    let prev_bike = state.prev_bike_pos.unwrap_or(bike_pose.translation);
    let steer_input =
        f32::from(i8::from(keys.pressed(KeyCode::KeyD)) - i8::from(keys.pressed(KeyCode::KeyA)));
    let mut active_count = 0usize;

    for (entity, mut lorry, mut pose) in &mut lorries {
        let prev_lorry_z = lorry.road_z;
        if !lorry.blocked {
            lorry.road_z += lorry.speed_mps * dt;
        }
        let (_, new_impact) = resolve_swept_collision(
            prev_bike,
            &mut bike_pose,
            &mut bike.speed,
            &mut bike.heading,
            steer_input,
            dt,
            prev_lorry_z,
            &mut lorry,
        );
        if new_impact {
            bike.impact_jolt = bike.impact_jolt.wrapping_add(1);
        }
        if lorry.road_z > bike_pose.translation.z + DESPAWN_BEHIND_DISTANCE || lorry.road_z >= 0.0
        {
            commands.entity(entity).despawn();
            continue;
        }
        *pose = lorry_transform(lorry.road_z);
        let engine_world = track::position(Vec3::new(
            ONCOMING_LANE_X,
            LORRY_ENGINE_LOCAL_POS.y,
            lorry.road_z - LORRY_ENGINE_LOCAL_POS.z,
        ));
        let rider_world = track::position(bike_pose.translation);
        let distance = engine_world.distance(rider_world);
        let behind_distance = (lorry.road_z - bike_pose.translation.z).max(0.0);
        let (running_gain, idle_gain) = lorry.update_audio(distance, behind_distance, dt);
        if let Ok(mut sink) = audio_sinks.get_mut(lorry.running_audio) {
            sink.set_volume(Volume::Linear(running_gain));
        }
        if let Ok(mut sink) = audio_sinks.get_mut(lorry.idle_audio) {
            sink.set_volume(Volume::Linear(idle_gain));
        }
        active_count += 1;
    }
    state.prev_bike_pos = Some(bike_pose.translation);

    let moving = bike.speed > STATIONARY_SPEED_THRESHOLD;
    if !moving || arrival.finished || active_count >= MAX_ACTIVE_LORRIES {
        return;
    }

    let road_dist = -bike_pose.translation.z;
    let mut rng = rand::rng();
    for encounter in &mut state.encounters {
        if encounter.consumed {
            continue;
        }
        if road_dist >= encounter.trigger_distance {
            encounter.consumed = true;
            let spawn_z = bike_pose.translation.z - SPAWN_AHEAD_DISTANCE;
            if spawn_z <= ROAD_END + 40.0 {
                continue;
            }
            let speed_mps =
                rng.random_range(LORRY_SPEED_RANGE_KMH.0..=LORRY_SPEED_RANGE_KMH.1) / KMH_PER_MPS;
            let cab_idx = state.next_cab;
            state.next_cab = (state.next_cab + 1) % assets.cab_materials.len();
            let running_idx = rng.random_range(0..assets.running_engines.len());
            spawn_lorry(
                &mut commands,
                &assets,
                cab_idx,
                running_idx,
                spawn_z,
                speed_mps,
            );
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_world(bike_z: f32, bike_speed: f32) -> (World, Entity) {
        let mut world = World::new();
        let meshes = Assets::<Mesh>::default();
        let materials = Assets::<StandardMaterial>::default();
        let audio = Assets::<AudioSource>::default();
        world.insert_resource(Menu::default());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(Arrival::default());

        let mut setup_sched = Schedule::default();
        setup_sched.add_systems(setup);
        world.insert_resource(meshes);
        world.insert_resource(materials);
        world.insert_resource(audio);
        setup_sched.run(&mut world);

        let bike = world
            .spawn((
                Bike {
                    speed: bike_speed,
                    ..default()
                },
                Transform::from_xyz(-1.4, 0.0, bike_z),
            ))
            .id();
        (world, bike)
    }

    #[test]
    fn encounters_are_sparse_and_within_configured_bounds() {
        let mut rng = rand::rng();
        for _ in 0..30 {
            let encounters = build_encounters(&mut rng);
            assert!(
                (ENCOUNTER_COUNT_RANGE.0..=ENCOUNTER_COUNT_RANGE.1).contains(&encounters.len())
            );
            for window in encounters.windows(2) {
                assert!(
                    window[1].trigger_distance - window[0].trigger_distance
                        >= ENCOUNTER_MIN_SPACING - 0.01
                );
            }
            for e in encounters {
                assert!((ENCOUNTER_RANGE.0..=ENCOUNTER_RANGE.1).contains(&e.trigger_distance));
            }
        }
    }

    #[test]
    fn lorry_lane_placement_opposite_motion_and_bend_tracking() {
        let straight = lorry_transform(-200.0);
        assert!((straight.translation.x - ONCOMING_LANE_X).abs() < 0.01);
        assert!((straight.translation.z - (-200.0)).abs() < 0.01);
        let fwd = straight.rotation * Vec3::NEG_Z;
        assert!(fwd.z > 0.99);

        let bend_z = -540.0;
        let bend_pose = lorry_transform(bend_z);
        let expected_pos = track::position(Vec3::new(ONCOMING_LANE_X, 0.0, bend_z));
        assert!(bend_pose.translation.distance(expected_pos) < 0.01);
    }

    #[test]
    fn headlamp_emissive_exceeds_selective_bloom_threshold() {
        let (world, _) = test_world(-100.0, 0.0);
        let mats = world.resource::<Assets<StandardMaterial>>();
        let has_headlamp = world
            .resource::<LorryAssets>()
            .shared_parts
            .iter()
            .filter_map(|p| mats.get(&p.material.0))
            .any(|m| {
                m.emissive == LORRY_HEADLIGHT_EMISSIVE
                    && m.emissive.red > 40.0
                    && m.emissive.green > 35.0
                    && m.emissive.blue > 25.0
            });
        assert!(has_headlamp);
    }

    #[test]
    fn persistent_frontal_collision_stops_both_prevents_dragging_and_recovers_on_steer() {
        let mut bike_pose = Transform::from_xyz(1.75, 0.0, -545.0);
        let mut bike_speed = 30.0;
        let mut bike_heading = 0.0;
        let mut lorry = OncomingLorry {
            road_z: -535.0,
            speed_mps: 16.0,
            blocked: false,
            side_contacted: false,
            running_idx: 0,
            idle_blend: 0.0,
            smoothed_gain: 0.0,
            running_audio: Entity::PLACEHOLDER,
            idle_audio: Entity::PLACEHOLDER,
        };

        let (kind, impact) = resolve_swept_collision(
            Vec3::new(1.75, 0.0, -534.0),
            &mut bike_pose,
            &mut bike_speed,
            &mut bike_heading,
            0.0,
            0.05,
            -545.0,
            &mut lorry,
        );
        assert_eq!(kind, CollisionKind::HeadOn);
        assert!(impact);
        assert_eq!(bike_speed, 0.0);
        assert!(lorry.blocked);
        let contact_lorry_z = lorry.road_z;
        let contact_bike_z = bike_pose.translation.z;

        for _ in 0..20 {
            let prev_b = bike_pose.translation;
            bike_pose.translation.z -= 0.25;
            let (k, imp) = resolve_swept_collision(
                prev_b,
                &mut bike_pose,
                &mut bike_speed,
                &mut bike_heading,
                0.0,
                0.05,
                lorry.road_z,
                &mut lorry,
            );
            assert_eq!(k, CollisionKind::HeadOn);
            assert!(!imp);
            assert!(lorry.blocked);
            assert_eq!(lorry.road_z, contact_lorry_z);
            assert_eq!(bike_pose.translation.z, contact_bike_z);
        }

        for _ in 0..30 {
            let prev_b = bike_pose.translation;
            resolve_swept_collision(
                prev_b,
                &mut bike_pose,
                &mut bike_speed,
                &mut bike_heading,
                -1.0,
                0.05,
                lorry.road_z,
                &mut lorry,
            );
            if !lorry.blocked {
                break;
            }
        }
        assert!(!lorry.blocked);
        assert!(bike_pose.translation.x < ONCOMING_LANE_X - COMBINED_HALF_W);
    }

    #[test]
    fn side_contact_and_normal_passing_behave_cleanly() {
        let mut bike_pose = Transform::from_xyz(-1.4, 0.0, -542.0);
        let mut bike_speed = 25.0;
        let mut bike_heading = 0.0;
        let mut lorry = OncomingLorry {
            road_z: -540.0,
            speed_mps: 15.0,
            blocked: false,
            side_contacted: false,
            running_idx: 0,
            idle_blend: 0.0,
            smoothed_gain: 0.0,
            running_audio: Entity::PLACEHOLDER,
            idle_audio: Entity::PLACEHOLDER,
        };
        let (kind, impact) = resolve_swept_collision(
            Vec3::new(-1.4, 0.0, -538.0),
            &mut bike_pose,
            &mut bike_speed,
            &mut bike_heading,
            0.0,
            0.05,
            -544.0,
            &mut lorry,
        );
        assert_eq!(kind, CollisionKind::None);
        assert!(!impact);
        assert_eq!(bike_speed, 25.0);

        let mut bike_pose = Transform::from_xyz(0.5, 0.0, -540.0);
        let mut bike_speed = 20.0;
        let (kind, impact) = resolve_swept_collision(
            Vec3::new(0.2, 0.0, -539.5),
            &mut bike_pose,
            &mut bike_speed,
            &mut bike_heading,
            0.0,
            0.05,
            -540.5,
            &mut lorry,
        );
        assert_eq!(kind, CollisionKind::Side);
        assert!(impact);
        assert!(bike_speed < 20.0 && bike_speed > 0.0);
        assert!(!lorry.blocked);
    }

    #[test]
    fn traffic_update_respects_stationary_arrival_max_active_cleanup_and_replay() {
        let (mut world, bike_entity) = test_world(-3_320.0, 0.0);
        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        schedule
            .initialize(&mut world)
            .expect("traffic::update must initialize without query conflicts");

        schedule.run(&mut world);
        assert_eq!(world.query::<&OncomingLorry>().iter(&world).count(), 0);

        world.get_mut::<Bike>(bike_entity).unwrap().speed = 15.0;
        schedule.run(&mut world);
        assert_eq!(
            world.query::<&OncomingLorry>().iter(&world).count(),
            MAX_ACTIVE_LORRIES
        );
        let (lorry_z_0, speed_mps) = {
            let lorry = world.query::<&OncomingLorry>().single(&world).unwrap();
            assert!(
                (LORRY_SPEED_RANGE_KMH.0 / KMH_PER_MPS..=LORRY_SPEED_RANGE_KMH.1 / KMH_PER_MPS)
                    .contains(&lorry.speed_mps)
            );
            (lorry.road_z, lorry.speed_mps)
        };
        assert_eq!(world.query::<&SpotLight>().iter(&world).count(), 2);

        world
            .resource_mut::<Time<()>>()
            .advance_by(std::time::Duration::from_secs_f32(0.05));
        schedule.run(&mut world);
        let lorry_z_1 = world.query::<&OncomingLorry>().single(&world).unwrap().road_z;
        assert!(lorry_z_1 > lorry_z_0 && speed_mps > 0.0);

        world.resource_mut::<Arrival>().finished = true;
        world
            .query::<&mut OncomingLorry>()
            .single_mut(&mut world)
            .unwrap()
            .road_z = -3_320.0 + DESPAWN_BEHIND_DISTANCE + 5.0;
        schedule.run(&mut world);
        assert_eq!(world.query::<&OncomingLorry>().iter(&world).count(), 0);
        assert_eq!(world.query::<&SpotLight>().iter(&world).count(), 0);

        world.resource_mut::<Arrival>().finished = false;
        world.spawn((
            OncomingLorry {
                road_z: -500.0,
                speed_mps: 12.0,
                blocked: false,
                side_contacted: false,
                running_idx: 0,
                idle_blend: 0.0,
                smoothed_gain: 0.0,
                running_audio: Entity::PLACEHOLDER,
                idle_audio: Entity::PLACEHOLDER,
            },
            Transform::default(),
        ));
        world.resource_mut::<Menu>().restart = true;
        schedule.run(&mut world);
        assert_eq!(world.query::<&OncomingLorry>().iter(&world).count(), 0);
        assert_eq!(world.query::<&AudioPlayer>().iter(&world).count(), 0);
    }

    #[test]
    fn lorry_distance_gain_matches_targets_and_bounds() {
        assert_eq!(lorry_distance_gain(150.0), 0.0);
        assert_eq!(lorry_distance_gain(100.0), 0.0);
        assert!((lorry_distance_gain(75.0) - 0.005).abs() < 1e-5);
        assert!((lorry_distance_gain(50.0) - 0.020).abs() < 1e-5);
        assert!((lorry_distance_gain(25.0) - 0.060).abs() < 1e-5);
        assert!((lorry_distance_gain(10.0) - 0.120).abs() < 1e-5);
        assert!(lorry_distance_gain(0.0) <= 0.20);

        let mut prev = lorry_distance_gain(0.0);
        for d in 1..=120 {
            let g = lorry_distance_gain(d as f32);
            assert!(g <= prev + 1e-6 && g <= 0.20 && g >= 0.0);
            prev = g;
        }
    }

    #[test]
    fn running_idle_crossfade_and_despawn_fade_stay_smooth() {
        let mut lorry = OncomingLorry {
            road_z: -540.0,
            speed_mps: 14.0,
            blocked: false,
            side_contacted: false,
            running_idx: 1,
            idle_blend: 0.0,
            smoothed_gain: 0.0,
            running_audio: Entity::PLACEHOLDER,
            idle_audio: Entity::PLACEHOLDER,
        };

        for _ in 0..40 {
            let (run_g, idle_g) = lorry.update_audio(10.0, 0.0, 0.05);
            assert!(run_g <= 0.20);
            assert_eq!(idle_g, 0.0);
        }
        assert!((lorry.smoothed_gain - 0.120).abs() < 0.005);

        lorry.blocked = true;
        for _ in 0..5 {
            let (run_g, idle_g) = lorry.update_audio(10.0, 0.0, 0.05);
            assert!(run_g > 0.0 && idle_g > 0.0);
        }
        for _ in 0..10 {
            lorry.update_audio(10.0, 0.0, 0.05);
        }
        let (run_g, idle_g) = lorry.update_audio(10.0, 0.0, 0.05);
        assert_eq!(run_g, 0.0);
        assert!(idle_g > 0.0 && idle_g <= 0.120 * LORRY_IDLE_SUBDUE + 0.005);

        lorry.blocked = false;
        for _ in 0..15 {
            lorry.update_audio(10.0, 0.0, 0.05);
        }
        let (run_g, idle_g) = lorry.update_audio(10.0, 0.0, 0.05);
        assert_eq!(idle_g, 0.0);
        assert!(run_g > 0.10);

        for _ in 0..40 {
            lorry.update_audio(75.0, DESPAWN_BEHIND_DISTANCE, 0.05);
        }
        let (run_g, idle_g) = lorry.update_audio(75.0, DESPAWN_BEHIND_DISTANCE, 0.05);
        assert_eq!(run_g, 0.0);
        assert_eq!(idle_g, 0.0);
    }

    #[test]
    fn lorry_audio_assets_emitter_placement_and_cleanup() {
        let (mut world, bike_entity) = test_world(-3_320.0, 15.0);
        {
            let assets = world.resource::<LorryAssets>();
            let audio_assets = world.resource::<Assets<AudioSource>>();
            for h in &assets.running_engines {
                assert!(audio_assets.get(h).is_some());
            }
            assert!(audio_assets.get(&assets.idle_engine).is_some());
            assert_ne!(assets.running_engines[0], assets.running_engines[1]);
            assert_ne!(assets.running_engines[1], assets.running_engines[2]);
            assert_ne!(assets.running_engines[0], assets.running_engines[2]);
        }

        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        schedule.initialize(&mut world).unwrap();
        schedule.run(&mut world);

        let (lorry_entity, running_idx, running_audio, idle_audio) = {
            let (e, lorry) = world.query::<(Entity, &OncomingLorry)>().single(&world).unwrap();
            (e, lorry.running_idx, lorry.running_audio, lorry.idle_audio)
        };
        assert!(running_idx < 3);
        let run_tf = world.get::<Transform>(running_audio).unwrap();
        let idle_tf = world.get::<Transform>(idle_audio).unwrap();
        assert_eq!(run_tf.translation, LORRY_ENGINE_LOCAL_POS);
        assert_eq!(idle_tf.translation, LORRY_ENGINE_LOCAL_POS);
        assert_eq!(
            world.get::<ChildOf>(running_audio).unwrap().parent(),
            lorry_entity
        );
        let run_settings = world.get::<PlaybackSettings>(running_audio).unwrap();
        assert!(run_settings.spatial);
        assert_eq!(
            run_settings.spatial_scale.unwrap().0,
            Vec3::splat(LORRY_SPATIAL_SCALE)
        );
        assert_eq!(
            world.get::<AudioPlayer>(running_audio).unwrap().0,
            world.resource::<LorryAssets>().running_engines[running_idx]
        );
        assert_eq!(world.query::<&AudioPlayer>().iter(&world).count(), 2);

        world.resource_mut::<Arrival>().finished = true;
        world
            .query::<&mut OncomingLorry>()
            .single_mut(&mut world)
            .unwrap()
            .road_z = world.get::<Transform>(bike_entity).unwrap().translation.z + DESPAWN_BEHIND_DISTANCE + 5.0;
        schedule.run(&mut world);
        assert_eq!(world.query::<&OncomingLorry>().iter(&world).count(), 0);
        assert_eq!(world.query::<&AudioPlayer>().iter(&world).count(), 0);
    }
}
