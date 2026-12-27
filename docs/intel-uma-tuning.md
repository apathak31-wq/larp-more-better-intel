# Larp More Better Intel — UHD 620+ low-RAM tuning

**Larp More Better Intel** is a cross-vendor-compatible Windows x64 translation runtime for Xbox Series (GDK) titles, tuned for Intel graphics on low-end PCs — especially **Intel UHD Graphics 620 and up**, 16 GiB system RAM, **no dedicated VRAM** (UMA / shared memory), with a working-set target of **~12 GiB RAM**.

It is derived from `larp-more-better` (built on `larp-frontier`). On NVIDIA and AMD it keeps the upstream behaviour: the new profile is strictly gated behind Intel's PCI vendor ID `0x8086` and never changes non-Intel defaults. The native Windows PSO blob identity scoping in `crates/larp-gpu/src/pipeline/blobs.rs` (PR #376) is untouched, and no shader-translation modules were changed (`Cache: NONE`).

## Hardware support matrix

| Intel GPU | Generation / features | Profile tier | Default output | Notes |
|---|---|---|---|---|
| **UHD 620** (Kaby Lake, `0x5917` etc.) | Gen9.5, D3D12 FL 12.0, SM 6.1, no mesh shaders / DXR / 16-bit ops | `Uhd620` | 720p, FSR 0.333, 30 fps, Texture Detail −2 | Lowest, aggressive tier; supports the runtime's graceful feature degradation. Expect slow boot and low frame rates ("Early: the game boots and plays, slowly"). |
| UHD 630 / 640, Gen11 UHD | Gen9.5–11 | `Uhd6xx` | 720p, FSR 0.333, 30 fps, Texture Detail −2 | Same aggressive envelope as UHD 620. |
| UHD 7xx / Iris Plus | Gen11–12 | `Uhd7xx` | 936p, FSR 0.5, 30 fps, Texture Detail −2 | Slightly larger stream budget. |
| Iris Xe (Alder/Raptor Lake iGPU) | Gen12, DP4a / XeSS capable | `IrisXe` | XeSS 0.5, 30 fps, Texture Detail −1 | Use **Series X** console if RAM allows. |
| Intel Arc (Alchemist / Battlemage) | Xe-HPG / Xe2, SM 6.6, DXR, XeSS | `Arc` | XeSS 0.5, 30 fps, Texture Detail −1 | Auto profile applies only when shared memory < 4 GiB and RAM <= 20 GiB; on Arc with dedicated VRAM the upstream settings stay. Arc support remains **Early**: reports welcome. |

**Honest limitation:** SM 6.6-only features (mesh shaders, hardware ray tracing, native 16-bit shader ops) are unavailable on UHD 620–Iris Xe. The engine probes D3D12 shader model and feature tiers at device creation and disables those paths automatically; the title will still load, with reduced visual features and low frame rates. This is not a hardware ray-tracing or frame-generation upgrade.

## The ~12 GiB RAM target (16 GiB PC, no VRAM)

The profile does **not** hard-cap the process with `SetProcessWorkingSetSize` (that would cause constant page faults and stalls). Instead it bounds every cache and stream pool that grows with use, so the working set settles comfortably inside 12 GiB and leaves ~4 GiB for Windows and your other apps.

| Consumer | Budget / setting | Why |
|---|---|---|
| Title streamed textures + geometry | `--stream-budget 1400` MB (`Uhd620`), 1600 (`Uhd6xx`), 2000 (`Uhd7xx`), 2200 (`IrisXe`), 2600 (`Arc`) | Equivalent to a 6 GB card; stops texture pools from filling shared RAM. |
| Layer's card-memory envelope | `--card-budget 1792` MB (`Uhd620`) … 3584 MB (`Arc`), capped at 6 GiB | UMA hosts report a large shared DXGI budget; an explicit cap keeps pools small. |
| Streamed texture detail | `LARP_TEXTURE_DETAIL=2` (two levels down on UHD 620–7xx; `1` on Iris Xe/Arc) | ~44% less nearest-texture memory than full detail. |
| Unused mip cache | `LARP_KEPT_MIPS_MB=64`, `LARP_KEPT_MIP_TTL_S=10` | Down from 512 MiB default. |
| Decoded DirectStorage inflate cache | `LARP_INFLATE_CACHE_MB=0` | Saves up to 192–768 MiB on 16 GiB hosts. |
| Shader prewarm / compile | `LARP_PREWARM_TIER=essential`, `LARP_PRELOAD_THREADS=2`, `LARP_KEEP_DRAWN_PIPELINES=1`, `LARP_KEEP_LASTING_PIPELINES=0` | Each compile worker uses ~0.5 GiB at startup; two workers avoids the 4-worker / ~2 GiB spike. |
| Upload/copy/work buffers | `LARP_TEX_UPLOAD_BOUND_MB=32`, `LARP_WC_KEEP=8`, `LARP_HEAP_SPARES=1`, `LARP_DSTORAGE_WORKERS=2` | Shrinks transient staging pools and worker count. |
| Host allocation retention | `MIMALLOC_PURGE_DELAY=10`, `LARP_MEMORY_ORPHANS=1`, `LARP_XMEM_LAZY_COMMIT=1`, `LARP_RAM_TRIM=1` | Returns free pages to the OS promptly, commits mapped views lazily, and unlocks cold read-only NVIDIA/AMD/**Intel** driver shader-cache views (`crates/larp-gpu/src/ramtrim.rs`). |
| Shared-memory aliasing | `LARP_ALIAS_SHARE=1`, `LARP_RR_ALIAS_SHARE=1` | Lets compatible render targets share UMA backing. |
| Output / frame pacing | 720p, FSR ultra performance (`0.333`), 30 fps, FG off | Cuts render-target and frame-buffer memory as well as GPU load; soft image, prioritizes frame rate. |

On an 8 GiB Intel host all stream/card budgets are scaled by ¾ automatically.

## Controls

| Switch | Meaning |
|---|---|
| `LARP_INTEL_UMA_PROFILE=0` | Disable the profile entirely (stock upstream behaviour). |
| `LARP_INTEL_UMA_PROFILE=1` | Force the profile on any Intel GPU (for example a 32 GiB Arc desktop). Never affects NVIDIA/AMD. |
| `LARP_INTEL_UMA_SKIP_GRAPHICS=1` | Keep only RAM/cache defaults; leave resolution, upscaler, texture detail and frame cap to your launcher. |

**Precedence:** command line > shell / Americas Launcher launch options / `env.ini` > `lmb.toml` `[overrides]` > Intel UMA defaults > upstream engine defaults. The engine applies the profile *after* settings resolution and only fills unset variables, so any setting you choose in F10 or in a launcher wins.

## Where to see the effect

`logs\play.log` prints:

- `larp-intel: UMA low-RAM profile active` with the detected tier, RAM, VRAM and chosen budgets.
- `mimalloc: purge_delay=10 ms (<=16 GiB host, MIMALLOC_PURGE_DELAY unset)`.
- `mimalloc: post-warmup mi_collect(true)` with before/after working-set samples.
- `memory:` lines once a minute (with `LARP_MEMORY_ORPHANS=1`).
- Optional `LARP_VRAM_XRAY=1` or `diag.counters = dump` for the largest live texture allocations.

## Americas Launcher

See [americas-launcher/README.md](../americas-launcher/README.md) for drop-in runner files (`series-s.cmd`, `series-x.cmd`, `options.ini`, `env.ini`), launch options, and the achievements / save compatibility contract.

## Memory growth, flicker and crashes

See [intel-stability-and-leaks.md](intel-stability-and-leaks.md) for how the profile mitigates climbing memory, geometry flicker and timed/location crashes, plus the `zip-logs` / DRED reporting steps.

## Verification status

Verified on the Linux development host:

- `cargo test -p larp-settings-core` (root and `launcher/` workspaces): **25 passed each**, including 9 new Intel UMA profile and Americas Launcher config-contract tests.
- `cargo test -p larp-launcher --lib mirrored_achievements_txt_matches_americas_launcher_contract`: **passed**.
- `packaging/frontier-launcher/tests/intel-uma.Tests.ps1` was authored for Windows Pester/PowerShell; `pwsh` is not installed on this host, so it has **not been executed here**.
- **No Intel GPU hardware or Windows runtime was available on this host**, so no in-game FPS, frame-time or measured RAM figures are claimed. Full `cargo check --workspace` / `cargo build --release -p larp` must be run on Windows with the pinned toolchain, Windows SDK and `dxc`; on this Linux host upstream `windows-future` fails to compile for the GNU target.
