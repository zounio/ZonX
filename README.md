# ZonX 1.3.2 by zounio

ZonX runs an Xbox Series (GDK, x64) title natively on Windows. The game's own x64 code executes directly on the host CPU. ZonX supplies the console's system APIs and translates its D3D12.X graphics to standard D3D12, all in Rust. You provide your own copy of the game.

**This repository contains no game files, code or assets.** It is not affiliated with or endorsed by the game's developer or publisher.

**New in 1.3.2** — Share controller profiles, adjust graphics in the launcher or F10, and press Ctrl+F12 to save a local diagnostic report. See the [release notes](docs/releases.md) and [F10 settings guide](docs/settings-1.3.md).

## What it can do

**Rendering**
- D3D12.X to host D3D12 translation, with an Xbox-to-host shader translator and a pipeline/shader cache.
- Shader and pipeline prewarm before launch, with background preparation of depth pipelines.
- AMD FSR 4.1.2 upscaling (3.1.6 fallback), with automatic reactive-mask generation.
- Frame generation: FSR 2x, and MVFG up to 6x where available.
- XeSS 2.0.2, and DLSS where an NGX runtime is present.
- Raster, ray-tracing and indirect-draw paths, plus VRAM budgeting for the card.
- AMD GPU Services (AGS) device creation and GPU detection, HDR10 mastering metadata.
- Motion vectors that follow the camera through fast turns.
- Optional depth-of-field and dark-screen-edge removal.

**System layer**
- Memory-mapped title image, NT/Xbox kernel API emulation, threads, timers (optional 0.5 ms tick) and synchronisation.
- DirectStorage-style asset streaming, with a choice of inflate backends.
- Audio, networking stubs, and a save and storage layer kept per title.
- A fix for the in-game weather getting stuck.
- Bulk-compile memory throttling and cold-chunk skipping in the memory-refresh path.
- Optional mods loader.

**Input**
- Keyboard and mouse through Raw Input, with remappable keys (`controls.example.ini`).
- Native DualSense over USB and Bluetooth, including touchpad swipes and PlayStation button prompts.
- XInput pads, plus mouse support on the world map (click for waypoint, drag to pan, wheel to zoom).

**Tools**
- `F9` performance panel and `F10` settings menu (upscaler, frame generation, effects, resolution, frame cap).
- Per-frame logging of any frame slower than 40 ms, plus a stats line every 5 s.
- Every setting is available as a `LARP_*` environment variable (see [docs/environment-variables.md](docs/environment-variables.md)).

## Download

Prebuilt Windows x64 package (no game files): [ZonX releases](https://github.com/zounio/ZonX/releases). Extract it and follow Setup from step 2.

## Setup

1. Build with `cargo build --release -p larp` (Rust toolchain pinned in `rust-toolchain.toml`, Windows SDK and a shader compiler on the path), or use a packaged build. The Cargo target remains `larp`. Copy the compiled `larp.exe` into the package as `bin\ZonX.exe`.
2. Run `configure.cmd` once and point it at the folder that contains `game_scarlett_master.exe`.
3. Open `Launch ZonX.exe` or use `series-x.cmd` (16 GB+ VRAM) or `series-s.cmd` (6–12 GB VRAM).
4. Wait for the shader-compile counter to reach 100% on first launch. Later launches are fast.

Details: [docs/setup-and-quickstart.md](docs/setup-and-quickstart.md), [docs/controls-and-input.md](docs/controls-and-input.md), [docs/troubleshooting-and-crashes.md](docs/troubleshooting-and-crashes.md), [docs/faq.md](docs/faq.md).

## Layout

| Path | Contents |
|---|---|
| `apps/` | The launcher and runtime executable |
| `crates/` | Loader, kernel/HLE, GPU translation, shader translator, game hooks |
| `shaders/` | Shader replacements |
| `docs/` | Setup, settings and release notes |
| `locales/` | UI translations |
| `third-party/` | Bundled third-party code |

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
