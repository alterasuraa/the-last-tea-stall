// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 alterasuraa

use bevy::prelude::*;

use crate::track::{self, BRIDGE_CENTER, BRIDGE_HALF_LENGTH};

const SHOP_ROW: f32 = 741.0;
const SHELTER: f32 = 1650.0;
const CHANNEL_HALF_WIDTH: f32 = 14.0;

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut scenery = Scenery {
        commands: &mut commands,
        materials: &mut materials,
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
    };
    scenery.terrain();
    scenery.shops();
    scenery.bus_shelter();
    scenery.bridge();
}

struct Scenery<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    materials: &'a mut Assets<StandardMaterial>,
    cube: Handle<Mesh>,
}

impl Scenery<'_, '_, '_> {
    fn surface(&mut self, color: Color) -> Handle<StandardMaterial> {
        self.materials.add(color)
    }

    fn glow(&mut self, color: Color, emissive: LinearRgba) -> Handle<StandardMaterial> {
        self.materials.add(StandardMaterial {
            base_color: color,
            emissive,
            ..default()
        })
    }

    fn block(
        &mut self,
        name: &'static str,
        position: [f32; 3],
        size: [f32; 3],
        surface: &Handle<StandardMaterial>,
    ) {
        let pose = track::place(Transform::from_translation(Vec3::from_array(position)));
        self.world_block(name, pose, Vec3::from_array(size), surface);
    }

    fn world_block(
        &mut self,
        name: &'static str,
        pose: Transform,
        size: Vec3,
        surface: &Handle<StandardMaterial>,
    ) {
        self.commands.spawn((
            Name::new(name),
            Mesh3d(self.cube.clone()),
            MeshMaterial3d(surface.clone()),
            pose.with_scale(size),
        ));
    }

    fn light(
        &mut self,
        name: &'static str,
        position: [f32; 3],
        color: Color,
        intensity: f32,
        range: f32,
    ) {
        self.commands.spawn((
            Name::new(name),
            PointLight {
                color,
                intensity,
                range,
                ..default()
            },
            track::place(Transform::from_translation(Vec3::from_array(position))),
        ));
    }

    fn terrain(&mut self) {
        let ground = self.materials.add(StandardMaterial {
            base_color: crate::NIGHT_COLOR,
            unlit: true,
            ..default()
        });
        let water = self.materials.add(StandardMaterial {
            base_color: Color::srgb(0.075, 0.13, 0.16),
            emissive: LinearRgba::rgb(0.001, 0.003, 0.005),
            perceptual_roughness: 0.31,
            ..default()
        });
        let axis = track::place(Transform::from_xyz(0.0, 0.0, -BRIDGE_CENTER));
        // Split the terrain along the bridge's heading to leave a real channel below the road.
        for (side, length) in [(1.0, 3800.0), (-1.0, 650.0)] {
            let offset = Vec3::new(0.0, -1.39, side * (CHANNEL_HALF_WIDTH + length / 2.0));
            let slab = Transform::from_translation(axis.transform_point(offset))
                .with_rotation(axis.rotation);
            self.world_block("Canal bank", slab, Vec3::new(2500.0, 2.64, length), &ground);
        }
        let water_pose =
            Transform::from_translation(axis.transform_point(Vec3::new(0.0, -1.58, 0.0)))
                .with_rotation(axis.rotation);
        self.world_block(
            "Canal water",
            water_pose,
            Vec3::new(2500.0, 0.05, 28.0),
            &water,
        );
    }

    fn shops(&mut self) {
        let wall = self.surface(Color::srgb(0.45, 0.34, 0.24));
        let cement = self.surface(Color::srgb(0.25, 0.23, 0.21));
        let roof = self.surface(Color::srgb(0.19, 0.135, 0.11));
        let metal = self.glow(
            Color::srgb(0.38, 0.36, 0.31),
            LinearRgba::rgb(0.008, 0.006, 0.003),
        );
        let inset = self.surface(Color::srgb(0.11, 0.095, 0.088));
        let teal = self.glow(
            Color::srgb(0.20, 0.38, 0.33),
            LinearRgba::rgb(0.012, 0.030, 0.022),
        );
        let maroon = self.glow(
            Color::srgb(0.41, 0.16, 0.11),
            LinearRgba::rgb(0.031, 0.009, 0.005),
        );
        let trim = self.surface(Color::srgb(0.65, 0.51, 0.31));
        let bulb = self.glow(
            Color::srgb(1.0, 0.67, 0.34),
            LinearRgba::rgb(2.1, 0.87, 0.23),
        );
        self.block(
            "Shop forecourt",
            [8.2, -0.045, -SHOP_ROW],
            [8.2, 0.10, 27.0],
            &cement,
        );
        for (i, sign) in [&teal, &maroon].into_iter().enumerate() {
            let z = -SHOP_ROW + 5.0 - i as f32 * 10.0;
            let height = 2.90 + i as f32 * 0.34;
            self.block(
                "Shop walls",
                [10.1, height / 2.0, z],
                [6.0, height, 9.4],
                &wall,
            );
            self.block(
                "Shop flat roof",
                [9.94, height, z],
                [6.72, 0.23, 9.74],
                &roof,
            );
            self.block("Shutter jamb", [7.05, 1.26, z], [0.15, 2.5, 5.92], &inset);
            self.block(
                "Rolling shutter",
                [6.96, 1.27, z],
                [0.10, 2.27, 5.58],
                &metal,
            );
            for row in 0..19 {
                self.block(
                    "Shutter slat",
                    [6.892, 0.22 + row as f32 * 0.115, z],
                    [0.034, 0.030, 5.53],
                    &inset,
                );
            }
            self.block(
                "Painted shop fascia",
                [6.92, height - 0.34, z],
                [0.21, 0.33, 8.85],
                sign,
            );
            self.block(
                "Fascia trim",
                [6.79, height - 0.50, z],
                [0.05, 0.035, 8.48],
                &trim,
            );
            self.block(
                "Shop awning",
                [6.61, height - 0.63, z],
                [1.39, 0.075, 8.90],
                &roof,
            );
            self.block(
                "Awning bulb",
                [6.29, height - 0.71, z + 0.5],
                [0.17, 0.12, 0.25],
                &bulb,
            );
            self.light(
                "Amber shop light",
                [6.18, height - 0.79, z + 0.5],
                Color::srgb(1.0, 0.63, 0.34),
                3650.0,
                12.0,
            );
        }
    }

    fn bus_shelter(&mut self) {
        let concrete = self.surface(Color::srgb(0.37, 0.40, 0.41));
        let blue = self.glow(
            Color::srgb(0.10, 0.32, 0.45),
            LinearRgba::rgb(0.008, 0.032, 0.065),
        );
        let paint = self.surface(Color::srgb(0.76, 0.82, 0.84));
        let tube = self.glow(
            Color::srgb(0.70, 0.88, 1.0),
            LinearRgba::rgb(0.45, 1.3, 2.1),
        );
        let z = -SHELTER;
        self.block(
            "Bus pullout",
            [-7.15, -0.044, z],
            [6.6, 0.10, 20.0],
            &concrete,
        );
        self.block(
            "Shelter back wall",
            [-9.88, 1.3, z],
            [0.22, 2.5, 6.5],
            &blue,
        );
        self.block(
            "Shelter side wall",
            [-8.94, 1.21, z - 3.12],
            [1.94, 2.34, 0.19],
            &concrete,
        );
        self.block(
            "Shelter flat roof",
            [-8.15, 2.59, z],
            [4.13, 0.18, 7.37],
            &blue,
        );
        for offset in [-2.92, 2.92] {
            self.block(
                "Shelter post",
                [-6.53, 1.30, z + offset],
                [0.13, 2.60, 0.14],
                &concrete,
            );
            self.block(
                "Bench support",
                [-9.16, 0.22, z + offset * 0.64],
                [0.31, 0.40, 0.14],
                &concrete,
            );
        }
        self.block("Bench", [-9.08, 0.48, z], [0.56, 0.14, 5.15], &paint);
        self.block(
            "Shelter fascia",
            [-6.06, 2.50, z],
            [0.13, 0.26, 7.39],
            &blue,
        );
        self.block(
            "Shelter strip light",
            [-7.25, 2.46, z],
            [0.15, 0.065, 2.20],
            &tube,
        );
        self.light(
            "Cool shelter light",
            [-7.13, 2.36, z],
            Color::srgb(0.57, 0.83, 1.0),
            5100.0,
            14.0,
        );
        self.block(
            "Bus stop pole",
            [-5.4, 1.44, z + 4.85],
            [0.11, 2.88, 0.11],
            &concrete,
        );
        self.block(
            "Bus stop marker",
            [-5.4, 2.68, z + 4.85],
            [0.53, 0.58, 0.13],
            &blue,
        );
        self.block(
            "Bus stop stripe",
            [-5.4, 2.73, z + 4.93],
            [0.34, 0.13, 0.022],
            &paint,
        );
    }

    fn bridge(&mut self) {
        let z = -BRIDGE_CENTER;
        let half = BRIDGE_HALF_LENGTH;
        let cement = self.glow(
            Color::srgb(0.42, 0.40, 0.36),
            LinearRgba::rgb(0.012, 0.010, 0.008),
        );
        let post = self.surface(Color::srgb(0.23, 0.22, 0.19));
        let stripe = self.glow(
            Color::srgb(0.82, 0.74, 0.51),
            LinearRgba::rgb(0.045, 0.032, 0.015),
        );
        let bulb = self.glow(
            Color::srgb(1.0, 0.69, 0.34),
            LinearRgba::rgb(3.0, 1.25, 0.21),
        );
        self.block(
            "Bridge deck",
            [0.0, -0.32, z],
            [9.0, 0.58, half * 2.0],
            &cement,
        );
        for side in [-1.0, 1.0] {
            let x = side * 4.29;
            self.block(
                "Bridge rail cap",
                [x, 0.64, z],
                [0.25, 0.19, half * 2.0],
                &cement,
            );
            self.block(
                "Bridge curb",
                [x, 0.08, z],
                [0.42, 0.19, half * 2.0],
                &cement,
            );
            for i in -5..=5 {
                self.block(
                    "Bridge pier post",
                    [x, 0.30, z + i as f32 * 3.84],
                    [0.29, 0.60, 0.42],
                    &cement,
                );
            }
            for offset in [-half + 0.5, half - 0.5] {
                self.block(
                    "Bridge entry marker",
                    [x, 0.43, z + offset],
                    [0.34, 0.82, 0.36],
                    &post,
                );
                self.block(
                    "Reflective bridge marker",
                    [x, 0.67, z + offset],
                    [0.35, 0.14, 0.37],
                    &stripe,
                );
            }
            self.block(
                "Canal pier",
                [side * 2.8, -0.99, z],
                [1.16, 1.65, 1.05],
                &cement,
            );
        }
        self.block(
            "Bridge lamp pole",
            [4.61, 2.38, z],
            [0.14, 4.82, 0.14],
            &post,
        );
        self.block(
            "Bridge lamp arm",
            [3.85, 4.67, z],
            [1.62, 0.11, 0.12],
            &post,
        );
        self.block(
            "Bridge lamp glass",
            [3.02, 4.57, z],
            [0.38, 0.10, 0.24],
            &bulb,
        );
        self.light(
            "Warm bridge lamp",
            [2.99, 4.45, z],
            Color::srgb(1.0, 0.70, 0.38),
            155_000.0,
            17.0,
        );
    }
}
