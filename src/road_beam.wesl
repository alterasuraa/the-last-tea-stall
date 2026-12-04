// SPDX-License-Identifier: GPL-3.0-only

import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};

struct RoadBeamUniform {
    origin_and_ignition: vec4<f32>,
    forward_and_mode: vec4<f32>,
    aux_and_wetness: vec4<f32>,
    low_params: vec4<f32>,
    high_params: vec4<f32>,
    aux_params: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> road_beam: RoadBeamUniform;

fn beam_profile(
    lon: f32,
    lat: f32,
    reach: f32,
    width_near: f32,
    width_far: f32,
    near_start: f32,
) -> f32 {
    let near_fade = smoothstep(near_start, near_start + 5.5, lon);
    let t_lon = clamp((lon - near_start) / max(reach - near_start, 1.0), 0.0, 1.0);
    let lon_falloff = pow(1.0 - t_lon, 0.65) * (1.0 - smoothstep(0.68, 1.0, t_lon));

    let spread_t = clamp(lon / max(reach, 1.0), 0.0, 1.0);
    let half_width = mix(width_near, width_far, pow(spread_t, 0.72));
    let lat_ratio = abs(lat) / max(half_width, 0.1);
    let lat_falloff = exp(-lat_ratio * lat_ratio * 1.9) * (1.0 - smoothstep(0.85, 1.45, lat_ratio));

    return near_fade * lon_falloff * lat_falloff;
}

@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var in = vertex_output;
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );

    var out: FragmentOutput;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
    } else {
        out.color = pbr_input.material.base_color;
    }

    if road_beam.origin_and_ignition.w > 0.5 {
        let delta = in.world_position.xyz - road_beam.origin_and_ignition.xyz;
        let fwd_raw = vec3<f32>(road_beam.forward_and_mode.x, 0.0, road_beam.forward_and_mode.z);
        let fwd_len = length(fwd_raw);
        if fwd_len > 0.001 {
            let fwd = fwd_raw / fwd_len;
            let right = vec3<f32>(-fwd.z, 0.0, fwd.x);
            let lon = dot(delta, fwd);
            let lat = dot(delta, right);
            let vert_mask = 1.0 - smoothstep(0.8, 2.2, abs(delta.y));

            let is_high = road_beam.forward_and_mode.w > 0.5;
            let head_p = select(road_beam.low_params, road_beam.high_params, is_high);
            let head_color = select(
                vec3<f32>(1.0, 0.83, 0.60),
                vec3<f32>(1.0, 0.85, 0.64),
                is_high,
            );
            let head_near = select(2.5, 4.0, is_high);
            let head_mask = beam_profile(lon, lat, head_p.x, head_p.y, head_p.z, head_near);
            let head_contrib = head_color * (head_mask * head_p.w);

            var aux_contrib = vec3<f32>(0.0);
            if road_beam.aux_and_wetness.x > 0.5 {
                let aux_p = road_beam.aux_params;
                let aux_mask = beam_profile(lon, lat, aux_p.x, aux_p.y, aux_p.z, 2.0);
                aux_contrib = vec3<f32>(1.0, 0.90, 0.72) * (aux_mask * aux_p.w);
            }

            let combined = (head_contrib + aux_contrib) * vert_mask;
            let compressed = combined / (vec3<f32>(1.0) + combined * 0.30);
            let wet_boost = 1.0 + 0.18 * road_beam.aux_and_wetness.y;
            out.color = vec4<f32>(
                out.color.rgb + pbr_input.material.base_color.rgb * compressed * wet_boost,
                out.color.a,
            );
        }
    }

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
