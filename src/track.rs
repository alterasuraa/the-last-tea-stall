use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

const BEND_START: f32 = 110.0;
const BEND_LENGTH: f32 = 148.0;
const BEND_ANGLE: f32 = 0.48;
const POTHOLE_BUFFER: f32 = 8.0;

pub(super) const POTHOLE_GAP: f32 = BEND_LENGTH + 2.0 * POTHOLE_BUFFER;

fn frame(z: f32) -> (Vec3, Quat) {
    let distance = -z;
    if distance <= BEND_START {
        return (Vec3::new(0.0, 0.0, z), Quat::IDENTITY);
    }

    let radius = BEND_LENGTH / BEND_ANGLE;
    let arc_distance = (distance - BEND_START).min(BEND_LENGTH);
    let heading = arc_distance / radius;
    let straight_distance = (distance - BEND_START - BEND_LENGTH).max(0.0);
    let (sin, cos) = heading.sin_cos();

    let center = Vec3::new(
        radius * (1.0 - cos) + straight_distance * sin,
        0.0,
        -BEND_START - radius * sin - straight_distance * cos,
    );

    (center, Quat::from_rotation_y(-heading))
}

pub(super) fn position(local: Vec3) -> Vec3 {
    let (center, rotation) = frame(local.z);
    center + rotation * Vec3::new(local.x, local.y, 0.0)
}

pub(super) fn place(mut transform: Transform) -> Transform {
    let (center, rotation) = frame(transform.translation.z);
    transform.translation =
        center + rotation * Vec3::new(transform.translation.x, transform.translation.y, 0.0);
    transform.rotation = rotation * transform.rotation;
    transform
}

pub(super) fn pothole_z(distance: f32) -> f32 {
    if distance >= BEND_START - POTHOLE_BUFFER {
        -(distance + POTHOLE_GAP)
    } else {
        -distance
    }
}

pub(super) fn outward_drift(z: f32, speed: f32) -> f32 {
    let into_bend = -z - BEND_START;
    let fade = (into_bend.min(BEND_LENGTH - into_bend) / 22.0).clamp(0.0, 1.0);

    // Right turn: a bike carrying too much speed tends to run wide to the left.
    -fade * ((speed - 17.5) * 0.14).clamp(0.0, 1.8)
}

pub(super) fn road_mesh(road_end: f32) -> Mesh {
    let sections = ((20.0 - road_end) / 2.0).ceil() as usize;
    let mut vertices = Vec::with_capacity(sections * 6);

    for i in 0..sections {
        let near = 10.0 - i as f32 * 2.0;
        let far = near - 2.0;
        let a = position(Vec3::new(-4.0, 0.0, near)).to_array();
        let b = position(Vec3::new(4.0, 0.0, near)).to_array();
        let c = position(Vec3::new(-4.0, 0.0, far)).to_array();
        let d = position(Vec3::new(4.0, 0.0, far)).to_array();
        vertices.extend([a, b, c, b, d, c]);
    }

    let normals = vec![[0.0_f32, 1.0, 0.0]; vertices.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}
