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
        RESOLUTION = '1280x720','1664x936','1920x1080','2560x1080','2560x1440','3440x1440','3840x1080','3840x1200','3840x1600','3840x2160','5120x1440'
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
