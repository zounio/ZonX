# Validate a disposable copy of the package without starting any GPU libraries.
param([Parameter(Mandatory)][string]$Package)
$ErrorActionPreference = 'Stop'
$bin = Join-Path (Resolve-Path -LiteralPath $Package).Path 'bin'
$folder = Join-Path $bin 'multiframe'
$ini = Join-Path $folder 'OptiScaler.ini'
if (Test-Path -LiteralPath $ini) { throw 'Use a fresh extraction. The settings file already exists.' }
. (Join-Path $bin 'zonx.ps1')
$env:ZONX_UI_TOKEN = 'a' * 32
$env:ZONX_UI_MFG_HUD = 'auto'
$env:ZONX_UI_MFG_MENU = 'insert'
$env:ZONX_UI_MFG_MODE = $null
if ((Get-ZonXPlayRuntime $bin) -ne "$bin\ZonX.exe" -or (Test-Path $ini)) { throw 'Standard path' }
if ((Get-FileHash "$bin\ZonX.exe").Hash -ne (Get-FileHash "$folder\ZonX.exe").Hash) { throw 'Runtime mismatch' }
$profiles = 0
foreach ($mode in 'fsr4','fsr','dlss','fsr-xefg','dlss-xefg') {
    $env:ZONX_UI_MFG_MODE = $mode
    foreach ($rate in 2..6) {
        $env:ZONX_UI_MFG_RATE = "$rate"
        $xe = $mode.EndsWith('xefg')
        $invalid = ($xe -and $rate -gt 4) -or ($mode -eq 'fsr4' -and ($rate % 2))
        try { $path = Get-ZonXPlayRuntime $bin }
        catch {
            if ($invalid -and $_.Exception.Message -like 'Invalid multi-frame*') { continue }
            throw
        }
        if ($invalid -or $path -ne "$folder\ZonX.exe") { throw "Routing $mode $rate" }
        $lines = Get-Content -LiteralPath $ini
        $output = if ($xe) {'xefg'} elseif ($mode -eq 'fsr4' -and $rate -eq 2) {'fsrfg'} else {'dlssg'}
        $provider = if ($mode -eq 'fsr4' -and $rate -gt 2) {'combo'} elseif ($mode -eq 'fsr') {'arturs'} else {'none'}
        $upscaler = if ($mode.StartsWith('dlss')) {'dlss'} else {'ffx'}
        $index = if ($mode -eq 'fsr4') {'0'} else {'auto'}
        foreach ($line in "Dx12Upscaler=$upscaler","FGOutput=$output","FGNvngxReplacement=$provider",
            "InterpolationCount=$($rate - 1)","FGIndex=$index","UpscalerIndex=$index",'ShortcutKey=-1','HUDFix=auto') {
            if ($line -cnotin $lines) { throw "$mode $rate missing $line" }
        }
        if ($env:LARP_FSR_FG_PROXY -ne '0' -or $env:LARP_FRAME_GENERATION -ne 'off') { throw 'Double generation' }
        $profiles++
    }
}
if ($profiles -ne 19) { throw 'Profile count' }
Write-Host "Passed standard launch, $profiles supported settings and 6 unsupported combinations."
