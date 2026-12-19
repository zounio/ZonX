param([switch]$Change)
# Windows PowerShell 5.1. Called before prewarm on the first interactive launch.
function Show-ZonXShaderChoice {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing
    [Windows.Forms.Application]::EnableVisualStyles()
    $dialog = New-Object Windows.Forms.Form
    try {
        $dialog.Text = 'ZonX 1.3.5  |  Shader math'
        $dialog.StartPosition = 'CenterScreen'
        $dialog.FormBorderStyle = 'FixedDialog'
        $dialog.MaximizeBox = $false
        $dialog.MinimizeBox = $false
        $dialog.TopMost = $true
        $dialog.ShowIcon = $false
        $dialog.BackColor = [Drawing.ColorTranslator]::FromHtml('#181B23')
        $dialog.ForeColor = [Drawing.Color]::White
        $dialog.Font = New-Object Drawing.Font('Segoe UI', 10)
        $dialog.AutoScaleMode = 'Dpi'
        $dialog.AutoScaleDimensions = New-Object Drawing.SizeF(96,96)
        $dialog.ClientSize = New-Object Drawing.Size(544,314)
        function Add-ChoiceLabel($text,$y,$height,$size,$color) {
            $label = New-Object Windows.Forms.Label
            $label.Text = $text
            $label.SetBounds(24,$y,496,$height)
            $label.Font = New-Object Drawing.Font('Segoe UI',$size)
            $label.ForeColor = [Drawing.ColorTranslator]::FromHtml($color)
            $dialog.Controls.Add($label)
        }
        Add-ChoiceLabel 'Choose shader math' 18 42 18 '#FFFFFF'
        Add-ChoiceLabel 'Normal uses standard math for consistent visuals.' 70 30 11 '#F2F4FF'
        Add-ChoiceLabel 'Advanced can improve performance on AMD RDNA GPUs, but may cause visual issues. I have seen none in my testing so far.' 108 70 11 '#F2F4FF'
        Add-ChoiceLabel 'Each mode keeps its own cache. You can change this later in options.ini.' 184 46 10 '#BBC1D3'
        foreach ($mode in 'Normal','Advanced') {
            $button = New-Object Windows.Forms.Button
            $button.Text = $mode
            $button.FlatStyle = 'Flat'
            $button.FlatAppearance.BorderSize = 0
            $button.Font = New-Object Drawing.Font('Segoe UI',11,[Drawing.FontStyle]::Bold)
            if ($mode -eq 'Normal') {
                $button.SetBounds(24,240,240,48)
                $button.BackColor = [Drawing.ColorTranslator]::FromHtml('#363D50')
                $button.DialogResult = 'Yes'
                $dialog.AcceptButton = $button
            } else {
                $button.SetBounds(280,240,240,48)
                $button.BackColor = [Drawing.ColorTranslator]::FromHtml('#FF907B')
                $button.ForeColor = $dialog.BackColor
                $button.DialogResult = 'No'
            }
            $dialog.Controls.Add($button)
        }
        switch ($dialog.ShowDialog().ToString()) {
            'Yes' { return 'normal' }
            'No'  { return 'advanced' }
            default { return $null }
        }
    } finally { $dialog.Dispose() }
}

function Save-ZonXShaderChoice([string]$Path,[ValidateSet('normal','advanced')][string]$Choice) {
    $encoding = [Text.Encoding]::GetEncoding(28591)
    $text = ''
    if ([IO.File]::Exists($Path)) { $text = $encoding.GetString([IO.File]::ReadAllBytes($Path)) }
    $pattern = [regex]'(?im)^([ \t]*shader_math[ \t]*=[ \t]*)([^;#\r\n]*?)([ \t]*(?:[;#][^\r\n]*)?\r?)$'
    $entries = $pattern.Matches($text)
    if ($entries.Count -gt 1) { throw 'Duplicate shader_math settings in options.ini.' }
    if ($entries.Count) {
        $value = $entries[0].Groups[2]
        $text = $text.Remove($value.Index,$value.Length).Insert($value.Index,$Choice)
    } else {
        $text += [Environment]::NewLine + "shader_math = $Choice" + [Environment]::NewLine
    }
    $temp = "$Path.$([Guid]::NewGuid().ToString('N')).tmp"
    try {
        [IO.File]::WriteAllBytes($temp,$encoding.GetBytes($text))
        if ([IO.File]::Exists($Path)) { [IO.File]::Replace($temp,$Path,[NullString]::Value) }
        else { [IO.File]::Move($temp,$Path) }
    } finally {
        if ([IO.File]::Exists($temp)) { [IO.File]::Delete($temp) }
    }
}

if ($Change) {
    $ErrorActionPreference = 'Stop'
    $file = Join-Path (Split-Path -Parent $PSScriptRoot) 'options.ini'
    $choice = Show-ZonXShaderChoice
    if ($choice) { Save-ZonXShaderChoice $file $choice }
}
