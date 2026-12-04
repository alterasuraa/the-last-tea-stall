# AGENTS.md

Guidance for coding agents working in **The Last Tea Stall** (`last-tea-stall`).

## 1. Project Purpose & Gameplay Philosophy

The Last Tea Stall is an atmospheric, minimalist nighttime motorcycle ride through rural South India, built in Rust with Bevy. The player rides a maroon Bullet down a 3.8 km dark village road, navigates bends and potholes in a warm halogen headlight beam, adapts to occasional rain, and pulls over at the last tea stall.

Preserve the game's core identity:
- **Quiet, grounded atmosphere over arcade spectacle**: No nitro, lap timers, traffic AI, scoreboards, or arcade racing mechanics.
- **Minimalist HUD**: Keep on-screen UI restrained (`GEAR` / speed readout in `ride_fx.rs`, subtle arrival/stall hints in `stall.rs`, and the clean title/pause overlay in `menu.rs`).
- **Tactile, readable night riding**: Visibility comes from headlight reach, warm street-lamp pools, silhouette contrast, and subtle surface cues rather than brightening the night.

## 2. Technical Stack & Module Responsibilities

- **Language / Engine**: Rust (edition `2024`), `bevy = "=0.20.1"` (with `wav` feature), `rand = "=0.9.2"`, `winit = "=0.30.13"` (`default-features = false`), and `winresource` (Windows build dependency in `build.rs`).
- **Procedural asset policy (with icon exception)**: All 3D meshes, materials, and 24 kHz mono WAV audio are procedurally generated in code. The sole exception is the application icon (`assets/icon.ico` embedded via `build.rs` on Windows, and `assets/icon.png` embedded via `include_bytes!` for the native window icon).

Module breakdown (`src/`):
- `main.rs`: App setup, `Bike` / `BikeRig` state, `ride` physics loop, bicycle-model `steer()`, `follow_track()`, and steering unit tests.
- `menu.rs`: `Screen::{Title, Riding, Paused}`, `Menu` resource, `window_mode()` (windowed in debug, borderless fullscreen in release), `set_window_icon()`, `Esc` pause toggle, and audio sink pause/resume.
- `track.rs`: Road centerline geometry (`BENDS`), coordinate transforms (`frame`, `position`, `place`, `advance`), bend `outward_drift()`, hazard placement helpers (`pothole_z`, `pothole_gap`, `broken_patch_z`), and `road_mesh()`.
- `bike_model.rs`: Procedural maroon Bullet assembly (`build()`), `WHEEL_RADIUS` (`0.322`), `STEERING_PIVOT`, `WHEELBASE` (`1.43`), and speed-limited `fork_angle()`.
- `bike_motion.rs`: Hierarchy animation (`MotionPart::{Lean, Body, Steering, Wheel}`), suspension bump dip, `ChaseCamera` world-space lag, speed-scaled FOV (`45°`–`50°`), `MotionBlur`, `DepthOfField`, and arrival camera transition.
- `ride_fx.rs`: 5-speed `Gearbox`, `Potholes` / `SurfaceHazard` generation and collision (`crosses()`), `broken_patch_hazards()` + `broken_asphalt_mesh()`, `GearDisplay` HUD, and procedural WAV synthesis (`make_wav`, engine loop, bump, shift).
- `weather.rs`: Per-ride `Weather` (`shower_start`, `rain`, `wetness`, `steering_grip()`), wet asphalt roughness/reflectance updates, and 200-streak `RainShades` headlight-cone lighting (`beam_strength()`).
- `roadside.rs`: 21 alternating warm amber `SpotLight` street lamps and procedural coconut palms (`spawn_palms`, `palm_frond`).
- `village_trees.rs`: 8 `AVENUES` of branching vertex-colored trees (`ColoredMesh`) and earthen `verges` fading into `NIGHT_COLOR`.
- `landmarks.rs`: Unlit night `terrain()` with canal gap, shuttered `shops()` (`741 m`), cool-lit `bus_shelter()` (`1650 m`), and concrete `bridge()` (`3442 m`).
- `stall.rs`: Destination bay (`right_edge()`, `Arrival`), tea stall & steaming tea glass (`Steam`), `parked_camera()`, `roof_rain()` audio, and `StallHint` UI.

## 3. Road Coordinate System & Motorcycle Physics Conventions

### Road-Local vs. World Space
- The road runs along `-Z` in **road-local coordinates**, from `z = 0.0` (start) to `ROAD_END = -3_800.0`, with road width `x` in `[-4.0, 4.0]` (`LEFT_EDGE = -3.5`, default right edge `3.5`, widening to `6.8` at the tea stall bay via `stall::right_edge(z)`).
- `Bike` stores its pose in road-local `Transform` (`translation.z` is `-distance` along the road; `translation.x` is lateral offset) plus `heading: f32`.
- `track::frame(z)` maps road-local `z` to world `(center, rotation)` across straight segments and 7 circular-arc `BENDS`.
- `track::position(local)` and `track::place(transform)` project road-local objects into curved world space. `follow_track` syncs `BikeRig` to `track::position(pose.translation)` and `Quat::from_rotation_y(bike.heading)`.
- `track::advance(local, travel, drift)` projects a world-space step back onto road-local `(x, y, z)` using a 2-pass tangent projection.

### Physics, Steering & Hazards
- **Drivetrain & Braking**: 5-speed `Gearbox` with upshift/downshift km/h thresholds, `0.23s` shift cut, `MAX_SPEED` = `110.0 km/h`, and `0.18s` brake pressure ramp (`braking_acceleration`).
- **Bicycle-Model Steering**: `steer()` uses `fork_angle(speed, input).tan() / WHEELBASE * weather.steering_grip()`. `heading` only changes over the distance actually rolled (`rolled`), so stationary steering turns the fork visually without rotating the bike.
- **Bend Drift & Shoulders**: `track::outward_drift(z, speed, wetness)` pushes the bike outward in bends above a wetness-lowered speed threshold (`17.5 - 3.7 * wetness` m/s). Hitting the lateral edge clamps `x` and caps speed to `SHOULDER_SPEED` (`1.5 m/s`) so the rider can steer back onto the tarmac.
- **Hazards**: `SurfaceHazard::crosses(from, to)` checks segment intersection in road-local space. Profile `0` (square bump) retains `0.76` speed; profiles `1..=3` (irregular oval potholes) retain `0.58` speed. Both increment `bike.bump_count`, triggering suspension dip and bump audio.

## 4. Lighting, Weather, Audio & Procedural Geometry

- **Lighting & Fog**: `ClearColor(NIGHT_COLOR)` (`srgb(0.027, 0.027, 0.027)`), `GlobalAmbientLight` brightness `35.0`, linear `DistanceFog` (`70.0..205.0`), warm halogen headlight `SpotLight` (`HALOGEN_COLOR`, `range: 43.0`), and warm amber roadside `SpotLight`s (`range: 15.0`).
- **Weather & Asphalt**: Each ride has a 65% chance of rain starting at a random distance. `Weather::wetness` lowers `asphalt_material` `perceptual_roughness` (`0.82` → `0.63`) and increases `reflectance` (`0.13` → `0.165`) without altering its base color. Raindrops switch among 32 pre-allocated `RainShades` materials based on `beam_strength()`.
- **Procedural Audio**: `ride_fx::make_wav` builds 24 kHz mono PCM `AudioSource`s in memory (looping thumper engine, shift clunk, bump thud; plus `stall::roof_rain` tin-roof droplet taps).
- **Procedural Geometry**: Meshes are built directly from `Cuboid`/`Cylinder`/`Torus`/`Sphere` primitives or `PrimitiveTopology::TriangleList` with vertex colors and flat normals (`ColoredMesh` in `village_trees.rs`, `pothole_mesh`/`broken_asphalt_mesh` in `ride_fx.rs`, `palm_frond` in `roadside.rs`, `steam_mesh` in `stall.rs`).

## 5. Development & Build Commands

Run from the repository root:
- `cargo check` — Fast compilation and type check (required after any code change).
- `cargo test` — Run unit tests (`main::tests`, `ride_fx::tests`, `weather::tests`).
- `cargo run` — Run windowed debug build.
- `cargo run --release` — Run borderless fullscreen release build.

## 6. Coding & Change Guidelines

- **Preserve visual direction & feel**: Keep the dark night palette, warm amber/halogen lighting contrast, and grounded Bullet handling intact.
- **Avoid unnecessary changes**:
  - Do **not** add new crates/dependencies to `Cargo.toml` unless explicitly requested.
  - Do **not** refactor working modules, rename public/internal APIs unnecessarily, or alter unrelated systems.
  - Keep changes local and consistent with existing Bevy ECS patterns and Rust 2024 idioms in the codebase.
- **Verification & Changelog**:
  - Include `// SPDX-License-Identifier: GPL-3.0-only` at the top of any new Rust source file.
  - Include `LICENSE` and `THIRD_PARTY_LICENSES.md` in any future binary release packages.
  - Update `CHANGELOG.md` under `## Unreleased` for any meaningful gameplay, visual, or audio changes.
  - Run `cargo check` (and `cargo test` when touching physics, track math, hazards, or weather logic) after implementation and before finishing.
  - Whenever ECS systems, query signatures, component filters, or system scheduling are modified, perform an actual runtime startup smoke test (`cargo run --locked`) to confirm the game launches to the title screen without `B0001` or other ECS panics—passing `cargo check` and `cargo test` alone is not sufficient runtime validation. Where practical, add an ECS schedule initialization regression test (`Schedule::initialize`) to catch query conflicts.
  - Preserve existing uncommitted changes. Never revert
  or overwrite unrelated user modifications.
  - Do not commit or push changes unless explicitly requested.
  - Treat documented constants as current implementation
    details, not immutable design constraints. Source code
    remains the source of truth.
  - Do not claim visual improvements are verified based
    solely on successful compilation.
