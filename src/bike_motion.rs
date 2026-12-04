// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::post_process::{
    dof::{DepthOfField, DepthOfFieldMode},
    motion_blur::MotionBlur,
};
use bevy::prelude::*;

use super::{
    Bike,
    bike_model::{
        LampMaterials, ModelParts, SPEEDO_MAX_KMH, SPEEDO_PIVOT, SPEEDO_START_ANGLE, SPEEDO_SWEEP,
        SPEEDO_TILT, STEERING_PIVOT, WHEEL_RADIUS, Wheel, dial_colors, digit_mask, fork_angle,
        high_beam_telltale_colors, indicator_colors, neutral_telltale_colors, odo_digit_colors,
        tail_lamp_colors, telltale_colors,
    },
};

const CHASE_OFFSET: Vec3 = Vec3::new(0.0, 2.8, 5.8);
const CHASE_FOCUS: Vec3 = Vec3::new(0.0, 0.4, -8.0);
const TANK_OFFSET: Vec3 = Vec3::new(0.0, 1.32, 0.14);
const TANK_FOCUS: Vec3 = Vec3::new(0.0, 0.12, -8.0);
const TANK_FOV: f32 = 54.0;
const RIDING_FOCUS_DISTANCE: f32 = 8.0;
const RIDING_APERTURE: f32 = 0.70;
const BUMP_DURATION: f32 = 0.48;
const START_VIBRATION_DURATION: f32 = 0.42;
const INDICATOR_PERIOD: f32 = 60.0 / 90.0;

#[derive(Component)]
pub(super) enum MotionPart {
    Lean,
    Body,
    Steering,
    SpeedoNeedle,
    Wheel,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum IndicatorSide {
    Left,
    Right,
}

#[derive(Component)]
pub(super) struct TailLight;

#[derive(Component)]
pub(super) struct IndicatorLight(IndicatorSide);

#[derive(Component)]
pub(super) struct OdometerSegment {
    place: usize,
    bit: u8,
}

#[derive(Component)]
pub(super) struct ChaseCamera;

pub(super) fn chase_focus() -> DepthOfField {
    DepthOfField {
        mode: DepthOfFieldMode::Gaussian,
        focal_distance: RIDING_FOCUS_DISTANCE,
        aperture_f_stops: RIDING_APERTURE,
        max_circle_of_confusion_diameter: 5.0,
        max_depth: 130.0,
        ..default()
    }
}

pub(super) fn spawn_model(bike: &mut ChildSpawnerCommands, model: ModelParts) -> LampMaterials {
    let lamps = model.lamps;
    bike.spawn((
        MotionPart::Lean,
        Transform::default(),
        Visibility::default(),
    ))
    .with_children(|lean| {
        lean.spawn((
            MotionPart::Body,
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|body| {
            for part in model.body {
                body.spawn(part);
            }
            body.spawn((
                TailLight,
                PointLight {
                    color: Color::srgb(1.0, 0.08, 0.03),
                    intensity: 35.0,
                    range: 4.5,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.59, 1.12),
            ));
            for (side, x) in [
                (IndicatorSide::Left, -0.185_f32),
                (IndicatorSide::Right, 0.185_f32),
            ] {
                body.spawn((
                    IndicatorLight(side),
                    PointLight {
                        color: Color::srgb(1.0, 0.44, 0.02),
                        intensity: 0.0,
                        range: 3.0,
                        ..default()
                    },
                    Transform::from_xyz(x, 0.598, 1.07),
                ));
            }
        });

        lean.spawn((
            MotionPart::Steering,
            Transform::from_translation(STEERING_PIVOT),
            Visibility::default(),
        ))
        .with_children(|steering| {
            for part in model.front_end {
                steering.spawn(part);
            }
            let speedo_origin = Transform::from_translation(SPEEDO_PIVOT - STEERING_PIVOT)
                .with_rotation(Quat::from_rotation_x(SPEEDO_TILT));
            steering
                .spawn((
                    MotionPart::SpeedoNeedle,
                    speedo_origin,
                    Visibility::default(),
                ))
                .with_children(|needle| {
                    for part in model.speedo_needle {
                        needle.spawn(part);
                    }
                });
            steering
                .spawn((speedo_origin, Visibility::default()))
                .with_children(|odo| {
                    for (mesh, material, pose, place, bit) in model.odometer_segments {
                        odo.spawn((
                            OdometerSegment { place, bit },
                            mesh,
                            material,
                            pose,
                            Visibility::Hidden,
                        ));
                    }
                });
            for (side, x) in [
                (IndicatorSide::Left, -0.205_f32),
                (IndicatorSide::Right, 0.205_f32),
            ] {
                steering.spawn((
                    IndicatorLight(side),
                    PointLight {
                        color: Color::srgb(1.0, 0.44, 0.02),
                        intensity: 0.0,
                        range: 3.0,
                        ..default()
                    },
                    Transform::from_translation(
                        Vec3::new(x, 0.960, -0.65) - STEERING_PIVOT,
                    ),
                ));
            }
            spawn_wheel(steering, model.front_wheel, STEERING_PIVOT);
        });
        spawn_wheel(lean, model.rear_wheel, Vec3::ZERO);
    });
    lamps
}

fn spawn_wheel(parent: &mut ChildSpawnerCommands, (center, parts): Wheel, origin: Vec3) {
    parent
        .spawn((
            MotionPart::Wheel,
            Transform::from_translation(center - origin),
            Visibility::default(),
        ))
        .with_children(|wheel| {
            for part in parts {
                wheel.spawn(part);
            }
        });
}

pub(super) struct MotionState {
    wheel_angle: f32,
    lean: f32,
    steering_angle: f32,
    needle_angle: f32,
    last_bump: u32,
    bump_time: Option<f32>,
    last_start_pulse: u32,
    start_time: Option<f32>,
    idle_phase: f32,
    camera_world: Option<Vec3>,
    last_bike_position: Option<Vec3>,
    arrival_blend: f32,
    speed_effect: f32,
    tank_camera: bool,
    tank_blend: f32,
    indicator: Option<IndicatorSide>,
    indicator_timer: f32,
    last_tail_state: Option<(bool, bool)>,
    last_headlight_state: Option<(bool, bool)>,
    last_ignition: Option<bool>,
    last_neutral: Option<bool>,
    last_indicator_lit: Option<(Option<IndicatorSide>, bool)>,
    last_odometer_tenths: Option<u32>,
}

impl Default for MotionState {
    fn default() -> Self {
        Self {
            wheel_angle: 0.0,
            lean: 0.0,
            steering_angle: 0.0,
            needle_angle: SPEEDO_START_ANGLE,
            last_bump: 0,
            bump_time: None,
            last_start_pulse: 0,
            start_time: None,
            idle_phase: 0.0,
            camera_world: None,
            last_bike_position: None,
            arrival_blend: 0.0,
            speed_effect: 0.0,
            tank_camera: false,
            tank_blend: 0.0,
            indicator: None,
            indicator_timer: 0.0,
            last_tail_state: None,
            last_headlight_state: None,
            last_ignition: None,
            last_neutral: None,
            last_indicator_lit: None,
            last_odometer_tenths: None,
        }
    }
}

pub(super) fn animate(
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    arrival: Res<crate::stall::Arrival>,
    lamps: Res<LampMaterials>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bikes: Query<&Bike>,
    mut parts: Query<(&MotionPart, &mut Transform), (Without<Bike>, Without<ChaseCamera>)>,
    anchors: Query<
        &Transform,
        (
            Without<MotionPart>,
            Without<ChaseCamera>,
            Without<crate::weather::Headlight>,
        ),
    >,
    mut cameras: Query<
        (
            &ChildOf,
            &mut Transform,
            &mut MotionBlur,
            &mut Projection,
            &mut DepthOfField,
        ),
        (With<ChaseCamera>, Without<Bike>),
    >,
    mut tail_lights: Query<&mut PointLight, (With<TailLight>, Without<IndicatorLight>)>,
    mut indicator_lights: Query<(&IndicatorLight, &mut PointLight), Without<TailLight>>,
    mut headlights: Query<
        (&mut SpotLight, &mut Transform),
        (
            With<crate::weather::Headlight>,
            Without<MotionPart>,
            Without<ChaseCamera>,
            Without<Bike>,
        ),
    >,
    mut odometer: Query<(&OdometerSegment, &mut Visibility)>,
    mut state: Local<MotionState>,
) {
    let (Ok(bike), Ok((camera_parent, mut camera, mut blur, mut projection, mut focus))) =
        (bikes.single(), cameras.single_mut())
    else {
        return;
    };
    let Ok(rig) = anchors.get(camera_parent.parent()) else {
        return;
    };

    let dt = time.delta_secs().min(0.05);
    let restarting = keys.just_pressed(KeyCode::KeyR) || menu.restart;
    if restarting {
        let tank_camera = state.tank_camera;
        *state = MotionState {
            tank_camera,
            tank_blend: if tank_camera { 1.0 } else { 0.0 },
            ..MotionState::default()
        };
    }
    if keys.just_pressed(KeyCode::KeyC) && !arrival.finished {
        state.tank_camera = !state.tank_camera;
    }
    let ignition_on = bike.ignition_on();
    if !ignition_on {
        state.indicator = None;
        state.indicator_timer = 0.0;
    } else if !arrival.finished {
        if keys.just_pressed(KeyCode::KeyQ) {
            state.indicator = if state.indicator == Some(IndicatorSide::Left) {
                None
            } else {
                Some(IndicatorSide::Left)
            };
            state.indicator_timer = 0.0;
        } else if keys.just_pressed(KeyCode::KeyE) {
            state.indicator = if state.indicator == Some(IndicatorSide::Right) {
                None
            } else {
                Some(IndicatorSide::Right)
            };
            state.indicator_timer = 0.0;
        }
    }
    if state.indicator.is_some() {
        state.indicator_timer = (state.indicator_timer + dt) % INDICATOR_PERIOD;
    } else {
        state.indicator_timer = 0.0;
    }
    let indicator_lit =
        ignition_on && state.indicator.is_some() && state.indicator_timer < INDICATOR_PERIOD * 0.5;

    let tail_state = (ignition_on, bike.braking);
    if state.last_tail_state != Some(tail_state) {
        state.last_tail_state = Some(tail_state);
        let (base_color, emissive) = tail_lamp_colors(ignition_on, bike.braking);
        if let Some(mut mat) = materials.get_mut(&lamps.tail_lamp) {
            mat.base_color = base_color;
            mat.emissive = emissive;
        }
        let intensity = if !ignition_on {
            0.0
        } else if bike.braking {
            650.0
        } else {
            35.0
        };
        for mut light in &mut tail_lights {
            light.intensity = intensity;
        }
    }

    if state.last_indicator_lit != Some((state.indicator, indicator_lit)) {
        state.last_indicator_lit = Some((state.indicator, indicator_lit));
        let left_lit = indicator_lit && state.indicator == Some(IndicatorSide::Left);
        let right_lit = indicator_lit && state.indicator == Some(IndicatorSide::Right);
        for (handle, lit) in [
            (&lamps.left_indicator, left_lit),
            (&lamps.right_indicator, right_lit),
        ] {
            let (base_color, emissive) = indicator_colors(lit);
            if let Some(mut mat) = materials.get_mut(handle) {
                mat.base_color = base_color;
                mat.emissive = emissive;
            }
        }
        let (tt_base, tt_emissive) = telltale_colors(indicator_lit);
        if let Some(mut mat) = materials.get_mut(&lamps.telltale_indicator) {
            mat.base_color = tt_base;
            mat.emissive = tt_emissive;
        }
        for (light_side, mut light) in &mut indicator_lights {
            let active = match light_side.0 {
                IndicatorSide::Left => left_lit,
                IndicatorSide::Right => right_lit,
            };
            light.intensity = if active { 260.0 } else { 0.0 };
        }
    }

    let headlight_state = (ignition_on, bike.high_beam);
    if state.last_headlight_state != Some(headlight_state) {
        state.last_headlight_state = Some(headlight_state);
        let (hb_base, hb_emissive) = high_beam_telltale_colors(ignition_on && bike.high_beam);
        if let Some(mut mat) = materials.get_mut(&lamps.high_beam_telltale) {
            mat.base_color = hb_base;
            mat.emissive = hb_emissive;
        }
        let spec = beam_spec(bike.high_beam);
        for (mut spot, _) in &mut headlights {
            spot.intensity = if ignition_on { spec.intensity } else { 0.0 };
            spot.range = spec.range;
            spot.inner_angle = spec.inner_angle;
            spot.outer_angle = spec.outer_angle;
        }
    }

    if state.last_ignition != Some(ignition_on) {
        state.last_ignition = Some(ignition_on);
        let (dial_base, dial_emissive) = dial_colors(ignition_on);
        if let Some(mut mat) = materials.get_mut(&lamps.dial) {
            mat.base_color = dial_base;
            mat.emissive = dial_emissive;
        }
        let (odo_base, odo_emissive) = odo_digit_colors(ignition_on);
        if let Some(mut mat) = materials.get_mut(&lamps.odo_digit) {
            mat.base_color = odo_base;
            mat.emissive = odo_emissive;
        }
    }

    let neutral = bike.neutral();
    if state.last_neutral != Some(neutral) {
        state.last_neutral = Some(neutral);
        let (n_base, n_emissive) = neutral_telltale_colors(neutral);
        if let Some(mut mat) = materials.get_mut(&lamps.neutral_telltale) {
            mat.base_color = n_base;
            mat.emissive = n_emissive;
        }
    }

    let odometer_tenths = ((bike.distance / 100.0).floor() as u32).min(9999);
    if state.last_odometer_tenths != Some(odometer_tenths) {
        state.last_odometer_tenths = Some(odometer_tenths);
        let digits = [
            ((odometer_tenths / 1000) % 10) as u8,
            ((odometer_tenths / 100) % 10) as u8,
            ((odometer_tenths / 10) % 10) as u8,
            (odometer_tenths % 10) as u8,
        ];
        for (segment, mut visibility) in &mut odometer {
            let mask = digit_mask(digits[segment.place]);
            let next = if mask & (1 << segment.bit) != 0 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            visibility.set_if_neq(next);
        }
    }

    let tank_target = if state.tank_camera { 1.0 } else { 0.0 };
    state.tank_blend += (tank_target - state.tank_blend) * (1.0 - (-10.0 * dt).exp());
    let tank_mix = state.tank_blend * state.tank_blend * (3.0 - 2.0 * state.tank_blend);

    let speed_kmh = bike.speed * crate::ride_fx::KMH_PER_MPS;
    let needle_target =
        SPEEDO_START_ANGLE - (speed_kmh / SPEEDO_MAX_KMH).clamp(0.0, 1.0) * SPEEDO_SWEEP;
    state.needle_angle += (needle_target - state.needle_angle) * (1.0 - (-14.0 * dt).exp());

    let speed_effect = if arrival.finished {
        0.0
    } else {
        speed_effect_at(speed_kmh)
    };
    state.speed_effect += (speed_effect - state.speed_effect) * (1.0 - (-7.0 * dt).exp());
    // The blur follows a target exposure so it remains visible at high refresh rates.
    let exposure = (0.037 / dt.max(0.005)).clamp(0.7, 4.0);
    blur.shutter_angle = exposure * state.speed_effect * (1.0 - tank_mix);
    if bike.bump_count != state.last_bump {
        state.bump_time = Some(0.0);
        state.last_bump = bike.bump_count;
    }
    let active_power = bike.power == crate::PowerState::EngineStarting || bike.engine_running();
    if bike.start_pulse != state.last_start_pulse {
        state.start_time = if active_power { Some(0.0) } else { None };
        state.last_start_pulse = bike.start_pulse;
    }
    if !active_power {
        state.start_time = None;
        state.idle_phase = 0.0;
    } else if bike.engine_running() {
        state.idle_phase = (state.idle_phase + dt * std::f32::consts::TAU * 9.5) % std::f32::consts::TAU;
    }

    let traveled = state
        .last_bike_position
        .map_or(0.0, |last| last.distance(rig.translation));
    state.last_bike_position = Some(rig.translation);
    state.wheel_angle =
        (state.wheel_angle - traveled / WHEEL_RADIUS).rem_euclid(std::f32::consts::TAU);

    let steering = i8::from(keys.pressed(KeyCode::KeyD)) - i8::from(keys.pressed(KeyCode::KeyA));
    let moving = (bike.speed / 7.5).clamp(0.0, 1.0);
    let target_lean = -0.19 * f32::from(steering) * moving;
    let old_lean = state.lean;
    state.lean += (target_lean - old_lean) * (1.0 - (-11.0 * dt).exp());

    let target_steering = if restarting {
        0.0
    } else {
        fork_angle(bike.speed, f32::from(steering))
    };
    let old_steering = state.steering_angle;
    state.steering_angle += (target_steering - old_steering) * (1.0 - (-14.0 * dt).exp());

    let bump = state.bump_time.map_or(0.0, suspension_dip);
    state.bump_time = state.bump_time.and_then(|age| {
        let next = age + dt;
        (next < BUMP_DURATION).then_some(next)
    });

    let start_vib = if active_power {
        state.start_time.map_or(0.0, start_vibration)
    } else {
        0.0
    };
    state.start_time = state.start_time.and_then(|age| {
        let next = age + dt;
        (next < START_VIBRATION_DURATION).then_some(next)
    });
    let idle_factor = if bike.engine_running() {
        (1.0 - bike.speed / 1.2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let idle_vib =
        (state.idle_phase.sin() + 0.35 * (state.idle_phase * 2.0).sin()) * idle_factor;

    for (part, mut pose) in &mut parts {
        match part {
            MotionPart::Lean => pose.rotation = Quat::from_rotation_z(state.lean),
            MotionPart::Body => {
                pose.translation.y = -0.025 * bump + 0.0014 * idle_vib + 0.0045 * start_vib;
                pose.rotation = Quat::from_rotation_x(
                    0.17 * bump + 0.0018 * idle_vib + 0.008 * start_vib,
                ) * Quat::from_rotation_z(0.0028 * idle_vib + 0.011 * start_vib);
            }
            MotionPart::Steering => {
                let axis = Vec3::new(0.0, 0.65, 0.23).normalize();
                pose.rotation = Quat::from_axis_angle(axis, state.steering_angle);
            }
            MotionPart::SpeedoNeedle => {
                pose.rotation =
                    Quat::from_rotation_x(SPEEDO_TILT) * Quat::from_rotation_y(state.needle_angle);
            }
            MotionPart::Wheel => pose.rotation = Quat::from_rotation_x(state.wheel_angle),
        }
    }

    let spec = beam_spec(bike.high_beam);
    for (_, mut pose) in &mut headlights {
        let mut base = Transform::from_xyz(0.0, 0.85 - 0.025 * bump, -0.90)
            .looking_at(spec.target, Vec3::Y);
        base.rotation = Quat::from_rotation_z(state.lean)
            * base.rotation
            * Quat::from_rotation_x(0.08 * bump);
        *pose = base;
    }

    // Smooth in world space so lane changes and the curve both create some lag.
    // Limit the lag in local space so braking cannot bring the camera into the bike.
    let desired = rig.translation + rig.rotation * CHASE_OFFSET;
    let softened = state
        .camera_world
        .map_or(desired, |last| last.lerp(desired, 1.0 - (-9.0 * dt).exp()));
    let local_lag = rig.rotation.inverse() * (softened - desired);
    let local_offset =
        CHASE_OFFSET + local_lag.clamp(Vec3::new(-0.72, -0.16, -0.28), Vec3::new(0.72, 0.16, 0.76));
    state.camera_world = Some(rig.translation + rig.rotation * local_offset);
    let chase = Transform::from_translation(local_offset).looking_at(CHASE_FOCUS, Vec3::Y);
    let mut tank = Transform::from_translation(
        TANK_OFFSET + Vec3::new(0.0, -0.018 * bump + 0.0007 * idle_vib + 0.0018 * start_vib, 0.0),
    )
    .looking_at(TANK_FOCUS, Vec3::Y);
    tank.rotation = Quat::from_rotation_z(0.42 * state.lean + 0.0012 * idle_vib)
        * tank.rotation
        * Quat::from_rotation_x(0.06 * bump + 0.0012 * start_vib);
    let riding_camera = Transform {
        translation: chase.translation.lerp(tank.translation, tank_mix),
        rotation: chase.rotation.slerp(tank.rotation, tank_mix),
        ..default()
    };
    let riding_fov = (45.0 + 5.0 * state.speed_effect).lerp(TANK_FOV, tank_mix);
    let riding_focus = RIDING_FOCUS_DISTANCE.lerp(12.0, tank_mix);
    let riding_aperture = RIDING_APERTURE.lerp(3.2, tank_mix);

    if arrival.finished {
        state.arrival_blend = (state.arrival_blend + dt / 1.8).min(1.0);
        let t = state.arrival_blend;
        let blend = t * t * (3.0 - 2.0 * t);
        let parked = crate::stall::parked_camera();
        let to_local = rig.rotation.inverse();
        camera.translation = riding_camera
            .translation
            .lerp(to_local * (parked.translation - rig.translation), blend);
        camera.rotation = riding_camera
            .rotation
            .slerp(to_local * parked.rotation, blend);
        if let Projection::Perspective(perspective) = &mut *projection {
            perspective.fov = riding_fov.lerp(45.0, blend).to_radians();
        }
        focus.focal_distance =
            riding_focus.lerp(crate::stall::tea_focus_distance(&parked), blend);
        focus.aperture_f_stops = riding_aperture.lerp(1.8, blend);
    } else {
        *camera = riding_camera;
        if let Projection::Perspective(perspective) = &mut *projection {
            perspective.fov = riding_fov.to_radians();
        }
        focus.focal_distance = riding_focus;
        focus.aperture_f_stops = riding_aperture;
    }
}

fn speed_effect_at(speed_kmh: f32) -> f32 {
    let t = ((speed_kmh - 42.0) / 53.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn suspension_dip(age: f32) -> f32 {
    let t = (age / BUMP_DURATION).clamp(0.0, 1.0);
    if t < 0.19 {
        (t / 0.19 * std::f32::consts::FRAC_PI_2).sin()
    } else {
        let recover = (t - 0.19) / 0.81;
        let decay = (1.0 - recover) * (1.0 - recover);
        decay * (recover * 4.6).cos()
    }
}

fn start_vibration(age: f32) -> f32 {
    let t = (age / START_VIBRATION_DURATION).clamp(0.0, 1.0);
    (1.0 - t) * (1.0 - t) * (age * 95.0).sin()
}

struct BeamSpec {
    intensity: f32,
    range: f32,
    inner_angle: f32,
    outer_angle: f32,
    target: Vec3,
}

fn beam_spec(high_beam: bool) -> BeamSpec {
    if high_beam {
        BeamSpec {
            intensity: 6_200_000.0,
            range: 95.0,
            inner_angle: 0.075,
            outer_angle: 0.19,
            target: Vec3::new(0.0, 0.35, -38.0),
        }
    } else {
        BeamSpec {
            intensity: 3_600_000.0,
            range: 43.0,
            inner_angle: 0.10,
            outer_angle: 0.27,
            target: Vec3::new(0.0, 0.0, -16.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_beam_reaches_farther_with_a_narrower_higher_cone() {
        let low = beam_spec(false);
        let high = beam_spec(true);
        assert!(high.range > low.range);
        assert!(high.outer_angle < low.outer_angle);
        assert!(high.inner_angle < low.inner_angle);
        assert!(high.target.y > low.target.y);
        assert!(high.target.z < low.target.z);

        let (_, low_emissive) = high_beam_telltale_colors(false);
        let (_, high_emissive) = high_beam_telltale_colors(true);
        assert_eq!(
            (low_emissive.red, low_emissive.green, low_emissive.blue),
            (0.0, 0.0, 0.0)
        );
        assert!(high_emissive.blue > high_emissive.red);
    }

    #[test]
    fn animate_system_initializes_without_query_conflicts() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let parts = crate::bike_model::build(&mut meshes, &mut materials);
        world.insert_resource(crate::menu::Menu::default());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(crate::stall::Arrival::default());
        world.insert_resource(parts.lamps);
        world.insert_resource(materials);

        let mut schedule = Schedule::default();
        schedule.add_systems(animate);
        schedule.initialize(&mut world).expect("animate schedule must initialize without B0001 conflicts");
        schedule.run(&mut world);
    }

    #[test]
    fn electrical_colors_follow_ignition_and_neutral_state() {
        let (_, tail_off) = tail_lamp_colors(false, true);
        let (_, tail_dim) = tail_lamp_colors(true, false);
        let (_, tail_brake) = tail_lamp_colors(true, true);
        assert_eq!(tail_off.red, 0.0);
        assert!(tail_dim.red > 0.0 && tail_brake.red > tail_dim.red);

        let (_, dial_off) = dial_colors(false);
        let (_, dial_on) = dial_colors(true);
        assert_eq!(dial_off.red, 0.0);
        assert!(dial_on.red > 0.0);

        let (_, n_off) = neutral_telltale_colors(false);
        let (_, n_on) = neutral_telltale_colors(true);
        assert_eq!(n_off.green, 0.0);
        assert!(n_on.green > n_on.red);
    }
}
