# Launcher: AMD GPU generation choice (for the launcher's author)

The exe (ZonX 1.0.3+v070perf+firstlane and later) reads two switches. A launcher only has to get them into
ZonX.exe's environment. `bin\launch.ps1` removes every `LARP_*` variable it inherits, so set them
there, after that line, from `options.ini`. Prewarm goes through `launch.ps1 -Prewarm`, so it gets
the same values and the shader cache matches.

## `options.ini`

```ini
; AMD cards: the generation the layer treats the card as. auto = as detected (AGS, else the
; card's name). rdna2 = RX 6000, rdna3 = RX 7000, rdna4 = RX 9000.
amd_generation = auto
```

`launch.ps1` today throws on any key it does not know, so add `amd_generation = 'auto'` to its
`$opt` defaults, check the value is one of `auto`, `rdna2`, `rdna3`, `rdna4`, and after the
`LARP_*` clean-up:

```powershell
if ($opt['amd_generation'] -ne 'auto') { $env:LARP_AMD_GEN = $opt['amd_generation'] }
```

UI: a drop-down "AMD card generation": Auto (recommended) / RDNA 2 (RX 6000) / RDNA 3 (RX 7000) /
RDNA 4 (RX 9000). Hide it on NVIDIA and Intel cards: ZonX.exe ignores it there.

## What each choice does

- **The RX 6000 device-loss fix (`LARP_KEEP_FIRST_LANE`) is on for every AMD card, whatever is
  chosen.** It is the fix of iceboerg00/larp-amd amd-4.7.1: the shader clean-up no longer removes
  the first-lane reads ahead of heap handles in pixel shaders. Leave it unset. `0` turns it off,
  for A/B tests only (an expert option at most).
- `LARP_AMD_GEN` overrides the detected generation. Today only `LARP_FSR_RR=auto` and
  `LARP_CASTABLE_FORMATS=auto` read it (both turn on for RDNA 4). With their defaults the choice
  changes nothing else. It is there for a card that is detected wrong and for later
  generation-specific fixes.
- The log shows the choice: `host device: AMD generation RDNA2 as chosen …`, and
  `keep_first_lane=true` on the `AMD GPU detected` line.

Changing `LARP_KEEP_FIRST_LANE` changes the shader cache key, so shaders are prepared again.
`LARP_AMD_GEN` does not.
