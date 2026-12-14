# The launcher passes validated preferences. Never import arbitrary LARP_* values.
function Set-ZonXStatus([string]$State) {
    if ($env:ZONX_UI_TOKEN -cmatch '^[0-9a-f]{32}$') {
        # Status is advisory. Closing the launcher must never abort the game or log collection.
        try {
            $signal = [Threading.EventWaitHandle]::OpenExisting("ZonX-$($env:ZONX_UI_TOKEN)-$State")
            try { [void]$signal.Set() } finally { $signal.Dispose() }
        } catch { Write-Verbose $_.Exception.Message }
    }
}
function Set-ZonXOptions {
    if ($env:ZONX_UI_TOKEN -cnotmatch '^[0-9a-f]{32}$') { return }
    $allowed = @{
        RESOLUTION = '1280x720','1664x936','1920x1080','2560x1080','2560x1440','2560x1600','3440x1440','3840x1080','3840x1200','3840x1600','3840x2160','5120x1440'
        UPSCALER = 'dlss','fsr','xess','dittosr','off'
        UPSCALER_SCALE = '1','0.77','0.75','0.6666666666666666','0.58','0.5','0.3333333333333333'
        SHARPENING = '0','0.1','0.2','0.3','0.4','0.5','0.6','0.7','0.8','0.9','1'
        HDR = 'on','off'
        EXPOSURE = '-2.0','-1.5','-1.0','-0.5','0.0','0.5','1.0','1.5','2.0'
        FRAME_GENERATION = 'off','2x','3x','4x','5x','6x'
        FRAME_GENERATOR = 'dlss','fsr','xess','mvfg','ditto'
        REFLEX = 'off','on','boost'
        TEXTURE_DETAIL = 'full','1 level down','2 levels down'
        CROWD_DENSITY = '0%','25%','50%','75%','100%','125%','150%'
        TRAFFIC_DENSITY = '0%','25%','50%','75%','100%','125%','150%'
        HUD_PLACEMENT = 'centered','screen edges'
        HUD_SCALE = '50%','75%','100%','125%','150%'
        FIRST_PERSON_FOV = '70','75','80','85','90','95','100','105','110','115','120'
        FIRST_PERSON_VEHICLE_FOV = '70','75','80','85','90','95','100','105','110','115','120'
        DEPTH_OF_FIELD = 'on','off'
        DARK_EDGES = 'on','off'
        AMD_GEN = 'auto','rdna2','rdna3','rdna4'
        FRAME_RATE = '30','40','60','120','240'
        CONTROLS = 'auto','mnk','pad'
        PROMPTS = 'auto','keys','xbox','playstation'
        FSR_VERSION = '3.1','4'
        FSR_FG_VERSION = '4.0.2','3.1.6'
        PERF_OVERLAY = '0','mini','medium'
        DSTORAGE_WORKERS = '4','8','12'
    }
    foreach ($name in 'DS_TRIGGERS','ANTILAG2','FEED_DIRECT','FSR_FG_UI','COPY_ON_GRAPHICS','WORLD_MENU','TRAINER') {
        $allowed[$name] = '0','1'
    }
    foreach ($name in $allowed.Keys) {
        $value = [Environment]::GetEnvironmentVariable("ZONX_UI_$name")
        if (!$value) { continue }
        if ($value -cnotin $allowed[$name]) { throw "Invalid launcher choice for $name" }
        [Environment]::SetEnvironmentVariable("LARP_$name", $value)
    }
    if ($env:ZONX_UI_RESOLUTION) {
        # The runtime checks these aliases before LARP_RESOLUTION.
        $env:LARP_NATIVE_OUTPUT = $null
        $env:LARP_NATIVE_SIZE = $null
    }
    if ($env:ZONX_UI_STREAM_BUDGET -cin 'auto','title') {
        $opt['stream_budget'] = $env:ZONX_UI_STREAM_BUDGET
    }
    if ($env:ZONX_UI_FRAME_RATE) { $opt['frame_rate'] = $env:ZONX_UI_FRAME_RATE }
    if ($env:ZONX_UI_ANTILAG2 -eq '0') { $env:LARP_ANTILAG2_FG = '0' }
}

# Prewarm uses ZonX's hardware and enhanced-barrier checks before any graphics
# plugins load. Never infer the render device from the order of a CIM list.
function Get-ZonXRenderGpu([string]$GpuNames, [string]$PrewarmLog) {
    if ($PrewarmLog -and (Test-Path -LiteralPath $PrewarmLog -PathType Leaf)) {
        foreach ($line in (Get-Content -LiteralPath $PrewarmLog -TotalCount 32 -ErrorAction SilentlyContinue)) {
            if ($line -match '^gpu\s+(.+?) \(vendor 0x[0-9a-f]+, device 0x[0-9a-f]+\)') {
                return $Matches[1].Trim()
            }
        }
    }
    $cards = @($GpuNames -split ';' | ForEach-Object { $_.Trim() } |
        Where-Object { $_ -and $_ -notmatch '^Microsoft (Basic|Remote)' } | Select-Object -Unique)
    if ($cards.Count -eq 1) { return $cards[0] }
    return 'unknown'
}

# The optional presenter has its own application directory. Standard launches
# and prewarming never load its libraries or touch a user's bin\OptiScaler.ini.
function Get-ZonXPlayRuntime([string]$BinPath, [string]$GpuNames, [string]$PrewarmLog) {
    $env:ZONX_XEFG_RATE = $null
    $mode = $env:ZONX_UI_MFG_MODE
    if ($env:ZONX_UI_TOKEN -cnotmatch '^[0-9a-f]{32}$' -or !$mode) {
        return Join-Path $BinPath 'ZonX.exe'
    }
    $rate = $env:ZONX_UI_MFG_RATE
    if ($mode -cnotin 'fsr','dlss' -or $rate -cnotmatch '\A[1-4]\z' -or ($mode -ceq 'fsr' -and $rate -ceq '1')) {
        throw 'Invalid multi-frame profile. Reselect the input in the launcher.'
    }
    if ($mode -ceq 'fsr' -and $rate -ceq '2') {
        # Use the standard AMD swap chain and SDK paths from launch.ps1.
        $env:LARP_UPSCALER = 'fsr'
        $env:LARP_FRAME_GENERATOR = 'fsr'
        $env:LARP_FRAME_GENERATION = '2x'
        $env:LARP_FSR_FG_PROXY = '1'
        $env:LARP_FSR_FG_UI = '1'
        $env:LARP_MFG_UNLOCKER = '0'
        Write-Host 'FSR 2x with AMD frame generation and separate HUD.'
        return Join-Path $BinPath 'ZonX.exe'
    }
    $gpu = Get-ZonXRenderGpu $GpuNames $PrewarmLog
    $generate = [int]$rate -gt 1
    $dlssInput = $mode -ceq 'dlss'
    $nativeDlss = $dlssInput -and $gpu -match '\bRTX\b'
    # Use the render adapter chosen during prewarm, not an idle Radeon iGPU.
    # OptiScaler input 2 prefers Anti-Lag 2 when the driver supplies it. With
    # auto selection, a Reflex marker from an overlay can take priority.
    $radeon = $gpu -match '\bRadeon\b'
    $antiLag = $radeon -and $env:ZONX_UI_ANTILAG2 -ne '0'
    $latencyInput = if ($antiLag) { '2' } else { 'auto' }
    $upscaler = if ($nativeDlss) { 'dlss' } else { 'ffx' }
    $folder = Join-Path $BinPath 'multiframe'
    $bundled = Join-Path $folder 'OptiScaler'
    $plugins = Join-Path $bundled 'plugins'
    $required = @('ZonX.exe','dxgi.dll','D3D12\D3D12Core.dll')
    if ($generate) {
        $required += 'OptiScaler\libxess_fg.dll','OptiScaler\libxell.dll','OptiScaler\plugins\XeFGUnlock.asi'
    }
    if ($nativeDlss) {
        $required += 'OptiScaler\nvngx_dlss.dll'
    } else {
        $required += 'OptiScaler\amd_fidelityfx_loader_dx12.dll','OptiScaler\amd_fidelityfx_upscaler_dx12.dll'
    }
    foreach ($name in $required) {
        if (!(Test-Path -LiteralPath (Join-Path $folder $name) -PathType Leaf)) {
            throw "Missing multi-frame component $name. Extract the complete package or select Custom."
        }
    }
    # The presenter loads every ASI from this private folder. Accept only the
    # XeFG plugin used with the bundled Intel runtime.
    if ($generate) {
        $files = @(Get-ChildItem -LiteralPath $plugins -File -Force -Filter '*.asi')
        if ($files.Count -ne 1 -or (Get-FileHash -LiteralPath $files[0].FullName -Algorithm SHA256).Hash -ne
            '6B1CD12AA59E72ABE4FBD3983CA871CC50DCFEFFF0087EC19ADD60BE7C950AE0') {
            throw 'Unexpected XeFG plugin. Restore the bundled plugin folder or select Custom on the Performance page.'
        }
    }
    # OptiScaler resets a zero interpolation count to its default. Disable
    # both FG endpoints and ASI loading explicitly for upscaling alone.
    $enabled = $generate.ToString().ToLowerInvariant()
    $inputApi = if ($generate) { 'upscaler' } else { 'NoFG' }
    $outputApi = if ($generate) { 'xefg' } else { 'NoFG' }
    $xeSettings = if ($generate) { "[XeFG]`nInterpolationCount=$([int]$rate - 1)`nDynamicMFG=false" }
    $config = @"
; Generated by ZonX for this launch. Settings are saved in launcher.ini.
[Upscalers]
Dx12Upscaler=$upscaler
[FSR]
UpscalerIndex=auto
[FrameGen]
Enabled=$enabled
FGInput=$inputApi
FGOutput=$outputApi
$xeSettings
[fakenvapi]
LowLatencyInput=$latencyInput
LowLatencyOutput=auto
[OptiFG]
HUDFix=auto
[Inputs]
EnableDlssInputs=$($dlssInput.ToString().ToLowerInvariant())
EnableFfxInputs=true
UseFfxInputs=true
[Menu]
OverlayMenu=true
DisableSplash=true
ShortcutKey=-1
FGShortcutKey=-1
[Spoofing]
Dxgi=false
StreamlineSpoofing=false
[Plugins]
LoadAsiPlugins=$enabled
[NvApi]
DisableOTA=true
[Log]
LogToConsole=false
LogToFile=false
"@
    [IO.File]::WriteAllText((Join-Path $folder 'OptiScaler.ini'), $config, [Text.Encoding]::ASCII)
    # FSR input needs the loader next to the isolated upscaler. DLSS uses NGX.
    $env:LARP_FSR_PATH = if ($dlssInput) { $null } else { $bundled }
    $env:LARP_DLSS_PATH = if ($nativeDlss) { $bundled } else { $null }
    $env:LARP_XESS_PATH = $null
    $env:LARP_UPSCALER = $mode
    $env:LARP_CONTROLS_INI = Join-Path (Split-Path -Parent $BinPath) 'controls.ini'
    $env:LARP_FSR_FG_PROXY = '0'
    $env:LARP_FRAME_GENERATION = 'off'
    if ($generate) { $env:ZONX_XEFG_RATE = $rate }
    $env:LARP_FRAME_GENERATOR = 'fsr'
    $env:LARP_FG_BACKEND = 'ngx'
    $env:LARP_MFG_UNLOCKER = '0'
    $env:LARP_REFLEX = 'off'
    # Restore the standalone Radeon wait behavior. XeFG handles generated
    # frames externally, so only the real game ticks need Anti-Lag markers.
    if ($radeon) { $env:LARP_WAIT_SPIN_US = '0' }
    $env:LARP_ANTILAG2 = if ($antiLag) { '1' } else { '0' }
    $env:LARP_ANTILAG2_FG = '0'
    Write-Host "Performance: $mode input, $upscaler upscaling, $outputApi $($rate)x. GPU: $gpu. Anti-Lag 2: $env:LARP_ANTILAG2. Wait polling: $env:LARP_WAIT_SPIN_US us."
    return Join-Path $folder 'ZonX.exe'
}
