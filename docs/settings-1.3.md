# ZonX 1.3.5 settings guide

## Launcher graphics controls

Open Graphics before starting the game.

- **Supersampling** renders more pixels and downsamples to your output resolution. Select a resolution first. At 1920 × 1080 the 1.78x, 2.25x and 4x settings request 2560 × 1440, 2880 × 1620 and 3840 × 2160 respectively. Settings that exceed 8192 on either axis are ignored. This can increase frame time and VRAM use.
- **DLSS model** selects preset K, L or M at launch. M is the default. Requires an active DLSS upscaler and a compatible NVIDIA driver and library.
- **Reflex frame limiter** requests the interval corresponding to Base FPS limit under Play. It enables Reflex. Choosing Off or Default for Reflex disables the limiter. Use a sustainable cap on supported NVIDIA hardware.
- **Graphics profiles** saves the Graphics tab and base FPS limit in one of three local slots under profiles. Select Save 1, 2 or 3, then use the matching Load action to restore it. A new save in the same slot replaces that profile and keeps the previous file as a backup. Advanced Graphics, controls, shader math and saves stay separate.
- **2560 × 1600** is available on both Play and Graphics.

To isolate a memory issue, set LARP_CARD_POOL=0 or LARP_EVICT_BUDGET=0 in the launch environment before starting the launcher. Each disables one memory feature for that process. Leave both unset for normal testing.

Automatic Radeon pipeline compilation uses up to eight workers. The RX 6000 compatibility path uses one. Explicit worker overrides can change the balance between startup speed and stability.

## Launcher

AMD Anti-Lag 2, NVIDIA Reflex and motion blur start off. Upscaler sharpening starts at 0%. You can change each option on the Graphics tab. Backspace restores the default for the selected option.

| Tab | What you can change |
| --- | --- |
| Play | Resolution, base FPS limit, input method, shader prewarm and intro. |
| Graphics | Window mode, resolution, sync interval, HDR10, gamma, exposure, motion blur, upscaling, sharpening, frame generation, console profile, AMD Anti-Lag 2 and NVIDIA Reflex. |
| Controller | Keyboard and mouse assignments for each gameplay layout, plus input and feedback options. |
| Performance | The initial F9 view, screen position, size, opacity, frame graph and visible metrics. |
| Advanced | Shader math, crowd and traffic density, prewarm and availability of the F10 Cheats tab. |
| Advanced Graphics | 95 quality options shared with F10 > Quality. Changes save automatically. |

Press **Ctrl+F** to find a setting, **Tab** to change pages and **Ctrl+Enter** to launch. Use the arrow keys to navigate, **Enter** to choose and **Backspace** to restore the default value. **Ctrl+M** lists changed settings. Use **Page Up / Page Down** to switch groups in Performance and Advanced Graphics.

### Graphics and shader math

The console profile sets the streaming budget. GPU generation is detected automatically. Resolution on Play and Graphics is the same setting. A fixed launcher selection takes precedence over a saved game setting.

Choose **Normal** or **Advanced** before the first prewarm or respond to the first-launch prompt. **Advanced** math can improve AMD RDNA performance but may cause artifacts. Switch back to **Normal** if lighting or reflections look wrong. The launcher stores this choice in `options.ini`. Each mode has a separate cache. Keep prewarm enabled when switching modes. The top bar shows the pipeline count and percentage once the total is known.

### Frame generation

On Radeon, select the method before launch. Automatic and FSR can use AMD's presenter for FSR 2×. Restart after switching away from AMD's presenter to another generator, or to restore AMD presentation after starting with a different method. The log may show an AMD swap chain even when generation is off.

Open **Graphics** in either menu. Set the multiplier to Off or 2x through 6x. Choose DLSS, FSR, XeSS, MVFG or Ditto. At 2x the game displays one additional frame per rendered frame. FSR and DittoSR support 2x. MVFG supports up to 6x. XeSS needs a restart. Available methods depend on the GPU and installed libraries.

Automatic in the launcher uses the saved F10 choice. When you change a fixed launcher choice in F10, ZonX updates it for the next launch. **If you use OptiScaler frame generation, keep ZonX generation off.** OptiScaler has a separate switch.

### Advanced Graphics and F10 Quality

For sharper car paint, set Global illumination quality to High in Lighting. In Image & HDR, turn on Full-size car paint reflections. Restart the game. Both interfaces store this as `full_size_reflections` in the `[picture]` section of `data/7952987A/settings.ini`. Default is off. This option only changes the High preset on game build 1.0.2.1.

**Use at your own risk.** The 81 experimental settings can cause crashes, missing effects or poor performance. Some have no confirmed visible effect. Raising tree quality or choosing Ultra imposters can temporarily hide trees. Change one setting at a time. F10 indicates when a change needs a restart.

Both menus save to `data/7952987A/settings.ini`. On first use the launcher starts with the packaged recommendations if no settings file exists. Select a group or press **Ctrl+F** to find a setting. See [Quality options by group](#quality-options-by-group) for the full list and all available values.

| Action | Launcher > Advanced Graphics | F10 > Quality |
| --- | --- | --- |
| Reset one setting | Choose Default or press Backspace | Press Space or controller X |
| Reset all 95 settings | Select Reset to defaults and confirm | Press F or controller Y and confirm |

Reset returns the options to their game or runtime defaults. To recover the previous configuration, close the game and launcher and copy `settings.ini.bak` over `settings.ini` in the same folder. For the configuration before your first Advanced Graphics or Quality change, use `settings.before-advanced.ini`. Each new quality edit replaces the previous-change backup. The original backup stays intact.

### Controller

Choose a layout and select a controller button or stick direction. Pick a press behavior and assign a key or mouse button. Use **Combination** to bind several buttons to one input. Save or discard changes before leaving. The Xbox and PlayStation buttons change the diagram. Select **Input & feedback** to set button icons, mouse sensitivity, inversion, adaptive triggers, trigger intensity, light bar, Controller Haptics and gain. Choose **Use F10** under Button icons if you want to manage icons from the game.

### Automatic button prompts

Use **Play > Input method > Automatic** with **Controller > Input & feedback > Button icons > Match input** or **Auto**. A keyboard key, mouse click, scroll or deliberate movement selects keyboard hints. A controller button, trigger or stick selects the corresponding controller icons. Existing supported prompts update while they are visible. Animated prompts can retain the original artwork.

### F9 performance overlay

Press **F9** to cycle views. Open **Performance** in the launcher for all 42 controls. Changes save in `launcher.ini` and apply on the next launch. **Detailed** and **Compact** preview sample data. Set the starting view in Layout. **Reset to defaults** on this tab resets only the overlay.

| Section | Controls |
| --- | --- |
| Layout | Starting view, corner, scale from 50% to 150%, opacity from 0% to 100%, ten background colors, compact frame time and low, compact sparkline. |
| Graph | Line, bars or hidden, history from 90 to 360 frames, target line off or 30 to 240 FPS, slow-frame highlights, threshold from 6.9 to 100 ms and trace color. |
| Style | Slow-frame color, target color, line thickness, fill under the line, grid and peak marker. Colors include aqua, pink, white, lime, amber, blue, violet and red. |
| Metrics | Estimated output FPS, lows and one-minute peak, GPU load, VRAM, pipeline counts and compilation, median and peak, hitches and session time. |
| System | Process CPU, likely performance limit, private commit, system commit, commit headroom, shared GPU memory, GPU load and copies, VRAM with the target budget. |
| Rendering | Upscaler, mode, render and output sizes, ZonX frame generation, ray tracing, denoiser and Anti-Lag 2. |

The compact sparkline shows the last 90 frames. History, target, grid, fill and peak marker apply to Detailed. Hitches count samples above the highlight threshold while highlighting is enabled. Some readings depend on the hardware or active rendering features. A dash means no reading is available.

## F10 in game

Select **Controller**, **Mouse**, **Camera**, **HUD**, **Graphics**, **Quality** or **Cheats**. Press **Ctrl+F** to search and **F10** to resume. Use **Q / E** or controller shoulders to switch pages. Inside Quality and Cheats they cycle categories. Press **Esc** or right-click to go back one level. **Enter** opens choices and Left or Right changes a value. Reset page asks for confirmation.

Launcher overrides appear dimmed. Choose Automatic for a supported setting in the launcher to let F10 manage it. The HUD tab also controls menu text size and transparency.

## Cheats

These 23 actions use the running game and require a supported build. No cheat selection is saved. The standard launcher enables this page.

### Weather

| Setting | What you may notice |
| --- | --- |
| Weather | Changes the forecast over about five seconds. Choose a preset to set the conditions or go back to Dynamic to let the game choose its weather again. |
| Freeze weather | Holds the current weather, useful for keeping a scene sunny or rainy. Turn it off to allow forecast changes again. The clock can still advance. |

### Time & speed

| Setting | What you may notice |
| --- | --- |
| Time of day | Jumps to a time of day to change the sunlight and sky. Choose a fixed time or move an hour forward or back. Select an hour shift again to repeat it. |
| Stop the clock | Keeps the sun and clock at the current time while you continue playing. Turn it off to resume the day and night cycle. |
| Game speed | Slows the whole game, including movement. Half speed stretches one second of action over two seconds. Quarter speed stretches it over four. Default restores normal speed. |

### Player

| Setting | What you may notice |
| --- | --- |
| Restore health or ammo | Restores health and armour or refills ammunition for the current weapon. Choose the same action again when you need another refill. |
| Invincible | Prevents your character from taking damage. Death or a character switch can end the effect. Select it again to reapply it. |
| Infinite stamina | Lets your character keep running, swimming or cycling without tiring. Turn it off to restore normal stamina limits. |
| Never fall over | Helps your character stay upright after a hit or collision. You can still take damage unless invincibility is enabled separately. |
| Infinite ammo | Lets your character keep firing without reloading. Turn it off to return to the game's normal ammunition rules. |

### Wanted level

| Setting | What you may notice |
| --- | --- |
| Wanted level | Sets the current police pursuit level. Choose 0 to clear it or a higher level for a stronger response. New actions can raise it again. |
| Never wanted | Prevents new wanted levels so police leave you alone. Turn it off to bring back the usual police response. |

### Vehicles

| Setting | What you may notice |
| --- | --- |
| Vehicle actions | Applies one action to the last vehicle you used. Repair or clean it, flip it upright, refill fuel or nitro, or give it a forward push. Select again to repeat. |
| Invincible vehicle | Protects the last vehicle you used from damage. Use Repair separately if the vehicle is already damaged. |
| Bulletproof tyres | Keeps the tyres of your last vehicle from bursting. Other parts of the vehicle can still take damage. |
| Seatbelt | Keeps your character inside a car or on a motorcycle during a collision. It does not prevent damage to the vehicle. |

### Spawn a vehicle

| Setting | What you may notice |
| --- | --- |
| Spawn: car | Choose a car model to place in front of you. It replaces the last vehicle you spawned. Models missing from this game build will not appear. |
| Spawn: motorcycle or bicycle | Choose a motorcycle or bicycle model to place in front of you. It replaces the last vehicle you spawned. Models missing from this game build will not appear. |
| Spawn: boat | Choose a boat model to place in front of you. It replaces the last vehicle you spawned. Models missing from this game build will not appear. |
| Spawn: aircraft | Choose an aircraft model to place in front of you. It replaces the last vehicle you spawned. Models missing from this game build will not appear. |
| Spawn: truck, van or utility | Choose a utility vehicle model to place in front of you. It replaces the last vehicle you spawned. Models missing from this game build will not appear. |
| Spawn: emergency or military | Choose an emergency or military vehicle model to place in front of you. It replaces the last vehicle you spawned. Models missing from this game build will not appear. |
| Spawn: other | Choose a special vehicle model to place in front of you. It replaces the last vehicle you spawned. Models missing from this game build will not appear. |

## Quality options by group

Every option includes **Default**. The first two groups contain 13 picture settings. The remaining 81 options are experimental. A listed value can be saved even if the game ignores it.

### Distant textures

| Setting | Available overrides |
| --- | --- |
| Texture distance, lone HD | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 |
| Texture distance, distant | 0.5, 1, 1.5, 2, 3, 4, 8 |
| Texture distance, far 1 | 1, 2, 3, 4, 6, 8, 16 |
| Texture distance, far 2 | 2, 4, 6, 8, 12, 16, 32 |
| Texture distance, far 3 | 4, 8, 12, 16, 24, 32, 64 |
| Texture distance, far 4 | 8, 16, 24, 32, 48, 64, 128 |

### Engine

| Setting | Available overrides |
| --- | --- |
| Asynchronous compute | off, on |
| Transfer queues | off, on |
| Variable-rate shading | off, on |
| Map multisampling | off, on |
| Desired frame rate | 30, 40, 60 |
| Graphics quality preset | 0, 1, 2, 3 |
| Texture quality | low, medium, high, ultra |
| Sharpening strength (adv.) | 0, 0.25, 0.5, 0.75, 1, 1.25, 1.5, 2 |

### Geometry

| Setting | Available overrides |
| --- | --- |
| Object detail distance | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 |
| Small object cull size | 0, 0.5, 1, 2, 4 |
| Grass detail distance | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 |
| High-detail vehicles | 0, 1, 2, 3, 4, 6, 8 |
| Vehicle detail bias | -1, -0.5, 0, 0.5, 1 |
| Imposter quality | low, medium, high, ultra |
| Tree quality | low, medium, high, ultra |
| Tree tessellation | off, on |
| Tessellation | low, medium, high, ultra |

### Image & HDR

| Setting | Available overrides |
| --- | --- |
| Full-size car paint reflections | off (default), on at High GI after restart |
| Texture detail | full, 1 level down, 2 levels down |
| Game render scale | 1/1, 1/2, 2/3, 3/4, 4/5, 5/6, 7/8, 9/10, 11/12, 14/15, 29/30 |
| Temporal anti-aliasing | 0, 1, 2 |
| HDR paper white (nits) | 80, 100, 120, 150, 203, 250, 300, 400, 500 |
| HDR peak brightness (nits) | 400, 600, 800, 1000, 1500, 2000, 4000 |
| NVAPI CPU-Visible VRAM (CVV) | off, on |

### Lighting

| Setting | Available overrides |
| --- | --- |
| Global illumination quality | low, medium, high, ultra |
| Lighting quality | low, medium, high, ultra |
| Reflection quality | low, medium, high, ultra |
| Mirror quality | low, medium, high, ultra |
| Screen-space samples | 1, 2, 4, 8 |
| Subsurface scattering | low, medium, high, ultra |
| Light through thin surfaces | low, medium, high, ultra |
| Parallax occlusion quality | low, medium, high, ultra |
| Time-of-day quality | low, medium, high, ultra |
| Lens flare resolution shift | 0, 1, 2, 3, 4 |

### Ray tracing

| Setting | Available overrides |
| --- | --- |
| Ray-tracing structure quality | low, medium, high, ultra |
| Ray-traced sun shadows | low, medium, high, ultra |
| Ray-traced local shadows | low, medium, high, ultra |
| Ray-traced distant lights | off, on |
| Ray-traced moving shadows | off, on |

### Screen effects

| Setting | Available overrides |
| --- | --- |
| Vignette | off, on |
| Film grain | off, on |
| Lens flares | off, on |
| Depth of field | off, on |
| Dark screen edges | off, on |
| Motion blur limit | 4, 8, 12, 16, 24, 32 |
| Motion blur scale | 0.25, 0.5, 0.75, 1, 1.5, 2 |

### Shadows

| Setting | Available overrides |
| --- | --- |
| Sun shadow quality | low, medium, high, ultra |
| Local shadow quality | low, medium, high, ultra |
| Soft shadows | low, medium, high, ultra |
| Grass shadows | low, medium, high, ultra |
| See-through shadow quality | low, medium, high, ultra |
| Tinted see-through shadows | off, on |
| Long shadows | off, on |
| Particle shadows | off, on |
| Sun screen-space shadows | 0, 1, 2, 3 |
| Height-map shadow quality | 0, 1, 2, 3 |

### Simulation

| Setting | Available overrides |
| --- | --- |
| Damage models | off, on |
| Hair simulation quality | low, medium, high, ultra |
| Hair memory budget | low, medium, high, ultra |
| Fur display quality | low, medium, high, ultra |
| Particle quality | low, medium, high, ultra |
| Decal quality | low, medium, high, ultra |
| Deep surface quality | low, medium, high, ultra |

### Texture distances

| Setting | Available overrides |
| --- | --- |
| Texture distance, all | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 |
| Texture distance, high mat. | 0.0625, 0.125, 0.1875, 0.25, 0.375, 0.5, 1 |
| Texture distance, medium mat. | 0.125, 0.25, 0.375, 0.5, 0.75, 1, 2 |
| Texture distance, low mat. | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 |
| Texture distance, buildings | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 |
| Texture distance, objects | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 |
| Texture distance, HD models | 0.25, 0.5, 0.75, 1, 1.5, 2, 4 |

### Texture streaming

| Setting | Available overrides |
| --- | --- |
| Texture streaming quality | low, medium, high, ultra |
| Texture upgrades a frame | 1, 2, 5, 10, 20, 40 |
| Texture level bias | -2, -1, -0.5, 0, 0.5, 1 |
| Decoration texture shift | 0, 1, 2, 3 |
| People texture limit | low, medium, high, ultra |
| People props texture limit | low, medium, high, ultra |
| Vehicle texture limit | low, medium, high, ultra |
| Weapon texture limit | low, medium, high, ultra |

### Volumetrics

| Setting | Available overrides |
| --- | --- |
| Volumetrics quality | low, medium, high, ultra |
| Volumetric lighting quality | low, medium, high, ultra |
| Volumetric full resolution | off, on |

### Water

| Setting | Available overrides |
| --- | --- |
| Water quality | low, medium, high, ultra |
| Water lighting quality | low, medium, high, ultra |
| Water reflection width | 256, 512, 1024, 2048 |
| Water reflection height | 128, 256, 512, 1024 |
| Water screen-space reflection | off, on |
| Water simulation quality | low, medium, high, ultra |
| Water wave simulation | low, medium, high, ultra |
| Water tessellation | low, medium, high, ultra |


## Controls and troubleshooting

The Controller editor can export its current layouts and preview an imported INI before saving. To share the F10 keyboard and mouse options separately, export settings and choose ZonX-controls-export.ini on import. Ctrl+F12 writes a local report with logs and configuration files. Review it before sharing.

For startup overrides, set the environment variable before launching ZonX. Restart after changing these values.

| Variable | Effect |
| --- | --- |
| LARP_CORES=fast | Use the previous core-placement policy on a hybrid Intel CPU. The automatic choice is free. |
| LARP_PRELOAD_THREADS=max | Request the maximum worker count. Low-memory systems benefit from leaving this unset. |
| LARP_RAM_TRIM=0 | Disable pressure-based trimming by the background heap worker. |
| LARP_RECORD_SIDE=0 | Disable the recording-thread priority boost to check audio crackling. |
| LARP_PLANE_WARM=0 | Create depth pipelines on first use. |
| LARP_D3D12_DRED=1 | Collect GPU failure details for troubleshooting. |

## Temporary comparisons

Set one variable to 0 in a PowerShell session and run the launcher from that session. Closing the session restores normal defaults. For example, to test the original synchronous submission path, run these two commands from the ZonX folder.

```powershell
$env:LARP_SUBMIT_AHEAD = '0'
& '.\Launch ZonX.exe'
```

| Variable | Effect of 0 |
| --- | --- |
| LARP_SUBMIT_AHEAD | Prepare queue submissions on the calling thread |
| LARP_FOLD_SENDS | Submit preparatory uploads separately |
| LARP_ASYNC_RESIDENT | Create read-only textures resident |
| LARP_AMD_SKIP_LENS_PREPASS | Draw the original AMD lamp prepass |
| LARP_AMD_PLAIN_BRANCHES | Keep the original shader branch form |
| LARP_GI_REFLECT_FIX | Restore the previous temporal reflection shader rules |
| LARP_CULL_FIRST | Disable waits specific to the culling chain |

Leave LARP_GI_REFLECT_FIX enabled when using full-size reflections. Changing shader translation options may trigger a rebuild.
