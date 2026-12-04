// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::{asset::RenderAssetUsages, audio::Volume, mesh::PrimitiveTopology, prelude::*};
use rand::{Rng, SeedableRng, rngs::StdRng};

use super::{Bike, IndicatorSide, PowerState, ROAD_END, stall::Arrival};

pub(super) const KMH_PER_MPS: f32 = 3.6;
pub(super) const SAMPLE_RATE: u32 = 24_000;

const UPSHIFT_KMH: [f32; 4] = [22.0, 42.0, 62.0, 82.0];
const DOWNSHIFT_KMH: [f32; 4] = [16.0, 34.0, 53.0, 72.0];
const DRIVE_ACCELERATION: [f32; 5] = [2.6, 2.25, 1.9, 1.65, 1.55];
const SHIFT_CUT_SECONDS: f32 = 0.23;
const IDLE_RPM: f32 = 760.0;
const MAX_RPM: f32 = 3_400.0;
const SHUTDOWN_DURATION: f32 = 0.25;

// Centralized Stage 2 mechanical & environmental riding audio gains / timings.
const INDICATOR_TICK_VOLUME: f32 = 0.07;
const SWITCH_CLICK_VOLUME: f32 = 0.16;
const HORN_VOLUME: f32 = 0.14;
const BUMP_MAX_VOLUME: f32 = 0.42;
const BUMP_COOLDOWN_SECONDS: f32 = 0.16;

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

    #[test]
    fn virtual_rpm_stays_within_bullet_bounds_and_responds_to_load() {
        let idle = target_virtual_rpm(0.0, 0.0);
        assert!((650.0..=800.0).contains(&idle));
        assert!((rpm_to_pitch(idle) - 0.76).abs() < 0.01);

        let cruise_30 = target_virtual_rpm(30.0 / KMH_PER_MPS, 0.0);
        let cruise_60 = target_virtual_rpm(60.0 / KMH_PER_MPS, 0.0);
        let cruise_100 = target_virtual_rpm(100.0 / KMH_PER_MPS, 0.0);
        assert!(idle < cruise_30 && cruise_30 < cruise_60 && cruise_60 < cruise_100);
        assert!(cruise_100 <= MAX_RPM);

        let accel_60 = target_virtual_rpm(60.0 / KMH_PER_MPS, 1.0);
        assert!(accel_60 > cruise_60);
        assert!(target_virtual_rpm(110.0 / KMH_PER_MPS, 1.0) <= MAX_RPM);
    }

    #[test]
    fn update_engine_initializes_and_manages_shutdown_lifecycle() {
        let mut world = World::new();
        let mut audio = Assets::<AudioSource>::default();
        let handle = audio.add(AudioSource {
            bytes: vec![0; 44].into(),
        });
        world.insert_resource(audio);
        world.insert_resource(RideSounds {
            bump: handle.clone(),
            shift: handle.clone(),
            starter: handle.clone(),
            shutdown: handle.clone(),
            tick_on: handle.clone(),
            tick_off: handle.clone(),
            ignition_click: handle.clone(),
            switch_click: handle,
        });
        world.insert_resource(crate::menu::Menu::default());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(Arrival::default());

        let bike_entity = world.spawn(Bike::default()).id();
        let mut schedule = Schedule::default();
        schedule.add_systems(update_engine);
        schedule
            .initialize(&mut world)
            .expect("update_engine must initialize without B0001 conflicts");

        // IgnitionOff -> no shutdown sound.
        schedule.run(&mut world);
        assert_eq!(
            world.query::<&ShutdownSound>().iter(&world).count(),
            0
        );

        // EngineRunning -> IgnitionOff spawns one ShutdownSound.
        world.get_mut::<Bike>(bike_entity).unwrap().power = PowerState::EngineRunning;
        schedule.run(&mut world);
        world.get_mut::<Bike>(bike_entity).unwrap().power = PowerState::IgnitionOff;
        schedule.run(&mut world);
        assert_eq!(
            world.query::<&ShutdownSound>().iter(&world).count(),
            1
        );

        // Subsequent EngineStarting cancels stale ShutdownSound and spawns StarterSound.
        world.get_mut::<Bike>(bike_entity).unwrap().power = PowerState::EngineStarting;
        schedule.run(&mut world);
        assert_eq!(
            world.query::<&ShutdownSound>().iter(&world).count(),
            0
        );
        assert_eq!(
            world.query::<&StarterSound>().iter(&world).count(),
            1
        );

        // Replay reset clears active StarterSound.
        world.resource_mut::<crate::menu::Menu>().restart = true;
        schedule.run(&mut world);
        assert_eq!(
            world.query::<&StarterSound>().iter(&world).count(),
            0
        );
    }
}

#[derive(Component)]
pub(super) struct PotholeMarker(usize);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum LoopChannel {
    Engine,
    Load,
    Horn,
}

#[derive(Component)]
pub(super) struct StarterSound;

#[derive(Component)]
pub(super) struct ShutdownSound;

#[derive(Component)]
pub(super) struct GearDisplay;

#[derive(Resource)]
pub(super) struct RideSounds {
    bump: Handle<AudioSource>,
    shift: Handle<AudioSource>,
    starter: Handle<AudioSource>,
    shutdown: Handle<AudioSource>,
    tick_on: Handle<AudioSource>,
    tick_off: Handle<AudioSource>,
    ignition_click: Handle<AudioSource>,
    switch_click: Handle<AudioSource>,
}

pub(super) fn setup(
    mut commands: Commands,
    potholes: Res<Potholes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut road_materials: ResMut<Assets<crate::road_lighting::RoadBeamMaterial>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    commands.spawn((
        Name::new("Broken asphalt around the potholes"),
        Mesh3d(meshes.add(broken_asphalt_mesh())),
        MeshMaterial3d(road_materials.add(crate::road_lighting::road_material(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.92,
            reflectance: 0.15,
            ..default()
        }))),
        Transform::default(),
    ));

    let meshes = [
        meshes.add(Cuboid::new(2.0, 0.04, 2.0)),
        meshes.add(pothole_mesh(1.7)),
        meshes.add(pothole_mesh(3.8)),
        meshes.add(pothole_mesh(5.2)),
    ];
    let bump_surface = road_materials.add(crate::road_lighting::road_material(StandardMaterial {
        base_color: Color::srgb(0.115, 0.110, 0.095),
        perceptual_roughness: 0.90,
        reflectance: 0.14,
        ..default()
    }));
    let hole_surface = road_materials.add(crate::road_lighting::road_material(StandardMaterial {
        base_color: Color::srgb(0.13, 0.13, 0.15),
        perceptual_roughness: 0.92,
        reflectance: 0.10,
        ..default()
    }));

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

    let bump = audio.add(suspension_bump_sound());

    let shift = audio.add(make_wav(SAMPLE_RATE / 16, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let envelope = (t / 0.002).min(1.0) * (-100.0 * t).exp();
        envelope * (0.6 * tone(175.0, t) + 0.25 * tone(430.0, t))
    }));

    let engine_load = audio.add(make_wav(SAMPLE_RATE * 48 / 100, |sample| {
        // Phase-aligned companion harmonic layer that fades in under throttle load.
        let cycle = SAMPLE_RATE * 12 / 100;
        let t = (sample % cycle) as f32 / SAMPLE_RATE as f32;
        let attack = (t / 0.005).min(1.0);
        let tail = ((0.120 - t) / 0.018).clamp(0.0, 1.0);
        let warmth = 0.45 * tone(98.0, t) + 0.28 * tone(147.0, t) * (-26.0 * t).exp();
        attack * tail * (-24.0 * t).exp() * warmth
    }));

    let starter = audio.add(starter_sound());
    let shutdown = audio.add(shutdown_sound());
    let horn = audio.add(horn_sound());
    let tick_on = audio.add(relay_tick_sound(true));
    let tick_off = audio.add(relay_tick_sound(false));
    let ignition_click = audio.add(switch_click_sound(true));
    let switch_click = audio.add(switch_click_sound(false));

    for (channel, source) in [
        (LoopChannel::Engine, engine),
        (LoopChannel::Load, engine_load),
        (LoopChannel::Horn, horn),
    ] {
        commands.spawn((
            channel,
            AudioPlayer::new(source),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }
    commands.insert_resource(RideSounds {
        bump,
        shift,
        starter,
        shutdown,
        tick_on,
        tick_off,
        ignition_click,
        switch_click,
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

pub(super) struct EngineState {
    gear: usize,
    virtual_rpm: f32,
    load: f32,
    pitch: f32,
    volume: f32,
    load_volume: f32,
    horn_volume: f32,
    starter_active: bool,
    was_running: bool,
    last_ignition: Option<bool>,
    last_high_beam: Option<bool>,
    last_fog_lights: Option<bool>,
    last_indicator: Option<Option<IndicatorSide>>,
    last_indicator_lit: bool,
    last_bump: u32,
    bump_cooldown: f32,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            gear: 0,
            virtual_rpm: IDLE_RPM,
            load: 0.0,
            pitch: IDLE_RPM / 1000.0,
            volume: 0.0,
            load_volume: 0.0,
            horn_volume: 0.0,
            starter_active: false,
            was_running: false,
            last_ignition: None,
            last_high_beam: None,
            last_fog_lights: None,
            last_indicator: None,
            last_indicator_lit: false,
            last_bump: 0,
            bump_cooldown: 0.0,
        }
    }
}

fn target_virtual_rpm(speed_mps: f32, load: f32) -> f32 {
    let speed_kmh = (speed_mps * KMH_PER_MPS).max(0.0);
    let cruise_rpm = IDLE_RPM + 18.0 * speed_kmh + 0.029 * speed_kmh * speed_kmh;
    (cruise_rpm + 260.0 * load.clamp(0.0, 1.0)).clamp(IDLE_RPM, MAX_RPM)
}

fn rpm_to_pitch(rpm: f32) -> f32 {
    (rpm / 1000.0).clamp(0.75, MAX_RPM / 1000.0)
}

pub(super) fn update_engine(
    mut commands: Commands,
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    arrival: Res<Arrival>,
    bikes: Query<&Bike>,
    mut loops: Query<(&LoopChannel, &mut AudioSink)>,
    starters: Query<Entity, (With<StarterSound>, Without<ShutdownSound>)>,
    shutdowns: Query<Entity, (With<ShutdownSound>, Without<StarterSound>)>,
    mut displays: Query<&mut Text, With<GearDisplay>>,
    mut state: Local<EngineState>,
    sounds: Res<RideSounds>,
) {
    let Ok(bike) = bikes.single() else {
        return;
    };

    let dt = time.delta_secs().min(0.05);
    state.bump_cooldown = (state.bump_cooldown - dt).max(0.0);

    let restarting = keys.just_pressed(KeyCode::KeyR) || menu.restart;
    if restarting {
        for entity in &starters {
            commands.entity(entity).despawn();
        }
        for entity in &shutdowns {
            commands.entity(entity).despawn();
        }
        *state = EngineState::default();
    } else if bike.power == PowerState::IgnitionOff {
        for entity in &starters {
            commands.entity(entity).despawn();
        }
        if state.was_running {
            commands.spawn((
                ShutdownSound,
                AudioPlayer::new(sounds.shutdown.clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.30)),
            ));
        }
        state.starter_active = false;
    } else if bike.power == PowerState::EngineStarting && !state.starter_active {
        for entity in &shutdowns {
            commands.entity(entity).despawn();
        }
        commands.spawn((
            StarterSound,
            AudioPlayer::new(sounds.starter.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.25)),
        ));
        state.starter_active = true;
    } else if bike.power != PowerState::EngineStarting {
        state.starter_active = false;
    }
    state.was_running = bike.engine_running();

    // Mechanical switch clicks (only on valid transitions after initial frame).
    let ignition_on = bike.ignition_on();
    if let Some(prev_ign) = state.last_ignition
        && prev_ign != ignition_on
        && !restarting
    {
        commands.spawn((
            AudioPlayer::new(sounds.ignition_click.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(SWITCH_CLICK_VOLUME)),
        ));
    }
    state.last_ignition = Some(ignition_on);

    if let Some(prev_hb) = state.last_high_beam
        && prev_hb != bike.high_beam
        && ignition_on
        && !restarting
    {
        commands.spawn((
            AudioPlayer::new(sounds.switch_click.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(SWITCH_CLICK_VOLUME * 0.85)),
        ));
    }
    state.last_high_beam = Some(bike.high_beam);

    if let Some(prev_fog) = state.last_fog_lights
        && prev_fog != bike.fog_lights
        && ignition_on
        && !restarting
    {
        commands.spawn((
            AudioPlayer::new(sounds.switch_click.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(SWITCH_CLICK_VOLUME * 0.85)),
        ));
    }
    state.last_fog_lights = Some(bike.fog_lights);

    let indicator_lit = bike.indicator_lit();
    if !restarting
        && let Some(prev_ind) = state.last_indicator
    {
        let ind_changed = prev_ind != bike.indicator;
        if ind_changed && ignition_on {
            commands.spawn((
                AudioPlayer::new(sounds.switch_click.clone()),
                PlaybackSettings::DESPAWN
                    .with_volume(Volume::Linear(SWITCH_CLICK_VOLUME * 0.85)),
            ));
        }
        if bike.indicator.is_some()
            && ignition_on
            && ((ind_changed && indicator_lit) || (!ind_changed && indicator_lit != state.last_indicator_lit))
        {
            let tick = if indicator_lit {
                sounds.tick_on.clone()
            } else {
                sounds.tick_off.clone()
            };
            commands.spawn((
                AudioPlayer::new(tick),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(INDICATOR_TICK_VOLUME)),
            ));
        }
    }
    state.last_indicator = Some(bike.indicator);
    state.last_indicator_lit = indicator_lit;

    // Suspension / pothole impacts with cooldown and severity/speed scaling.
    if bike.bump_count != state.last_bump {
        state.last_bump = bike.bump_count;
        if !restarting && state.bump_cooldown <= 0.0 {
            let speed_scale = 0.35 + 0.65 * (bike.speed / 22.0).clamp(0.0, 1.0);
            let vol = (BUMP_MAX_VOLUME * bike.bump_severity.clamp(0.3, 1.0) * speed_scale)
                .clamp(0.08, BUMP_MAX_VOLUME);
            commands.spawn((
                AudioPlayer::new(sounds.bump.clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
            ));
            state.bump_cooldown = BUMP_COOLDOWN_SECONDS;
        }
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

    let target_load =
        if bike.engine_running() && !arrival.finished && keys.pressed(KeyCode::KeyW) && !keys.pressed(KeyCode::KeyS) {
            1.0
        } else {
            0.0
        };
    let load_rate = if target_load > state.load { 7.5 } else { 4.2 };
    state.load += (target_load - state.load) * (1.0 - (-load_rate * dt).exp());

    let target_rpm = target_virtual_rpm(bike.speed, state.load);
    let rpm_rate = if target_rpm > state.virtual_rpm { 5.5 } else { 3.2 };
    state.virtual_rpm += (target_rpm - state.virtual_rpm) * (1.0 - (-rpm_rate * dt).exp());
    let target_pitch = rpm_to_pitch(state.virtual_rpm);

    let (target_volume, target_load_volume) = if bike.power == PowerState::EngineStarting {
        let catch = if bike.start_elapsed >= super::ENGINE_CATCH_TIME {
            ((bike.start_elapsed - super::ENGINE_CATCH_TIME)
                / (super::ENGINE_START_DURATION - super::ENGINE_CATCH_TIME))
                .clamp(0.0, 1.0)
        } else {
            0.0
        };
        (0.21 * catch, 0.0)
    } else if !bike.engine_running() {
        (0.0, 0.0)
    } else if arrival.finished {
        (0.24, 0.0)
    } else {
        let base = 0.21 + 0.17 * state.load;
        let cut = if shifting { 0.72 } else { 1.0 };
        (base * cut, 0.11 * state.load * cut)
    };

    let target_horn = if ignition_on && !arrival.finished && keys.pressed(KeyCode::KeyB) {
        HORN_VOLUME
    } else {
        0.0
    };
    let horn_rate = if target_horn > state.horn_volume { 55.0 } else { 45.0 };
    state.horn_volume += (target_horn - state.horn_volume) * (1.0 - (-horn_rate * dt).exp());

    let pitch_rate = 8.0;
    let volume_rate = if !bike.engine_running() { 11.0 } else { 12.0 };
    state.pitch += (target_pitch - state.pitch) * (1.0 - (-pitch_rate * dt).exp());
    state.volume += (target_volume - state.volume) * (1.0 - (-volume_rate * dt).exp());
    state.load_volume += (target_load_volume - state.load_volume) * (1.0 - (-volume_rate * dt).exp());

    let pitch = state.pitch.max(0.75);
    for (channel, mut sink) in &mut loops {
        match channel {
            LoopChannel::Engine => {
                sink.set_speed(pitch);
                sink.set_volume(Volume::Linear(state.volume));
            }
            LoopChannel::Load => {
                sink.set_speed(pitch);
                sink.set_volume(Volume::Linear(state.load_volume));
            }
            LoopChannel::Horn => sink.set_volume(Volume::Linear(state.horn_volume)),
        }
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

fn shutdown_sound() -> AudioSource {
    let count = (SAMPLE_RATE as f32 * SHUTDOWN_DURATION).round() as u32;
    let mut rng = StdRng::seed_from_u64(353);
    let mut lp_low = 0.0_f32;
    let mut lp_mid = 0.0_f32;

    make_wav(count, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let white = rng.random_range(-1.0_f32..1.0);
        lp_low += (white - lp_low) * 0.03;
        lp_mid += (white - lp_mid) * 0.14;

        let tail = ((SHUTDOWN_DURATION - t) / 0.05).clamp(0.0, 1.0);
        // Final decaying exhaust thump and soft mechanical settle.
        let p1 = 0.44 * (-19.0 * t).exp() * (0.72 * tone(46.0, t) + 0.20 * tone(82.0, t));
        let p2 = if t >= 0.105 {
            let dt = t - 0.105;
            0.24 * (dt / 0.004).min(1.0) * (-22.0 * dt).exp() * tone(39.0, dt)
        } else {
            0.0
        };
        let settle = 0.14 * (-16.0 * t).exp() * (lp_mid - lp_low);

        (tail * (p1 + p2 + settle) * 0.80).clamp(-0.85, 0.85)
    })
}

fn suspension_bump_sound() -> AudioSource {
    let count = SAMPLE_RATE * 13 / 100;
    let mut rng = StdRng::seed_from_u64(354);
    let mut lp = 0.0_f32;
    make_wav(count, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let white = rng.random_range(-1.0_f32..1.0);
        lp += (white - lp) * 0.09;
        let attack = (t / 0.004).min(1.0);
        let thud = 0.65 * tone(52.0, t) + 0.25 * tone(104.0, t) + 0.20 * lp;
        (attack * (-38.0 * t).exp() * thud).clamp(-0.90, 0.90)
    })
}

fn horn_sound() -> AudioSource {
    // 395 Hz completes an exact integer number of cycles in 1.0 s for click-free looping.
    make_wav(SAMPLE_RATE, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let raw = 0.56 * tone(395.0, t)
            + 0.24 * tone(790.0, t)
            + 0.14 * tone(1185.0, t)
            + 0.06 * tone(1580.0, t);
        (raw * 0.72).clamp(-0.85, 0.85)
    })
}

fn relay_tick_sound(on_phase: bool) -> AudioSource {
    let count = SAMPLE_RATE * 24 / 1000;
    let mut rng = StdRng::seed_from_u64(if on_phase { 355 } else { 356 });
    let mut lp = 0.0_f32;
    let (hi, lo, gain) = if on_phase {
        (1150.0, 380.0, 0.75)
    } else {
        (880.0, 310.0, 0.58)
    };
    make_wav(count, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let white = rng.random_range(-1.0_f32..1.0);
        lp += (white - lp) * 0.25;
        let env = (t / 0.0007).min(1.0) * (-230.0 * t).exp();
        let click = 0.45 * tone(hi, t) + 0.35 * tone(lo, t) + 0.20 * lp;
        (gain * env * click).clamp(-0.85, 0.85)
    })
}

fn switch_click_sound(ignition: bool) -> AudioSource {
    let count = if ignition {
        SAMPLE_RATE * 28 / 1000
    } else {
        SAMPLE_RATE * 18 / 1000
    };
    let mut rng = StdRng::seed_from_u64(if ignition { 357 } else { 358 });
    let mut lp = 0.0_f32;
    let (hi, lo, decay) = if ignition {
        (780.0, 320.0, 175.0)
    } else {
        (1350.0, 540.0, 260.0)
    };
    make_wav(count, |sample| {
        let t = sample as f32 / SAMPLE_RATE as f32;
        let white = rng.random_range(-1.0_f32..1.0);
        lp += (white - lp) * 0.22;
        let env = (t / 0.0006).min(1.0) * (-decay * t).exp();
        (0.70 * env * (0.42 * tone(hi, t) + 0.38 * tone(lo, t) + 0.20 * lp)).clamp(-0.85, 0.85)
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
