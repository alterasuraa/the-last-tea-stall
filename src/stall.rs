use bevy::prelude::*;

use super::{Bike, ROAD_END};

const BAY_START: f32 = ROAD_END + 34.0;
const BAY_END: f32 = ROAD_END + 4.0;
const BAY_EDGE: f32 = 6.8;
const STALL_Z: f32 = ROAD_END + 17.0;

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

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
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
}

pub(super) fn update_hint(
    arrival: Res<Arrival>,
    bike: Query<&Transform, With<Bike>>,
    mut hints: Query<&mut Text, With<StallHint>>,
) {
    let (Ok(bike), Ok(mut hint)) = (bike.single(), hints.single_mut()) else {
        return;
    };
    let z = bike.translation.z;
    let message = if arrival.finished {
        "Last Tea Stall\nYou made it.  •  R to ride again"
    } else if z < BAY_END {
        "You passed the stall.  •  R to ride again"
    } else if z <= BAY_START + 18.0 {
        "Pull into the lit bay on the right.  •  S to brake"
    } else if z <= BAY_START + 65.0 {
        "Tea stall ahead"
    } else {
        ""
    };

    if hint.0 != message {
        hint.0 = message.to_owned();
    }
}
