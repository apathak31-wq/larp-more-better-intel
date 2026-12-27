# Intel edition: memory growth, flicker and crash mitigation

## Honest scope

Three symptom families reported across the community:

1. **VRAM / memory climbing** until the GPU or system limit is hit, with stuttering, unresponsive controls and sharp FPS drops in busy areas and on the PS5 Pro preset.
2. **Flickering or disappearing geometry** (buildings, trees, sidewalks, interior surfaces) for a few seconds at a time.
3. **Timed and location-specific crashes** (every 20–60 minutes, on first world-entry frame, or in specific areas).

These are upstream runtime / title / driver issues. Without Windows + Intel hardware and `zip-logs` / DRED dumps from a reproducing machine, this edition **cannot claim to have root-caused or eliminated all of them**. What it does is remove the retention paths that *can* be proven from source, bound every cache that grows with play time on UMA hosts, and keep Intel's existing safety workarounds enabled.

## What the Intel edition does about them

### 1. Bounded memory instead of slow climb

- Conservative `--stream-budget` (1400 MB on UHD 620) and `--card-budget` (1792 MB) cap the pools that otherwise grow as you drive across the map; the PS5 Pro preset's uncapped/native-resolution behaviour is not used on Intel UMA.
- `LARP_VRAM_TRIM=1` keeps the proactive age-tiered trimmer on, `LARP_KEPT_MIPS_MB=64` + `LARP_KEPT_MIP_TTL_S=10` shrink the unused mip cache, and `LARP_INFLATE_CACHE_MB=0` removes the decode cache.
- `LARP_TEX_UPLOAD_BOUND_MB=32`, `LARP_WC_KEEP=8`, `LARP_HEAP_SPARES=1`, `LARP_DSTORAGE_WORKERS=2` shrink transient staging pools.
- `LARP_MEMORY_ORPHANS=1` releases host buffer copies that only stale address-table entries still hold.
- `LARP_RAM_TRIM=1` unlocks cold read-only **Intel** (as well as NVIDIA/AMD/D3DSCache) driver shader-cache views; `crates/larp-gpu/src/ramtrim.rs` now recognizes `Intel\ShaderCache`, `Intel\D3D12ShaderCache`, `Intel\GraphicsCache` and `Intel\DXCache` and pauses whenever pipeline workers compile.
- `MIMALLOC_PURGE_DELAY=10` returns freed pages to Windows quickly on 16 GiB hosts.

### 2. Geometry flicker / disappearing surfaces

- Intel's `LARP_COMPILER_GUARD` (skip pipelines that crash Intel's shader compiler) and `LARP_RT_DROP_UNBUILT` remain **enabled** — never disable these on Intel.
- `LARP_PIPELINE_WAIT_MS=8` in the Americas Launcher `options.ini` spreads non-lasting pipeline creation across frames to avoid first-use hitches/pops.
- `LARP_TEXTURE_DETAIL=2` and FSR `0.333` reduce texture/geometry streaming pressure in busy areas on UHD 620–7xx.

### 3. Timed and location-specific crashes

- First-world-entry-frame crashes are often shader-compilation or device-hung timeouts: `LARP_PREWARM_TIER=essential` + `LARP_PRELOAD_THREADS=2` lower peak compile RAM, and `LARP_COMPILER_GUARD` stays on.
- Lower stream/card budgets and proactive trimming reduce driver memory pressure that shows up after 20–60 minutes or in dense areas.
- **Never** increase `stream_budget`, `card_budget`, resolution or `LARP_TEXTURE_DETAIL` while diagnosing a crash. Stay on `series-s.cmd`.

## How to report a remaining issue

1. Reproduce with `LARP_D3D12_DRED=1` (required for `0x887A0005` / `0x887A0006` device removes) and `LARP_VRAM_XRAY=1` (logs the 20 largest live allocations at 60 s).
2. Run `bin\larp.exe zip-logs` and attach the ZIP plus: exact version/commit, GPU + driver, Windows build, profile (`series-s` / `series-x`), console, env vars/mods, and the in-game location/time-to-crash.
3. The `memory:` lines in `logs\play.log` (once a minute) and `diag.counters = dump` show whether a given build is actually climbing.
