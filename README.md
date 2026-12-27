# Larp More Better Intel v0.9.1-intel

General-purpose Windows x64 compatibility and translation runtime for Xbox Series (GDK) titles — tuned for **Intel UHD Graphics 620 and up** on low-end PCs (16 GiB RAM, shared system memory, no discrete VRAM), targeting a **~12 GiB runtime working set**, with **Americas Launcher** compatibility.

> **No proprietary title files or copyrighted game assets are included.** You must supply your own legally owned Xbox Series (GDK) title directory.

## What is new in the Intel edition

- **Automatic Intel UMA low-RAM profile** (`crates/larp-settings-core/src/intel_uma.rs`), wired into `apps/larp/src/main.rs` and `packaging/frontier-launcher/bin/launch.ps1`. It recognizes Intel `0x8086` adapters from UHD 620 (Gen9.5) through Iris Xe and Arc, detects shared memory / <= 20 GiB host RAM, and seeds streaming budgets, cache ceilings, compile-thread caps and allocator purging — **only for unset variables**, so launcher/shell/F10 choices always win. NVIDIA and AMD are untouched (cross-vendor compatibility preserved).
- **Americas Launcher integration** in [americas-launcher/](americas-launcher/): drop-in `series-s.cmd` / `series-x.cmd`, `options.ini` with Americas Launcher `CnfLaunchOptions`-compatible comments, `env.ini` and `launch-options.env`, plus a regression test for the `<data>\<TITLEID>\achievements.txt` progress format Americas Launcher reads.
- **Docs and tests**: [docs/intel-uma-tuning.md](docs/intel-uma-tuning.md) has the hardware matrix, 12 GiB budget breakdown and opt-out switches; [docs/intel-stability-and-leaks.md](docs/intel-stability-and-leaks.md) covers memory growth, geometry flicker and timed crashes; `packaging/frontier-launcher/tests/intel-uma.Tests.ps1` covers the PowerShell defaults.

## Quick start

1. Extract the Intel edition to a new folder on an NTFS drive and open `larp-launcher.exe` (or install it into your Americas Launcher CNF runner folder — see [americas-launcher/README.md](americas-launcher/README.md)).
2. Choose your legally owned title folder and prepare the texture packs.
3. Prefer **Series S** on UHD 620 / UHD 630 with 16 GiB RAM; try **Series X** on Iris Xe or Arc.
4. Check `logs\play.log` for `larp-intel: UMA low-RAM profile active` and the memory lines.

If you want only the memory savings and your own resolution/upscaler settings, set `LARP_INTEL_UMA_SKIP_GRAPHICS=1`. To turn the whole profile off, set `LARP_INTEL_UMA_PROFILE=0`. To force it on a bigger Intel machine, set `LARP_INTEL_UMA_PROFILE=1`.

## Reality check

Intel Arc support is **Early**: the game boots and plays, slowly; reports are welcome. UHD 620 (Gen9.5) lacks SM 6.6, mesh shaders, hardware ray tracing and native 16-bit shader ops — the runtime degrades those features automatically and performance is limited. These are conservative software defaults, not measured in-game FPS or RAM figures; see [docs/intel-uma-tuning.md](docs/intel-uma-tuning.md#verification-status) for what was actually verified.

## Source

The root workspace contains the runtime and shader baker. The desktop launcher is in [launcher](launcher/). The converter, texture baker, HAL and setup tools are in [tools](tools/). Run `git submodule update --init --recursive` before building the texture baker.

## Integrity and credits

`larp-frontier` is the base repository for `larp-more-better` and was built by [CuddlyBlanket](https://git.gtahub.st/cuddlyblanket/larp-frontier) under GPL-3.0-or-later. Additional v0.8.0 and v0.8.1 credits include **skodar** (NVIDIA Streamline Frame Generation), **Beer** (varied weather & raw reflection RR), **Vodka** (shader optimizations, fixes, KBM preset), **dualsense-ps5-compatibility / DualSense PS5 Parity / SAxense**, **RenoDX (`clshortfuse`)**, and community contributors (`alfredhermesthethird`, `EmanuelErnesto`, `plt-ops`, `Feroz`, `@Phantom`, `moistman7`, `clank`, `reium`, `dabiin`, `pawl`, `zecadinha`).

See [LICENSE](LICENSE), [CREDITS.md](CREDITS.md) and [THIRD-PARTY.txt](packaging/frontier-launcher/THIRD-PARTY.txt).
