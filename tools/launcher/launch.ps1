# Starts the game with the program in this folder, in its window, and waits for it to end. Started by
# series-x.cmd (the game sees an Xbox Series X) and series-s.cmd (which passes -SeriesS); both hand on
# -Intro, which keeps the game's intro video.
#
# The game's folder is read from game-dir.txt (configure.cmd writes it), the frame-rate cap and the
# stream budget from options.ini, both in the package's folder, at each launch. The shader cache, the
# game's saves and settings, and the log stay there too: cache\ or cache-advanced\, data\, logs\play.log (written anew at
# each launch).
param([switch]$Intro, [switch]$SeriesS, [switch]$CpuSample, [switch]$Prewarm, [switch]$NoPrewarm, [switch]$Setup)
$ErrorActionPreference = 'Stop'
$bin = $PSScriptRoot
$here = Split-Path -Parent $bin
$larp = Join-Path $bin 'ZonX.exe'
if ($Setup) {
    $flags = @($PSBoundParameters.Keys | Where-Object { $_ -ne 'Setup' -and $PSBoundParameters[$_] } | ForEach-Object { "-$_" })
    $launcher = Join-Path $here 'Launch ZonX.exe'
    if ($flags.Count) { Start-Process -FilePath $launcher -ArgumentList $flags -WindowStyle Normal }
    else { Start-Process -FilePath $launcher -WindowStyle Normal }
    return
}
. (Join-Path $bin 'zonx.ps1')

$gameFile = Join-Path $here 'game-dir.txt'
if (-not (Test-Path $gameFile)) { throw 'no game-dir.txt: run configure.cmd first' }
$gameDir = (Get-Content $gameFile -TotalCount 1).Trim().Trim('"')
$title = @('game_scarlett_master.exe', 'game.exe') |
    ForEach-Object { Join-Path $gameDir $_ } |
    Where-Object { Test-Path $_ } |
    Select-Object -First 1
if (-not $title) { throw "no game_scarlett_master.exe or game.exe in ${gameDir}: run configure.cmd again" }

# options.ini: `key = value` lines, `;` starts a comment. A key left out keeps the value below.
$ini = Join-Path $here 'options.ini'
$opt = @{ frame_rate = '60'; stream_budget = 'default'; upscaler_scale = 'default'; amd_generation = 'auto'; shader_math = 'ask' }
if (Test-Path $ini) {
    foreach ($line in Get-Content $ini) {
        $t = ($line -replace '[;#].*$', '').Trim()
        if (-not $t) { continue }
        $k, $v = $t -split '=', 2 | ForEach-Object { $_.Trim().ToLowerInvariant() }
        if ($null -eq $v -or -not $opt.ContainsKey($k)) { throw "${ini}: not an option: $line" }
        $opt[$k] = $v
    }
}
if (@(Get-Content -LiteralPath $ini -ErrorAction SilentlyContinue | Where-Object { $_ -match '^\s*shader_math\s*=' }).Count -gt 1) { throw 'Duplicate shader_math settings in options.ini.' }
if ($opt['frame_rate'] -notin '30', '40', '60') {
    throw "${ini}: frame_rate is 30, 40 or 60, not $($opt['frame_rate'])"
}
if ($opt['stream_budget'] -notmatch '^(default|[1-9][0-9]{0,6})$') {
    throw "${ini}: stream_budget is default or a number of MB (as 2000), not $($opt['stream_budget'])"
}
if ($opt['upscaler_scale'] -ne 'default' -and $opt['upscaler_scale'] -notmatch '^(0?\.[0-9]+|1(\.0+)?)$') {
    throw "${ini}: upscaler_scale is default or a number in 0.33..1.0, not $($opt['upscaler_scale'])"
}

# Retain only explicit boolean opt-outs for the 1.3.3 changes.
$optOut = @('LARP_CARD_POOL','LARP_EVICT_BUDGET','LARP_SUBMIT_AHEAD','LARP_FOLD_SENDS','LARP_COALESCE_SENDS','LARP_ASYNC_RESIDENT',
            'LARP_AMD_PLAIN_BRANCHES','LARP_AMD_SKIP_LENS_PREPASS','LARP_GI_REFLECT_FIX','LARP_CULL_FIRST')
Get-ChildItem env:LARP_* | ForEach-Object {
    if ($_.Name -in $optOut -and $_.Value.Trim() -in '0','off','false','no') { Set-Item "env:$($_.Name)" '0' }
    else { Remove-Item "env:$($_.Name)" }
}
$math = $opt['shader_math']
if ($math -notin 'ask','normal','advanced') { throw 'Set shader_math to ask, normal or advanced in options.ini.' }
if ($math -eq 'ask') {
    # A standalone prewarm must not consume the first interactive choice.
    if ($Prewarm) { $math = 'normal' }
    else {
        . (Join-Path $bin 'shader-math.ps1')
        $math = Show-ZonXShaderChoice
        if (!$math) { exit 0 }
        Save-ZonXShaderChoice $ini $math
    }
}
if ($math -eq 'advanced') {
    $env:LARP_RDNA_FLOAT = '0x1f'
    $env:LARP_CACHE_DIR = Join-Path $here 'cache-advanced'
} else {
    $env:LARP_RDNA_FLOAT = '0xf'
    $env:LARP_CACHE_DIR = Join-Path $here 'cache'
}
Write-Host "Shader math $math (AMD RDNA $env:LARP_RDNA_FLOAT)"
$env:LARP_DATA_DIR = Join-Path $here 'data'
# Use the bundled folder beside ZonX.exe so the runtime enforces packaged shader checksums.
$env:LARP_FRAME_RATE = $opt['frame_rate']
if ($opt['upscaler_scale'] -ne 'default') { $env:LARP_UPSCALER_SCALE = $opt['upscaler_scale'] }
$env:LARP_DLSS_PATH = Join-Path $bin 'dlss'
$env:LARP_FSR_PATH = Join-Path $bin 'fsr'
$env:LARP_DS_TRIGGERS = '1'
$env:LARP_PROMPTS = 'auto'
$env:LARP_TRAINER = '1'
$env:LARP_OWNED = '9PN4LLBR8RCH,9PLVSSH8849X'
# Every pipeline the game has drawn before is made at the menu (longer menu load, no freeze
# at world entry while they are loaded one by one).
$env:LARP_PRELOAD_HOT_MAX = 'all'
# Leave off: '1' DEFERS cached compute pipelines to their first dispatch (fewer made at the menu, more hitching in play).
# $env:LARP_DEFER_CACHED_COMPUTE = '1'
# Views of per-frame memory named by a ring, not a shape kept for the run: no shape-table exhaustion
# around minute 8. A line a minute says the counts (gone / gone_verify / differ must stay 0).
$env:LARP_VIEW_SHAPES = '1'
# 128 MiB upload and card heaps made ahead on a worker, so none is made on demand in play.
$env:LARP_HEAP_AHEAD = '1'
$env:LARP_BUFFER_AHEAD = '1'
# Heap and placed-buffer creations timed; each of 20 ms+ said in the log (report only).
# $env:LARP_HOST_STALL = 'report'
# Guard on the title's 16-bit record-set overflow (checks the game's bytes first; refuses on another build).
$env:LARP_RECSET_GUARD = '1'
$env:LARP_HOOK_CATCH = '1'
# Card waits in 1 s slices: a removed device or a 30 s wait ends the run with a reason instead of hanging.
$env:LARP_CARD_WAIT = '1'
# Graphics defaults for both direct launches and the launcher. Set-ZonXOptions applies user choices.
$env:LARP_ANTILAG2 = '0'
$env:LARP_ANTILAG2_FG = '0'
$env:LARP_REFLEX = 'off'
$env:LARP_MOTION_BLUR = 'off'
$env:LARP_SHARPENING = '0'
# FSR frame generation presented by AMD's own frame-generation swap chain, which paces the generated frames.
$env:LARP_FSR_FG_PROXY = '1'
# FSR 4's frame generation (4.0.2) on that swap chain: fewer shadow, particle and edge artifacts than 3.1.
# Cards whose runtime refuses it fall back to FSR 3.1's frame generation by themselves.
$env:LARP_FSR_FG_VERSION = '4.0.2'   # '3.1.6' = older and softer in motion, but the car and screen-edge fixes work there (no smear behind a driven car)
# RC 3: AMD's 4.0 presenter = driver-assisted frame pacing (Adrenalin 26.10.1+, borderless/exclusive fullscreen, VSync off,
# inside the VRR range; bench: frame pacing 0.13 ms vs 1.17 ms on 3.1). A device removal was once reported on RDNA 4:
# if the GPU crashes with frame generation on, comment this line out (back to 3.1).
$env:LARP_FSR_FG_SWAPCHAIN_VERSION = '4.0'
$env:LARP_FSR_FG_UI = '1'            # RC 3: the HUD goes to AMD's FG swap chain as its own UI texture, sharp over every real and generated frame
# Intel XeSS (F10 upscaler; LARP_XESS_FG=2 for its frame generation): put Intel's libxess*.dll and libxell.dll in bin\xess.
$xess = Join-Path $bin 'xess'
if (Test-Path -LiteralPath (Join-Path $xess 'libxess.dll')) { $env:LARP_XESS_PATH = $xess }
# A submission's lists sent in groups as each is prepared (about 0.5 ms earlier on the GPU).
$env:LARP_SEND_AS_PREPARED = '1'
# Keep individual overrides for comparisons and driver workarounds.
if (-not $env:LARP_SUBMIT_AHEAD) { $env:LARP_SUBMIT_AHEAD = '1' }
if (-not $env:LARP_FOLD_SENDS) { $env:LARP_FOLD_SENDS = '1' }
if (-not $env:LARP_ASYNC_RESIDENT) { $env:LARP_ASYNC_RESIDENT = '1' }
# The game's 30 s watchdog fed while one of LARP's own waits is open (never for the game's own hangs).
$env:LARP_FEED_ON_STALL = '1'
# Render and recording threads raised to the job pools' priority (the core-reserve half needs a hybrid CPU).
if (-not $env:LARP_RECORD_SIDE) { $env:LARP_RECORD_SIDE = '1' } # explicit 0 for audio-sensitive hosts
if (-not $env:LARP_RECORD_SIDE_PARTS) { $env:LARP_RECORD_SIDE_PARTS = 'priority' }
# Disable mip-drain cap so world textures stream in at full speed.
$env:LARP_MIPS_BUDGET_MS = '0'
# -CpuSample (series-x-fp16-cpusample.cmd): where the processor time goes, by function and thread,
# for 60 s starting 3 min after launch (be in the world, at a spot that runs slow, by then).
# Summary in the log; counts in logs\cpu-sample-fp16.txt.
if ($CpuSample) {
    $env:LARP_CARD_TIMES = '1'
    $env:LARP_CPU_SAMPLE = '250'
    $env:LARP_CPU_SAMPLE_FROM = '180'
    $env:LARP_CPU_SAMPLE_SECONDS = '60'
    $env:LARP_CPU_SAMPLE_OUT = Join-Path (Join-Path $here 'logs') 'cpu-sample.txt'
}
# Optional A/B switches (off by default unless noted):
$env:LARP_FEED_DIRECT = '1'       # #1931 direct-write fed heap over GPU_UPLOAD (needs SAM/ReBAR; falls back to copies without)
# $env:LARP_RESIDENCY_PRIORITY = '0'# #1450 WDDM residency priorities (on by default; Low sysmem tier omitted)
# $env:LARP_FG_CAR_FIX = '0'        # #1784 FSR 4.0.2 FG car disocclusion fix (on by default; also _CAR_SHADOW, _EDGE_FIX)
# $env:LARP_MFG_UNLOCKER = '1'
# $env:LARP_HDR = '1'               # #2046/#2051 HDR10 output (also toggleable in F10)
$env:LARP_WORLD_MENU = '1'          # #2109 F10 World page (weather, time, vehicle spawn, player/vehicle)
# $env:LARP_MIP_BIAS = 'auto-soft'  # v1.3.0: off. The game's own upscaler texture bias now reaches the card by itself (frontier 6d88d32);
#                                      an extra bias here would add to it (shimmering textures).
# $env:LARP_MEM_LOG = '1'           # #2073 10s VRAM breakdown + DXGI budget overrun logging
# $env:LARP_MESH_EXACT = '1'         # exact mesh shader vertex/primitive counts (shader-cache change)
$env:LARP_F16_NATIVE = 'hw-rne'      # RC 6: native SM 6.2 fptrunc + exact RNE fixup (shader-cache change; '1' = software bit-exact, 'hw' = raw fptrunc)
# The card decides two switches below: RX 6000 (RDNA 2) is not yet confirmed with LARP_KILLS_GO_ON,
# and LARP_CASTABLE_FORMATS is for RDNA 4 (RX 9000) only.
$gpuNames = try { (Get-CimInstance Win32_VideoController -ErrorAction Stop | ForEach-Object Name) -join '; ' } catch { '' }
$rdna2 = $gpuNames -match 'RX 6\d{3}'
$rx6000 = $rdna2
$rdna4 = $gpuNames -match 'RX 9\d{3}'
$generation = $opt['amd_generation']
if ($env:ZONX_UI_TOKEN -cmatch '^[0-9a-f]{32}$' -and $env:ZONX_UI_AMD_GEN) {
    $generation = $env:ZONX_UI_AMD_GEN
}
if ($generation -notin 'auto','rdna2','rdna3','rdna4') { throw 'AMD generation must be auto, rdna2, rdna3 or rdna4' }
if ($generation -ne 'auto') {
    $env:LARP_AMD_GEN = $generation
    $rdna2 = $generation -eq 'rdna2'
    $rdna4 = $generation -eq 'rdna4'
}
if (-not $rdna2) { $env:LARP_KILLS_GO_ON = 'all' }  # PR #3535: no dark stair-stepped outlines above tree canopies (#3027; shader-cache change)
# HF4 keeps the runtime's RX 6000 protection when a newer profile is selected.
# The runtime protects the two sensitive compute programs. Keep the pixel heap
# workaround and the compiler guard. Use the same settings for prewarm and play.
$rdna2Compiler = $rx6000 -or $rdna2
if ($rdna2Compiler) {
    $env:LARP_UNIFORM_LOADS = '1'
    $env:LARP_PRELOAD_THREADS = '1'
    $compilerNote = 'ZonX 1.3.5 | targeted shader protection | 1 pipeline worker'
    Write-Host $compilerNote
} else {
    $env:LARP_UNIFORM_LOADS = '1'
}
$env:LARP_FEED_MERGE = '1'          # fed-heap uploads planned as disjoint spans before copy-queue submission
$env:LARP_BCPACK_AVX2 = '1'         # AVX2 texture-decoder arithmetic
$env:LARP_DSTORAGE_WORKERS = '8'    # 8 workers (down from 12) to reduce contention with the 8 recording threads
$env:LARP_JOIN_WAKE = '1'           # wake job workers when the main thread waits on a task graph (20-40 ms frame jumps)
$env:LARP_RANGE_LOCK = '1'          # fixes a range-allocator race that hangs the frame until the 30 s watchdog
$env:LARP_VIEW_FINISH_GUARD = '1'   # fixes an endless view-finish probe that ends in the 30 s watchdog
# $env:LARP_FILES_BUFFERED = '1'      # RC 7: off by default (on 32 GB RAM, buffered reads + prefetch caused page-fault aiming stutters)
# --- performance defaults (tuned on RX 9070 XT 16 GB / Ryzen 5 7500F / 32 GB / NVMe / 2560x1440 144 Hz) ---
# Below-4K monitor: the game outputs at the monitor's size instead of 3840x2160 scaled down, render size kept
# (2560x1440 -> render 1920x1088). Does nothing when options.ini's upscaler_scale or a resolution is set.
$env:LARP_MATCH_MONITOR = '1'
$env:LARP_DSTORAGE_IO = 'handles'   # a file handle per DirectStorage worker: reads side by side on NVMe (was only set for -CpuSample)
$env:LARP_COPY_SLAB = '1'           # use reusable 4 MiB copy heaps
$env:LARP_KEEP_WORLD_LOAD = '1'     # keep the pipelines made during the world load (no ~1.6 s frame at world entry)
$env:LARP_EVEN_PACING = '1'         # no catch-up frames after a slow one (frame generation shows those as judder)
$env:LARP_AUDIO_LOCK = '1'          # APU heap pages kept resident (no audio misses after long sessions; 32 GB RAM)
$env:LARP_PIPELINE_SKIP_MS = '1500'   # a draw is dropped (up to 1.5 s) while its new pipeline is made, instead of a freeze
$env:LARP_HITCH_MS = '40'             # every frame of 40 ms+ logged with what the layer did in it ('hitch:' in logs\play.log); attach play.log to stutter reports
# $env:LARP_SHADOW_WAIT = '0'         # shadow draws wait for their pipeline instead of being skipped (fixes far-shadow flicker on AMD)
# $env:LARP_TILES_AFTER_COPIES = '0'  # texture tile mappings wait for the copies before them (fixes a tile/copy race)
# Streaming-arena stutter fix (14 December, runtime B96BE26B; remove this line for the old behaviour):
$env:LARP_ARENA_KEEP_MB = '2048'      # given-back pager blocks stay committed up to 2 GB (off when unset)
# $env:LARP_PAGER_LINE = '1'        # diagnostic: pager commits/decommits, kept and reused MB every frame line
# $env:LARP_HITCH_STACKS_MS = '150'   # diagnostic: every thread's stack for a frame still running past 150 ms (large log)
# $env:LARP_WEATHER_VERIFIED = '1'    # upstream 1.3.2's weather fix (also F10 > World > Weather fix); not together with LARP_WEATHER_FIX
#     commented out on its own; if something looks wrong, turn them off one at a time and tell us which one it was.
# $env:LARP_MESH_EXACT = '1'          # RC 6: commented out for RDNA 4 (caused under-bridge shadow flicker on RX 9070 XT; uncomment on RX 6000 / gun-shop crashes)
$env:LARP_TITLE_PRIO_CLAMP = '1'      # the game's threads at above normal at most (priority inversion; fewer 50 ms+ frames)
$env:LARP_PRIORITY_BOOST = 'keep'     # the game's call turning Windows' priority boost off is answered and not passed on
$env:LARP_TEXTURE_AT_CACHE = '1'      # per-thread cache for texture lookups (less lock contention on the recording threads)
$env:LARP_COPY_MEMO = '1'             # per-list memo for buffer-copy lookups while binding
$env:LARP_KEEP_USED = '1'             # pipelines drawn in earlier runs made at the menu and kept (first run only writes the list)
$env:LARP_WAIT_SPIN_US = '0'          # Temporarily disable wait polling for TV playback testing (was 50 us)
$env:LARP_ANISOTROPY = '16'           # the game's anisotropic samplers (2x-8x) at 16x at least: sharper roads and ground at angles
$env:LARP_RT_FAST_TRACE = '1'         # ray-tracing structures built for faster tracing
$env:LARP_RT_STRUCT_CACHE = '1'       # a reloaded ray-tracing structure with the same inputs reuses the built one ('verify' checks it)
$env:LARP_ALIAS_SHARE = '1'           # RC 7: on (safe with #6026 pooled RT discard->read clear; saves ~650 MB VRAM & ~760 MB RAM on 16 GB cards)
$env:LARP_STREAM_AUTO = '1'           # streaming pool starts at the floor and grows only when full and the card has room (cards of 10 GB+)
$env:LARP_STREAM_FLOOR_MB = '3600'    # the floor (2000 left ground and trees missing)
$env:LARP_LOAD_RESET = '1'            # a frame reset 5 s after a load (cures post-load shadow/light flicker; one short hitch)
# 32 GB of RAM or more: preload 2 GB of file reads into the Windows file cache (dialed back from 6 GB in RC 7 to prevent RAM starvation / page-fault aiming stutters).
$ramGb = try { [math]::Round((Get-CimInstance Win32_ComputerSystem -ErrorAction Stop).TotalPhysicalMemory / 1GB) } catch { 0 }
if ($ramGb -ge 30) { $env:LARP_DSTORAGE_PREFETCH_MB = '2048' }
# $env:LARP_QUAD_PREWARM = '1'        # prewarm also makes every fade-in variant (re-run bin\prewarm.ps1; costs RAM)
# $env:LARP_VIGNETTE = 'off'; $env:LARP_NO_VIGNETTE = '1'  # no vignette (taste)
# LARP_AMD_LEAVE_OUT is on by itself on AMD (3 draws the driver loses the device at are left out); '=off' draws them
# $env:LARP_OWNED_SLAB = '0'          # only if the GPU freezes right after the world loads
# On by themselves in this build; '0' turns each off:
$env:LARP_ASYNC_COMPUTE = '0'         # RC 3: async compute off (+7-9% fps on an RX 9070 XT in the bench); comment out to turn it back on
# $env:LARP_RECORD_ORDER = '0'        # recording tasks taken as queued instead of longest first
# $env:LARP_OPT_FENCE_WAIT = '0'      # the game's fence spin back instead of WaitOnAddress
$env:LARP_DSTORAGE_PRIORITY = '0'     # DirectStorage workers at normal priority (unset = below normal)
$env:LARP_AUDIO_OFFLOAD = '1'         # Opus decode and convolution reverb on their own threads, off the game's mixer thread
$env:LARP_WEATHER_VERIFIED = '1'      # upstream 1.3.2's verified weather fix (also F10 > Weather fix); not with LARP_WEATHER_FIX
$env:LARP_NO_AIM_VIGNETTE = '1'       # no vignette / exposure re-meter when aiming or moving fast (fixes the aim stutter)
# Experimental (each one alone can be commented out if something looks wrong):
$env:LARP_CASTABLE_FORMATS = 'auto' # RDNA 4 DCC (native AGS detection): written sRGB textures typed + castable instead of typeless (falls back if the driver refuses)
$env:LARP_DESCRIPTOR_STRIPES = '1'  # up to 1,024 hashed descriptor-slot locks instead of 64 (8 recording threads)
$env:LARP_MEMORY_ORPHANS = '1'      # free host copies of buffers the game freed after 8 idle frames (less card memory held)
# $env:LARP_WEATHER_FIX = '1'        # dynamic weather and season fixes (with it, LARP_WEATHER_VERIFIED gives way)
# $env:LARP_NO_VIGNETTE = '1'; $env:LARP_NO_LENS_FLARE = '1'   # (LARP_NO_AIM_VIGNETTE is on in the RC 3 block)
# $env:LARP_LUMASHARPEN = '0.5'      # 0..3; $env:LARP_VIBRANCE = '0.2' # -1..1
# AMD FSR Ray Regeneration 1.2.0 (RX 9000 / RDNA 4, bin\fsr\amd_fidelityfx_denoiser_dx12.dll):
# Off by default in RC 6 (opt-in). Set $env:LARP_FSR_RR = 'auto' (or '1') to enable on RDNA 4.
$env:LARP_FSR_RR = '0'
# $env:LARP_FSR_RR = 'auto'              # uncomment to enable AMD FSR Ray Regeneration on RDNA 4 (native AGS detection)
# $env:LARP_FSR_RR_SPLIT = '1'           # A/B split: left half = game's own reflections, right half = AMD RR
# $env:LARP_FSR_RR_SHARP = '1'           # sharper denoiser overrides (off by default: standard AMD defaults)
# $env:LARP_FSR_RR_ROUGH_SCALE = '0.5'   # 0.1..1: lower = narrower filter on glossy paint and glass
# $env:LARP_FSR_RR_STABILITY = '0.5'     # 0..1 history in motion: 0 = no trailing/blurrier, 1 (default) = sharper
$env:LARP_FSR_RR_BYPASS_TR = '1'         # 1 (default): fused LDS upsample + bypass past the game's reflection temporal pass; 0 = game's pass
# Let the runtime apply its driver limit on Radeon or when adapter detection failed.
# Keep explicit worker choices and the RX 6000 compiler workaround above.
if (-not $env:LARP_PRELOAD_THREADS -and -not $env:LARP_PRELOAD_CPU -and $ramGb -gt 24 -and
    $gpuNames -and $gpuNames -notmatch 'AMD|Radeon') {
    $env:LARP_PRELOAD_THREADS = 'max'
}
# Smaller systems use the runtime's memory-aware limits. Preserve explicit overrides.
if ($ramGb -gt 0 -and $ramGb -le 16) {
    if (-not $env:LARP_HEAP_AHEAD_UPLOAD_MB) { $env:LARP_HEAP_AHEAD_UPLOAD_MB = '512' }
    if (-not $env:LARP_HEAP_AHEAD_UPLOAD_HEAPS) { $env:LARP_HEAP_AHEAD_UPLOAD_HEAPS = '2' }
}
# Captures pre-alpha scene colour and runs AMD's GenerateReactiveMask before FSR upscaling to reduce
# ghosting on rain, particles, glass, and vehicle lights. Set to '0' to disable.
$env:LARP_FSR_REACTIVE = '1'
$env:LARP_FSR_REACTIVE_THRESHOLD = '0'       # 0 = continuous 0..1 mask (default, better for FSR 4 ML), 1 = binary threshold
$env:LARP_FSR_REACTIVE_SCALE = '0.8'         # 0..4 (default 0.8)
# $env:LARP_FSR_REACTIVE_CUTOFF = '0.2'      # 0..1 (default 0.2)
# $env:LARP_FSR_REACTIVE_BINARY = '0.9'      # 0..1 (default 0.9, used only when THRESHOLD=1)
# Zero-cost Depth of Field removal: zeroes circle-of-confusion clamps in the 23 DoF shaders (comment out to keep game DoF).
# $env:LARP_DOF = 'off'   # ZonX: not set (game DoF kept); DoF can instead be removed with the F10 depth_of_field row / LARP_DEPTH_OF_FIELD=0 (one mechanism at a time)
# 0.5 ms Windows timer tick via NtSetTimerResolution for tighter audio mixer sleeps and frame-pacing wakes (500..1000 us).
$env:LARP_TIMER_RES_US = '500'
# Native SM 6.6 Wave32 mesh shaders (cuts mesh VGPR pressure and doubles occupancy on RDNA 4; shader-cache change).
$env:LARP_MESH_WAVE32 = '1'
# Route small/heap buffer copies onto the graphics queue to eliminate cross-queue SDMA/WDDM fence stalls.
$env:LARP_COPY_ON_GRAPHICS = '1'

Set-ZonXOptions
$logs = Join-Path $here 'logs'
New-Item -ItemType Directory -Force $env:LARP_CACHE_DIR, $env:LARP_DATA_DIR, $logs | Out-Null

function Invoke-LarpPrewarm {
    $prewarmLog = Join-Path $logs 'prewarm.log'
    $archive = Join-Path $gameDir 'shaders.rpf'
    $prewarmArgs = @('prewarm')
    if (Test-Path -LiteralPath $archive) {
        $prewarmArgs += @('--scan', "`"$archive`"")
    }
    Write-Host "Prewarming shaders & pipelines into $env:LARP_CACHE_DIR (pass -NoPrewarm to skip)..."
    Set-ZonXStatus 'warming'
    $warm = Start-Process -FilePath $larp -ArgumentList $prewarmArgs `
        -WorkingDirectory $here -NoNewWindow -Wait -PassThru `
        -RedirectStandardOutput $prewarmLog -RedirectStandardError "$prewarmLog.err"
    if (Test-Path -LiteralPath "$prewarmLog.err") {
        Get-Content -LiteralPath "$prewarmLog.err" | Add-Content -LiteralPath $prewarmLog
        Remove-Item -LiteralPath "$prewarmLog.err" -Force
    }
    if (Test-Path -LiteralPath $prewarmLog) {
        if ($rdna2Compiler) { Add-Content -LiteralPath $prewarmLog -Value $compilerNote }
        Get-Content -LiteralPath $prewarmLog |
            Where-Object { $_ -match '^(shaders|pipelines)\s' } |
            ForEach-Object { Write-Host $_ }
    }
    return $warm.ExitCode
}

if ($Prewarm) {
    $code = Invoke-LarpPrewarm
    Write-Host "prewarm exit $code (full log: $(Join-Path $logs 'prewarm.log'))"
    exit $code
}

if (-not $NoPrewarm) {
    $prewarmCode = Invoke-LarpPrewarm
    if ($prewarmCode -ne 0) {
        Write-Host "warning: prewarm exited with code $prewarmCode (see logs\prewarm.log); continuing launch..." -ForegroundColor Yellow
    }
}
# First launch: the package's recommended settings (every graphics setting the title's own). An existing
# settings.ini is never replaced; one with tree quality raised, or imposter quality past high, gets a warning (upstream #2973).
$settingsDir = Join-Path $env:LARP_DATA_DIR '7952987A'
$settings = Join-Path $settingsDir 'settings.ini'
$recommended = Join-Path $bin 'settings.recommended.ini'
if (-not (Test-Path -LiteralPath $settings)) {
    if (Test-Path -LiteralPath $recommended) {
        New-Item -ItemType Directory -Force $settingsDir | Out-Null
        Copy-Item -LiteralPath $recommended -Destination $settings
        Write-Host 'settings: recommended settings written to data\7952987A\settings.ini'
    }
} elseif (Select-String -LiteralPath $settings -Pattern '^\s*(tree_quality\s*=\s*(high|ultra)|imposter_quality\s*=\s*ultra)\s*$' -Quiet) {
    Write-Host 'warning: tree quality is raised (or imposter quality is ultra) in data\7952987A\settings.ini; trees can vanish while they load. Set tree quality to default and imposters to high or lower (F10).' -ForegroundColor Yellow
}
$log = Join-Path $logs 'play.log'
Set-Location $here
$args_ = @('run', "`"$title`"", '--execute')
if ($SeriesS) { $args_ += @('--console', 'series-s') }
elseif ($env:ZONX_UI_TOKEN -cmatch '^[0-9a-f]{32}$') { $args_ += @('--console', 'series-x') }
if ($opt['stream_budget'] -ne 'default') { $args_ += @('--stream-budget', $opt['stream_budget']) }
$args_ += '--'
if (-not $Intro) { $args_ += '-skipToIIS' }
Write-Host ''
Write-Host '  ==============================================' -ForegroundColor Magenta
Write-Host '     ZonX 1.3.5' -ForegroundColor Cyan
Write-Host '  ==============================================' -ForegroundColor Magenta
Write-Host "game: $title, as an Xbox Series $(if ($SeriesS) { 'S' } else { 'X' })"
Write-Host "options.ini: $($opt['frame_rate']) frames a second, stream budget $($opt['stream_budget'])"
Write-Host "log:  $log"
Set-ZonXStatus 'starting'
$p = Start-Process -FilePath $larp -ArgumentList $args_ -NoNewWindow -PassThru `
    -RedirectStandardOutput $log -RedirectStandardError "$log.err"
$null = $p.Handle
Set-ZonXStatus 'running'
$p.WaitForExit()
Get-Content "$log.err" | Add-Content $log
if ($rdna2Compiler) { Add-Content -LiteralPath $log -Value $compilerNote }
Remove-Item -LiteralPath "$log.err"
Write-Host "exit $($p.ExitCode)"
exit $p.ExitCode
