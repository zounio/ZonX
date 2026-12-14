# ZonX 1.2.1 launcher

## Performance

Open **Performance** in the launcher to choose a graphics profile. Press **Insert** or **F10 → Performance** during play. Quit and reopen **Launch ZonX.exe** after changing the profile, multiplier or FSR upscaler version in game.

| Profile | Multiplier | How it works |
| --- | --- | --- |
| Custom | Depends on the method | Choose your upscaler and frame generation method separately. Select Off for the multiplier to disable generation. |
| FSR | 2× | AMD upscaling and AMD frame generation with a separate HUD. |
| FSR | 3× or 4× | FSR input with OptiScaler and XeFG. |
| DLSS + OptiScaler | 1× | Upscaling only. The DLSS input uses DLSS on compatible RTX cards and FSR on Radeon. |
| DLSS + OptiScaler | 2× to 4× | The same DLSS input with XeFG generating one to three extra frames. |

Each profile remembers its own settings. Saved DLSS multipliers of 5× and 6× open at 4×. Custom mode keeps 5× and 6× available for MVFG. Select **Custom** to return to the standard runtime if an OptiScaler profile fails.

**FSR upscaler version** controls image scaling with standard FSR. Auto prefers 3.1 on RDNA 1 and 2 when available. Choose 3.1 or 4.x to request a specific version. Check the version actually used in `logs/play.log`. **FSR generation version** on the launcher’s Performance page controls AMD frame generation separately. The OptiScaler profiles use their own upscaler configuration.

Display controls output size, render resolution and sharpening. Performance shows the latency and AMD generation controls that apply to the current profile. With XeFG on Radeon, Anti-Lag 2 paces the game frames. The launcher checks the bundled XeFG plugin before using it. Higher multipliers can increase latency and artifacts.

OptiScaler profiles use the isolated runtime in `bin/multiframe`. Standard FSR 2× and shader preparation use `bin/ZonX.exe`. The launcher generates an isolated OptiScaler configuration for each launch.

To check a fresh disposable extraction, run `tests/MultiFrame.ps1 -Package <path-to-ZonX>` in a separate PowerShell process. This writes a generated INI and checks the configuration without starting the game.

Open **Launch ZonX.exe** or use `bin\launch.ps1 -Setup`. The two console shortcuts open the same window with the corresponding console selected. Calling the script directly without `-Setup` still supports unattended launches.

Use **Ctrl+F** or the search field to find a setting across all launch pages. Select a result to go to its row. Click a row or press Enter to open its choices. Use the wheel or arrow keys to browse a list and Esc to cancel. Tab changes sections. **Ctrl+Enter** launches the game from the main settings screen.

Use **Reset this setting** or Backspace to restore just the selected row. The launcher saves changes immediately in `launcher.ini` beside the executable. **Reset launcher** clears launcher overrides on every page. This leaves options.ini, F10 settings and key bindings intact. Shortcut flags apply to that launch only. Direct PowerShell launches bypass launcher.ini.

**Display** offers 12 output sizes including 2560×1600. Automatic sharpening follows the saved F10 value. Selecting a specific value overrides it at launch. Render size estimates use the selected or saved output. Native displays 100%. For example, 2560×1440 with Quality renders at about 1712×960. Off uses the game's own upscaling.

**Advanced → Stream budget** controls the memory available to streamed textures and geometry. The original 6,236 MB preset now uses the active adapter's Windows memory budget on cards below 10 GiB. On larger cards it keeps the selected console's pool. This works for both console profiles and leaves your files intact. Choose Console to use the full console pool or Auto to enable hardware sizing including dynamic management on larger cards. Direct launches accept `stream_budget = auto`, `title`, `default` or a custom MB count in `options.ini`. The legacy number 6236 has the same behavior on direct launches.

**Performance** offers frame generation, provider, Reflex, texture detail, crowd and traffic density. **HUD & camera** covers HUD position and size, first-person and vehicle FOV, depth of field and dark edges. Hardware and installed libraries determine which features work. Explicit launcher choices can lock their F10 rows for that run. Choose Auto or Automatic to restore the usual game and script behavior.

All input methods allow keyboard and mouse navigation in F10. Your gameplay controls and prompt preference stay selected when you close the menu.

| Controls | Input | Prompts |
| --- | --- | --- |
| Automatic | Automatic | Automatic |
| Mouse & keyboard | Mouse and keyboard enabled | Keycaps |
| Xbox controller | Gamepad | Xbox |
| PlayStation controller | Gamepad | PlayStation |
| Gamepad (auto icons) | Gamepad | Automatic |

**Advanced → Direct GPU uploads** and **Graphics queue copies** start off. This uses queued uploads to reduce the risk of trees, buildings and shadows flickering. For a comparison with the previous 1.2.1 build, turn both on. If flicker returns, try one switch at a time. Backspace restores each switch to Off.

## Key bindings

A new installation seeds controller-bindings.ini from the embedded pc-defaults.ini on first use. **Restore defaults** previews the full preset in the editor. Save applies it to all five layouts. Discard keeps the previous file. Gold labels show physical keys. The gray descriptions assume the game's Default pad layout.

The preset translates [GTA V PC controls](https://thegta.wiki/wiki/controls-for-gta-v/) to the [GTA VI controller layout](https://www.gtabase.com/articles/gta-6/gta-6-controls-guide-ps5-xbox-button-layout) by action.

| Action | PC | GTA V Xbox / PS | GTA VI Xbox / PS |
|---|---|---|---|
| Run | Shift | A / Cross | LS click / L3 |
| Jump | Space | X / Square | A / Cross |
| Stealth or crouch | Ctrl | LS click / L3 | B / Circle |
| Cover | Q | RB / R1 | RB / R1 |
| Enter or exit | F | Y / Triangle | Y / Triangle |
| Handbrake | Space | RB / R1 | A / Cross |
| Headlights | H | D-pad right | B / Circle |
| Aircraft yaw | A and D | LB and RB / L1 and R1 | X and B / Square and Circle |

WASD on foot follows the classic controls.ini movement settings for native walk speed. The native rows assume that file uses its original WASD layout. Mouse movement stays on the native camera. W and S control the pedals or throttle. Numpad 4 and 6 roll, 8 and 5 pitch. The build keeps G for horn or landing gear and M for the map. Some functions have no exact equivalent across games. The launcher maps buttons and simultaneous chords, so context-sensitive actions still depend on the game.

Open **Edit key bindings**. Choose On foot, Vehicle, Boat, Aircraft or Passenger. The game selects the layout from the current seat. On foot is the fallback when the seat is unavailable. The Xbox and PlayStation views share assignments.

Click a controller button, trigger, stick center or direction. For a chord, enable **Combination** and select additional buttons. Pick a press behavior and click **Assign key or mouse**, then press a key or one of five mouse buttons. Underlined behaviors already have assignments. Tap and hold can use different keys for the same control. **Next saved** cycles the assignments for the active layout. Multiple controls activate simultaneously. Choose **While held** to follow the physical press, **Tap** for a single 90 ms press, or a timed hold of 0.5, 1, 2 or 3 seconds. A held key does not repeat a timed press. Esc cancels capture, and F5 through F10 stay reserved.

**Save bindings** persists overrides in the package root in `controller-bindings.ini`. The previous version is backed up as `controller-bindings.ini.bak`. **Remove** followed by **Save bindings** unbinds the selected input in that layout. Existing controls.ini mappings stay in place. Overrides affect gameplay through the mouse and keyboard input path, with mouse buttons active during capture. They do not change navigation in F10, on the world map or in title menus. Select **Mouse & keyboard** when playing with overrides while a physical gamepad is connected.

## Startup settings

**Advanced → Stream budget** offers the saved setting, the console budget and a GPU estimate. Series X uses 6236 MB and Series S uses 3977 MB as reference values. Auto passes `--stream-budget auto` so the game can use the live process budget and actual adapter. The preview uses the primary display's physical memory when Windows provides it. On systems with multiple adapters or limited free VRAM the result can differ.

**Shader prewarm** is on by default. Skipping it may cause stutter. A moving bar covers scanning. Once counts become available, the bar shows completed pipelines divided by the reported total. The launcher closes when the game process starts. PowerShell continues collecting output in `logs\play.log`.

**F10** opens the sidebar. Use Up and Down to move, Enter / Cross / A to enter and Esc / Circle / B to go back. Left and Right adjust the selected setting. F9 cycles the performance views. Gold bars mark frames taking over 1.5 times the recent median.

## F10 settings catalogue

Select a page, then click a section along the top or jump with **Q / E**, **Page Up / Page Down**, **LB / RB** or **L1 / R1**. Up and Down continue into the next section. Use Enter or the controller confirm button to browse long lists before applying a choice. Long lists show up to 14 choices at a time. While browsing, Q / E or the shoulder buttons change pages. Left and Right jump between columns. Choose a real vehicle model and confirm to spawn it. Back cancels without spawning.

Reset page asks first and affects the whole selected page.

| Group | Pages |
| --- | --- |
| Video | Display for output and screen effects, Graphics for presets, upscaling and world detail, Performance for frame generation, latency and memory |
| Game | Controls, HUD and stats, Cheats, System for console, language, menu preferences and configuration files |
| Advanced | Quality, Shadows, Textures, Water & fog. These options have unverified effects. |

**Cheats** contains Weather, Time & speed, Player, Wanted level, Vehicles and Spawn a vehicle. These actions last for the current session. The launcher enables them with `LARP_WORLD_MENU=1`. Availability depends on game build support. The saved weather fix, crowd density and traffic density are under **Graphics → World**.

**No shader rebuild is required when updating from 1.1.0.** Keep your cache. The normal startup check can still run.

## Build and test

Run from the launcher source directory on Windows.

```powershell
& "$env:SystemRoot\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /win32icon:zx.ico '/out:Launch ZonX.exe' /r:System.Windows.Forms.dll /r:System.Drawing.dll /resource:pc-defaults.ini /resource:xbox.png /resource:dualsense.png Launcher.cs ZonXForm.cs Bindings.cs
.\tests\Smoke.ps1
```

The test uses a temporary package and a simulated game. It exercises the mouse controls, checks saved overrides across restarts and reset, checks pipeline counts and verifies the launcher closes. It leaves the rendered screens in the temporary package.

Install the executable and both console shortcuts at the package root. Place `launch.ps1` and `zonx.ps1` in its `bin` folder. This launch script carries the local ZonX package defaults. Preserve any custom defaults when integrating into a different package.

## Controller images

The front views are embedded resources. Sources are [Microsoft Xbox Wireless Controller](https://cdn-dynmedia-1.microsoft.com/is/image/microsoftcorp/gldn-Xbox-Cntrl-Black-b00?fmt=png-alpha&wid=600) and [Sony DualSense](https://gmedia.playstation.com/is/image/SIEPDC/dualsense-controller-product-thumbnail-01-en-14sep21?fmt=png-alpha&wid=600). Redistribution rights for these product images have not been verified. Review before publishing.
