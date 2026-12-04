// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

const POTHOLE_BUFFER: f32 = 8.0;
pub(super) const BRIDGE_CENTER: f32 = 3_442.0;
pub(super) const BRIDGE_HALF_LENGTH: f32 = 20.0;
const BRIDGE_CLEARANCE: f32 = BRIDGE_HALF_LENGTH + 4.0;
const BROKEN_BEND: usize = 1;
const BROKEN_PATCH_CLEARANCE: f32 = 38.0;

struct Bend {
    start: f32,
    length: f32,
    angle: f32,
}

impl Bend {
    fn end(&self) -> f32 {
        self.start + self.length
    }
}

const BENDS: [Bend; 7] = [
    Bend {
        start: 440.0,
        length: 210.0,
        angle: 0.34,
    },
    Bend {
        start: 880.0,
        length: 240.0,
        angle: -0.62,
    },
    Bend {
        start: 1_390.0,
        length: 190.0,
        angle: 0.52,
    },
    Bend {
        start: 1_765.0,
        length: 250.0,
        angle: 0.43,
    },
    Bend {
        start: 2_225.0,
        length: 260.0,
        angle: -0.69,
    },
    Bend {
        start: 2_700.0,
        length: 215.0,
        angle: -0.46,
    },
    Bend {
        start: 3_160.0,
        length: 250.0,
        angle: 0.58,
    },
];

pub(super) fn pothole_gap() -> f32 {
    BENDS
        .iter()
        .enumerate()
        .map(|(index, bend)| hazard_gap(index, bend))
        .sum::<f32>()
        + 2.0 * BRIDGE_CLEARANCE
}

fn frame(z: f32) -> (Vec3, Quat) {
    let distance = -z;
    let mut center = Vec3::ZERO;
    let mut heading = 0.0;
    let mut previous_end = 0.0;
    for bend in &BENDS {
        let rotation = Quat::from_rotation_y(-heading);
        if distance <= bend.start {
            return (
                center + rotation * Vec3::NEG_Z * (distance - previous_end),
                rotation,
            );
        }
        center += rotation * Vec3::NEG_Z * (bend.start - previous_end);

        let radius = bend.length / bend.angle;
        let arc = (distance - bend.start).min(bend.length) / radius;
        let (sin, cos) = arc.sin_cos();
        center += rotation * Vec3::new(radius * (1.0 - cos), 0.0, -radius * sin);
        heading += arc;
        if distance <= bend.end() {
            return (center, Quat::from_rotation_y(-heading));
        }
        previous_end = bend.end();
    }

    let rotation = Quat::from_rotation_y(-heading);
    (
        center + rotation * Vec3::NEG_Z * (distance - previous_end),
        rotation,
    )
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

pub(super) fn advance(local: Vec3, travel: Vec3, drift: f32) -> Vec3 {
    let (center, rotation) = frame(local.z);
    let target = center + rotation * Vec3::new(local.x + drift, local.y, 0.0) + travel;
    let mut z = local.z;
    // Project the short world-space step onto the nearby stretch of road. A second
    // pass corrects for the road's changing tangent and the bike's offset from center.
    for _ in 0..2 {
        let (center, rotation) = frame(z);
        z += (target - center).dot(rotation * Vec3::Z);
    }
    let (center, rotation) = frame(z);
    Vec3::new((target - center).dot(rotation * Vec3::X), local.y, z)
}

pub(super) fn pothole_z(mut distance: f32) -> f32 {
    for (index, bend) in BENDS.iter().enumerate() {
        if distance < bend.start - POTHOLE_BUFFER {
            break;
        }
        distance += hazard_gap(index, bend);
    }
    if distance >= BRIDGE_CENTER - BRIDGE_CLEARANCE {
        distance += 2.0 * BRIDGE_CLEARANCE;
    }
    -distance
}

fn hazard_gap(index: usize, bend: &Bend) -> f32 {
    let exit_buffer = if index == BROKEN_BEND {
        BROKEN_PATCH_CLEARANCE
    } else {
        POTHOLE_BUFFER
    };
    bend.length + POTHOLE_BUFFER + exit_buffer
}

pub(super) fn broken_patch_z() -> f32 {
    -BENDS[BROKEN_BEND].end() - 9.0
}

pub(super) fn outward_drift(z: f32, speed: f32, wetness: f32) -> f32 {
    let distance = -z;
    let Some(bend) = BENDS
        .iter()
        .find(|bend| (bend.start..bend.end()).contains(&distance))
    else {
        return 0.0;
    };
    let fade = ((distance - bend.start).min(bend.end() - distance) / 22.0).clamp(0.0, 1.0);

    // Wet asphalt lowers the speed where the bike begins running wide.
    let speed_threshold = 17.5 - 3.7 * wetness;
    let drift_gain = 0.14 + 0.07 * wetness;
    -bend.angle.signum()
        * fade
        * ((speed - speed_threshold) * drift_gain).clamp(0.0, 1.8 + 0.65 * wetness)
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
