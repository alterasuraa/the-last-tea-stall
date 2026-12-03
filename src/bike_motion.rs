use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::post_process::{
    dof::{DepthOfField, DepthOfFieldMode},
    motion_blur::MotionBlur,
};
use bevy::prelude::*;

use super::{
    Bike,
    bike_model::{ModelParts, STEERING_PIVOT, WHEEL_RADIUS, Wheel, fork_angle},
};

const CHASE_OFFSET: Vec3 = Vec3::new(0.0, 2.8, 5.8);
const CHASE_FOCUS: Vec3 = Vec3::new(0.0, 0.4, -8.0);
const RIDING_FOCUS_DISTANCE: f32 = 8.0;
const RIDING_APERTURE: f32 = 0.70;
const BUMP_DURATION: f32 = 0.48;

#[derive(Component)]
pub(super) enum MotionPart {
    Lean,
    Body,
    Steering,
    Wheel,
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

pub(super) fn spawn_model(bike: &mut ChildSpawnerCommands, model: ModelParts) {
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
            spawn_wheel(steering, model.front_wheel, STEERING_PIVOT);
        });
        spawn_wheel(lean, model.rear_wheel, Vec3::ZERO);
    });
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

#[derive(Default)]
pub(super) struct MotionState {
    wheel_angle: f32,
    lean: f32,
    steering_angle: f32,
    last_bump: u32,
    bump_time: Option<f32>,
    camera_world: Option<Vec3>,
    last_bike_position: Option<Vec3>,
    arrival_blend: f32,
    speed_effect: f32,
}

pub(super) fn animate(
    menu: Res<crate::menu::Menu>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    arrival: Res<crate::stall::Arrival>,
    bikes: Query<&Bike>,
    mut parts: Query<(&MotionPart, &mut Transform), (Without<Bike>, Without<ChaseCamera>)>,
    anchors: Query<&Transform, (Without<MotionPart>, Without<ChaseCamera>)>,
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
        *state = MotionState::default();
    }
    let speed_kmh = bike.speed * crate::ride_fx::KMH_PER_MPS;
    let speed_effect = if arrival.finished {
        0.0
    } else {
        speed_effect_at(speed_kmh)
    };
    state.speed_effect += (speed_effect - state.speed_effect) * (1.0 - (-7.0 * dt).exp());
    // The blur follows a target exposure so it remains visible at high refresh rates.
    let exposure = (0.037 / dt.max(0.005)).clamp(0.7, 4.0);
    blur.shutter_angle = exposure * state.speed_effect;
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = (45.0 + 5.0 * state.speed_effect).to_radians();
    }
    if bike.bump_count != state.last_bump {
        state.bump_time = Some(0.0);
        state.last_bump = bike.bump_count;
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

    for (part, mut pose) in &mut parts {
        match part {
            MotionPart::Lean => pose.rotation = Quat::from_rotation_z(state.lean),
            MotionPart::Body => {
                pose.translation.y = -0.025 * bump;
                pose.rotation = Quat::from_rotation_x(0.17 * bump);
            }
            MotionPart::Steering => {
                let axis = Vec3::new(0.0, 0.65, 0.23).normalize();
                pose.rotation = Quat::from_axis_angle(axis, state.steering_angle);
            }
            MotionPart::Wheel => pose.rotation = Quat::from_rotation_x(state.wheel_angle),
        }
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
    if arrival.finished {
        state.arrival_blend = (state.arrival_blend + dt / 1.8).min(1.0);
        let t = state.arrival_blend;
        let blend = t * t * (3.0 - 2.0 * t);
        let parked = crate::stall::parked_camera();
        let to_local = rig.rotation.inverse();
        camera.translation = chase
            .translation
            .lerp(to_local * (parked.translation - rig.translation), blend);
        camera.rotation = chase.rotation.slerp(to_local * parked.rotation, blend);
        focus.focal_distance =
            RIDING_FOCUS_DISTANCE.lerp(crate::stall::tea_focus_distance(&parked), blend);
        focus.aperture_f_stops = RIDING_APERTURE.lerp(1.8, blend);
    } else {
        *camera = chase;
        focus.focal_distance = RIDING_FOCUS_DISTANCE;
        focus.aperture_f_stops = RIDING_APERTURE;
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
