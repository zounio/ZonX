# ZonX 1.2.1 settings guide

## Graphics profiles

Press **F9** to cycle between the compact HUD, the detailed view and Off. **FG** shows total FPS including generated frames. A tilde marks an estimate from the base rate and the selected multiplier. For example, `28 FPS  FG ~112` means 28 rendered frames per second with 4× selected. The actual output can be lower when generation pauses or skips frames.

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

Mouse and keyboard work in F10 with every gameplay input setting. Click a page or setting, scroll with the wheel, and right-click to go back one level. Press **Ctrl+F** to search. Press **F10** again to return to the game with your selected controls.

Open **F10** and select a page. Use **Q / E**, **Page Up / Page Down**, controller shoulders or the section names across the top to jump. Use **Enter** to browse choices before confirming. Left and Right can apply changes immediately.

**Reset page** resets all sections on the current page after confirmation. Cheats last for this session. Saved settings marked for relaunch need a restart.

### Custom profile

| Setting | What you may notice |
| --- | --- |
| Upscaler | Chooses how a smaller rendered image is rebuilt at output resolution. Try DLSS, FSR or DittoSR for different balances of clarity and speed. Off uses the game's own scaling. |
| Frame generation | Adds frames between rendered ones. At 2x, one extra frame can make motion smoother without doubling input updates. Higher modes may show artifacts. FSR and DittoSR add one frame. |
| Frame generator | Chooses the method for adding frames. Compare smoothness and artifacts around moving objects. MVFG supports up to 6x. XeSS needs a restart. DittoSR needs frame_gen enabled. |
| Frame generation pacing | Chooses how DLSS frames reach the display. Compare ZonX and Streamline if motion looks uneven despite high FPS. Streamline requires its libraries and a restart. |
| MFG Unlocker | Enables additional DLSS frame generation modes on compatible hardware. Higher multipliers may improve motion but can add artifacts. Support depends on the GPU and installed libraries. |

## Find a page

[Graphics profiles](#graphics-profiles) · [Display](#display) · [Graphics](#graphics) · [Performance](#performance) · [Controls](#controls) · [HUD and stats](#hud-and-stats) · [Cheats](#cheats) · [System](#system) · [Quality](#quality) · [Shadows](#shadows) · [Textures](#textures) · [Water & fog](#water--fog)

## Display

### Output

| Setting | What you may notice |
| --- | --- |
| Window mode | Use a window to keep other apps visible, or borderless to fill the desktop. Alt+Enter switches while playing. |
| Resolution | Sets the size of the finished image. Higher resolutions can sharpen distant detail but require more GPU work and memory. Render scale controls how much is drawn internally. |
| Frame-rate cap | Sets the target for frames the game renders before frame generation. A lower cap can steady uneven frame times. A higher cap can improve response if the CPU and GPU keep up. |
| Sync interval | Sets how many display refreshes each frame lasts when the game has no frame cap. On a 60 Hz screen, 1 targets 60 FPS and 2 targets 30 FPS. A set frame cap takes priority. |
| Stretch to the window | Fills the window by stretching the picture. Turn this off to keep circles round and accept black bars when the display and game have different proportions. |

### Picture

| Setting | What you may notice |
| --- | --- |
| Gamma | Adjusts midtones, especially detail in shadows. Start at 15 and compare a dark room with a daylight scene. Aim for visible shadow detail without turning black areas grey. |
| Exposure (EV) | Brightens or darkens the finished image. Positive values lift dark areas but may wash out highlights. Negative values protect bright detail but can hide shadows. |

### HDR

| Setting | What you may notice |
| --- | --- |
| HDR10 output | Sends HDR10 to a compatible display when Windows HDR is enabled. Bright lights can stand out more against dark areas. Turn it off for standard range output. |
| HDR paper white (nits) | Sets how bright menus and HUD elements appear in HDR. Raise it if text looks dim, or lower it if the interface is glaring against the scene. |
| HDR peak brightness (nits) | Sets the brightness target for the brightest HDR highlights. Match the display's peak brightness. Too high can lose bright detail and too low can make sunlight look dull. |

### Screen effects

| Setting | What you may notice |
| --- | --- |
| Vignette | Darkens the corners of the picture, including during fast movement. Turn it off for more even brightness across the screen. Requires game build 1.0.2.1. |
| Film grain | Adds a fine noise pattern over the image. Turning it off may make skies and dark walls look cleaner. Experimental on game build 1.0.2.1. |
| Lens flares | Adds glare and light streaks when the camera faces bright lights. Turning it off may make driving into sunlight clearer. Experimental on game build 1.0.2.1. |
| Depth of field | Blurs objects outside the camera's focus. Turn it off to keep more of the foreground and background sharp. This experimental change needs a restart. |
| Dark screen edges | Darkens the outer borders of the picture. Off may reveal more detail at the edges. This experimental change is partial. Turn it back on if square blocks appear. |

### Motion blur

| Setting | What you may notice |
| --- | --- |
| Motion blur | Adds streaks during movement. On can make camera pans look smoother. Off keeps signs and scenery easier to read when turning quickly. |
| Motion blur limit | Caps the length of the longest streaks during fast turns. Lower it to keep rapid movement clearer while leaving gentle blur in place. The game normally uses 16. |
| Motion blur scale | Adjusts blur strength during motion. At 1 the usual length applies. At 0.5 streaks are half as long. At 2 they can double until they reach the blur limit. |

## Graphics

### Detail

| Setting | What you may notice |
| --- | --- |
| Performance preset | Switches to ultra-performance upscaling and drops texture detail by two levels. This can ease GPU load at the cost of a softer image. Restore brings back your previous values. |
| Texture detail | Requests coarser textures at all distances. Each level down uses about a quarter of the previous texture data. Lower detail may reduce memory pressure but softens signs and surfaces. |
| Temporal anti-aliasing | Combines recent frames to smooth jagged edges and reduce shimmering. Off may look crisper in motion but can make fences and thin lines flicker. Zero disables it. |

### Upscaler

| Setting | What you may notice |
| --- | --- |
| Render scale (title's) | Sets the game's internal resolution. At 1/2, each side is halved, so only a quarter as many pixels are drawn. A lower fraction can be faster but softer. External upscalers use their own mode. |
| Upscaler mode | Sets how much detail the upscaler starts with. Native draws the full image. Quality draws about two thirds of each side and Performance about half. Lower modes can look softer in motion. |
| Upscaler sharpening | Emphasizes edges after upscaling. Raise it for clearer detail or lower it if outlines glow or shimmer. Works with FSR and DLSS. DittoSR uses its own settings. |

### World

| Setting | What you may notice |
| --- | --- |
| Crowd density | Scales new pedestrians and street activity. At 100% the game uses its usual density. Lower values can ease CPU load in busy areas. Higher values can make sidewalks busier. |
| Traffic density | Scales moving and parked vehicle spawns. Below 100% can ease CPU load and thin traffic. Above 100% may fill more roads and parking spaces. Existing cars can take time to clear. |
| Weather fix | Tries to release weather locks left by scripts so the forecast can change naturally. Changes may take time. Use Cheats to pick a specific forecast. Experimental on game build 1.0.2.1. |

## Performance

Use the [graphics profiles](#graphics-profiles) at the top of this page for upscaling, frame generation and latency.

### Latency

| Setting | What you may notice |
| --- | --- |
| NVIDIA Reflex | Reduces how long input waits in the render queue on NVIDIA GPUs. Boost keeps GPU clocks high, which can improve response at the cost of extra power and heat. |
| AMD Anti-Lag 2 | Times game updates closer to rendering on supported AMD GPUs. This can make controls feel more immediate when the GPU is busy. With XeFG, the driver paces the base frames. |

### Memory budgets

| Setting | What you may notice |
| --- | --- |
| Streaming budget | Reserves a working budget for streamed textures and geometry. More room may reduce visible detail changes while driving. Too much can crowd out other GPU data and cause stutter. |
| VRAM limit | Limits how much video memory ZonX plans to use when the chosen limit is below the system budget. Lower limits leave more room for other apps but can increase texture reloading. |
| NVIDIA shader heap | Sets the NVIDIA driver's memory allowance for compiled shaders. More room can help if shader allocation fails, but uses more memory. It does not set the game's texture budget. |
| NVAPI CPU-Visible VRAM (CVV) | Lets the CPU write directly to NVIDIA video memory when standard GPU uploads are unavailable. May reduce copying on compatible systems. Requires expanded BAR access and a restart. |

## Controls

### Mouse

| Setting | What you may notice |
| --- | --- |
| Mouse sensitivity | Controls how far the camera turns for the same mouse movement. At 2 it turns twice as far as at 1. Lower values give finer control when making small adjustments. |
| Invert mouse Y axis | Reverses vertical mouse look. Turn it on to look down when you push the mouse forward. Horizontal movement stays the same. |
| Invert mouse wheel | Reverses which way the mouse wheel scrolls through choices. Use it if wheel movement feels backwards. |

### Camera

| Setting | What you may notice |
| --- | --- |
| First-person view | Switches to an eye-level view on foot and in vehicles. Turn it off to see your character from behind. F7 also toggles this on game build 1.0.2.1. |
| First-person FOV | Widens or narrows the first-person view on foot. Higher angles show more at the sides but make objects ahead appear smaller. The zoom ratio is preserved. |
| First-person vehicle FOV | Sets how much of the cabin and road you see in first person. Wider angles show more side traffic but shrink distant objects. Default follows the on-foot first-person angle. |
| FOV: third person, on foot | Sets the width of the camera view behind your character. Higher angles reveal more surroundings. Lower angles bring the centre of the scene closer. |
| FOV: third person, vehicle | Sets the width of the chase camera. A wider view can help you see adjacent lanes. A narrower view makes the road ahead appear larger. |
| Auto-center the camera when driving | Returns the camera behind the vehicle after you look around. Auto briefly holds the mouse view before centring. Off lets you keep the angle you chose. |

### Vehicles

| Setting | What you may notice |
| --- | --- |
| Keyboard driving | Uses W and S for throttle and braking in cars, on bikes and in boats. Enable it for keyboard driving and restart the game to apply the change. |

### Controller

| Setting | What you may notice |
| --- | --- |
| Input mode | Selects which devices can control the game. Auto accepts both. Choose a single input type if a connected controller interferes with keyboard or mouse input. |
| Button icons | Changes the symbols shown in button hints. Choose keyboard, Xbox or PlayStation to match the controls you use. This leaves your bindings unchanged. |
| DualSense adaptive triggers | Sends resistance and trigger rumble to a DualSense. Turn it off if the triggers feel distracting or you prefer an even pull. |
| DualSense trigger intensity | Sets how strongly the DualSense triggers push back. Reduce it for a lighter pull or raise it for more pronounced feedback. |
| DualSense light bar | Lets the DualSense light bar follow in-game effects. Choose a fixed colour for steady lighting or Off to darken the controller. |
| DualSense USB haptics | Sends game vibration effects to a DualSense over USB. Use this for more detailed feedback through the grips. The controller speaker stays silent. |
| DualSense haptics gain | Adjusts the strength of USB DualSense vibration. Raise it for stronger feedback or lower it if subtle effects feel harsh. The default boost is 8 dB. |

## HUD and stats

### On-screen indicators

| Setting | What you may notice |
| --- | --- |
| HUD placement | Moves the radar on native ultrawide displays. Centred keeps it closer to your main view. Screen edges moves it farther out to free the middle. Experimental. |
| HUD scale | Resizes the radar around its bottom-left corner. Above 100% makes it easier to read. Below 100% leaves more of the scene visible. Experimental. |
| Start-up advice | Checks for issues such as shader memory limits and slow memory at startup. Turn it on to include advice in the log. It does not tune the game automatically. |

### Performance panels

| Setting | What you may notice |
| --- | --- |
| Panel shown | Chooses how much performance information you see right now. Use Small for a compact readout or Medium for more detail. F9 cycles the views. |
| Performance panel at start (F9) | Chooses the performance panel shown when the game starts. Pick Off for a clear screen on launch. F9 can still bring the panel back during play. |
| Panel corner | Moves the performance panel to a different corner. Choose one that leaves your radar, subtitles and other game information visible. |
| Panels size | Resizes the performance panel and its text together. Raise it for easier reading at a distance or lower it to cover less of the game. |
| Panel background | Controls how much scenery shows through the panel background. Higher percentages improve contrast over bright scenes. Lower percentages reveal more of the game. |
| Panel colour | Changes the backdrop behind performance figures. Pick a colour that keeps the numbers readable against the scenery. |
| Frame time and 1% low | Adds frame time and the 1% low to the small panel. Large frame-time spikes or low 1% lows can reveal stutter even when average FPS looks good. |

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

## System

### Menu

| Setting | What you may notice |
| --- | --- |
| Console | Chooses the console profile the game sees after restart. Series S can reduce resource demands while Series X can favour higher detail. A command-line selection takes priority. |
| Language | Changes the language of ZonX menus, performance panels and startup advice immediately. The game's dialogue and subtitle settings are separate. |
| Menu style | Switches between the grouped ZonX sidebar and the compact Classic list. Both use the same saved settings. |
| Interface text size | Enlarges or shrinks F10 labels and button prompts. Larger text is easier to read at a distance but leaves less room for long option names. |
| Menu background transparency | Sets how much of the game shows through the menu. Raise it to compare changes against the scene or lower it for stronger contrast behind text. |

### Configuration

| Setting | What you may notice |
| --- | --- |
| Export settings | Saves shareable settings to `larp-settings-export.ini` beside settings.ini and opens the folder. Machine-specific paths and temporary cheats stay out of the file. |
| Import settings | Applies compatible settings from a file you select. Check the resulting values before restarting. Unknown keys and invalid values are skipped. |
| Restart game | Closes and relaunches the game so pending settings can take effect. Save your progress first. Unsaved changes in the game will be lost. |
| Factory reset (all) | Restores the original settings, menu preferences and controls.ini. Back up custom settings first. Saved games and the shader cache are left in place. |

## Quality

**Experimental.** These effects are unverified. Change one value at a time and compare the same scene. A stored value may have no effect.

### Geometry

| Setting | What you may notice |
| --- | --- |
| Object detail distance | Sets how far detailed objects may stay visible. A higher multiplier can delay the switch to simpler models, reducing visible changes while driving at the cost of more rendering work. |
| Small object cull size | Controls when small objects disappear from view. Raising the threshold may skip more distant props and reduce rendering work. Lower it if small details vanish too early. |
| Grass detail distance | A higher multiplier may keep grass detailed farther from the camera. Lower it to ease the load in fields if you can tolerate a more visible boundary between grass and bare ground. |
| High-detail vehicles | Limits how many vehicles may use detailed models at once. Raising it could keep more cars sharp in traffic. Lowering it may save memory in crowded areas. |
| Vehicle detail bias | Shifts when cars switch between detailed and simpler models. Try small changes around zero and watch grilles or wheels as cars approach. The direction is unconfirmed on this build. |
| Imposter quality | Distant objects can use flat images in place of full models. Higher quality may improve their silhouettes and make the transition less obvious as you approach. |
| Tree quality | Higher settings may preserve more branches and fuller canopies. Lower settings can reduce the cost of wooded areas at the expense of simpler outlines. |
| Tree tessellation | May add geometry to tree surfaces, making nearby trunks appear rounder. Turning it off can reduce GPU work where many trees are visible. |
| Tessellation | Subdivides surfaces into smaller shapes. Higher levels may make curved or uneven surfaces look less angular up close but require more GPU work. |

### Simulation

| Setting | What you may notice |
| --- | --- |
| Damage models | May show dents or broken parts on vehicles and objects after impacts. Off could simplify the visible damage. The effect on collision physics is unknown. |
| Hair simulation quality | Higher levels may make hair move more naturally when a character turns or runs. Lower levels may reduce simulation work at the cost of stiffer motion. |
| Hair memory budget | Sets how much video memory hair rendering may use. A higher budget could retain finer strands in close-ups. A lower one leaves more room for textures. |
| Fur display quality | Higher levels may show finer strands and fuller outlines on animals. Lower settings may reduce rendering work when several animals are nearby. |
| Particle quality | Higher levels may add detail to smoke, sparks and dust. Lower levels can help during busy effects but may make clouds and trails look sparse. |
| Decal quality | Controls surface marks such as tyre tracks, dirt and impact marks. Higher levels may keep their edges clearer at the cost of more texture memory. |
| Deep surface quality | May add finer tracks and indentations in mud, snow or sand. Lower levels could simplify those marks and reduce work on deformable ground. |

### Lighting

| Setting | What you may notice |
| --- | --- |
| Global illumination quality | May improve how light bounces into shade. Higher levels can give indoor corners and shaded streets more natural colour and brightness but require more GPU work. |
| Lighting quality | Higher levels may improve light falloff and shading around lamps or headlights. Lower settings may ease the load in night scenes with many lights. |
| Reflection quality | Higher levels may sharpen reflected scenery on glossy cars and wet roads. Lower levels can reduce rendering cost but may soften or simplify reflections. |
| Mirror quality | May change how clearly mirrors show nearby traffic and scenery. Higher levels can improve detail in the reflected view but add rendering work. |
| Screen-space samples | Sets how many points the game may check per pixel for reflections and contact shading. More samples can reduce grain or flicker at a higher GPU cost. |
| Subsurface scattering | Simulates light spreading beneath surfaces such as skin. Higher quality may soften harsh facial shading, especially around backlit ears and cheeks. |
| Light through thin surfaces | May improve how sunlight filters through thin leaves and fabric. Higher quality could give backlit foliage more variation at a higher rendering cost. |
| Parallax occlusion quality | Creates apparent depth in textured surfaces such as brick and paving. Higher settings may make grooves look more convincing at an angle but cost more GPU time. |
| Time-of-day quality | May change how sky colours and lighting shift over the day. Compare the same spot near dawn or dusk for smoother transitions. |
| Lens flare resolution shift | Higher values draw lens flares at a smaller resolution. Each step halves each side, so glare may look softer and cost less. Zero requests full resolution. |

### Engine

| Setting | What you may notice |
| --- | --- |
| Asynchronous compute | May let the GPU overlap calculations with drawing. This can improve frame times if spare capacity exists, or add contention. Compare the same scene with it off. |
| Transfer queues | May let the GPU copy resources while rendering. This could reduce pauses when textures load, but the result depends on the driver and available bandwidth. |
| Variable-rate shading | May shade groups of pixels together in less detailed areas to save GPU time. Watch fine patterns and distant signs for a loss of sharpness. |
| Map multisampling | May smooth jagged lines along roads and other map edges. Turning it off could reduce memory use and drawing work while the map is open. |
| Desired frame rate | Appears to store a target frame rate. No code using this value has been confirmed, so changing it may do nothing. Use Display → Frame-rate cap to set a target. |
| Graphics quality preset | Appears to store a numbered graphics profile. No code using these numbers has been confirmed. Use the preset under Graphics for a reversible performance change. |
| Texture quality | Appears to request an overall texture quality level, but no code using it has been confirmed. Use Graphics → Texture detail to reduce texture memory use. |
| Sharpening strength (adv.) | Appears to control edge contrast. No effect has been confirmed for this slider. Use the sharpening control under Graphics → Upscaler for DLSS or FSR. |

## Shadows

**Experimental.** These effects are unverified. Change one value at a time and compare the same scene. A stored value may have no effect.

### Ray tracing & BVH (CPU/GPU)

| Setting | What you may notice |
| --- | --- |
| Ray-tracing structure quality | May improve how accurately rays find scene geometry for shadows or reflections. Higher quality can require more memory and more work when objects move. |
| Ray-traced sun shadows | Higher levels may refine sunlight shadows under cars and trees. Lowering the setting may reduce ray-tracing cost at the expense of rougher edges. |
| Ray-traced local shadows | May improve shadows cast by nearby lamps and headlights. Higher levels could reduce noise around moving lights, especially on busy streets at night. |
| Ray-traced distant lights | May extend ray-traced shadows to faraway lights. Off can save GPU work but may make distant illuminated areas look flatter. |
| Ray-traced moving shadows | May update ray-traced shadows as characters or cars move. Off can reduce tracing work in traffic but may leave moving objects less grounded. |

### Raster & world shadows

| Setting | What you may notice |
| --- | --- |
| Sun shadow quality | Higher quality may sharpen shadows from sunlight, especially roof edges and poles. Lower it to reduce rendering work if those shadows are less important. |
| Local shadow quality | May sharpen shadows from lamps and headlights. Lower levels can reduce the cost of scenes with many nearby lights. |
| Soft shadows | Higher quality may soften shadow edges gradually as they move away from the casting object. Lower levels may draw harder or grainier edges more cheaply. |
| Grass shadows | May add small shadows between grass blades and clumps. Lower settings can make fields look flatter but reduce the cost of dense vegetation. |
| See-through shadow quality | May preserve holes and fine edges in shadows from fences or leaves. Lower quality can make these shadows look more solid or jagged. |
| Tinted see-through shadows | May let coloured translucent surfaces tint the shadows behind them. Off could leave more neutral shadows beneath coloured glass or fabric. |
| Long shadows | May extend the shadows of buildings and trees when the sun is low. Turning it off could reduce rendering work at dawn and dusk. |
| Particle shadows | May let smoke and other particles cast shadows. Turning it off could make dense effects look lighter while easing GPU load. |
| Sun screen-space shadows | Higher levels may fill small gaps in sunlight shadows near visible objects. Look at where tyres meet the road. Details outside the camera view may be missed. |
| Height-map shadow quality | May improve broad shadows cast by hills and uneven terrain. Higher values could give distant slopes smoother shadow boundaries at a greater rendering cost. |

## Textures

**Experimental.** These effects are unverified. Change one value at a time and compare the same scene. A stored value may have no effect.

### Streaming & quality caps (VRAM)

| Setting | What you may notice |
| --- | --- |
| Texture streaming quality | May favour sharper textures as new areas load. A higher setting could reduce blurry surfaces after fast travel while increasing memory and streaming demands. |
| Texture upgrades a frame | Limits how many textures can gain detail in one frame. A higher cap may clear blurry surfaces sooner. A lower cap spreads the work over time and may reduce sudden hitches. |
| Texture level bias | Selects sharper or softer versions of textures. Negative values may reveal fine detail but increase shimmer and memory use. Positive values soften surfaces. Zero adds no bias. |
| Decoration texture shift | Each step up requests half the texture width and height for decorative objects. Higher values may save memory but soften small patterns on props. Zero keeps full size. |
| People texture limit | Caps texture detail on characters. Raising it may sharpen faces and clothing in close-ups. A lower limit can ease video memory use in crowds. |
| People props texture limit | Caps texture detail on character accessories. Lowering it may soften bags, hats or similar props while freeing memory in crowds. |
| Vehicle texture limit | Caps detail on vehicle surfaces. Higher levels may improve paint, trim and markings. Lower levels may reduce memory use on busy roads. |
| Weapon texture limit | Caps texture detail on carried equipment. Higher quality may sharpen small surface markings in close-ups, while lower quality saves texture memory. |

### Texture LOD distances

| Setting | What you may notice |
| --- | --- |
| Texture distance, all | Scales how far sharp textures may stay visible on all surfaces. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, high mat. | Scales how far sharp textures may stay visible on high-detail materials. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, medium mat. | Scales how far sharp textures may stay visible on medium-detail materials. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, low mat. | Scales how far sharp textures may stay visible on low-detail materials. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, buildings | Scales how far sharp textures may stay visible on buildings. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, objects | Scales how far sharp textures may stay visible on individual props. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, HD models | Scales how far sharp textures may stay visible on high-detail models. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, lone HD | Scales how far sharp textures may stay visible on standalone high-detail models. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, distant | Scales how far sharp textures may stay visible on distant scenery. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, far 1 | Scales how far sharp textures may stay visible on the first far-distance model group. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, far 2 | Scales how far sharp textures may stay visible on the second far-distance model group. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, far 3 | Scales how far sharp textures may stay visible on the third far-distance model group. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |
| Texture distance, far 4 | Scales how far sharp textures may stay visible on the fourth far-distance model group. Larger values can delay blurring as you move away. Smaller values may reduce streaming and memory use. |

## Water & fog

**Experimental.** These effects are unverified. Change one value at a time and compare the same scene. A stored value may have no effect.

### Water

| Setting | What you may notice |
| --- | --- |
| Water quality | May change overall surface detail and shading on lakes and the ocean. Lower levels could ease GPU load in coastal scenes at the expense of flatter water. |
| Water lighting quality | May refine sunlight and lamp highlights on ripples. Higher levels can make moving highlights more convincing but increase GPU work around water. |
| Water reflection width | Sets the width of the reflection image in pixels. Higher values may sharpen vertical edges of reflected buildings. Doubling the width doubles the pixel count at the same height. |
| Water reflection height | Sets the height of the reflection image in pixels. Higher values may sharpen horizontal edges in reflections. Lowering it saves memory and rendering work. |
| Water screen-space reflection | May reflect visible buildings and boats using the current screen image. Turning it on can add detail, but reflections can disappear as objects leave the screen. |
| Water simulation quality | May increase detail in wakes and the way water reacts to moving objects. Lower levels could reduce simulation work around boats. |
| Water wave simulation | Higher levels may produce finer moving waves and more variation across open water. Lower levels can make the surface simpler to simulate. |
| Water tessellation | May add geometry to wave crests so their outlines look smoother near the camera. Lower levels can save GPU work at the cost of more angular waves. |

### Volumetrics

| Setting | What you may notice |
| --- | --- |
| Volumetrics quality | May improve the depth and smoothness of fog, haze and light shafts. Lower levels can reduce GPU load but may introduce bands in the mist. |
| Volumetric lighting quality | May refine how lights illuminate mist and smoke. Higher levels could make headlight beams look less grainy on foggy nights, at a higher GPU cost. |
| Volumetric full resolution | May lift the resolution limit for fog and light shafts. On could reduce blocky edges at high display resolutions but may substantially increase GPU work. |
