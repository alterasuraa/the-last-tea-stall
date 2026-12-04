// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::{light::NotShadowCaster, prelude::*};

use crate::{BikeRig, ROAD_END};

const DROP_COUNT: usize = 200;
const RAIN_SHADE_COUNT: usize = 32;
pub(super) const HALOGEN_COLOR: Color = Color::srgb(1.0, 0.83, 0.60);

pub(super) fn asphalt_material() -> StandardMaterial {
    let mut material = StandardMaterial {
        base_color: Color::srgb(0.16, 0.16, 0.17),
        ..default()
    };
    asphalt_finish(&mut material, 0.0);
    material
}

fn asphalt_finish(material: &mut StandardMaterial, wetness: f32) {
    // Wetness changes the sheen under nearby lights. The asphalt has one base color.
    material.perceptual_roughness = 0.82 - 0.19 * wetness;
    material.reflectance = 0.13 + 0.035 * wetness;
}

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

#[derive(Resource)]
pub(super) struct RainShades([Handle<StandardMaterial>; RAIN_SHADE_COUNT]);

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let streak = meshes.add(Cuboid::new(0.012, 0.26, 0.012));
    let ambient = Color::srgba(0.64, 0.65, 0.67, 0.045);
    let beam = HALOGEN_COLOR.with_alpha(0.43);
    // Share a palette across drops so lighting them only switches their material handle.
    let shades = std::array::from_fn(|index| {
        let strength = index as f32 / (RAIN_SHADE_COUNT - 1) as f32;
        materials.add(StandardMaterial {
            base_color: ambient.mix(&beam, strength),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })
    });

    for index in 0..DROP_COUNT {
        commands.spawn((
            Drop {
                index,
                velocity: Vec3::ZERO,
            },
            Mesh3d(streak.clone()),
            MeshMaterial3d(shades[0].clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
    }
    commands.insert_resource(RainShades(shades));
}

pub(super) fn render(
    time: Res<Time>,
    weather: Res<Weather>,
    rig: Query<&Transform, (With<BikeRig>, Without<Drop>)>,
    headlight: Query<(&Transform, &SpotLight), (With<Headlight>, Without<Drop>)>,
    asphalt: Query<&MeshMaterial3d<crate::road_lighting::RoadBeamMaterial>, (With<Asphalt>, Without<Drop>)>,
    mut road_materials: ResMut<Assets<crate::road_lighting::RoadBeamMaterial>>,
    shades: Res<RainShades>,
    mut drops: Query<(
        &mut Drop,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    if weather.is_changed()
        && let Ok(asphalt) = asphalt.single()
        && let Some(mut material) = road_materials.get_mut(&asphalt.0)
    {
        asphalt_finish(&mut material.base, weather.wetness);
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

    for (mut drop, mut pose, mut visibility, mut material) in &mut drops {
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
        let strength = beam_strength(offset, light);
        let shade = (strength * (RAIN_SHADE_COUNT - 1) as f32).round() as usize;
        material.set_if_neq(MeshMaterial3d(shades.0[shade].clone()));
        visibility.set_if_neq(Visibility::Inherited);
    }
}

fn beam_strength(offset: Vec3, light: &SpotLight) -> f32 {
    let depth = -offset.z;
    let distance = offset.length();
    if light.intensity <= 0.0 || depth <= 2.5 || distance >= light.range {
        return 0.0;
    }
    let angle = depth / distance;
    let cone = ramp(angle, light.outer_angle.cos(), light.inner_angle.cos());
    let near = ramp(depth, 2.5, 4.0);
    let reach = (1.0 - (distance / light.range).powi(4)).powi(2);
    cone * near * reach / (1.0 + (distance / 14.0).powi(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rain_lighting_follows_the_headlight_cone_and_fades_with_distance() {
        let mut light = SpotLight {
            intensity: 920_000.0,
            inner_angle: 0.19,
            outer_angle: 0.44,
            range: 43.0,
            ..default()
        };
        let near = Vec3::new(0.0, 0.0, -6.0);
        let center = beam_strength(near, &light);
        let edge = beam_strength(Vec3::new(2.0, 0.0, -6.0), &light);
        let far = beam_strength(Vec3::new(0.0, 0.0, -20.0), &light);
        assert!(center > edge && edge > 0.0);
        assert!(center > far && far > 0.0);
        for unlit in [Vec3::new(4.0, 0.0, -6.0), -near, Vec3::Z * -44.0] {
            assert_eq!(beam_strength(unlit, &light), 0.0);
        }
        light.intensity = 0.0;
        assert_eq!(beam_strength(near, &light), 0.0);
    }
}
