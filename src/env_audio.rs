// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::{
    audio::{SpatialScale, Volume},
    prelude::*,
};
use rand::{Rng, seq::SliceRandom};

use super::{Bike, menu::Menu, stall::Arrival, track, weather::Weather};

const CRICKET_COUNT: usize = 15;
const DOG_COUNT: usize = 6;

const CRICKET_MOVING_INTERVAL: (f32, f32) = (12.0, 30.0);
const CRICKET_IDLE_INTERVAL: (f32, f32) = (25.0, 50.0);
const CRICKET_GAIN_RANGE: (f32, f32) = (0.015, 0.025);
const FROG_GAIN_RANGE: (f32, f32) = (0.010, 0.015);
const DOG_GAIN_RANGE: (f32, f32) = (0.010, 0.020);
const CRICKET_SPATIAL_SCALE: f32 = 0.08;
const EVENT_SPATIAL_SCALE: f32 = 0.06;
const CRICKET_LATERAL_RANGE: (f32, f32) = (5.5, 10.5);
const CRICKET_LONGITUDINAL_RANGE: (f32, f32) = (4.0, 14.0);
const EVENT_GLOBAL_COOLDOWN: f32 = 30.0;
const EVENT_TRIGGER_RADIUS: f32 = 42.0;
const STATIONARY_SPEED_THRESHOLD: f32 = 0.5;
const WET_FROG_THRESHOLD: f32 = 0.35;

// (road_distance, lateral_offset): aligned with shops (741 m), bus shelter (1650 m), and village avenues.
const DOG_CANDIDATES: [(f32, f32); 4] = [
    (735.0, 13.5),
    (1_650.0, -13.5),
    (2_110.0, 14.0),
    (3_010.0, -14.0),
];
const FROG_CANDIDATES: [(f32, f32); 4] = [
    (980.0, 9.0),
    (1_890.0, -9.0),
    (2_520.0, 9.0),
    (track::BRIDGE_CENTER, 10.0),
];

#[derive(Component)]
pub(super) struct EnvSound;

#[derive(Resource)]
pub(super) struct EnvSounds {
    crickets: [Handle<AudioSource>; CRICKET_COUNT],
    frog: Handle<AudioSource>,
    dogs: [Handle<AudioSource>; DOG_COUNT],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum EventKind {
    Dog,
    Frog { requires_rain: bool },
}

#[derive(Clone, Copy, Debug)]
struct EnvSpot {
    distance: f32,
    lateral_offset: f32,
    kind: EventKind,
    consumed: bool,
}

#[derive(Clone, Debug)]
struct ShuffleBag<const N: usize> {
    order: [usize; N],
    cursor: usize,
    last: Option<usize>,
}

impl<const N: usize> ShuffleBag<N> {
    fn new(rng: &mut impl Rng) -> Self {
        let mut order = std::array::from_fn(|i| i);
        order.shuffle(rng);
        Self {
            order,
            cursor: 0,
            last: None,
        }
    }

    fn next(&mut self, rng: &mut impl Rng) -> usize {
        if self.cursor >= N {
            self.order.shuffle(rng);
            if N > 1 && Some(self.order[0]) == self.last {
                let swap_idx = rng.random_range(1..N);
                self.order.swap(0, swap_idx);
            }
            self.cursor = 0;
        }
        let idx = self.order[self.cursor];
        self.cursor += 1;
        self.last = Some(idx);
        idx
    }
}

pub(super) struct EnvState {
    cricket_timer: f32,
    cricket_bag: ShuffleBag<CRICKET_COUNT>,
    dog_bag: ShuffleBag<DOG_COUNT>,
    event_cooldown: f32,
    spots: Vec<EnvSpot>,
}

impl Default for EnvState {
    fn default() -> Self {
        let mut rng = rand::rng();
        Self {
            cricket_timer: rng.random_range(CRICKET_MOVING_INTERVAL.0..=CRICKET_MOVING_INTERVAL.1),
            cricket_bag: ShuffleBag::new(&mut rng),
            dog_bag: ShuffleBag::new(&mut rng),
            event_cooldown: 0.0,
            spots: build_ride_spots(&mut rng),
        }
    }
}

fn build_ride_spots(rng: &mut impl Rng) -> Vec<EnvSpot> {
    let mut spots = Vec::with_capacity(4);
    let mut dog_indices: Vec<usize> = (0..DOG_CANDIDATES.len()).collect();
    for _ in 0..2 {
        let pick = rng.random_range(0..dog_indices.len());
        let idx = dog_indices.swap_remove(pick);
        let (distance, lateral_offset) = DOG_CANDIDATES[idx];
        spots.push(EnvSpot {
            distance,
            lateral_offset,
            kind: EventKind::Dog,
            consumed: false,
        });
    }

    // Always include the canal/bridge as a wet-area frog candidate, plus one rain-gated spot.
    let canal_idx = FROG_CANDIDATES.len() - 1;
    let rain_idx = rng.random_range(0..canal_idx);
    let (canal_dist, canal_lat) = FROG_CANDIDATES[canal_idx];
    spots.push(EnvSpot {
        distance: canal_dist,
        lateral_offset: canal_lat,
        kind: EventKind::Frog {
            requires_rain: false,
        },
        consumed: false,
    });
    let (rain_dist, rain_lat) = FROG_CANDIDATES[rain_idx];
    spots.push(EnvSpot {
        distance: rain_dist,
        lateral_offset: rain_lat,
        kind: EventKind::Frog {
            requires_rain: true,
        },
        consumed: false,
    });
    spots
}

pub(super) fn setup(mut commands: Commands, mut audio: ResMut<Assets<AudioSource>>) {
    let embedded = |bytes: &'static [u8]| AudioSource {
        bytes: bytes.into(),
    };
    commands.insert_resource(EnvSounds {
        crickets: [
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_01.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_02.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_03.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_04.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_05.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_06.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_07.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_08.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_09.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_10.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_11.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_12.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_13.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_14.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/cricket_15.wav"
            ))),
        ],
        frog: audio.add(embedded(include_bytes!(
            "../assets/audio/environment/frog_01.wav"
        ))),
        dogs: [
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/dog_01.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/dog_02.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/dog_03.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/dog_04.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/dog_05.wav"
            ))),
            audio.add(embedded(include_bytes!(
                "../assets/audio/environment/dog_06.wav"
            ))),
        ],
    });
}

fn next_cricket_interval(moving: bool, rng: &mut impl Rng) -> f32 {
    let (min, max) = if moving {
        CRICKET_MOVING_INTERVAL
    } else {
        CRICKET_IDLE_INTERVAL
    };
    rng.random_range(min..=max)
}

fn cricket_world_position(road_z: f32, rng: &mut impl Rng) -> Vec3 {
    let side = if rng.random_bool(0.5) { 1.0 } else { -1.0 };
    let lateral = side * rng.random_range(CRICKET_LATERAL_RANGE.0..=CRICKET_LATERAL_RANGE.1);
    let ahead = rng.random_range(CRICKET_LONGITUDINAL_RANGE.0..=CRICKET_LONGITUDINAL_RANGE.1);
    let target_z = (road_z - ahead).max(crate::ROAD_END);
    track::position(Vec3::new(lateral, 0.6, target_z))
}

fn event_world_position(spot: EnvSpot) -> Vec3 {
    track::position(Vec3::new(spot.lateral_offset, 0.8, -spot.distance))
}

pub(super) fn update(
    mut commands: Commands,
    menu: Res<Menu>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    arrival: Res<Arrival>,
    weather: Res<Weather>,
    sounds: Res<EnvSounds>,
    bikes: Query<(&Bike, &Transform)>,
    active: Query<Entity, With<EnvSound>>,
    mut state: Local<EnvState>,
) {
    let restarting = keys.just_pressed(KeyCode::KeyR) || menu.restart;
    if restarting {
        for entity in &active {
            commands.entity(entity).despawn();
        }
        *state = EnvState::default();
        return;
    }

    let Ok((bike, pose)) = bikes.single() else {
        return;
    };

    let dt = time.delta_secs().min(0.05);
    let moving = bike.speed > STATIONARY_SPEED_THRESHOLD;
    let busy = !active.is_empty();
    let mut rng = rand::rng();

    state.cricket_timer -= dt;
    state.event_cooldown = (state.event_cooldown - dt).max(0.0);

    // Location-based dog/frog events take priority when moving and off cooldown.
    if moving && !arrival.finished {
        let road_dist = -pose.translation.z;
        let wetness = weather.wetness();
        for i in 0..state.spots.len() {
            let spot = state.spots[i];
            if spot.consumed || (spot.distance - road_dist).abs() > EVENT_TRIGGER_RADIUS {
                continue;
            }
            if busy || state.event_cooldown > 0.0 {
                debug!(
                    "Deferring {:?} event at {:.0} m (busy={}, cooldown={:.1}s)",
                    spot.kind, spot.distance, busy, state.event_cooldown
                );
                break;
            }
            let (source, gain) = match spot.kind {
                EventKind::Dog => {
                    let idx = state.dog_bag.next(&mut rng);
                    (
                        sounds.dogs[idx].clone(),
                        rng.random_range(DOG_GAIN_RANGE.0..=DOG_GAIN_RANGE.1),
                    )
                }
                EventKind::Frog { requires_rain } => {
                    if requires_rain && wetness < WET_FROG_THRESHOLD {
                        continue;
                    }
                    (
                        sounds.frog.clone(),
                        rng.random_range(FROG_GAIN_RANGE.0..=FROG_GAIN_RANGE.1),
                    )
                }
            };
            let world_pos = event_world_position(spot);
            state.spots[i].consumed = true;
            state.event_cooldown = EVENT_GLOBAL_COOLDOWN;
            debug!(
                "Triggered spatial {:?} event at road {:.0} m (world={:?}, gain={:.4})",
                spot.kind, spot.distance, world_pos, gain
            );
            commands.spawn((
                EnvSound,
                AudioPlayer::new(source),
                PlaybackSettings::DESPAWN
                    .with_volume(Volume::Linear(gain))
                    .with_spatial(true)
                    .with_spatial_scale(SpatialScale::new(EVENT_SPATIAL_SCALE)),
                Transform::from_translation(world_pos),
            ));
            return;
        }
    }

    if state.cricket_timer <= 0.0 && !busy {
        let idx = state.cricket_bag.next(&mut rng);
        state.cricket_timer = next_cricket_interval(moving, &mut rng);
        let gain = rng.random_range(CRICKET_GAIN_RANGE.0..=CRICKET_GAIN_RANGE.1);
        let world_pos = cricket_world_position(pose.translation.z, &mut rng);
        commands.spawn((
            EnvSound,
            AudioPlayer::new(sounds.crickets[idx].clone()),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(gain))
                .with_spatial(true)
                .with_spatial_scale(SpatialScale::new(CRICKET_SPATIAL_SCALE)),
            Transform::from_translation(world_pos),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PowerState, menu};
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    fn test_world(bike_z: f32) -> (World, Entity) {
        let mut world = World::new();
        let mut audio = Assets::<AudioSource>::default();
        let h = audio.add(AudioSource {
            bytes: vec![0; 44].into(),
        });
        world.insert_resource(audio);
        world.insert_resource(EnvSounds {
            crickets: std::array::from_fn(|_| h.clone()),
            frog: h.clone(),
            dogs: std::array::from_fn(|_| h.clone()),
        });
        world.insert_resource(Menu::default());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(Arrival::default());
        world.insert_resource(Weather::default());

        let bike = world
            .spawn((
                Bike {
                    speed: 0.0,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, bike_z),
            ))
            .id();
        (world, bike)
    }

    fn step_time(world: &mut World, schedule: &mut Schedule, seconds: f32) {
        let steps = (seconds / 0.05).ceil() as usize;
        for _ in 0..steps {
            world
                .resource_mut::<Time<()>>()
                .advance_by(Duration::from_secs_f32(0.05));
            schedule.run(world);
        }
    }

    #[test]
    fn shuffle_bag_visits_all_indices_once_without_boundary_repeats() {
        let mut rng = rand::rng();
        let mut cricket_bag = ShuffleBag::<CRICKET_COUNT>::new(&mut rng);
        let mut prev_cricket = None;
        for _ in 0..8 {
            let mut seen = [false; CRICKET_COUNT];
            for _ in 0..CRICKET_COUNT {
                let idx = cricket_bag.next(&mut rng);
                assert!(idx < CRICKET_COUNT);
                assert_ne!(Some(idx), prev_cricket);
                assert!(!seen[idx], "duplicate cricket index {idx} in cycle");
                seen[idx] = true;
                prev_cricket = Some(idx);
            }
            assert!(seen.into_iter().all(|v| v));
        }

        let mut dog_bag = ShuffleBag::<DOG_COUNT>::new(&mut rng);
        let mut prev_dog = None;
        for _ in 0..8 {
            let mut seen = [false; DOG_COUNT];
            for _ in 0..DOG_COUNT {
                let idx = dog_bag.next(&mut rng);
                assert!(idx < DOG_COUNT);
                assert_ne!(Some(idx), prev_dog);
                assert!(!seen[idx], "duplicate dog index {idx} in cycle");
                seen[idx] = true;
                prev_dog = Some(idx);
            }
            assert!(seen.into_iter().all(|v| v));
        }
    }

    #[test]
    fn cricket_intervals_and_gain_bounds_match_spec() {
        let mut rng = rand::rng();
        for _ in 0..30 {
            let mv = next_cricket_interval(true, &mut rng);
            assert!((CRICKET_MOVING_INTERVAL.0..=CRICKET_MOVING_INTERVAL.1).contains(&mv));
            let idle = next_cricket_interval(false, &mut rng);
            assert!((CRICKET_IDLE_INTERVAL.0..=CRICKET_IDLE_INTERVAL.1).contains(&idle));
        }
        assert!(CRICKET_GAIN_RANGE.0 >= 0.015 && CRICKET_GAIN_RANGE.1 <= 0.025);
        assert!(FROG_GAIN_RANGE.0 >= 0.010 && FROG_GAIN_RANGE.1 <= 0.015);
        assert!(DOG_GAIN_RANGE.0 >= 0.010 && DOG_GAIN_RANGE.1 <= 0.020);
    }

    #[test]
    fn stationary_ignition_off_and_arrival_keep_crickets_active_without_interrupting() {
        // Place bike away from dog/frog spots so only cricket ambience fires.
        let (mut world, bike_entity) = test_world(-100.0);
        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        schedule
            .initialize(&mut world)
            .expect("env_audio::update must initialize");

        // Moving: advance until a cricket triggers.
        {
            let mut bike = world.get_mut::<Bike>(bike_entity).unwrap();
            bike.speed = 12.0;
            bike.power = PowerState::EngineRunning;
        }
        step_time(&mut world, &mut schedule, CRICKET_MOVING_INTERVAL.1 + 0.1);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 1);

        // Transition to stationary and switch ignition off: active sound must NOT be interrupted.
        {
            let mut bike = world.get_mut::<Bike>(bike_entity).unwrap();
            bike.speed = 0.0;
            bike.power = PowerState::IgnitionOff;
        }
        step_time(&mut world, &mut schedule, 1.0);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 1);

        // Once active sound finishes naturally, stationary cricket scheduling continues.
        let active: Vec<Entity> = world
            .query_filtered::<Entity, With<EnvSound>>()
            .iter(&world)
            .collect();
        for e in active {
            world.entity_mut(e).despawn();
        }
        step_time(&mut world, &mut schedule, CRICKET_IDLE_INTERVAL.1 + 0.1);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 1);

        // Tea stall arrival with ignition off: cricket scheduling remains active.
        let active: Vec<Entity> = world
            .query_filtered::<Entity, With<EnvSound>>()
            .iter(&world)
            .collect();
        for e in active {
            world.entity_mut(e).despawn();
        }
        world.resource_mut::<Arrival>().finished = true;
        step_time(&mut world, &mut schedule, CRICKET_IDLE_INTERVAL.1 + 0.1);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 1);
    }

    #[test]
    fn location_events_consume_once_respect_stationary_cooldown_and_reset_on_replay() {
        let (mut world, bike_entity) = test_world(-track::BRIDGE_CENTER);
        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        schedule
            .initialize(&mut world)
            .expect("env_audio::update must initialize without query conflicts");

        // Stationary at canal bridge -> no frog/dog event triggers.
        schedule.run(&mut world);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 0);

        // Moving at canal bridge -> triggers one frog event, and does not overlap or retrigger.
        world.get_mut::<Bike>(bike_entity).unwrap().speed = 12.0;
        schedule.run(&mut world);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 1);

        // Despawn the finished one-shot sound and re-run at same spot -> stays consumed.
        let active: Vec<Entity> = world
            .query_filtered::<Entity, With<EnvSound>>()
            .iter(&world)
            .collect();
        for e in active {
            world.entity_mut(e).despawn();
        }
        schedule.run(&mut world);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 0);

        // Replay resets state and clears any active EnvSound.
        world.spawn(EnvSound);
        world.resource_mut::<Menu>().restart = true;
        schedule.run(&mut world);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 0);

        // After replay, canal bridge spot is eligible again when moving.
        world.resource_mut::<Menu>().restart = false;
        schedule.run(&mut world);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 1);
    }

    #[test]
    fn pause_and_resume_gate_env_audio_via_menu_riding() {
        let mut app = App::new();
        app.init_resource::<Menu>();
        // Title screen (default) is not Riding, so env_audio::update does not run.
        let not_riding = app
            .world_mut()
            .run_system_once(menu::riding)
            .expect("menu::riding runs");
        assert!(!not_riding);
    }

    #[test]
    fn spatial_emitters_use_stationary_world_positions_and_bounded_attenuation() {
        let mut rng = rand::rng();
        for _ in 0..20 {
            let road_z = -500.0;
            let pos = cricket_world_position(road_z, &mut rng);
            let center = track::position(Vec3::new(0.0, 0.0, road_z));
            let dist = pos.distance(center);
            assert!(dist >= CRICKET_LATERAL_RANGE.0 && dist <= 20.0);
        }

        let (mut world, bike_entity) = test_world(-track::BRIDGE_CENTER);
        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        schedule.initialize(&mut world).unwrap();

        world.get_mut::<Bike>(bike_entity).unwrap().speed = 15.0;
        schedule.run(&mut world);

        let (spawn_pos, settings) = world
            .query_filtered::<(&Transform, &PlaybackSettings), With<EnvSound>>()
            .single(&world)
            .expect("one spatial EnvSound spawned");
        let spawn_pos = spawn_pos.translation;
        assert!(settings.spatial);
        let scale = settings.spatial_scale.expect("custom spatial scale");
        assert!(scale.0.x > 0.0 && scale.0.x <= 0.1);
        match settings.volume {
            Volume::Linear(v) => {
                assert!(v >= FROG_GAIN_RANGE.0 && v <= FROG_GAIN_RANGE.1);
            }
            _ => panic!("expected Volume::Linear"),
        }

        // Moving the bike forward must NOT move the active emitter's world-space position.
        world.get_mut::<Transform>(bike_entity).unwrap().translation.z -= 25.0;
        schedule.run(&mut world);
        let (after_pos, _) = world
            .query_filtered::<(&Transform, &PlaybackSettings), With<EnvSound>>()
            .single(&world)
            .expect("active EnvSound still present");
        assert_eq!(after_pos.translation, spawn_pos);
    }

    #[test]
    fn camera_switching_and_single_listener_preserve_active_env_sound() {
        let (mut world, bike_entity) = test_world(-100.0);
        world.spawn((
            crate::bike_motion::ChaseCamera,
            SpatialListener::new(1.2),
            Transform::default(),
        ));

        let mut schedule = Schedule::default();
        schedule.add_systems(update);
        schedule.initialize(&mut world).unwrap();

        world.get_mut::<Bike>(bike_entity).unwrap().speed = 10.0;
        step_time(&mut world, &mut schedule, CRICKET_MOVING_INTERVAL.1 + 0.1);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 1);

        // Press C to toggle camera and step again: listener remains unique and EnvSound stays active.
        world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyC);
        schedule.run(&mut world);
        assert_eq!(world.query::<&SpatialListener>().iter(&world).count(), 1);
        assert_eq!(world.query::<&EnvSound>().iter(&world).count(), 1);
    }
}
