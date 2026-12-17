$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
& "$PSScriptRoot/quality-options.ps1"
Push-Location "$root/tools/launcher"
try {
    $assets='play','graphics','controller','performance','advanced' | ForEach-Object { "/resource:neon/$_.png,$_.png" }
    & "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /codepage:65001 /win32icon:zx.ico "/out:$PSScriptRoot/Launch ZonX.exe" /r:System.Windows.Forms.dll /r:System.Drawing.dll /resource:pc-defaults.ini /resource:xbox.png /resource:dualsense.png "/resource:$PSScriptRoot/quality.tsv,quality.tsv" @assets Launcher.cs ZonXForm.cs Bindings.cs Neon.cs Quality.cs
    if($LASTEXITCODE){throw "Launcher build failed"}
} finally {Pop-Location}
