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

# The optional presenter has its own application directory. Standard launches
# and prewarming never load its libraries or touch a user's bin\OptiScaler.ini.
function Get-ZonXPlayRuntime([string]$BinPath) {
    $mode = $env:ZONX_UI_MFG_MODE
    if ($env:ZONX_UI_TOKEN -cnotmatch '^[0-9a-f]{32}$' -or !$mode) {
        return Join-Path $BinPath 'ZonX.exe'
    }
    $rate = $env:ZONX_UI_MFG_RATE
    $hud = $env:ZONX_UI_MFG_HUD
    $menu = $env:ZONX_UI_MFG_MENU
    $xe = $mode -cin 'fsr-xefg','dlss-xefg'
    $fsr4 = $mode -ceq 'fsr4'
    $direct = $fsr4 -and $rate -ceq '2'
    if ($mode -cnotin 'fsr','dlss','fsr-xefg','dlss-xefg','fsr4' -or
        ($fsr4 -and $rate -cnotin '2','4','6') -or
        $rate -cnotmatch '^[2-6]$' -or ($xe -and [int]$rate -gt 4) -or
        $hud -cnotin 'auto','true','false' -or $menu -cnotin 'off','insert') {
        throw 'Invalid multi-frame profile. Reselect the profile in the launcher.'
    }
    $folder = Join-Path $BinPath 'multiframe'
    $required = @('ZonX.exe','dxgi.dll','D3D12\D3D12Core.dll','OptiScaler\amd_fidelityfx_loader_dx12.dll',
        'OptiScaler\amd_fidelityfx_upscaler_dx12.dll')
    if ($fsr4) { $required += 'OptiScaler\amd_fidelityfx_framegeneration_dx12.dll' }
    if ($xe) {
        $required += 'OptiScaler\libxess_fg.dll','OptiScaler\libxell.dll'
    } elseif (!$direct) {
        foreach ($name in 'sl.interposer','sl.common','sl.pcl','sl.reflex','sl.dlss_g','nvngx_dlssg') {
            $required += "OptiScaler\streamline\$name.dll"
        }
    }
    if ($mode -ceq 'fsr' -or ($fsr4 -and !$direct)) { $required += 'OptiScaler\dlss-enabler-headless.dll' }
    $upscaler = if ($mode.StartsWith('dlss')) { 'dlss' } else { 'ffx' }
    if ($upscaler -eq 'dlss') { $required += 'OptiScaler\nvngx_dlss.dll' }
    foreach ($name in $required) {
        if (!(Test-Path -LiteralPath (Join-Path $folder $name) -PathType Leaf)) {
            throw "Missing multi-frame component $name. Extract the complete package or select Off."
        }
    }
    # Direct FSR FG accepts one interpolated frame. For FSR 3 MFG use
    # OptiScaler's DLSSG output with the Enabler interpolation provider.
    $output = if ($xe) { 'xefg' } elseif ($direct) { 'fsrfg' } else { 'dlssg' }
    $provider = if ($mode -ceq 'fsr') { 'arturs' } elseif ($fsr4 -and !$direct) { 'combo' } else { 'none' }
    $ffxIndex = if ($fsr4) { '0' } else { 'auto' }
    $count = [int]$rate - 1
    $config = @"
; Generated by ZonX for this launch. Settings are saved in launcher.ini.
[Upscalers]
Dx12Upscaler=$upscaler
[FSR]
UpscalerIndex=$ffxIndex
FGIndex=$ffxIndex
[FrameGen]
Enabled=true
FGInput=upscaler
FGOutput=$output
FGNvngxReplacement=$provider
[DLSSG]
InterpolationCount=$count
ForceDMFG=false
UseGamesReflexMarkers=false
[XeFG]
InterpolationCount=$([Math]::Min(3,$count))
DynamicMFG=false
[OptiFG]
HUDFix=$hud
[Inputs]
EnableFfxInputs=true
UseFfxInputs=true
[Menu]
OverlayMenu=true
DisableSplash=true
ShortcutKey=-1
FGShortcutKey=-1
[Spoofing]
Dxgi=false
[Plugins]
LoadAsiPlugins=false
[NvApi]
DisableOTA=true
[Log]
LogToConsole=false
LogToFile=false
"@
    [IO.File]::WriteAllText((Join-Path $folder 'OptiScaler.ini'), $config, [Text.Encoding]::ASCII)
    # Use one FFX input for both upscalers. The external presenter owns FG.
    $env:LARP_UPSCALER = 'fsr'
    $env:LARP_CONTROLS_INI = Join-Path (Split-Path -Parent $BinPath) 'controls.ini'
    $env:LARP_FSR_FG_PROXY = '0'
    $env:LARP_FRAME_GENERATION = 'off'
    $env:LARP_FRAME_GENERATOR = 'fsr'
    $env:LARP_FG_BACKEND = 'ngx'
    $env:LARP_MFG_UNLOCKER = '0'
    $env:LARP_REFLEX = 'off'
    $env:LARP_ANTILAG2 = '0'
    $env:LARP_ANTILAG2_FG = '0'
    Write-Host "Multi-frame: $mode $($rate)x requested through OptiScaler. Native generation off."
    return Join-Path $folder 'ZonX.exe'
}
