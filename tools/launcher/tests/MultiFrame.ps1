# Validate a disposable copy of the package without starting any GPU libraries.
param([Parameter(Mandatory)][string]$Package)
$ErrorActionPreference = 'Stop'
$bin = Join-Path (Resolve-Path -LiteralPath $Package).Path 'bin'
$folder = Join-Path $bin 'multiframe'
$ini = Join-Path $folder 'OptiScaler.ini'
if (Test-Path -LiteralPath $ini) { throw 'Use a fresh extraction. The settings file already exists.' }
. (Join-Path $bin 'zonx.ps1')
$env:ZONX_UI_TOKEN = 'a' * 32
$env:ZONX_UI_MFG_MODE = $null
function Set-StandardPaths {
    $env:ZONX_UI_ANTILAG2 = $null
    $env:LARP_WAIT_SPIN_US = '50'
    $env:LARP_ANTILAG2 = '1'
    $env:LARP_ANTILAG2_FG = '1'
    $env:LARP_FSR_PATH = "$bin\fsr"
    $env:LARP_DLSS_PATH = "$bin\dlss"
    $env:LARP_XESS_PATH = "$bin\xess"
}
Set-StandardPaths
if ((Get-ZonXPlayRuntime $bin) -ne "$bin\ZonX.exe" -or (Test-Path $ini)) { throw 'Standard path' }
if ($env:LARP_FSR_PATH -ne "$bin\fsr" -or $env:LARP_DLSS_PATH -ne "$bin\dlss" -or
    $env:LARP_XESS_PATH -ne "$bin\xess") { throw 'Standard SDK paths changed' }
if ((Get-FileHash "$bin\ZonX.exe").Hash -ne (Get-FileHash "$folder\ZonX.exe").Hash) { throw 'Runtime mismatch' }
$profiles = 0
$rejected = 0
$hybrid = 'AMD Radeon Graphics; NVIDIA GeForce RTX 4070 Laptop GPU'
$fixture = Join-Path $Package 'test-prewarm.log'
$cases = @(
    @{gpu='AMD Radeon RX 9070'; radeon=$true}
    @{gpu='NVIDIA GeForce RTX 5080'; rtx=$true}
    @{gpu='NVIDIA GeForce RTX 4070 Ti'; rtx=$true}
    @{gpu='NVIDIA GeForce RTX 3080'; rtx=$true}
    @{gpu='NVIDIA GeForce RTX 2060'; rtx=$true}
    @{gpu='NVIDIA GeForce GTX 1660'}
    @{gpu='Intel Arc A770'}
    @{gpu=$hybrid}
    @{gpu=$hybrid; active='AMD Radeon Graphics'; vendor='1002'; radeon=$true}
    @{gpu=$hybrid; rtx=$true; active='NVIDIA GeForce RTX 4070 Laptop GPU'; vendor='10de'}
    @{gpu='Microsoft Basic Display Adapter; AMD Radeon RX 6800'; radeon=$true}
    @{gpu=''}
)
foreach ($case in $cases) {
    $gpu = $case.gpu
    $log = $null
    if ($case.active) {
        Set-Content -LiteralPath $fixture -Value "gpu            $($case.active) (vendor 0x$($case.vendor), device 0x1234), driver test"
        $log = $fixture
    }
    foreach ($mode in 'fsr','dlss','xefg','unknown') {
        $env:ZONX_UI_MFG_MODE = $mode
        foreach ($rate in 0..7) {
            $env:ZONX_UI_MFG_RATE = "$rate"
            $invalid = !(($mode -eq 'dlss' -and $rate -in (1..4)) -or ($mode -eq 'fsr' -and $rate -in (2..4)))
            Set-StandardPaths
            $before = if ($mode -eq 'fsr' -and (Test-Path $ini)) { [IO.File]::ReadAllText($ini) }
            try { $path = Get-ZonXPlayRuntime $bin $gpu $log }
            catch {
                if ($invalid -and $_.Exception.Message -like 'Invalid multi-frame*') { $rejected++; continue }
                throw
            }
            if ($invalid) { throw "Accepted $mode $rate" }
            $external = $rate -gt 1 -and !($mode -eq 'fsr' -and $rate -eq 2)
            if (($external -and $env:ZONX_XEFG_RATE -ne "$rate") -or
                (!$external -and $env:ZONX_XEFG_RATE)) { throw "HUD multiplier $mode $rate" }
            if ($mode -eq 'fsr' -and $rate -eq 2) {
                $after = if (Test-Path $ini) { [IO.File]::ReadAllText($ini) }
                if ($path -ne "$bin\ZonX.exe" -or $after -cne $before -or
                    $env:LARP_UPSCALER -ne 'fsr' -or $env:LARP_FRAME_GENERATOR -ne 'fsr' -or
                    $env:LARP_FRAME_GENERATION -ne '2x' -or $env:LARP_FSR_FG_PROXY -ne '1' -or
                    $env:LARP_FSR_FG_UI -ne '1' -or $env:LARP_FSR_PATH -ne "$bin\fsr" -or
                    $env:LARP_ANTILAG2_FG -ne '1') { throw "Standard FSR 2x routing for $gpu" }
                $profiles++
                continue
            }
            if ($path -ne "$folder\ZonX.exe") { throw "Routing $mode $rate" }
            $lines = Get-Content -LiteralPath $ini
            $native = $case.rtx -and $mode -eq 'dlss'
            $fsrPath = if ($mode -eq 'fsr') { "$folder\OptiScaler" } else { $null }
            $modelPath = if ($native) { "$folder\OptiScaler" } else { $null }
            if ($env:LARP_FSR_PATH -ne $fsrPath -or $env:LARP_DLSS_PATH -ne $modelPath -or
                $env:LARP_XESS_PATH) { throw "SDK paths leaked into $gpu $mode $rate" }
            $upscaler = if ($native) {'dlss'} else {'ffx'}
            $inputTech = if ($case.radeon) { '2' } else { 'auto' }
            $wait = if ($case.radeon) { '0' } else { '50' }
            $antiLag = if ($case.radeon) { '1' } else { '0' }
            if ($env:LARP_WAIT_SPIN_US -ne $wait -or $env:LARP_ANTILAG2 -ne $antiLag -or
                $env:LARP_ANTILAG2_FG -ne '0') { throw "Pacing $gpu $mode $rate" }
            $expected = if ($rate -eq 1) {
                if ($lines -match '^InterpolationCount=') { throw 'XeFG count left enabled at 1x' }
                'Enabled=false','FGInput=NoFG','FGOutput=NoFG','LoadAsiPlugins=false'
            } else {
                'Enabled=true','FGInput=upscaler','FGOutput=xefg','LoadAsiPlugins=true',
                    "InterpolationCount=$($rate - 1)",'DynamicMFG=false'
            }
            $expected += "Dx12Upscaler=$upscaler",'UpscalerIndex=auto','ShortcutKey=-1',
                "LowLatencyInput=$inputTech",'LowLatencyOutput=auto',
                'HUDFix=auto',"EnableDlssInputs=$(($mode -eq 'dlss').ToString().ToLowerInvariant())",'Dxgi=false',
                'StreamlineSpoofing=false','EnableFfxInputs=true','UseFfxInputs=true'
            foreach ($line in $expected) {
                if ($line -cnotin $lines) { throw "$gpu $mode $rate missing $line" }
            }
            if ($lines -match 'FGNvngxReplacement|^\[DLSSG\]' -or @($lines -match '^FGOutput=').Count -ne 1) {
                throw 'Multiple presentation paths'
            }
            if ($env:LARP_FSR_FG_PROXY -ne '0' -or $env:LARP_FRAME_GENERATION -ne 'off' -or
                $env:LARP_UPSCALER -ne $mode) { throw 'Incorrect generation or input' }
            $profiles++
        }
    }
}
if ($profiles -ne 7*$cases.Count -or $rejected -ne 25*$cases.Count) { throw "Profile count $profiles / $rejected" }
foreach ($choice in '0','1') {
    Set-StandardPaths
    $env:ZONX_UI_ANTILAG2 = $choice
    $env:ZONX_UI_MFG_MODE = 'dlss'
    $env:ZONX_UI_MFG_RATE = '4'
    Set-ZonXOptions
    $null = Get-ZonXPlayRuntime $bin 'AMD Radeon RX 9070'
    $expectedTech = if ($choice -eq '1') { '2' } else { 'auto' }
    if ($env:LARP_ANTILAG2 -ne $choice -or $env:LARP_ANTILAG2_FG -ne '0' -or
        "LowLatencyInput=$expectedTech" -notin (Get-Content $ini)) { throw "Anti-Lag choice $choice ignored" }
}
foreach ($choice in '3.1','4') {
    $env:ZONX_UI_FSR_VERSION = $choice
    $env:ZONX_UI_FSR_FG_VERSION = '4.0.2'
    Set-ZonXOptions
    if ($env:LARP_FSR_VERSION -ne $choice -or $env:LARP_FSR_FG_VERSION -ne '4.0.2') {
        throw 'FSR upscaler and frame generation versions must be independent'
    }
}
$env:ZONX_UI_FSR_VERSION = $null
$env:ZONX_UI_FSR_FG_VERSION = $null
# Never load a substituted or additional ASI from the launcher's private folder.
$env:ZONX_UI_MFG_MODE = 'dlss'
$env:ZONX_UI_MFG_RATE = '4'
$plugin = "$folder\OptiScaler\plugins\XeFGUnlock.asi"
$bytes = [IO.File]::ReadAllBytes($plugin)
$extra = "$folder\OptiScaler\plugins\unexpected.asi"
foreach ($case in 'missing','substituted','additional') {
    try {
        switch ($case) {
            'missing' {
                Remove-Item -LiteralPath $plugin
                $env:ZONX_UI_MFG_MODE = 'fsr'
                $env:ZONX_UI_MFG_RATE = '2'
                if ((Get-ZonXPlayRuntime $bin) -ne "$bin\ZonX.exe") { throw 'FSR requires plugin' }
                $env:ZONX_UI_MFG_MODE = 'dlss'
                $env:ZONX_UI_MFG_RATE = '1'
                if ((Get-ZonXPlayRuntime $bin) -ne "$folder\ZonX.exe") { throw '1x requires plugin' }
                $env:ZONX_UI_MFG_RATE = '4'
            }
            'substituted' { [IO.File]::WriteAllText($plugin, 'fixture') }
            'additional' { [IO.File]::WriteAllText($extra, 'fixture') }
        }
        try { $null = Get-ZonXPlayRuntime $bin 'AMD Radeon RX 9070' }
        catch {
            if ($_.Exception.Message -match '^(Missing multi-frame component|Unexpected XeFG plugin)') { continue }
            throw
        }
        throw "Accepted $case plugin"
    } finally {
        [IO.File]::WriteAllBytes($plugin, $bytes)
        if (Test-Path -LiteralPath $extra) { Remove-Item -LiteralPath $extra }
    }
}
Write-Host "Passed standard launch, $profiles profile configurations, $rejected invalid requests and 3 plugin checks."
