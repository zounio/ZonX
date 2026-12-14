# ZonX

ZonX runs an Xbox Series (GDK, x64) title natively on Windows. The game's own x64 code executes directly on the host CPU. ZonX supplies the console's system APIs and translates its D3D12.X graphics to standard D3D12, all in Rust. You provide your own copy of the game.

**This repository contains no game files, code or assets.** It is not affiliated with or endorsed by the game's developer or publisher.

**ZonX 1.2.1** brings upscaling, frame generation and Anti-Lag 2 together under **Performance**. Press **Insert** or open **F10 → Performance**. See the [settings guide](docs/settings-1.2.md) and [Windows downloads](https://github.com/zounio/ZonX/releases/tag/v1.2.1).

Both Windows packages include [OptiScaler](https://github.com/optiscaler/OptiScaler) by **cdozdil and the OptiScaler contributors**. Their work powers the FSR 3×, FSR 4× and DLSS + OptiScaler profiles. See the [component credits and licenses](tools/launcher/THIRD-PARTY.txt) and [OptiScaler source](https://github.com/optiscaler/OptiScaler/tree/a50c3d8b807792485facef07af26a3a4311b51a9).

## Community and support

[Join ZonX on Fluxer](https://fluxer.gg/hRSpzJ4s) to discuss settings in `#discussion` or get help in `#troubleshooting`. Report bugs in `#error-reports` and share `logs\play.log` in `#play-logs`. Remove personal information and tokens before uploading logs.

## What it can do

**Rendering**
- D3D12.X to host D3D12 translation, with an Xbox-to-host shader translator and a pipeline/shader cache.
- Shader and pipeline prewarm before each launch, so first-time compilation does not cause in-game stutter.
- AMD FSR 4.1.2 upscaling (3.1.6 fallback), with automatic reactive-mask generation.
- Frame generation with AMD FSR at 2×, OptiScaler with XeFG at up to 4×, and MVFG at up to 6× where available.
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

## Performance test: last play log

The reference performance test was recorded on 11 December 2026 with an earlier build.

| | |
|---|---|
| CPU / GPU | Ryzen 5 5600X (6C/12T) / Radeon RX 9070 (16 GB) |
| RAM | 32 GB |
| OS | Windows 11 (build 26300) |
| Output | 1920×1080, borderless |
| Upscaler | FSR 4, ultra quality |
| Frame generation | FSR 2x |
| Console profile | Xbox Series X |
| Session | about 100 minutes, 1,188 five-second frame-rate samples |

Results from the frame-rate lines in that log, counting only the 738 samples with 1,000 or more draws per frame (in the open world, not menus or loading):

| Metric | Value |
|---|---|
| Average | 34.3 fps |
| Median | 33.2 fps |
| 5th percentile | 22.1 fps |
| 1st percentile | 18.8 fps |
| Minimum / maximum | 16.1 / 60.0 fps (60 is the frame cap) |
| Average draws per frame | about 5,800 (up to about 10,900 in dense areas) |
| Worst frame time | 62.1 ms |
| Samples slower than 33 ms | 36% |
| Device removals | 0 |

Each sample covers one second. Read the log to see per-frame stalls, shader and pipeline counts, and the GPU and CPU timing lines.

To produce a comparable run, play the same session length at the same settings and compare your `logs\play.log` against the reference above.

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
| `docs/` | Guides and the reference play log |
| `locales/` | UI translations |
| `third-party/` | Bundled third-party code |

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
