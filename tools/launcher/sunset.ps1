# The launcher passes only one-run choices. Never import arbitrary LARP_* values.
function Set-SunsetStatus([string]$State) {
    if ($env:ZONX_UI_TOKEN -cmatch '^[0-9a-f]{32}$') {
        # Status is advisory. Closing the launcher must never abort the game or log collection.
        try {
            $signal = [Threading.EventWaitHandle]::OpenExisting("ZonX-$($env:ZONX_UI_TOKEN)-$State")
            try { [void]$signal.Set() } finally { $signal.Dispose() }
        } catch { Write-Verbose $_.Exception.Message }
    }
}
function Set-SunsetOptions {
    if ($env:ZONX_UI_TOKEN -cnotmatch '^[0-9a-f]{32}$') { return }
    $allowed = @{
        AMD_GEN = 'auto','rdna2','rdna3','rdna4'
        FRAME_RATE = '30','40','60'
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
    if ($env:ZONX_UI_STREAM_BUDGET -cin 'auto','title') {
        $opt['stream_budget'] = $env:ZONX_UI_STREAM_BUDGET
    }
    if ($env:ZONX_UI_FRAME_RATE) { $opt['frame_rate'] = $env:ZONX_UI_FRAME_RATE }
    if ($env:ZONX_UI_ANTILAG2 -eq '0') { $env:LARP_ANTILAG2_FG = '0' }
}
