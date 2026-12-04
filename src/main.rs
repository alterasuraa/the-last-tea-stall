// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod bike_model;
mod bike_motion;
mod env_audio;
mod landmarks;
mod menu;
mod ride_fx;
mod road_lighting;
mod roadside;
mod stall;
mod track;
mod traffic;
mod village_trees;
mod weather;
use bevy::{
    post_process::{
        bloom::{Bloom, BloomCompositeMode, BloomPrefilter},
        motion_blur::MotionBlur,
    },
    prelude::*,
};

const ROAD_END: f32 = -3_800.0;
const NIGHT_COLOR: Color = Color::srgb(0.027, 0.027, 0.027);
const MAX_SPEED: f32 = 110.0 / ride_fx::KMH_PER_MPS;
const BRAKE_ENGAGE_SECONDS: f32 = 0.16;
const BRAKE_RELEASE_SECONDS: f32 = 0.14;
const COAST_DECELERATION: f32 = 2.0;
const REAR_BRAKE_DECEL: f32 = 2.5;
const FRONT_BRAKE_DECEL: f32 = 5.5;
const COMBINED_BRAKE_DECEL: f32 = 7.0;
const WET_BRAKE_GRIP_LOSS: f32 = 0.28;
const LEFT_EDGE: f32 = -3.5;
const SHOULDER_SPEED: f32 = 1.5;
pub(crate) const ENGINE_CATCH_TIME: f32 = 0.40;
pub(crate) const ENGINE_START_DURATION: f32 = 0.60;
pub(crate) const INDICATOR_PERIOD: f32 = 60.0 / 90.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum IndicatorSide {
    Left,
    Right,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) enum PowerState {
    #[default]
    IgnitionOff,
    IgnitionOnEngineOff,
    EngineStarting,
    EngineRunning,
}

#[derive(Component, Default)]
struct Bike {
    speed: f32,
    heading: f32,
    distance: f32,
    braking: bool,
    high_beam: bool,
    fog_lights: bool,
    power: PowerState,
    start_elapsed: f32,
    catch_triggered: bool,
    drive_demand: bool,
    indicator: Option<IndicatorSide>,
    indicator_timer: f32,
    start_pulse: u32,
    bump_count: u32,
    bump_severity: f32,
    impact_jolt: u32,
    gearbox: ride_fx::Gearbox,
    rear_brake: f32,
    front_brake: f32,
}

impl Bike {
    pub(crate) fn ignition_on(&self) -> bool {
        self.power != PowerState::IgnitionOff
    }

    pub(crate) fn engine_running(&self) -> bool {
        self.power == PowerState::EngineRunning
    }

    pub(crate) fn neutral(&self) -> bool {
        self.ignition_on() && self.speed <= 0.05 && !self.drive_demand
    }

    pub(crate) fn indicator_lit(&self) -> bool {
        self.ignition_on()
            && self.indicator.is_some()
            && self.indicator_timer < INDICATOR_PERIOD * 0.5
    }

    pub(crate) fn toggle_indicator(&mut self, side: IndicatorSide) -> bool {
        if !self.ignition_on() {
            return false;
        }
        self.indicator = if self.indicator == Some(side) {
            None
        } else {
            Some(side)
        };
        self.indicator_timer = 0.0;
        true
    }

    pub(crate) fn toggle_ignition(&mut self) {
        if self.ignition_on() {
            self.power = PowerState::IgnitionOff;
            self.start_elapsed = 0.0;
            self.catch_triggered = false;
            self.high_beam = false;
            self.fog_lights = false;
            self.drive_demand = false;
            self.indicator = None;
            self.indicator_timer = 0.0;
        } else {
            self.power = PowerState::IgnitionOnEngineOff;
            self.high_beam = false;
            self.fog_lights = false;
        }
    }

    pub(crate) fn toggle_fog_lights(&mut self) -> bool {
        if self.ignition_on() {
            self.fog_lights = !self.fog_lights;
            true
        } else {
            false
        }
    }

    pub(crate) fn start_engine(&mut self) -> bool {
        if self.power == PowerState::IgnitionOnEngineOff {
            self.power = PowerState::EngineStarting;
            self.start_elapsed = 0.0;
            self.catch_triggered = false;
            true
        } else {
            false
        }
    }

    pub(crate) fn advance_startup(&mut self, dt: f32) {
        if self.power != PowerState::EngineStarting {
            return;
        }
        self.start_elapsed += dt;
        if !self.catch_triggered && self.start_elapsed >= ENGINE_CATCH_TIME {
            self.catch_triggered = true;
            self.start_pulse = self.start_pulse.wrapping_add(1);
        }
        if self.start_elapsed >= ENGINE_START_DURATION {
            self.power = PowerState::EngineRunning;
        }
    }
}

#[derive(Component)]
struct BikeRig;

fn main() {
    App::new()
        .insert_resource(ClearColor(NIGHT_COLOR))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                mode: menu::window_mode(),
                title: "Last Tea Stall".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(road_lighting::RoadBeamPlugin)
        .init_resource::<stall::Arrival>()
        .init_resource::<ride_fx::Potholes>()
        .init_resource::<weather::Weather>()
        .add_systems(
            Startup,
            (
                setup,
                roadside::setup,
                landmarks::setup,
                stall::setup,
                ride_fx::setup,
                env_audio::setup,
                traffic::setup,
                weather::setup,
            ),
        )
        .init_resource::<menu::Menu>()
        .add_systems(Startup, menu::setup)
        .add_systems(Update, (menu::set_window_icon, menu::update))
        .add_systems(
            Update,
            (
                ride,
                traffic::update,
                follow_track,
                ride_fx::sync_potholes,
                ride_fx::update_engine,
                bike_motion::animate,
                weather::render,
                road_lighting::update_road_lighting,
                stall::update_arrival,
                stall::update_hint,
                env_audio::update,
            )
                .chain()
                .run_if(menu::riding)
                .after(menu::update),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut road_materials: ResMut<Assets<road_lighting::RoadBeamMaterial>>,
    mut ambient: ResMut<GlobalAmbientLight>,
) {
    ambient.brightness = 35.0;

    commands.spawn((
        weather::Asphalt,
        Mesh3d(meshes.add(track::road_mesh(ROAD_END))),
        MeshMaterial3d(road_materials.add(road_lighting::road_material(weather::asphalt_material()))),
        Transform::default(),
    ));

    let stripe = meshes.add(Cuboid::new(0.12, 0.01, 1.8));
    let paint = road_materials.add(road_lighting::road_material(StandardMaterial::from_color(
        Color::srgb(0.82, 0.76, 0.56),
    )));
    for i in 0..=((-ROAD_END / 6.0) as usize) {
        commands.spawn((
            Mesh3d(stripe.clone()),
            MeshMaterial3d(paint.clone()),
            track::place(Transform::from_xyz(0.0, 0.01, -6.0 * i as f32)),
        ));
    }

    let body_parts = bike_model::build(&mut meshes, &mut materials);

    commands.spawn((Bike::default(), Transform::from_xyz(-1.4, 0.0, 0.0)));
    let mut lamps = None;
    commands
        .spawn((
            BikeRig,
            Transform::from_xyz(-1.4, 0.0, 0.0),
            Visibility::default(),
        ))
        .with_children(|bike| {
            lamps = Some(bike_motion::spawn_model(bike, body_parts));
            bike.spawn((
                bike_motion::ChaseCamera,
                SpatialListener::new(1.2),
                Camera3d::default(),
                bike_motion::chase_focus(),
                DistanceFog {
                    color: NIGHT_COLOR,
                    directional_light_color: Color::NONE,
                    falloff: FogFalloff::Linear {
                        start: 70.0,
                        end: 205.0,
                    },
                    ..default()
                },
                MotionBlur {
                    shutter_angle: 0.0,
                    samples: 8,
                },
                Bloom {
                    intensity: 0.55,
                    low_frequency_boost: 0.95,
                    low_frequency_boost_curvature: 0.90,
                    high_pass_frequency: 1.0,
                    prefilter: BloomPrefilter {
                        threshold: 5.5,
                        threshold_softness: 0.35,
                    },
                    composite_mode: BloomCompositeMode::Additive,
                    ..default()
                },
                Transform::from_xyz(0.0, 2.8, 5.8).looking_at(Vec3::new(0.0, 0.4, -8.0), Vec3::Y),
            ));
            bike.spawn((
                weather::Headlight,
                SpotLight {
                    color: weather::HALOGEN_COLOR,
                    intensity: 0.0,
                    range: 43.0,
                    inner_angle: 0.10,
                    outer_angle: 0.27,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.85, -0.90)
                    .looking_at(Vec3::new(0.0, 0.0, -16.0), Vec3::Y),
            ));
            for side in [-1.0_f32, 1.0] {
                bike.spawn((
                    bike_motion::AuxFogLight(side),
                    bike_motion::aux_fog_spot_light(),
                    bike_motion::aux_fog_transform(side, 0.0, 0.0, 0.0),
                ));
            }
        });
    if let Some(lamps) = lamps {
        commands.insert_resource(lamps);
    }
}

fn ride(
    menu: Res<menu::Menu>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut bikes: Query<(&mut Bike, &mut Transform)>,
    mut arrival: ResMut<stall::Arrival>,
    mut potholes: ResMut<ride_fx::Potholes>,
    mut weather: ResMut<weather::Weather>,
) {
    let dt = time.delta_secs().min(0.05);

    for (mut bike, mut pose) in &mut bikes {
        if keys.just_pressed(KeyCode::KeyR) || menu.restart {
            *arrival = stall::Arrival::default();
            *potholes = ride_fx::Potholes::default();
            *bike = Bike::default();
            *weather = weather::Weather::default();
            pose.translation = Vec3::new(-1.4, 0.0, 0.0);
            continue;
        }

        if arrival.finished {
            bike.braking = false;
            bike.rear_brake = 0.0;
            bike.front_brake = 0.0;
            bike.drive_demand = false;
            continue;
        }

        if keys.just_pressed(KeyCode::KeyI) {
            bike.toggle_ignition();
        }
        if keys.just_pressed(KeyCode::Enter) {
            bike.start_engine();
        }
        bike.advance_startup(dt);
        if keys.just_pressed(KeyCode::KeyH) && bike.ignition_on() {
            bike.high_beam = !bike.high_beam;
        }
        if keys.just_pressed(KeyCode::KeyF) {
            bike.toggle_fog_lights();
        }
        if keys.just_pressed(KeyCode::KeyQ) {
            bike.toggle_indicator(IndicatorSide::Left);
        } else if keys.just_pressed(KeyCode::KeyE) {
            bike.toggle_indicator(IndicatorSide::Right);
        }
        if bike.ignition_on() && bike.indicator.is_some() {
            bike.indicator_timer = (bike.indicator_timer + dt) % INDICATOR_PERIOD;
        } else {
            bike.indicator_timer = 0.0;
        }

        let rear_pressed = keys.pressed(KeyCode::KeyS);
        let front_pressed = keys.pressed(KeyCode::Space);
        let braking = rear_pressed || front_pressed;
        bike.braking = braking;
        update_brake_demand(&mut bike.rear_brake, rear_pressed, dt);
        update_brake_demand(&mut bike.front_brake, front_pressed, dt);
        let throttle = keys.pressed(KeyCode::KeyW) && !braking && bike.engine_running();
        bike.drive_demand = throttle;
        let speed = bike.speed;
        bike.gearbox.update(speed, throttle, dt);

        let acceleration = if braking {
            -braking_deceleration(bike.rear_brake, bike.front_brake, weather.wetness())
        } else if throttle {
            bike.gearbox.drive_acceleration()
        } else {
            -COAST_DECELERATION.max(abs_limited_decel(
                bike.rear_brake,
                bike.front_brake,
                weather.wetness(),
            ))
        };

        bike.speed = (bike.speed + acceleration * dt).clamp(0.0, MAX_SPEED);

        let steering =
            i8::from(keys.pressed(KeyCode::KeyD)) - i8::from(keys.pressed(KeyCode::KeyA));
        let old_position = pose.translation;
        let speed = bike.speed;
        let (new_position, hit_edge) = steer(
            old_position,
            &mut bike.heading,
            speed,
            f32::from(steering),
            &weather,
            dt,
        );
        for hazard in &potholes.0 {
            if hazard.crosses(old_position, new_position) {
                let retention = hazard.speed_retention();
                bike.speed *= retention;
                bike.bump_count = bike.bump_count.wrapping_add(1);
                bike.bump_severity = if retention > 0.7 { 0.45 } else { 1.0 };
            }
        }

        pose.translation = new_position;
        bike.distance += old_position.distance(new_position);
        let next_weather = weather.at(new_position.z);
        weather.set_if_neq(next_weather);
        if hit_edge {
            if new_position.z == ROAD_END || new_position.z == 0.0 {
                bike.speed = 0.0;
            } else {
                bike.speed = bike.speed.min(SHOULDER_SPEED);
            }
        }

        arrival.update(pose.translation, bike.speed, dt);
        if arrival.finished {
            bike.speed = 0.0;
        }
    }
}

fn steer(
    position: Vec3,
    heading: &mut f32,
    speed: f32,
    input: f32,
    weather: &weather::Weather,
    dt: f32,
) -> (Vec3, bool) {
    let distance = speed * dt;
    if distance <= 0.0 {
        return (position, false);
    }

    // The fork angle and wheelbase set the turning radius. The chassis only
    // changes heading over the arc covered by the wheels.
    let fork = bike_model::fork_angle(speed, input);
    let curvature = fork.tan() / bike_model::WHEELBASE * weather.steering_grip();
    let turn = curvature * distance;
    let travel = Quat::from_rotation_y(*heading + turn * 0.5) * Vec3::NEG_Z * distance;
    let drift = track::outward_drift(position.z, speed, weather.wetness());
    let target = track::advance(position, travel, drift * dt);
    let z = target.z.clamp(ROAD_END, 0.0);
    let x = target.x.clamp(LEFT_EDGE, stall::right_edge(z));
    let next = Vec3::new(x, position.y, z);
    let hit_edge = x != target.x || z != target.z;
    let rolled = if hit_edge {
        let displacement = track::position(next) - track::position(position);
        displacement.dot(travel / distance).clamp(0.0, distance)
    } else {
        distance
    };
    *heading = (*heading + curvature * rolled) % std::f32::consts::TAU;
    (next, hit_edge)
}

fn update_brake_demand(demand: &mut f32, active: bool, dt: f32) {
    if active {
        *demand = (*demand + dt / BRAKE_ENGAGE_SECONDS).min(1.0);
    } else {
        *demand = (*demand - dt / BRAKE_RELEASE_SECONDS).max(0.0);
    }
}

/// Computes ABS-assisted braking deceleration (m/s^2) capped by weather wetness.
fn abs_limited_decel(rear: f32, front: f32, wetness: f32) -> f32 {
    let rear = rear.clamp(0.0, 1.0);
    let front = front.clamp(0.0, 1.0);
    let overlap = REAR_BRAKE_DECEL + FRONT_BRAKE_DECEL - COMBINED_BRAKE_DECEL;
    let target = rear * REAR_BRAKE_DECEL + front * FRONT_BRAKE_DECEL - rear * front * overlap;
    let grip = 1.0 - WET_BRAKE_GRIP_LOSS * wetness.clamp(0.0, 1.0);
    target * grip
}

fn braking_deceleration(rear: f32, front: f32, wetness: f32) -> f32 {
    let max_demand = rear.max(front).clamp(0.0, 1.0);
    abs_limited_decel(rear, front, wetness) + COAST_DECELERATION * (1.0 - max_demand)
}

fn follow_track(
    bikes: Query<(&Bike, &Transform)>,
    mut rigs: Query<&mut Transform, (With<BikeRig>, Without<Bike>)>,
) {
    if let (Ok((bike, pose)), Ok(mut rig)) = (bikes.single(), rigs.single_mut()) {
        rig.translation = track::position(pose.translation);
        rig.rotation = Quat::from_rotation_y(bike.heading);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn road_heading(position: Vec3) -> f32 {
        track::place(Transform::from_translation(position))
            .rotation
            .to_euler(EulerRot::YXZ)
            .0
    }

    #[test]
    fn stationary_steering_moves_the_fork_without_turning_the_bike() {
        let dry = weather::Weather::default().at(0.0);
        for position in [Vec3::new(-1.4, 0.0, 0.0), Vec3::new(LEFT_EDGE, 0.0, -500.0)] {
            let original_heading = road_heading(position);
            for input in [-1.0, 1.0] {
                let mut heading = original_heading;
                assert_ne!(bike_model::fork_angle(0.0, input), 0.0);
                for _ in 0..100 {
                    let (next, _) = steer(position, &mut heading, 0.0, input, &dry, 0.05);
                    assert_eq!(next, position);
                    assert_eq!(heading, original_heading);
                }
            }
        }
    }

    #[test]
    fn at_a_crawl_the_turn_scales_with_distance_rolled() {
        let dry = weather::Weather::default().at(0.0);
        let position = Vec3::new(0.0, 0.0, -50.0);
        let mut slow_heading = 0.0;
        let mut faster_heading = 0.0;
        let (slow, _) = steer(position, &mut slow_heading, 0.2, 1.0, &dry, 0.05);
        let (faster, _) = steer(position, &mut faster_heading, 0.4, 1.0, &dry, 0.05);
        assert!(slow.z < position.z && faster.z < slow.z);
        assert!(slow_heading < 0.0);
        assert!((faster_heading - 2.0 * slow_heading).abs() < 0.000_01);
    }

    #[test]
    fn coasting_straight_through_a_bend_reaches_the_outside_shoulder() {
        let dry = weather::Weather::default().at(0.0);
        for (start, expected_edge) in [(440.0, LEFT_EDGE), (880.0, 3.5)] {
            let mut position = Vec3::new(0.0, 0.0, -start);
            let original_heading = road_heading(position);
            let mut heading = original_heading;
            for _ in 0..120 {
                let (next, hit_edge) = steer(position, &mut heading, 13.6, 0.0, &dry, 0.05);
                position = next;
                if hit_edge {
                    break;
                }
            }
            assert_eq!(heading, original_heading);
            assert_eq!(position.x, expected_edge);
            let (along_edge, hit_edge) =
                steer(position, &mut heading, SHOULDER_SPEED, 0.0, &dry, 0.05);
            assert!(hit_edge);
            assert_eq!(along_edge.x, expected_edge);
            assert!(along_edge.z < position.z);
            assert_eq!(heading, original_heading);

            let input = -expected_edge.signum();
            for _ in 0..60 {
                (position, _) = steer(position, &mut heading, SHOULDER_SPEED, input, &dry, 0.05);
                if (position.x - expected_edge).abs() > 0.2 {
                    break;
                }
            }
            assert!((position.x - expected_edge).abs() > 0.2);
        }
    }

    #[test]
    fn manual_steering_can_follow_both_bend_directions() {
        let dry = weather::Weather::default().at(0.0);
        for (start, end) in [(440.0, 650.0), (880.0, 1120.0)] {
            let mut position = Vec3::new(0.0, 0.0, -start);
            let mut heading = road_heading(position);
            for _ in 0..500 {
                let target = road_heading(position) + position.x * 0.065;
                let error = heading - target;
                let input = if error.abs() > 0.012 {
                    error.signum()
                } else {
                    0.0
                };
                let (next, hit_edge) = steer(position, &mut heading, 13.6, input, &dry, 0.05);
                assert!(!hit_edge);
                position = next;
                if position.z <= -end {
                    break;
                }
            }
            assert!(position.z <= -end);
        }
    }

    #[test]
    fn bike_defaults_to_low_beam_on_start_and_replay() {
        let bike = Bike::default();
        assert!(!bike.high_beam);
        assert_eq!(bike.power, PowerState::IgnitionOff);
        assert!(!bike.ignition_on());
        assert!(!bike.engine_running());
    }

    #[test]
    fn ignition_and_engine_state_transitions_and_throttle_gating() {
        let mut bike = Bike::default();
        // Cannot start engine while ignition is off.
        assert!(!bike.start_engine());
        assert_eq!(bike.power, PowerState::IgnitionOff);

        // Switching ignition on restores low beam and neutral while stationary.
        bike.toggle_ignition();
        assert_eq!(bike.power, PowerState::IgnitionOnEngineOff);
        assert!(bike.ignition_on());
        assert!(!bike.engine_running());
        assert!(bike.neutral());
        assert!(!bike.high_beam);

        // Engine enters EngineStarting when ignition is on, and rejects repeated Enter.
        assert!(bike.start_engine());
        assert_eq!(bike.power, PowerState::EngineStarting);
        assert!(!bike.engine_running());
        assert!(!bike.start_engine());

        // Catch pulse fires at ENGINE_CATCH_TIME, then transitions to EngineRunning.
        bike.advance_startup(ENGINE_CATCH_TIME);
        assert_eq!(bike.power, PowerState::EngineStarting);
        assert_eq!(bike.start_pulse, 1);
        assert!(!bike.engine_running());

        bike.advance_startup(ENGINE_START_DURATION - ENGINE_CATCH_TIME);
        assert_eq!(bike.power, PowerState::EngineRunning);
        assert!(bike.engine_running());
        assert!(!bike.start_engine());

        // Neutral turns off when drive demand or movement is present.
        bike.drive_demand = true;
        assert!(!bike.neutral());
        bike.drive_demand = false;
        bike.speed = 5.0;
        assert!(!bike.neutral());

        // Switching ignition off during startup immediately cancels it.
        let mut cancelling = Bike::default();
        cancelling.toggle_ignition();
        assert!(cancelling.start_engine());
        cancelling.advance_startup(0.15);
        assert_eq!(cancelling.power, PowerState::EngineStarting);
        cancelling.toggle_ignition();
        assert_eq!(cancelling.power, PowerState::IgnitionOff);
        assert_eq!(cancelling.start_elapsed, 0.0);
        assert!(!cancelling.catch_triggered);

        // Switching ignition off stops the engine and clears high beam, while speed coasts naturally.
        bike.high_beam = true;
        bike.toggle_ignition();
        assert_eq!(bike.power, PowerState::IgnitionOff);
        assert!(!bike.engine_running());
        assert!(!bike.high_beam);
        assert!(!bike.neutral());
        assert_eq!(bike.speed, 5.0);
    }

    #[test]
    fn fog_lights_require_ignition_stay_independent_and_reset_on_shutdown_and_replay() {
        let mut bike = Bike::default();
        assert!(!bike.fog_lights);

        // F toggle with ignition off must do nothing.
        assert!(!bike.toggle_fog_lights());
        assert!(!bike.fog_lights);

        // F toggle works with ignition on (even with engine off) and is independent of high_beam.
        bike.toggle_ignition();
        assert!(bike.ignition_on());
        assert!(!bike.engine_running());
        assert!(bike.toggle_fog_lights());
        assert!(bike.fog_lights);
        assert!(!bike.high_beam); // low beam + fog lights

        bike.high_beam = true;
        assert!(bike.high_beam && bike.fog_lights); // high beam + fog lights

        assert!(bike.toggle_fog_lights());
        assert!(!bike.fog_lights);
        assert!(bike.high_beam);

        assert!(bike.toggle_fog_lights());
        assert!(bike.fog_lights);

        // Ignition shutdown clears fog_lights.
        bike.toggle_ignition();
        assert!(!bike.ignition_on());
        assert!(!bike.fog_lights);

        // Replay resets Bike::default() with fog_lights off.
        let replayed = Bike::default();
        assert!(!replayed.fog_lights);
    }

    fn simulate_stop_distance(initial_kmh: f32, rear: bool, front: bool, wetness: f32) -> f32 {
        let mut speed = initial_kmh / ride_fx::KMH_PER_MPS;
        let mut rear_demand = 0.0_f32;
        let mut front_demand = 0.0_f32;
        let mut dist = 0.0_f32;
        let dt = 1.0 / 60.0;
        for _ in 0..3600 {
            if speed <= 0.0 {
                break;
            }
            update_brake_demand(&mut rear_demand, rear, dt);
            update_brake_demand(&mut front_demand, front, dt);
            let decel = braking_deceleration(rear_demand, front_demand, wetness);
            speed = (speed - decel * dt).max(0.0);
            dist += speed * dt;
        }
        assert_eq!(speed, 0.0, "bike should come to a complete stop");
        dist
    }

    #[test]
    fn braking_deceleration_progressive_engagement_release_and_abs_wet_grip() {
        // Full dry targets.
        assert!((braking_deceleration(1.0, 0.0, 0.0) - REAR_BRAKE_DECEL).abs() < 1e-4);
        assert!((braking_deceleration(0.0, 1.0, 0.0) - FRONT_BRAKE_DECEL).abs() < 1e-4);
        assert!((braking_deceleration(1.0, 1.0, 0.0) - COMBINED_BRAKE_DECEL).abs() < 1e-4);

        // Front > rear, combined > front.
        assert!(FRONT_BRAKE_DECEL > REAR_BRAKE_DECEL);
        assert!(COMBINED_BRAKE_DECEL > FRONT_BRAKE_DECEL);

        // Progressive engagement and release.
        let mut demand = 0.0;
        update_brake_demand(&mut demand, true, 0.08);
        assert!(demand > 0.0 && demand < 1.0);
        update_brake_demand(&mut demand, true, 0.16);
        assert_eq!(demand, 1.0);
        update_brake_demand(&mut demand, false, 0.07);
        assert!(demand > 0.0 && demand < 1.0);
        update_brake_demand(&mut demand, false, 0.14);
        assert_eq!(demand, 0.0);

        // Wet-road ABS grip reduction reduces deceleration cleanly.
        assert!(braking_deceleration(1.0, 0.0, 1.0) < braking_deceleration(1.0, 0.0, 0.0));
        assert!(braking_deceleration(0.0, 1.0, 1.0) < braking_deceleration(0.0, 1.0, 0.0));
        assert!(braking_deceleration(1.0, 1.0, 1.0) < braking_deceleration(1.0, 1.0, 0.0));

        // Stopping distance ordering and complete stop for 60, 80, 100 km/h dry & wet.
        for &kmh in &[60.0_f32, 80.0, 100.0] {
            let dry_rear = simulate_stop_distance(kmh, true, false, 0.0);
            let dry_front = simulate_stop_distance(kmh, false, true, 0.0);
            let dry_comb = simulate_stop_distance(kmh, true, true, 0.0);
            let wet_rear = simulate_stop_distance(kmh, true, false, 1.0);
            let wet_front = simulate_stop_distance(kmh, false, true, 1.0);
            let wet_comb = simulate_stop_distance(kmh, true, true, 1.0);

            assert!(dry_comb < dry_front && dry_front < dry_rear);
            assert!(wet_comb < wet_front && wet_front < wet_rear);
            assert!(dry_rear < wet_rear);
            assert!(dry_front < wet_front);
            assert!(dry_comb < wet_comb);
            eprintln!(
                "STOPPING_DIST {kmh:.0}kmh | dry: rear={dry_rear:.2}m front={dry_front:.2}m comb={dry_comb:.2}m | wet: rear={wet_rear:.2}m front={wet_front:.2}m comb={wet_comb:.2}m"
            );
        }
    }

    #[test]
    fn ride_system_handles_braking_priority_ignition_off_and_replay() {
        let mut world = World::new();
        world.insert_resource(menu::Menu::default());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(stall::Arrival::default());
        world.insert_resource(ride_fx::Potholes::default());
        world.insert_resource(weather::Weather::default());

        let bike_entity = world
            .spawn((
                Bike {
                    speed: 20.0,
                    power: PowerState::IgnitionOff,
                    ..default()
                },
                Transform::from_xyz(-1.4, 0.0, -50.0),
            ))
            .id();

        let mut schedule = Schedule::default();
        schedule.add_systems(ride);
        schedule
            .initialize(&mut world)
            .expect("ride system must initialize without query conflicts");

        // Front brake works with ignition off and activates braking (brake light flag).
        world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Space);
        world
            .resource_mut::<Time<()>>()
            .advance_by(std::time::Duration::from_secs_f32(0.05));
        schedule.run(&mut world);
        let b = world.get::<Bike>(bike_entity).unwrap();
        assert!(b.braking);
        assert!(b.front_brake > 0.0);
        assert_eq!(b.rear_brake, 0.0);
        assert!(b.speed < 20.0);

        // Simultaneous W + S: braking takes priority over throttle.
        {
            let mut bike = world.get_mut::<Bike>(bike_entity).unwrap();
            bike.power = PowerState::EngineRunning;
            bike.speed = 15.0;
        }
        {
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::Space);
            keys.press(KeyCode::KeyS);
            keys.press(KeyCode::KeyW);
        }
        world
            .resource_mut::<Time<()>>()
            .advance_by(std::time::Duration::from_secs_f32(0.05));
        schedule.run(&mut world);
        let b = world.get::<Bike>(bike_entity).unwrap();
        assert!(b.braking);
        assert!(!b.drive_demand);
        assert!(b.speed < 15.0);

        // Replay resets brake demands and braking flag.
        world.resource_mut::<menu::Menu>().restart = true;
        schedule.run(&mut world);
        let b = world.get::<Bike>(bike_entity).unwrap();
        assert!(!b.braking);
        assert_eq!(b.rear_brake, 0.0);
        assert_eq!(b.front_brake, 0.0);
    }
}
