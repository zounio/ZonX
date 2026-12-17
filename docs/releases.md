# ZonX 1.3.3 for Windows x64

By zounio · 17 December 2026

## Car paint reflections

Choose **Advanced Graphics > Image & HDR > Full-size car paint reflections** in the launcher or **F10 > Quality > Image & HDR** in game. Both edit the same setting. Choose **On**, set global illumination to **High** under Lighting and restart the game. **Default** and **Off** leave the original preset unchanged.

On game build 1.0.2.1 the option traces car paint at the full render resolution. Glass and water stay at half resolution on High. Other GI presets keep their own resolutions. Higher resolution can cost GPU time. The runtime checks the game build and preset before applying the change.

## Rendering

- AMD texture size queries get separate handles, with four character head shaders kept on the shared path. AMD branches and 32-lane operations on wider waves now have dedicated handling.
- An AMD workaround skips the car lamp prepass that can make lenses sparkle. Check headlamps and tail lamps both at noon and at night.
- The two temporal reflection passes have more shared memory for full-resolution reads. Depth pyramid passes use the existing culling pipeline wait policy.
- Loops containing whole-wave operations use a higher iteration limit to address streaks from distant burning trees and gaps in fire effects.

## Submission and texture loading

The launcher enables a worker for ordered queue submission, batches compatible uploads with graphics work and requests asynchronous residency for eligible committed textures. The worker drains before presentation. Uploads keep explicit resource transitions and separate checks. Drivers that reject the paging request use normal resident creation.

## Installation and comparison

Extract to a fresh folder, start Launch ZonX.exe and select your game folder. Keep 1.3.2 available for rollback. To transfer progress manually, close both versions and copy your data folder. Leave prewarm enabled. The translator changed, so the first start can take longer. Normal and Advanced keep separate caches.

For comparisons use the same save, route, graphics settings, frame-generation mode and warm cache. Compare base frame time and long frames. See SETTINGS.md for temporary opt-outs. No gameplay speedup is assumed.
