# Americas Launcher compatibility — Larp More Better Intel

This folder makes **Larp More Better Intel** usable from [Americas Launcher](https://github.com/isaac-btw/AmericasLauncher) as a Larp-based runner, while keeping full compatibility with the stock `larp-launcher.exe` and direct `larp.exe run` launches.

No game files, DLLs or executables are included here. You supply your own legally owned Xbox Series (GDK) title directory.

## What is compatible

| Contract | What this edition does |
|---|---|
| Runner folder | `series-s.cmd` / `series-x.cmd` beside `bin\`, `options.ini`, `env.ini`, `game-dir.txt`, `data\`, `mods\` |
| Configure step | Americas Launcher runs `bin\configure.ps1 -GameDir <path>` directly (skipping `configure.cmd`'s final pause); this edition ships the upstream `configure.ps1` in `bin\` |
| Launch options | `options.ini` top-level keys with plain-word value comments, read by `CnfLaunchOptions.Read`; last assignment wins |
| Environment | Americas Launcher launch options (`LARP_*=VALUE`) are set before the `.cmd` runs; this edition's profile only seeds variables that are still unset, so launcher/shell values always win |
| Achievements | `launcher/apps/larp-launcher/src/achievements.rs` mirrors progress to `<data>\<8-HEX TITLE ID>\achievements.txt` as `<id>\t<percent>` lines, matching `LarpAchievements.Read` (UTF-8, no BOM, <= 64 KiB, <= 1024 IDs) |
| Game folder / saves / mods | Americas Launcher keeps `data\`, `mods\`, `saves\`, `options.ini` and `game-dir.txt` when installing or updating a runner |

## Install as a Larp-based runner (drop-in)

1. Back up your current runner folder (`%LOCALAPPDATA%\CNF-Larp-Community`, or `LauncherData\CNF-Larp-Community` in portable mode).
2. Build/copy the **Larp More Better Intel** release into that folder so it contains `bin\larp.exe`, `bin\launch.ps1` and `bin\configure.ps1`.
3. Copy the files from `runner\` in this folder into the runner folder **without overwriting** `game-dir.txt`, `options.ini`, `data\` or `mods\` if you have customized them. (Merge the `LARP_INTEL_UMA_*` / memory lines from `runner\env.ini` into your existing `env.ini` instead.) `runner\BUILD.txt` names the **Windows-Arc** platform so `LarpCityBuild.InstalledPlatform` matches an Intel/Arc build.
4. In Americas Launcher, choose **Larpcity (Community)** and set the build/platform to **Windows-Arc** when shown; configure your Game Folder and Game Executable in Settings.
5. Press **Series S** (`series-s.cmd`) for the lowest memory use on UHD 620 / 16 GB RAM, or **Series X** (`series-x.cmd`) on Iris Xe / Arc.

Americas Launcher prints `exit N` from the script to detect game exit; the supplied `.cmd` templates do that.

## Install via Custom Runner / Launch Options (non-destructive)

If you prefer to leave the Community runner untouched, add these variables under Americas Launcher **Settings → Launch Options** (or paste `launch-options.env` into `env.ini`):

- `LARP_INTEL_UMA_PROFILE=1` forces the low-RAM profile on any Intel GPU; omit it on UHD 620–Arc with <= 16 GiB RAM and no discrete VRAM (auto-detected), or set `0` to disable.
- `LARP_INTEL_UMA_SKIP_GRAPHICS=1` keeps only the memory/cache defaults and leaves resolution, upscaler, texture detail and frame cap to Americas Launcher.

Every value in `launch-options.env` is a default: delete any line you want the launcher or the game to control.

## Precedence (highest first)

1. Command line (`--stream-budget`, `--card-budget`, `--console`)
2. Shell / Americas Launcher launch options / `env.ini`
3. `lmb.toml` `[overrides]` and `larp-settings-export.ini`
4. **Intel UMA low-RAM profile** (only on Intel `0x8086`, auto for <= 20 GiB RAM and < 4 GiB dedicated VRAM)
5. Upstream engine defaults

Because the Intel profile is applied after settings resolution and only fills unset variables, changing a setting in Americas Launcher's Game Settings or F10 menu always wins.

## Verification

Unit tests cover the Americas Launcher achievement file contract, the `options.ini`/`env.ini` parse rules and the Intel vendor gating; see `docs/intel-uma-tuning.md` for the full budget breakdown and hardware caveats.
