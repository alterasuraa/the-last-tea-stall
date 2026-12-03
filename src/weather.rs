use bevy::{light::NotShadowCaster, prelude::*};

use crate::{BikeRig, ROAD_END};

const DROP_COUNT: usize = 200;

#[derive(Resource, PartialEq)]
pub(super) struct Weather {
    shower_start: Option<f32>,
    rain: f32,
    wetness: f32,
}

impl Default for Weather {
    fn default() -> Self {
        Self {
            shower_start: rand::random_bool(0.65)
                .then(|| rand::random_range(280.0..(-ROAD_END - 420.0))),
            rain: 0.0,
            wetness: 0.0,
        }
    }
}

impl Weather {
    pub(super) fn at(&self, road_z: f32) -> Self {
        let Some(start) = self.shower_start else {
            return Self {
                shower_start: None,
                rain: 0.0,
                wetness: 0.0,
            };
        };
        let distance = -road_z;
        Self {
            shower_start: self.shower_start,
            rain: ramp(distance, start, start + 110.0),
            wetness: ramp(distance, start + 20.0, start + 160.0),
        }
    }

    pub(super) fn rain(&self) -> f32 {
        self.rain
    }

    pub(super) fn wetness(&self) -> f32 {
        self.wetness
    }

    pub(super) fn steering_grip(&self) -> f32 {
        1.0 - 0.19 * self.wetness
    }
}

fn ramp(distance: f32, start: f32, end: f32) -> f32 {
    let t = ((distance - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Component)]
pub(super) struct Asphalt;

#[derive(Component)]
pub(super) struct Headlight;

#[derive(Component)]
pub(super) struct Drop {
    index: usize,
    velocity: Vec3,
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let streak = meshes.add(Cuboid::new(0.012, 0.26, 0.012));
    let color = materials.add(StandardMaterial {
        base_color: Color::srgba(0.79, 0.81, 0.83, 0.34),
        emissive: LinearRgba::rgb(0.10, 0.11, 0.12),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    for index in 0..DROP_COUNT {
        commands.spawn((
            Drop {
                index,
                velocity: Vec3::ZERO,
            },
            Mesh3d(streak.clone()),
            MeshMaterial3d(color.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
}

pub(super) fn render(
    time: Res<Time>,
    weather: Res<Weather>,
    rig: Query<&Transform, (With<BikeRig>, Without<Drop>)>,
    headlight: Query<(&Transform, &SpotLight), (With<Headlight>, Without<Drop>)>,
    asphalt: Query<&MeshMaterial3d<StandardMaterial>, With<Asphalt>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drops: Query<(&mut Drop, &mut Transform, &mut Visibility)>,
) {
    if weather.is_changed()
        && let Ok(asphalt) = asphalt.single()
        && let Some(mut material) = materials.get_mut(&asphalt.0)
    {
        let wet = weather.wetness;
        let gray = 0.20 - 0.050 * wet;
        material.base_color = Color::srgb(gray, gray, gray + 0.02 - 0.01 * wet);
        // Keep the grazing-angle highlight from washing out the road in the chase view.
        material.perceptual_roughness = 0.50 + 0.13 * wet;
        material.reflectance = 0.50 - 0.35 * wet;
    }

    let (Ok(rig), Ok((headlight, light))) = (rig.single(), headlight.single()) else {
        return;
    };
    let origin = rig.translation + rig.rotation * headlight.translation;
    let rotation = rig.rotation * headlight.rotation;
    let inverse = rotation.inverse();
    let cone = light.outer_angle.tan();
    let active_count = (weather.rain * DROP_COUNT as f32).round() as usize;
    let dt = time.delta_secs().min(0.05);

    for (mut drop, mut pose, mut visibility) in &mut drops {
        if drop.index >= active_count {
            if drop.velocity != Vec3::ZERO {
                drop.velocity = Vec3::ZERO;
            }
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }

        pose.translation += drop.velocity * dt;
        let offset = inverse * (pose.translation - origin);
        if drop.velocity == Vec3::ZERO
            || pose.translation.y < 0.16
            || !(-34.0..=-2.5).contains(&offset.z)
            || offset.x.abs() > 14.0
        {
            // Drops keep their world-space velocity until they fall out of view.
            let depth = rand::random_range(4.0..32.0);
            let x = rand::random_range(-0.82..0.82) * cone * depth;
            pose.translation = origin + rotation * Vec3::new(x, 0.0, -depth);
            pose.translation.y = rand::random_range(0.30..4.2);
            drop.velocity = Vec3::new(0.8, rand::random_range(-12.0..-7.0), -1.0);
            pose.rotation = Quat::from_rotation_arc(Vec3::NEG_Y, drop.velocity.normalize());
            pose.scale.y = -drop.velocity.y / 10.0;
        }

        let offset = inverse * (pose.translation - origin);
        let depth = -offset.z;
        let inside_beam = depth > 2.5
            && depth < light.range
            && offset.truncate().length_squared() < (depth * cone * 0.88).powi(2);
        visibility.set_if_neq(if inside_beam {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
