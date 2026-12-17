# ZonX 1.3.2 for Windows x64

By zounio · 17 December 2026

## Installation

Extract the ZIP to a fresh folder and open **Launch ZonX.exe**. Select your game folder. Keep your previous installation for rollback. To carry over progress, close both versions and copy your existing data folder to the new ZonX folder. Leave prewarm enabled. The first launch may take longer while shaders and pipelines rebuild.

## Rendering

- Five shadow shaders now share tile information across the appropriate lanes. The existing two-wave implementation for the sixth shader is retained.
- The ray-binning shader counts matching lanes together. A scene build and a geometry build in the same batch wait for one another when the build level changes.
- The runtime prepares depth pipelines in the background. The normal on-demand path remains available.
- With **Dark screen edges** off, the main composite keeps the original brightness for local exposure and removes the gradient only from the displayed colour. Other translated passes retain the original exposure guide. Restart after changing this setting. Vignette remains independent.
- For persistent blocky shadows from lamps or headlights on RX 9000 cards, try **F10 > Quality > Shadows > Ray-traced local shadows > Low**. This optional workaround leaves directional shadows alone.

## Scheduling and memory

- Intel hybrid processors use Windows scheduling automatically. LARP_CORES=fast restores the earlier placement. Explicit placement choices take priority.
- Up to 24 GiB of RAM, startup uses the runtime's memory-based compiler limits unless overridden. On systems with up to 16 GiB, the launcher also reduces speculative upload allocations. The heap worker can release extra empty heaps after sustained memory pressure, retaining a spare.
- If sound crackles in busy areas, test LARP_RECORD_SIDE=0 before starting the launcher. The normal priority boost remains available.

## Controls and diagnostics

- In the launcher's Controller editor, **Export** saves the current mappings as an INI. **Import** previews a saved layout. Choose **Save bindings** to apply it or discard to return to the previous mappings.
- F10's settings export also writes **ZonX-controls-export.ini** next to the full settings export. Import that file through F10 to share the keyboard and mouse profile without changing graphics. Use the launcher for controller mappings.
- Press **Ctrl+F12** during play to save a local ZIP of logs and settings under logs. Plain F12 still takes a screenshot. No report is sent. Check the contents before sharing.
- LARP_D3D12_DRED=1 enables device-removal diagnostics, including command list and queue names where available.
