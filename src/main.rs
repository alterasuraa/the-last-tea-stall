mod bike_model;
mod bike_motion;
mod landmarks;
mod menu;
mod ride_fx;
mod roadside;
mod stall;
mod track;
mod village_trees;
mod weather;
use bevy::{post_process::motion_blur::MotionBlur, prelude::*};

const ROAD_END: f32 = -3_800.0;
const MAX_SPEED: f32 = 110.0 / ride_fx::KMH_PER_MPS;
const BRAKE_RAMP_SECONDS: f32 = 0.18;

#[derive(Component, Default)]
struct Bike {
    speed: f32,
    bump_count: u32,
    gearbox: ride_fx::Gearbox,
    brake_pressure: f32,
}

#[derive(Component)]
struct BikeRig;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.025, 0.03, 0.05)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                mode: menu::window_mode(),
                title: "Last Tea Stall".into(),
                ..default()
            }),
            ..default()
        }))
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
                weather::setup,
            ),
        )
        .init_resource::<menu::Menu>()
        .add_systems(Startup, menu::setup)
        .add_systems(Update, menu::update)
        .add_systems(
            Update,
            (
                ride,
                follow_track,
                ride_fx::sync_potholes,
                ride_fx::update_engine,
                bike_motion::animate,
                weather::render,
                stall::update_arrival,
                stall::update_hint,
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
    mut ambient: ResMut<GlobalAmbientLight>,
) {
    ambient.brightness = 35.0;

    commands.spawn((
        weather::Asphalt,
        Mesh3d(meshes.add(track::road_mesh(ROAD_END))),
        MeshMaterial3d(materials.add(Color::srgb(0.20, 0.20, 0.22))),
        Transform::default(),
    ));

    let stripe = meshes.add(Cuboid::new(0.12, 0.01, 1.8));
    let paint = materials.add(Color::srgb(0.82, 0.76, 0.56));
    for i in 0..=((-ROAD_END / 6.0) as usize) {
        commands.spawn((
            Mesh3d(stripe.clone()),
            MeshMaterial3d(paint.clone()),
            track::place(Transform::from_xyz(0.0, 0.01, -6.0 * i as f32)),
        ));
    }

    let body_parts = bike_model::build(&mut meshes, &mut materials);

    commands.spawn((Bike::default(), Transform::from_xyz(-1.4, 0.0, 0.0)));
    commands
        .spawn((
            BikeRig,
            Transform::from_xyz(-1.4, 0.0, 0.0),
            Visibility::default(),
        ))
        .with_children(|bike| {
            bike_motion::spawn_model(bike, body_parts);
            bike.spawn((
                bike_motion::ChaseCamera,
                Camera3d::default(),
                MotionBlur {
                    shutter_angle: 0.0,
                    samples: 8,
                },
                Transform::from_xyz(0.0, 2.8, 5.8).looking_at(Vec3::new(0.0, 0.4, -8.0), Vec3::Y),
            ));
            bike.spawn((
                weather::Headlight,
                SpotLight {
                    color: Color::srgb(1.0, 0.88, 0.67),
                    intensity: 160_000.0,
                    range: 55.0,
                    inner_angle: 0.23,
                    outer_angle: 0.48,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.85, -0.90)
                    .looking_at(Vec3::new(0.0, 0.0, -14.0), Vec3::Y),
            ));
        });
}

fn ride(
    menu: Res<menu::Menu>,
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut bikes: Query<(&mut Bike, &mut Transform)>,
    mut arrival: ResMut<stall::Arrival>,
    mut potholes: ResMut<ride_fx::Potholes>,
    sounds: Res<ride_fx::RideSounds>,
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
            continue;
        }

        let braking = keys.pressed(KeyCode::KeyS);
        let throttle = keys.pressed(KeyCode::KeyW) && !braking;
        let speed = bike.speed;
        bike.gearbox.update(speed, throttle, dt);

        let acceleration = if braking {
            braking_acceleration(&mut bike.brake_pressure, dt)
        } else {
            bike.brake_pressure = 0.0;
            if throttle {
                bike.gearbox.drive_acceleration()
            } else {
                -2.0
            }
        };

        bike.speed = (bike.speed + acceleration * dt).clamp(0.0, MAX_SPEED);

        let steering =
            i8::from(keys.pressed(KeyCode::KeyD)) - i8::from(keys.pressed(KeyCode::KeyA));
        let lateral_speed = (bike.speed * 0.3).min(3.5) * weather.steering_grip();
        let right_edge = stall::right_edge(pose.translation.z);
        pose.translation.x = (pose.translation.x
            + (f32::from(steering) * lateral_speed
                + track::outward_drift(pose.translation.z, bike.speed, weather.wetness()))
                * dt)
            .clamp(-3.5, right_edge);

        let old_z = pose.translation.z;
        let new_z = (old_z - bike.speed * dt).max(ROAD_END);
        for hazard in &potholes.0 {
            if hazard.crosses(pose.translation.x, old_z, new_z) {
                bike.speed *= hazard.speed_retention();
                bike.bump_count = bike.bump_count.wrapping_add(1);
                sounds.play_bump(&mut commands);
            }
        }

        pose.translation.z = new_z;
        let next_weather = weather.at(new_z);
        weather.set_if_neq(next_weather);
        if new_z <= ROAD_END {
            bike.speed = 0.0;
        }

        arrival.update(pose.translation, bike.speed, dt);
        if arrival.finished {
            bike.speed = 0.0;
        }
    }
}

fn braking_acceleration(pressure: &mut f32, dt: f32) -> f32 {
    *pressure = (*pressure + dt / BRAKE_RAMP_SECONDS).min(1.0);
    -2.0 - 9.0 * *pressure
}

fn follow_track(
    bikes: Query<&Transform, With<Bike>>,
    mut rigs: Query<&mut Transform, (With<BikeRig>, Without<Bike>)>,
) {
    if let (Ok(bike), Ok(mut rig)) = (bikes.single(), rigs.single_mut()) {
        *rig = track::place(*bike);
    }
}
