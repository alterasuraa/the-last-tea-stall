use bevy::audio::Volume;
use bevy::prelude::*;

use super::{Bike, ROAD_END, stall::Arrival};

pub(super) const KMH_PER_MPS: f32 = 3.6;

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
pub(super) struct Potholes(pub(super) Vec<(f32, f32)>);

impl Default for Potholes {
    fn default() -> Self {
        // Keep the start and the approach to the stall clear.
        let span = -ROAD_END - 74.0 - super::track::POTHOLE_GAP;
        if span <= 0.0 {
            return Self(Vec::new());
        }

        let count = ((span / 30.0).ceil() as usize).clamp(1, 20);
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
                    let x = rand::random_range(-2.8..=2.8);
                    let z = super::track::pothole_z(14.0 + offset + 10.0 * i as f32);
                    (x, z)
                })
                .collect(),
        )
    }
}

#[derive(Component)]
pub(super) struct PotholeMarker(usize);

#[derive(Component)]
pub(super) struct EngineLoop;

#[derive(Component)]
pub(super) struct GearDisplay;

#[derive(Resource)]
pub(super) struct RideSounds {
    bump: Handle<AudioSource>,
    shift: Handle<AudioSource>,
}

pub(super) fn setup(
    mut commands: Commands,
    potholes: Res<Potholes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let mesh = meshes.add(Cuboid::new(1.25, 0.02, 1.0));
    let surface = materials.add(Color::srgb(0.025, 0.028, 0.032));

    for (i, &(x, z)) in potholes.0.iter().enumerate() {
        commands.spawn((
            PotholeMarker(i),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(surface.clone()),
            super::track::place(Transform::from_xyz(x, 0.015, z)),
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

    commands.spawn((
        EngineLoop,
        AudioPlayer::new(engine),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
    ));
    commands.insert_resource(RideSounds { bump, shift });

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

pub(super) fn sync_potholes(
    potholes: Res<Potholes>,
    mut markers: Query<(&PotholeMarker, &mut Transform)>,
) {
    if potholes.is_changed() {
        for (marker, mut pose) in &mut markers {
            let (x, z) = potholes.0[marker.0];
            *pose = super::track::place(Transform::from_xyz(x, 0.015, z));
        }
    }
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
}

pub(super) fn update_engine(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    arrival: Res<Arrival>,
    bikes: Query<&Bike>,
    mut engines: Query<&mut AudioSink, With<EngineLoop>>,
    mut displays: Query<&mut Text, With<GearDisplay>>,
    mut state: Local<EngineState>,
    sounds: Res<RideSounds>,
) {
    let Ok(bike) = bikes.single() else {
        return;
    };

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
    let target_volume = if arrival.finished {
        0.0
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

const SAMPLE_RATE: u32 = 24_000;

fn tone(hz: f32, seconds: f32) -> f32 {
    (std::f32::consts::TAU * hz * seconds).sin()
}

fn make_wav(count: u32, mut wave: impl FnMut(u32) -> f32) -> AudioSource {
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
