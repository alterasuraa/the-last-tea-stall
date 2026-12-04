# Changelog

## Unreleased

- Added Stage 5.2B real spatial lorry engine audio using four embedded CC0 diesel recordings (`lorry_running_01`–`03`, `lorry_idle_01`), with per-encounter running sample selection, engine-bay spatial emitters following straights and bends via the existing `SpatialListener`, distance-attenuated gain curve (`> 100 m` silent to `<= 0.20` peak), `0.45 s` running/idle crossfade on frontal blockage, pause/resume support, and clean despawn/replay fade-out.
- Redesigned the main menu ("A MIDNIGHT RIDE" / "The Last Tea Stall" / "Somewhere in South India.") with embedded SIL OFL 1.1 `Libre Baskerville` and `DM Sans` typography, a dedicated procedural nocturnal road-and-streetlamp backdrop, text-only secondary navigation (`Controls`, `Credits`, `Quit`), dedicated `Controls` and `Credits` screens, and automatic hiding of gameplay HUD (`GearDisplay`, `StallHint`) outside `Screen::Riding`.
- Fixed Stage 5.1 lorry collision recovery (frozen contact state without ratcheting/dragging, zero-speed lateral steering escape, single impact jolt) and replaced oncoming high-beam glare billboards with Bevy native HDR `Bloom` (`intensity: 0.55`, `low_frequency_boost: 0.95`, `threshold: 5.5`, `Additive`) driven by `LinearRgba::rgb(250.0, 230.0, 190.0)` lorry headlamp lenses.
- Added Stage 5.1 occasional oncoming Indian goods lorries (`2–4` sparse encounters per ride at `40–60 km/h` in the right-hand oncoming lane, with restrained downward halogen headlamps, muted cab variants, and clean spawn/despawn lifecycle).
- Added Stage 4 spatial audio and distance attenuation: single `SpatialListener` on the active camera, stationary world-space emitters for crickets, landmark-aligned dog and frog events, localized tea-stall roof rain, `SpatialAudioSink` pause/resume support, and widened dog/frog trigger windows (`42 m`) so high-speed rides do not skip events behind active crickets.
- Added independent rear (`S`), front (`Space`), and combined (`S + Space`) braking with progressive engagement/release, ABS-style wet-road grip limiting, subtle front suspension weight transfer, and tank-camera dip.
- Added art-directed projected motorcycle road illumination (`ExtendedMaterial<StandardMaterial, RoadBeamExtension>` + embedded `road_beam.wesl`) with distinct low-beam, high-beam, and auxiliary-light profiles across road asphalt, markings, broken patches, and potholes while keeping surrounding trees and terrain dark.
- Added compact `2×2` LED auxiliary fog lamps (`F`) mounted symmetrically below the front indicators, with downward-contained warm-white `SpotLight` beams (`58 m` range), green dashboard telltale, ignition/replay gating, and switch click feedback.
- Expanded Stage 3 environmental audio with 15 non-overlapping cricket excerpts (`cricket_01`–`15`), 6 distant dog excerpts (`dog_01`–`06`), and `frog_01`, driven by zero-allocation shuffle bags (no cycle-boundary repeats) that remain active while stationary and after tea stall arrival.
- Added Stage 2 mechanical audio: synchronized indicator relay ticks (`Q`/`E`), electromagnetic horn (`B`), speed- and severity-scaled suspension thuds with cooldown, and tactile ignition/switch clicks.
- Refined engine audio with an audio-only virtual Bullet RPM curve, a phase-aligned throttle-load exhaust layer (`LoadLoop`), smooth deceleration, and a brief `0.25s` mechanical shutdown settle when switching ignition off (`ShutdownSound`), while preserving the existing exhaust thump and self-start sound.
- Added a procedural Bullet 350 electric self-start audio sequence (relay click, starter motor cranking against compression, irregular catch pulses, and smooth transition into the idle thump) synchronized with startup vibration and `EngineStarting` state.
- Added a functional ignition (`I`) and engine start (`Enter`) system: new rides start with ignition and engine off, electrical systems and dashboard backlighting follow ignition state, the green neutral telltale lights while stationary in neutral, and the Bullet idles with subtle single-cylinder vibration.
- Added a functional high/low beam headlight toggle (`H`), defaulting to low beam and illuminating the speedometer's blue high-beam telltale when high beam is active.
- Licensed the project under GNU General Public License v3.0 only (`GPL-3.0-only`), adding `LICENSE`, SPDX headers, `THIRD_PARTY_LICENSES.md`, `CONTRIBUTING.md`, `CREDITS.md`, GitHub issue templates, and updated `v0.1.0-alpha.2` documentation.
- Added a working rectangular rear tail/brake lamp (dim operational glow, brighter on S), four synchronized amber turn indicators (Q/E at ~90 fpm), and a vintage Bullet 0–160 km/h ivory-dial speedometer with a mechanical odometer and bottom telltale lamps.
- Added an embedded application icon for the Windows executable and native game window.
- Refined the Bullet cockpit for the tank camera with curved chrome handlebars, ribbed grips, levers, switch housings, cables, a sculpted maroon tank with knee pads and metallic cap, and a glass-covered speedometer with 0–120 km/h markings.
- Press C to switch between the chase camera and a tank-mounted rider view over the maroon tank, handlebars, and a warm-lit analogue speedometer.
- A longer halogen beam reveals broken tarmac ahead, and wider pools from the street lamps make the lane easier to read.
- The village lamps cast clearer pools of light, and the warm headlight reaches a little farther along the tarmac.
- Distant scenery softens while riding, and the camera refocuses on the glass when you park at the tea stall.
- Raindrops brighten to soft amber inside the headlight beam and fade toward its edges.
- Removed the blue cast from the unlit ground, made the warm headlight beam easier to see, and added soft pools of light under the roadside lamps.
- Asphalt stays black in dry and wet weather, and the terrain behind the trees blends into the night.
- Steering changes the bike's heading only while it rolls. Running wide slows it to walking pace so you can ride back off the shoulder.
- Added avenues of broad roadside trees with branches arching over earthen verges.
- Added a broken stretch of asphalt after the second bend, with a clean line on the left.
- Added a coconut-lined opening, two shuttered shops, a blue-lit bus shelter, and a concrete bridge before the final run to the tea stall.

- Rain starts before the bend, shows up in the headlight, and leaves a wet sheen under the village lamps.
- Wet asphalt reduces steering grip. Carrying too much speed into the bend makes the bike run wider.
- Parking at the tea stall lets the engine fall quiet as rain taps on the tin roof. The camera settles on a steaming glass of tea. Press R whenever you're ready for another ride.
- Roof rain now sounds like quieter, distinct drops on tin. At higher speeds the chase camera widens slightly and adds motion blur.
- The ride now covers 3.8 km, with seven left and right bends and longer straights.
- Each ride can stay dry or get rain at a different point along the route. The bike idles at the stall, with softer tin-roof rain on wet rides.
- Square bumps and irregular oval potholes look and feel different. Motion blur is stronger at high speeds.

## v0.1.0-alpha.1

First playable Windows build.

- Take a nighttime ride down a village road and pull over at the tea stall.
- Ride a maroon Bullet with five gears, engine audio, and a top speed of 110 km/h.
- Dodge randomly placed potholes. Hitting one slows the bike and dips the rear suspension.
- The wheels spin, the bike leans, and the front wheel and handlebars turn together.
- The release opens fullscreen. Press Esc to resume, replay, return to the main menu, or quit.
