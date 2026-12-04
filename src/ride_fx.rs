// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::{asset::RenderAssetUsages, audio::Volume, mesh::PrimitiveTopology, prelude::*};
use rand::{Rng, SeedableRng, rngs::StdRng};

use super::{Bike, PowerState, ROAD_END, stall::Arrival};

pub(super) const KMH_PER_MPS: f32 = 3.6;
pub(super) const SAMPLE_RATE: u32 = 24_000;

const UPSHIFT_KMH: [f32; 4] = [22.0, 42.0, 62.0, 82.0];
const DOWNSHIFT_KMH: [f32; 4] = [16.0, 34.0, 53.0, 72.0];
const DRIVE_ACCELERATION: [f32; 5] = [2.6, 2.25, 1.9, 1.65, 1.55];
const RPM_PER_MPS: [f32; 5] = [565.0, 310.0, 211.0, 158.0, 112.0];
const SHIFT_CUT_SECONDS: f32 = 0.23;

#[derive(Default)]
pub(super) struct Gearbox {
    gear: usize,
    cut_remaining: f32,
}

impl Gearbox {
    pub(super) fn update(&mut self, speed: f32, throttle: bool, dt: f32) {
        let speed_kmh = speed * KMH_PER_MPS;
        self.cut_remaining = (self.cut_remaining - dt).max(0.0);

        while self.gear > 0 && speed_kmh < DOWNSHIFT_KMH[self.gear - 1] {
            self.gear -= 1;
            self.cut_remaining = 0.0;
        }
        if throttle
            && self.cut_remaining == 0.0
            && self.gear < UPSHIFT_KMH.len()
            && speed_kmh >= UPSHIFT_KMH[self.gear]
        {
            self.gear += 1;
            self.cut_remaining = SHIFT_CUT_SECONDS;
        }
    }

    pub(super) fn drive_acceleration(&self) -> f32 {
        if self.cut_remaining > 0.0 {
            -0.7
        } else {
            DRIVE_ACCELERATION[self.gear]
        }
    }

    fn pitch(&self, speed: f32) -> f32 {
        (850.0 + speed * RPM_PER_MPS[self.gear]).max(950.0) / 1000.0
    }
}

#[derive(Resource)]
pub(super) struct Potholes(pub(super) Vec<SurfaceHazard>);

pub(super) struct SurfaceHazard {
    center: Vec2,
    half_size: Vec2,
    yaw: f32,
    profile: usize,
}

impl SurfaceHazard {
    fn pose(&self) -> Transform {
        let height = if self.profile == 0 { 0.020 } else { 0.013 };
        super::track::place(
            Transform::from_xyz(self.center.x, height, self.center.y)
                .with_rotation(Quat::from_rotation_y(self.yaw))
                .with_scale(Vec3::new(self.half_size.x, 1.0, self.half_size.y)),
        )
    }

    pub(super) fn crosses(&self, from: Vec3, to: Vec3) -> bool {
        let moved = to.z - from.z;
        if moved == 0.0 {
            return false;
        }
        let fraction = (self.center.y - from.z) / moved;
        if fraction <= 0.0 || fraction > 1.0 {
            return false;
        }
        let x = from.x + fraction * (to.x - from.x);
        let offset = x - self.center.x;
        let (sin, cos) = self.yaw.sin_cos();
        let point = Vec2::new(offset * cos, offset * sin);
        let normalized = point / (self.half_size + Vec2::splat(0.13));
        if self.profile == 0 {
            normalized.abs().max_element() <= 1.0
        } else {
            normalized.length_squared() <= 1.0
        }
    }

    pub(super) fn speed_retention(&self) -> f32 {
        if self.profile == 0 { 0.76 } else { 0.58 }
    }
}

impl Default for Potholes {
    fn default() -> Self {
        // Keep the start and the approach to the stall clear.
        let span = -ROAD_END - 74.0 - super::track::pothole_gap();
        if span <= 0.0 {
            return Self(Vec::new());
        }

        let count = (span / 30.0).ceil() as usize;
        let free_space = span - 10.0 * (count - 1) as f32;
        let mut offsets: Vec<f32> = (0..count)
            .map(|_| rand::random_range(0.0..=free_space))
            .collect();
        offsets.sort_by(f32::total_cmp);

        Self(
            offsets
                .into_iter()
                .enumerate()
                .map(|(i, offset)| {
                    let x = rand::random_range(-2.65..=2.65);
                    let z = super::track::pothole_z(14.0 + offset + 10.0 * i as f32);
                    let profile = i % 4;
                    let half_size = if profile == 0 {
                        Vec2::splat(rand::random_range(0.50..0.74))
                    } else {
                        Vec2::new(
                            rand::random_range(0.63..0.94),
                            rand::random_range(0.31..0.53),
                        )
                    };
                    SurfaceHazard {
                        center: Vec2::new(x, z),
                        half_size,
                        yaw: rand::random_range(-0.55..0.55),
                        profile,
                    }
                })
                .chain(broken_patch_hazards())
                .collect(),
        )
    }
}

fn broken_patch_hazards() -> impl Iterator<Item = SurfaceHazard> {
    let start = super::track::broken_patch_z();
    // Each row shifts the damage, leaving a continuous line on the left.
    [
        (2.02, 1.8, 1.40, 0.68, -0.14, 1),
        (0.74, 4.5, 1.37, 0.82, 0.23, 2),
        (2.69, 7.7, 0.79, 0.96, -0.30, 3),
        (0.41, 10.5, 1.16, 0.68, -0.33, 3),
        (2.01, 13.6, 1.33, 0.64, 0.17, 2),
    ]
    .into_iter()
    .map(
        move |(x, offset, width, length, yaw, profile)| SurfaceHazard {
            center: Vec2::new(x, start - offset),
            half_size: Vec2::new(width, length),
            yaw,
            profile,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_patch_leaves_a_clear_left_line_on_every_ride() {
        let start = super::super::track::broken_patch_z();
        let crossing = |hazard: &SurfaceHazard, x| {
            let from = Vec3::new(x, 0.0, start);
            let to = Vec3::new(x, 0.0, start - 16.0);
            let hit = hazard.crosses(from, to);
            assert_eq!(hit, hazard.crosses(to, from));
            hit
        };
        for _ in 0..8 {
            let hazards = Potholes::default();
            let patch: Vec<_> = hazards
                .0
                .iter()
                .filter(|hazard| (start - 27.0..start + 9.0).contains(&hazard.center.y))
                .collect();
            assert_eq!(patch.len(), 5);
            for x in [-3.0, -2.0, -1.4] {
                assert!(patch.iter().all(|hazard| !crossing(hazard, x)));
            }
            for x in [-0.1, 0.75, 2.0, 3.2] {
                assert!(patch.iter().any(|hazard| crossing(hazard, x)));
            }
        }
    }
}

#[derive(Component)]
pub(super) struct PotholeMarker(usize);

#[derive(Component)]
pub(super) struct EngineLoop;

#[derive(Component)]
pub(super) struct StarterSound;

#[derive(Component)]
pub(super) struct GearDisplay;

#[derive(Resource)]
pub(super) struct RideSounds {
    bump: Handle<AudioSource>,
    shift: Handle<AudioSource>,
    starter: Handle<AudioSource>,
}

pub(super) fn setup(
    mut commands: Commands,
    potholes: Res<Potholes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    commands.spawn((
        Name::new("Broken asphalt around the potholes"),
        Mesh3d(meshes.add(broken_asphalt_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.92,
            reflectance: 0.15,
            ..default()
        })),
        Transform::default(),
    ));

    let meshes = [
        meshes.add(Cuboid::new(2.0, 0.04, 2.0)),
        meshes.add(pothole_mesh(1.7)),
        meshes.add(pothole_mesh(3.8)),
        meshes.add(pothole_mesh(5.2)),
    ];
    let bump_surface = materials.add(StandardMaterial {
        base_color: Color::srgb(0.115, 0.110, 0.095),
        perceptual_roughness: 0.90,
        reflectance: 0.14,
        ..default()
    });
    let hole_surface = materials.add(StandardMaterial {
        base_color: Color::srgb(0.13, 0.13, 0.15),
        perceptual_roughness: 0.92,
        reflectance: 0.10,
        ..default()
    });

    for (i, hazard) in potholes.0.iter().enumerate() {
        let surface = if hazard.profile == 0 {
            &bump_surface
        } else {
            &hole_surface
        };
        commands.spawn((
            PotholeMarker(i),
            Mesh3d(meshes[hazard.profile].clone()),
            MeshMaterial3d(surface.clone()),
            hazard.pose(),
        ));
    }

    let engine = audio.add(make_wav(SAMPLE_RATE * 48 / 100, |sample| {
        // One combustion pulse every 120 ms at the base playback speed.
        let cycle = SAMPLE_RATE * 12 / 100;
        let t = (sample % cycle) as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.004).min(1.0);
        let tail = ((0.120 - t) / 0.018).clamp(0.0, 1.0);
        let thump = 0.67 * tone(49.0, t) + 0.22 * tone(89.0, t);
        let crack = 0.16 * tone(184.0, t) * (-43.0 * t).exp();
        attack * tail * (-31.0 * t).exp() * (thump + crack)
    }));

    let bump = audio.add(make_wav(SAMPLE_RATE / 8, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.003).min(1.0);
        attack * (-46.0 * t).exp() * (0.7 * tone(55.0, t) + 0.3 * tone(118.0, t))
    }));

    let shift = audio.add(make_wav(SAMPLE_RATE / 16, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let envelope = (t / 0.002).min(1.0) * (-100.0 * t).exp();
        envelope * (0.6 * tone(175.0, t) + 0.25 * tone(430.0, t))
    }));

    let starter = audio.add(starter_sound());

    commands.spawn((
        EngineLoop,
        AudioPlayer::new(engine),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
    ));
    commands.insert_resource(RideSounds {
        bump,
        shift,
        starter,
    });

    commands.spawn((
        GearDisplay,
        Text::new("GEAR 1"),
        TextFont::from_font_size(18.0),
        TextColor(Color::srgb(1.0, 0.85, 0.58)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(22.0),
            right: Val::Px(24.0),
            ..default()
        },
    ));
}

fn broken_asphalt_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let start = super::track::broken_patch_z();
    let mut triangle = |points: [Vec2; 3], height: f32, value: f32| {
        let color = Color::srgb(value, value * 0.98, value * 0.94).to_linear();
        for point in points {
            positions.push(
                super::track::position(Vec3::new(point.x, height, start - point.y)).to_array(),
            );
            colors.push([color.red, color.green, color.blue, 1.0]);
        }
    };
    // A jagged repair scar links the potholes into one readable stretch of damage.
    let edges = [
        (0.0, 2.05, 2.38),
        (0.75, 0.76, 3.34),
        (2.2, 0.10, 3.75),
        (4.4, -0.97, 3.23),
        (7.2, -0.44, 3.85),
        (10.5, -1.04, 3.33),
        (13.5, -0.31, 3.68),
        (15.3, 1.65, 3.11),
        (16.0, 2.30, 2.55),
    ];
    for (index, row) in edges.windows(2).enumerate() {
        let [(near, left, right), (far, next_left, next_right)] = [row[0], row[1]];
        let a = Vec2::new(left, near);
        let b = Vec2::new(right, near);
        let c = Vec2::new(next_left, far);
        let d = Vec2::new(next_right, far);
        let tone = if index % 2 == 0 { 0.148 } else { 0.155 };
        triangle([a, b, c], 0.004, tone);
        triangle([b, d, c], 0.004, tone + 0.006);

        let mid = a.lerp(b, 0.42).lerp(c.lerp(d, 0.68), 0.52);
        for (from, to) in [
            (a.lerp(b, 0.22), mid),
            (mid, c.lerp(d, 0.62)),
            (mid, b.lerp(d, 0.70)),
        ] {
            let w = (to - from).perp().normalize() * 0.026;
            triangle([from + w, from - w, to + w], 0.007, 0.065);
            triangle([from - w, to - w, to + w], 0.007, 0.065);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 1.0, 0.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

pub(super) fn sync_potholes(
    potholes: Res<Potholes>,
    mut markers: Query<(&PotholeMarker, &mut Transform)>,
) {
    if potholes.is_changed() {
        for (marker, mut pose) in &mut markers {
            *pose = potholes.0[marker.0].pose();
        }
    }
}

fn pothole_mesh(seed: f32) -> Mesh {
    const SIDES: usize = 20;
    let rim = |i: usize| {
        let angle = (i % SIDES) as f32 * std::f32::consts::TAU / SIDES as f32;
        let radius = 1.0 + 0.10 * (angle * 3.0 + seed).sin() + 0.08 * (angle * 7.0 - seed).cos();
        Vec3::new(angle.cos() * radius, 0.0, angle.sin() * radius)
    };
    let mut positions = Vec::with_capacity(SIDES * 9);
    let mut colors = Vec::with_capacity(SIDES * 9);
    let mut triangle = |a: (Vec3, f32), b: (Vec3, f32), c: (Vec3, f32)| {
        for (point, shade) in [a, b, c] {
            positions.push(point.to_array());
            colors.push([shade, shade, shade, 1.0]);
        }
    };
    for i in 0..SIDES {
        let a = rim(i);
        let b = rim(i + 1);
        let inner_a = (a * 0.79, 0.09);
        let inner_b = (b * 0.79, 0.09);
        triangle((Vec3::ZERO, 0.055), inner_b, inner_a);
        triangle(inner_a, inner_b, (b, 0.62));
        triangle(inner_a, (b, 0.62), (a, 0.62));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 1.0, 0.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

impl RideSounds {
    pub(super) fn play_bump(&self, commands: &mut Commands) {
        commands.spawn((
            AudioPlayer::new(self.bump.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.45)),
        ));
    }
}

#[derive(Default)]
pub(super) struct EngineState {
    gear: usize,
    pitch: f32,
    volume: f32,
    starter_active: bool,
}

pub(super) fn update_engine(
    mut commands: Commands,
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    arrival: Res<Arrival>,
    bikes: Query<&Bike>,
    mut engines: Query<&mut AudioSink, With<EngineLoop>>,
    starters: Query<Entity, With<StarterSound>>,
    mut displays: Query<&mut Text, With<GearDisplay>>,
    mut state: Local<EngineState>,
    sounds: Res<RideSounds>,
) {
    let Ok(bike) = bikes.single() else {
        return;
    };

    let restarting = keys.just_pressed(KeyCode::KeyR) || menu.restart;
    if restarting || bike.power == PowerState::IgnitionOff {
        for entity in &starters {
            commands.entity(entity).despawn();
        }
        state.starter_active = false;
    } else if bike.power == PowerState::EngineStarting && !state.starter_active {
        commands.spawn((
            StarterSound,
            AudioPlayer::new(sounds.starter.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.25)),
        ));
        state.starter_active = true;
    } else if bike.power != PowerState::EngineStarting {
        state.starter_active = false;
    }

    let gearbox = &bike.gearbox;
    let shifting = gearbox.cut_remaining > 0.0;
    if shifting && gearbox.gear > state.gear && !arrival.finished {
        commands.spawn((
            AudioPlayer::new(sounds.shift.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.25)),
        ));
    }
    state.gear = gearbox.gear;

    let target_pitch = gearbox.pitch(bike.speed);
    let target_volume = if bike.power == PowerState::EngineStarting {
        if bike.start_elapsed >= super::ENGINE_CATCH_TIME {
            0.21 * ((bike.start_elapsed - super::ENGINE_CATCH_TIME)
                / (super::ENGINE_START_DURATION - super::ENGINE_CATCH_TIME))
                .clamp(0.0, 1.0)
        } else {
            0.0
        }
    } else if !bike.engine_running() {
        0.0
    } else if arrival.finished {
        0.24
    } else if shifting {
        0.055
    } else if keys.pressed(KeyCode::KeyW) && !keys.pressed(KeyCode::KeyS) {
        0.40
    } else {
        0.21
    };

    let dt = time.delta_secs().min(0.05);
    let pitch_rate = if shifting { 25.0 } else { 9.0 };
    let volume_rate = if shifting { 35.0 } else { 14.0 };
    state.pitch += (target_pitch - state.pitch) * (1.0 - (-pitch_rate * dt).exp());
    state.volume += (target_volume - state.volume) * (1.0 - (-volume_rate * dt).exp());

    if let Ok(mut sink) = engines.single_mut() {
        sink.set_speed(state.pitch.max(0.75));
        sink.set_volume(Volume::Linear(state.volume));
    }

    if let Ok(mut display) = displays.single_mut() {
        let label = if arrival.finished {
            String::new()
        } else {
            format!(
                "GEAR {}  /  {:.0} km/h",
                state.gear + 1,
                bike.speed * KMH_PER_MPS
            )
        };
        if display.0 != label {
            display.0 = label;
        }
    }
}

fn tone(hz: f32, seconds: f32) -> f32 {
    (std::f32::consts::TAU * hz * seconds).sin()
}

fn starter_sound() -> AudioSource {
    let count = (SAMPLE_RATE as f32 * super::ENGINE_START_DURATION).round() as u32;
    let mut rng = StdRng::seed_from_u64(352);
    let mut lp_sub = 0.0_f32;
    let mut lp1 = 0.0_f32;
    let mut lp2 = 0.0_f32;

    make_wav(count, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let white = rng.random_range(-1.0_f32..1.0);
        // Two-stage low-pass keeps mechanical noise warm and muffled with no harsh HF crackle.
        lp_sub += (white - lp_sub) * 0.025;
        lp1 += (white - lp1) * 0.14;
        lp2 += (lp1 - lp2) * 0.18;
        let muffled_mech = lp2 - lp_sub;

        // 1. Subdued solenoid/relay engagement thud.
        let relay = if t >= 0.004 {
            let dt = t - 0.004;
            0.18 * (dt / 0.002).min(1.0) * (-135.0 * dt).exp() * (tone(240.0, dt) + 0.5 * lp2)
        } else {
            0.0
        };

        // 2. Three slightly irregular, heavy muffled compression cranks ("krrsh-krrsh").
        let crank = |start: f32, duration_decay: f32, gain: f32| {
            if t < start {
                return 0.0;
            }
            let dt = t - start;
            let env = (dt / 0.018).min(1.0) * (-duration_decay * dt).exp();
            let body = 0.28 * tone(62.0, dt) + 0.14 * tone(108.0, dt) + 0.22 * lp_sub;
            let gear = 0.34 * muffled_mech;
            gain * env * (body + gear)
        };
        let cranks = crank(0.032, 23.0, 0.72)
            + crank(0.162, 21.0, 0.80)
            + crank(0.302, 25.0, 0.76);

        // 3. Distinct but controlled combustion catch settling into idle.
        let catch_pulse = |start: f32, hz: f32, gain: f32| {
            if t < start {
                return 0.0;
            }
            let dt = t - start;
            let attack = (dt / 0.005).min(1.0);
            let thump = 0.70 * tone(hz, dt) + 0.22 * tone(hz * 1.82, dt);
            let crack = 0.09 * tone(hz * 3.6, dt) * (-42.0 * dt).exp();
            gain * attack * (-23.0 * dt).exp() * (thump + crack)
        };
        let tail = ((super::ENGINE_START_DURATION - t) / 0.06).clamp(0.0, 1.0);
        let combustion = tail
            * (catch_pulse(super::ENGINE_CATCH_TIME, 49.0, 0.58)
                + catch_pulse(super::ENGINE_CATCH_TIME + 0.115, 50.0, 0.44));

        ((relay + cranks + combustion) * 0.78).clamp(-0.90, 0.90)
    })
}

pub(super) fn make_wav(count: u32, mut wave: impl FnMut(u32) -> f32) -> AudioSource {
    let data_size = count * 2;
    let mut bytes = Vec::with_capacity(44 + data_size as usize);

    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1_u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_size.to_le_bytes());

    for i in 0..count {
        let sample = (wave(i).clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }

    AudioSource {
        bytes: bytes.into(),
    }
}
