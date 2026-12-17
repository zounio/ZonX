# Embed the choices and grouping from this runtime, including all experimental fields.
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$settings=Get-Content "$root/crates/larp-game/src/settings.rs" -Raw
$layout=Get-Content "$root/crates/larp-hle/src/settings/look.rs" -Raw
$messages=(Get-Content "$root/locales/en.json" -Raw -Encoding UTF8 | ConvertFrom-Json).messages
$groups=[ordered]@{
    effects='Screen effects';image='Image & HDR';cpu_world='Geometry';cpu_physics='Simulation'
    gpu_lighting='Lighting';untested_engine='Engine';rt_bvh='Ray tracing';raster_shadows='Shadows'
    tex_streaming='Texture streaming';tex_lod='Texture distances';distant_textures='Distant textures';water='Water';volumetrics='Volumetrics'
}
$all=@{}
$aliases=@{}
foreach($pair in [regex]::Matches($settings,'\("(\w+)", "(\w+)"\),')){
    $aliases[$pair.Groups[2].Value]=$pair.Groups[1].Value
}
$rows=foreach($group in $groups.Keys){
    $keys=[regex]::Match($layout,'"look.section.'+$group+'",\s*&\[([^\]]+)\]').Groups[1].Value
    if(!$keys){throw "Missing quality group $group"}
    foreach($match in [regex]::Matches($keys,'"(\w+)"')){
        $key=$match.Groups[1].Value
        if($all.ContainsKey($key)){throw "Duplicate $key"}
        $section='untested'
        $entry=[regex]::Match($settings,'untested\("'+$key+'", "([^"]+)", "([^"]+)".*?, Kind::\w+, (.*), When::')
        if(!$entry.Success){
            $section='picture'
            $entry=[regex]::Match($settings,'(?s)key: "'+$key+'",\s*page: Page::Picture,\s*label: "([^"]+)",\s*about: "([^"]+)".*?choices: (.*?),\s*when: When::')
        }
        if(!$entry.Success){throw "Missing LARP definition for $key"}
        $all[$key]=$section
        $label=$messages."setting.$key.label"
        $about=$messages."setting.$key.about"
        if(!$label){$label=$entry.Groups[1].Value}
        if(!$about){$about=$entry.Groups[2].Value}
        # Older help points to the original menu layout.
        switch($key){
            'desired_fps' {$about='This experimental target may have no effect. Set your base FPS limit on the Play tab.'}
            'graphics_quality_preset' {$about='Select a numbered game profile. Its effect is unverified. Default lets the game decide.'}
            'texture_quality' {$about='The effect of this overall quality level is unverified. To reduce video memory use, open Image & HDR and lower Texture detail.'}
            'sharpen_intensity' {$about='The effect of this setting is unverified. For DLSS or FSR, use Sharpening on the Graphics tab.'}
        }
        $choices=$entry.Groups[3].Value
        if($choices -in 'SWITCH','QUALITY'){
            $choices=[regex]::Match($settings,'const '+$choices+': &\[Choice\] = (.*);').Groups[1].Value
        }
        $values=[regex]::Matches($choices,'c\("([^"]+)"') | ForEach-Object {$_.Groups[1].Value}
        if(!$values){throw "Missing choices for $key"}
        $title=$groups[$group]
        @($title,$section,$key,$label,('default|'+($values -join '|')),($about -replace '\s+',' '),$aliases[$key]) -join [char]9
    }
}
foreach($entry in [regex]::Matches($settings,'untested\("(\w+)"')){
    if(!$all.ContainsKey($entry.Groups[1].Value)){throw "Unlisted option $entry"}
}
[IO.File]::WriteAllLines("$PSScriptRoot/quality.tsv",[string[]]$rows,[Text.UTF8Encoding]::new($false))
"Prepared $($rows.Count) LARP quality options"
