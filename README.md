# Last Tea Stall

A short nighttime motorcycle game. Ride a maroon Bullet down a quiet 3.8 km village road, dodge potholes in your headlight, and pull over at the last tea stall.

## Downloads (`v0.1.0-alpha.2`)

Grab the archive for your platform from [the Alpha 2 release](https://github.com/alterasuraa/the-last-tea-stall/releases/tag/v0.1.0-alpha.2):

### Windows (x64)
- Download the Windows x64 ZIP archive, extract it, and run `last-tea-stall.exe`.

### Linux (x86-64, Experimental)
- Download `The-Last-Tea-Stall-v0.1.0-alpha.2-Linux-x86_64.tar.gz`, extract it, and run:
  ```bash
  tar -xzf The-Last-Tea-Stall-v0.1.0-alpha.2-Linux-x86_64.tar.gz
  cd The-Last-Tea-Stall-v0.1.0-alpha.2-Linux-x86_64
  chmod +x ./last-tea-stall
  ./last-tea-stall
  ```
- **Linux runtime requirements**:
  - x86-64 Linux with **GLIBC >= 2.39** (e.g. Fedora 40+, Ubuntu 24.04+, Debian 13+, Arch Linux)
  - Vulkan-capable GPU driver (`libvulkan.so.1`)
  - Wayland (`libwayland-client.so.0`, `libxkbcommon.so.0`) or X11 (`libX11`, `libXcursor`, `libXi`, `libXrandr`)
  - ALSA (`libasound.so.2`, or PipeWire/PulseAudio ALSA bridge) and `libudev.so.1`
- **Experimental status**: The Alpha 2 Linux build was smoke-tested under WSL2/WSLg (`llvmpipe` software Vulkan, no audio device). Native Linux desktop sessions, hardware GPU rendering, and live audio playback are not yet verified.

## Controls

| Key | Action |
| --- | --- |
| I | Toggle ignition |
| Enter | Start engine |
| W | Accelerate |
| S | Rear brake / Brake light |
| Space | Front brake / Brake light |
| S + Space | Combined front & rear braking |
| A / D | Steer |
| Q / E | Left / Right turn indicator |
| H | Toggle high/low beam |
| F | Toggle auxiliary fog lights |
| B | Horn |
| C | Toggle tank camera |
| Esc | Pause |
| R | Restart the ride |

## Build from source

Built in Rust with Bevy. From the repository root, run `cargo run --locked` for a windowed build or `cargo run --release --locked` for fullscreen.

See the [changelog](CHANGELOG.md) for what changed. If something breaks or feels off, [open an issue](https://github.com/alterasuraa/the-last-tea-stall/issues/new) and tell us what happened.

## License

Copyright (C) 2026 alterasuraa

The Last Tea Stall is licensed under the **GNU General Public License v3.0 only (`GPL-3.0-only`)**. See [LICENSE](LICENSE) for the full license text and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for third-party dependency notices.
