# Compile a test-only package. The simulated game records its arguments and exits.
$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ("Sunset test " + [guid]::NewGuid().ToString('N'))
$bin = Join-Path $root 'bin'
$source = Split-Path $PSScriptRoot -Parent
$csc = Join-Path $env:SystemRoot 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
New-Item -ItemType Directory -Path $bin -Force | Out-Null
Copy-Item "$source\launch.ps1","$source\sunset.ps1" $bin
Set-Content "$root\game-dir.txt" $root -Encoding UTF8
Set-Content "$root\options.ini" @('frame_rate = 60','stream_budget = 6236','amd_generation = auto') -Encoding ASCII
New-Item -ItemType File -Path "$root\game.exe" | Out-Null
& $csc /nologo /target:exe "/out:$bin\larp.exe" "$PSScriptRoot\Probe.cs"
if ($LASTEXITCODE) {throw 'Probe build failed'}
& $csc /nologo /target:exe "/out:$root\Test.exe" /main:Test "/win32icon:$source\zx.ico" "/resource:$source\pc-defaults.ini,pc-defaults.ini" "/resource:$source\xbox.png,xbox.png" "/resource:$source\dualsense.png,dualsense.png" /r:System.Windows.Forms.dll /r:System.Drawing.dll "$source\Launcher.cs" "$source\Sunset.cs" "$source\Bindings.cs" "$PSScriptRoot\Test.cs"
if ($LASTEXITCODE) {throw 'Launcher test build failed'}
Write-Host "Test package and rendered screens in $root"
& "$root\Test.exe"
if ($LASTEXITCODE) {throw 'Smoke test failed'}
