# ZonX 1.3.4 launcher

Open **Launch ZonX.exe**. The C# sources in this folder build the six-tab launcher shipped in the package. Graphics includes frame generation. Performance contains the F9 overlay editor. Advanced Graphics and F10 > Quality use the same 95 options in `data/7952987A/settings.ini`. Both keep `settings.before-advanced.ini` and `settings.ini.bak` next to the file.

Use the Advanced tab to select shader math at any time before starting the game. A clean install prompts on first launch if no mode is selected. Normal and Advanced have separate caches.

Use Ctrl+F to find a setting or Ctrl+M to list changes. Tab switches pages. Ctrl+Enter starts the game. Backspace resets the selected value. Preferences go to launcher.ini, bindings to controller-bindings.ini and the shader mode to options.ini. Direct PowerShell launches bypass launcher overrides.

AMD Anti-Lag 2, NVIDIA Reflex and motion blur start off. Upscaler sharpening starts at 0%. You can change each option on the Graphics tab. Backspace restores the default for the selected option.

## Key bindings

A new installation seeds controller-bindings.ini from the embedded pc-defaults.ini on first use. **Restore defaults** previews the full preset in the editor. Save applies it to all five layouts. Discard keeps the previous file. Aqua labels show physical keys. Descriptions assume the game's Default pad layout.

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

## Build and test

From the release root run `pwsh -File build/neon-launcher.ps1`. The build runs `build/quality-options.ps1` to generate the embedded quality catalogue from the Rust settings, English labels and F10 layout. It also embeds the controller images, five skyline banners, pc-defaults.ini and zx.ico. Run `powershell.exe -NoProfile -File build/test-neon-launcher.ps1` for render checks, save and reset tests and launch option validation in a scratch directory. The runtime builds with `pwsh -File build/runtime.ps1`. Use `pwsh -File build/test-neon.ps1` for settings, game input and overlay tests.

## Controller images

The front views are embedded resources. Sources are [Microsoft Xbox Wireless Controller](https://cdn-dynmedia-1.microsoft.com/is/image/microsoftcorp/gldn-Xbox-Cntrl-Black-b00?fmt=png-alpha&wid=600) and [Sony DualSense](https://gmedia.playstation.com/is/image/SIEPDC/dualsense-controller-product-thumbnail-01-en-14sep21?fmt=png-alpha&wid=600). Redistribution rights for these product images have not been verified. Review before publishing.
