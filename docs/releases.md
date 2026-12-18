## What's new in ZonX 1.3.4

- **Radeon stability.** Updated how damage decals read textures during combat. The release includes the RX 6000 shader compilation and lighting fixes from the RDNA hotfixes. Leave **AMD RDNA generation** on **Auto** unless detection fails.
- **Shadows and camera transitions.** Fixed synchronization in checkerboard shadows. DLSS and FidelityFX now clear old image history after pauses longer than a second. Frame generation shows a real frame first after a camera reset and waits for pending GPU copies on the direct submission path.
- **Texture streaming and memory.** Texture quality can recover after a streaming peak. ZonX keeps recently reloaded texture detail longer, reuses small GPU allocations and releases unused memory when VRAM or Windows commit space runs low.
- **Graphics controls.** Save and load three local graphics profiles, enable supersampling or choose **2560 × 1600**. Supported NVIDIA setups also get DLSS presets K, L and M and a Reflex frame limiter.

## Gameplay performance

**37.5 FPS average** across 32 minutes and 23 seconds of gameplay on a Radeon RX 9070 and Ryzen 5 5600X at 1920 × 1080, with a 60 FPS target and frame generation off.

This single run covered 72,881 frames. The calculation excludes startup and low-activity menu or loading intervals. Results vary with the scene, hardware and settings.

## Install on Windows x64

Extract **ZonX-1.3.4-windows-x64.zip** to a new writable folder, open **Launch ZonX.exe** and select your game folder. Leave prewarm enabled while shaders rebuild. This package includes the previous RDNA hotfixes.

Keep your previous installation as a backup. To transfer progress, close both versions and copy your previous `data` folder into `ZonX-1.3.4`. Leave old caches and graphics add-ons behind.

[Settings guide](https://github.com/zounio/ZonX/blob/v1.3.4/docs/settings-1.3.md) · [Source code](https://github.com/zounio/ZonX/tree/v1.3.4) · [Credits](https://github.com/zounio/ZonX/blob/v1.3.4/THIRD-PARTY-NOTICES.txt) · GPL-3.0-or-later
