// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::{
    asset::{load_internal_asset, uuid_handle},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use super::{Bike, BikeRig, weather::Weather};

const ROAD_BEAM_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("a7b3c1d2-4e5f-6789-abcd-ef0123456789");

#[derive(Clone, Copy, Debug)]
pub(super) struct BeamProfile {
    pub(super) reach: f32,
    pub(super) width_near: f32,
    pub(super) width_far: f32,
    pub(super) intensity: f32,
}

impl BeamProfile {
    const fn as_vec4(self) -> Vec4 {
        Vec4::new(self.reach, self.width_near, self.width_far, self.intensity)
    }
}

pub(super) const LOW_BEAM_PROFILE: BeamProfile = BeamProfile {
    reach: 34.0,
    width_near: 1.6,
    width_far: 3.2,
    intensity: 0.30,
};

pub(super) const HIGH_BEAM_PROFILE: BeamProfile = BeamProfile {
    reach: 75.0,
    width_near: 1.3,
    width_far: 2.6,
    intensity: 0.65,
};

pub(super) const AUX_BEAM_PROFILE: BeamProfile = BeamProfile {
    reach: 60.0,
    width_near: 2.2,
    width_far: 4.3,
    intensity: 0.50,
};

pub(super) type RoadBeamMaterial = ExtendedMaterial<StandardMaterial, RoadBeamExtension>;

pub(super) struct RoadBeamPlugin;

impl Plugin for RoadBeamPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            ROAD_BEAM_SHADER_HANDLE,
            "road_beam.wesl",
            Shader::from_wesl
        );
        app.add_plugins(MaterialPlugin::<RoadBeamMaterial>::default());
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Reflect)]
pub(super) struct RoadBeamUniform {
    pub(super) origin_and_ignition: Vec4,
    pub(super) forward_and_mode: Vec4,
    pub(super) aux_and_wetness: Vec4,
    pub(super) low_params: Vec4,
    pub(super) high_params: Vec4,
    pub(super) aux_params: Vec4,
}

impl Default for RoadBeamUniform {
    fn default() -> Self {
        Self {
            origin_and_ignition: Vec4::ZERO,
            forward_and_mode: Vec4::new(0.0, 0.0, -1.0, 0.0),
            aux_and_wetness: Vec4::ZERO,
            low_params: LOW_BEAM_PROFILE.as_vec4(),
            high_params: HIGH_BEAM_PROFILE.as_vec4(),
            aux_params: AUX_BEAM_PROFILE.as_vec4(),
        }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub(super) struct RoadBeamExtension {
    #[uniform(100)]
    pub(super) uniform: RoadBeamUniform,
}

impl MaterialExtension for RoadBeamExtension {
    fn fragment_shader() -> ShaderRef {
        ROAD_BEAM_SHADER_HANDLE.into()
    }
}

pub(super) fn road_material(base: StandardMaterial) -> RoadBeamMaterial {
    ExtendedMaterial {
        base,
        extension: RoadBeamExtension::default(),
    }
}

pub(super) fn build_uniform(
    rig: &Transform,
    bike: &Bike,
    wetness: f32,
) -> RoadBeamUniform {
    let forward = (rig.rotation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
    let ignition = if bike.ignition_on() { 1.0 } else { 0.0 };
    let high_beam = if bike.ignition_on() && bike.high_beam {
        1.0
    } else {
        0.0
    };
    let aux_on = if bike.ignition_on() && bike.fog_lights {
        1.0
    } else {
        0.0
    };
    RoadBeamUniform {
        origin_and_ignition: Vec4::new(
            rig.translation.x,
            rig.translation.y,
            rig.translation.z,
            ignition,
        ),
        forward_and_mode: Vec4::new(forward.x, forward.y, forward.z, high_beam),
        aux_and_wetness: Vec4::new(aux_on, wetness, 0.0, 0.0),
        low_params: LOW_BEAM_PROFILE.as_vec4(),
        high_params: HIGH_BEAM_PROFILE.as_vec4(),
        aux_params: AUX_BEAM_PROFILE.as_vec4(),
    }
}

pub(super) fn update_road_lighting(
    bikes: Query<&Bike>,
    rigs: Query<&Transform, With<BikeRig>>,
    weather: Res<Weather>,
    mut road_materials: ResMut<Assets<RoadBeamMaterial>>,
) {
    let (Ok(bike), Ok(rig)) = (bikes.single(), rigs.single()) else {
        return;
    };
    let next = build_uniform(rig, bike, weather.wetness());
    for (_, material) in road_materials.iter_mut() {
        material.extension.uniform = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PowerState;

    #[test]
    fn beam_profiles_respect_reach_and_width_hierarchy() {
        assert_eq!(LOW_BEAM_PROFILE.reach, 34.0);
        assert_eq!(HIGH_BEAM_PROFILE.reach, 75.0);
        assert_eq!(AUX_BEAM_PROFILE.reach, 60.0);

        assert!(HIGH_BEAM_PROFILE.reach > AUX_BEAM_PROFILE.reach);
        assert!(AUX_BEAM_PROFILE.reach > LOW_BEAM_PROFILE.reach);
        assert!(HIGH_BEAM_PROFILE.width_far < LOW_BEAM_PROFILE.width_far);
        assert!(AUX_BEAM_PROFILE.width_far > LOW_BEAM_PROFILE.width_far);
        assert!(HIGH_BEAM_PROFILE.intensity > LOW_BEAM_PROFILE.intensity);
    }

    #[test]
    fn uniform_syncs_electrical_states_and_extinguishes_when_ignition_off() {
        let rig = Transform::from_xyz(-1.4, 0.0, -100.0);
        let mut bike = Bike::default();
        let off = build_uniform(&rig, &bike, 0.4);
        assert_eq!(off.origin_and_ignition.w, 0.0);
        assert_eq!(off.forward_and_mode.w, 0.0);
        assert_eq!(off.aux_and_wetness.x, 0.0);
        assert_eq!(off.aux_and_wetness.y, 0.4);

        bike.power = PowerState::IgnitionOnEngineOff;
        bike.high_beam = true;
        bike.fog_lights = true;
        let on = build_uniform(&rig, &bike, 0.8);
        assert_eq!(on.origin_and_ignition.w, 1.0);
        assert_eq!(on.forward_and_mode.w, 1.0);
        assert_eq!(on.aux_and_wetness.x, 1.0);
        assert_eq!(on.aux_and_wetness.y, 0.8);

        bike.toggle_ignition();
        let shut = build_uniform(&rig, &bike, 0.8);
        assert_eq!(shut.origin_and_ignition.w, 0.0);
        assert_eq!(shut.forward_and_mode.w, 0.0);
        assert_eq!(shut.aux_and_wetness.x, 0.0);
    }

    #[test]
    fn update_road_lighting_initializes_without_query_conflicts() {
        let mut world = World::new();
        world.insert_resource(Weather::default());
        world.insert_resource(Assets::<RoadBeamMaterial>::default());
        world.spawn(Bike::default());
        world.spawn((BikeRig, Transform::default()));

        let mut schedule = Schedule::default();
        schedule.add_systems(update_road_lighting);
        schedule
            .initialize(&mut world)
            .expect("update_road_lighting must initialize without conflicts");
        schedule.run(&mut world);
    }
}
