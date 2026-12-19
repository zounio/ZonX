## What's new in ZonX 1.3.5

- **World loading.** ZonX now keeps eligible graphics pipelines while the game builds its first render phases, even after a long wait at the menu. The existing limit of 256 pipelines and the low-memory safeguard still apply.
- **Rendering.** Invalid descriptor indices bypass locks for unrelated resources. Large batches of command lists with waits use a faster lookup to find repeated lists.
- **Frame generation.** On Radeon, choosing another generator before launch now leaves the AMD FSR presenter out of the way. Automatic and FSR can still use AMD's presenter. If you switch away from that presenter in F10, restart with the new method selected.
- **AMD startup.** The launcher now respects the runtime's automatic limit of eight pipeline workers on Radeon. RX 6000 keeps its single-worker protection. Initial compilation may take longer.

## Installation

Extract **ZonX-1.3.5-windows-x64.zip** to a new writable folder. Open **Launch ZonX.exe**, choose your existing game folder and leave prewarm enabled. Keep the previous installation for rollback. To transfer progress, close both versions, back up your saves and copy the previous `data` folder into `ZonX-1.3.5`. Keep the old caches and graphics add-ons separate.

For native FSR frame generation, choose **FSR** and **2×** under Graphics before launch. If you use OptiScaler for frame generation, keep ZonX generation off. Use one generator at a time.

The shader set is unchanged from 1.3.4. Gameplay frame rates, frame pacing and crash frequency have not been measured on this build. See the settings guide for controls and recovery options.

[Settings guide](https://github.com/zounio/ZonX/blob/v1.3.5/docs/settings-1.3.md) · [Source code](https://github.com/zounio/ZonX/tree/v1.3.5) · [Credits](https://github.com/zounio/ZonX/blob/v1.3.5/THIRD-PARTY-NOTICES.txt) · GPL-3.0-or-later
