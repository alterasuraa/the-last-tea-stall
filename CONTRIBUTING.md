# Contributing to The Last Tea Stall

Thank you for your interest in contributing to **The Last Tea Stall**.

## Project Philosophy
The Last Tea Stall is a quiet, atmospheric nighttime motorcycle ride through rural South India. Contributions should preserve its grounded pace, restrained HUD, and procedural-first architecture—avoiding arcade racing mechanics, clutter, or unnecessary dependencies.

## Development Setup
1. Install Rust (edition `2024` compatible, e.g. latest stable via `rustup`).
2. On Linux, install Bevy's native build dependencies (ALSA, udev, Wayland/X11, xkbcommon, Vulkan loader development headers).
3. Verify compilation and unit tests before opening a pull request:
   ```bash
   cargo check --locked
   cargo test --locked
   ```

## Guidelines
- Follow the conventions in [AGENTS.md](AGENTS.md).
- Include the SPDX license header at the top of any new Rust source file:
  ```rust
  // SPDX-License-Identifier: GPL-3.0-only
  ```
- Update [CHANGELOG.md](CHANGELOG.md) under `## Unreleased` for meaningful gameplay, visual, or audio changes.
- Avoid adding new crate dependencies or external binary assets unless discussed first.

## Licensing of Contributions
By submitting a contribution to this repository, you agree that your contribution is licensed under the **GNU General Public License v3.0 only (`GPL-3.0-only`)**, matching [LICENSE](LICENSE).
