# Credits

## Project
- **The Last Tea Stall** — Copyright (C) 2026 alterasuraa ([alterasuraa/the-last-tea-stall](https://github.com/alterasuraa/the-last-tea-stall))

## Core Open-Source Technologies
- **Bevy Engine** (`0.20.1`) — Rendering, ECS, windowing, audio, and UI framework (`MIT OR Apache-2.0`)
- **winit** (`0.30.13`) — Cross-platform windowing and native icon integration (`Apache-2.0`)
- **rand** (`0.9.2`) — Procedural variation for road hazards, weather, and scenery (`MIT OR Apache-2.0`)
- **winresource** (`0.1.34`) — Windows executable icon resource embedding (`MIT`)

See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for the complete list of third-party crates and licensing notices.

## Assets
- All 3D meshes, materials, and motorcycle/rain procedural WAV audio are generated in Rust code.
- Environmental nighttime field recordings (`assets/audio/environment/*.wav`) are derived from **CC0 1.0 Universal** Freesound recordings by `Defelozedd94`, `Sadiquecat`, `clif_creates`, and `SpinOpel` (see [assets/audio/LICENSES.md](assets/audio/LICENSES.md) for full provenance and hashes).
- Traffic diesel engine recordings (`assets/audio/traffic/*.wav`) are derived from **CC0 1.0 Universal** Freesound recordings by `kyles` (see [assets/audio/LICENSES.md](assets/audio/LICENSES.md) for full provenance and hashes).
- Menu typography (`assets/fonts/*.ttf`) uses **Libre Baskerville** (Copyright 2012 The Libre Baskerville Project Authors) and **DM Sans** (Copyright 2014 The DM Sans Project Authors) under the **SIL Open Font License 1.1** (see [assets/fonts/LICENSES.md](assets/fonts/LICENSES.md)).
- Application icon files (`assets/icon.ico` and `assets/icon.png`) were AI-generated specifically for this project using ChatGPT and are embedded at compile time for executable and window branding.
