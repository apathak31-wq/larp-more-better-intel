//! Intel integrated / UMA low-RAM profile for Larp More Better Intel.
//!
//! This module is deliberately platform-neutral and has no global state: the
//! Windows entry point feeds it the DXGI adapter facts and host RAM, and it
//! returns the defaults that should be seeded before any title or proxy DLL
//! starts. Every knob is vendor-gated behind [`INTEL_VENDOR_ID`] (`0x8086`),
//! so NVIDIA and AMD machines keep the upstream cross-vendor behaviour.
//!
//! The profile targets a 16 GiB system with no discrete VRAM (for example an
//! Intel UHD Graphics 620 laptop) and keeps the runtime's own working set under
//! roughly [`TARGET_RAM_BUDGET_MIB`] (12 GiB), leaving room for Windows and the
//! user's other applications. All values are defaults: an explicit environment
//! variable, `env.ini`, Americas Launcher launch option, `lmb.toml` or command
//! line always wins.

use std::fmt;

/// PCI vendor ID of Intel graphics adapters.
pub const INTEL_VENDOR_ID: u32 = 0x8086;

/// Soft working-set target for 16 GiB Intel UMA hosts (MiB).
pub const TARGET_RAM_BUDGET_MIB: u32 = 12 * 1024;

/// Largest host RAM size that gets the profile automatically (MiB).
pub const AUTO_MAX_RAM_MIB: u32 = 20 * 1024;

/// Largest dedicated VRAM size that still counts as a UMA / shared-memory host (MiB).
pub const AUTO_MAX_DEDICATED_VRAM_MIB: u32 = 4096;

/// Switch controlling the profile: `0` disables, `1` forces it on any Intel host.
pub const PROFILE_SWITCH: &str = "LARP_INTEL_UMA_PROFILE";

/// Coarse Intel graphics generation, from UHD 620 (Gen9.5, Kaby Lake) upwards.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum IntelTier {
    /// Gen9.5 UHD 620 and siblings (Kaby Lake / Coffee Lake / Comet Lake low end).
    Uhd620,
    /// Gen9.5/Gen11 UHD 630/640 and similar integrated parts.
    Uhd6xx,
    /// Gen11/Gen12 UHD 7xx and Iris Plus integrated parts.
    Uhd7xx,
    /// Gen12 Iris Xe integrated graphics.
    IrisXe,
    /// Intel Arc discrete or Arc integrated graphics.
    Arc,
    /// Any other Intel graphics adapter: conservatively treated as `Uhd6xx`.
    Generic,
}

impl IntelTier {
    /// Classify an Intel PCI device ID. Unknown IDs fall back to [`Self::Generic`]
    /// so newer adapters still receive safe low-RAM defaults.
    pub fn from_device_id(device_id: u32) -> Self {
        match device_id {
            // Kaby Lake / Amber Lake UHD 620 and mobile derivatives (Gen9.5).
            0x5912 | 0x5916 | 0x5917 | 0x591B | 0x591C | 0x591E | 0x5926 | 0x5927 | 0x9BAA => {
                Self::Uhd620
            }
            // Desktop/mobile UHD 630/640 and Gen9.5-11 integrated parts.
            0x3E90 | 0x3E91 | 0x3E92 | 0x3E93 | 0x3E99 | 0x3E9B | 0x3E9C | 0x3EA0 | 0x3EA1
            | 0x3EA3 | 0x3EA5 | 0x3EA6 | 0x3EA7 | 0x3EA8 | 0x3EA9 | 0x9BAC | 0x9BAD | 0x8A52
            | 0x8A56 | 0x8A58 | 0x8A5A | 0x8A5B | 0x8A70 | 0x8A71 | 0x8A73 => Self::Uhd6xx,
            // Ice Lake / Tiger Lake / Rocket Lake UHD 7xx and Iris Plus.
            0x8A50 | 0x8A51 | 0x8A53 | 0x8A57 | 0x8A59 | 0x8A5C | 0x8A5D | 0x9A40 | 0x9A41
            | 0x9A49 | 0x9A59 | 0x9A60 | 0x9A61 | 0x9A68 | 0x9A78 | 0x9A7C | 0x4C8A | 0x4C8B
            | 0x4C90 => Self::Uhd7xx,
            // Gen12 Iris Xe (Tiger Lake / Alder Lake / Raptor Lake iGPU).
            0x9A48 | 0x9A4A | 0x9A50 | 0x9A52 | 0x9A54 | 0x9A5A | 0x9A62 | 0x9A64 | 0x9A6A
            | 0x9A70 | 0x9A72 | 0x9A74 | 0x9A76 | 0x9A7A | 0x9A7B | 0x4680 | 0x4682 | 0x4684
            | 0x4688 | 0x468A | 0x468C | 0x4690 | 0x4692 | 0x4694 | 0x4698 | 0x469A | 0x469C
            | 0xA78A | 0xA7A0 | 0xA7A1 | 0xA7A8 | 0xA7A9 | 0xA7AA => Self::IrisXe,
            // Arc Alchemist / Battlemage.
            0x56A0 | 0x56A1 | 0x56A2 | 0x56A3 | 0x56A4 | 0x56A5 | 0x56A6 | 0x56B0 | 0x56B1
            | 0x56B2 | 0x56B3 | 0xE201 | 0xE202 | 0xE203 | 0xE20A | 0xE20B | 0xE20C | 0xE20D => {
                Self::Arc
            }
            _ => Self::Generic,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Uhd620 => "Intel UHD 620 (Gen9.5)",
            Self::Uhd6xx => "Intel UHD 630/640 class",
            Self::Uhd7xx => "Intel UHD 7xx / Iris Plus class",
            Self::IrisXe => "Intel Iris Xe class",
            Self::Arc => "Intel Arc class",
            Self::Generic => "Intel graphics (generic)",
        }
    }

    fn base_budgets(self) -> (u32, u32) {
        match self {
            // (stream_budget_mb, card_budget_mb)
            Self::Uhd620 => (1400, 1792),
            Self::Uhd6xx | Self::Generic => (1600, 2048),
            Self::Uhd7xx => (2000, 2560),
            Self::IrisXe => (2200, 3072),
            Self::Arc => (2600, 3584),
        }
    }

    /// Graphics defaults for the slowest UMA parts. Kept separate from RAM
    /// trimming so a player can opt out with `LARP_INTEL_UMA_SKIP_GRAPHICS=1`.
    fn graphics_defaults(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Uhd620 | Self::Uhd6xx | Self::Generic => &[
                ("LARP_RESOLUTION", "720p"),
                ("LARP_UPSCALER", "fsr"),
                ("LARP_UPSCALER_SCALE", "0.333"),
                ("LARP_TEXTURE_DETAIL", "2"),
                ("LARP_FRAME_RATE", "30"),
                ("LARP_FRAME_GENERATION", "off"),
            ],
            Self::Uhd7xx => &[
                ("LARP_RESOLUTION", "936p"),
                ("LARP_UPSCALER", "fsr"),
                ("LARP_UPSCALER_SCALE", "0.5"),
                ("LARP_TEXTURE_DETAIL", "2"),
                ("LARP_FRAME_RATE", "30"),
                ("LARP_FRAME_GENERATION", "off"),
            ],
            Self::IrisXe | Self::Arc => &[
                ("LARP_UPSCALER", "xess"),
                ("LARP_UPSCALER_SCALE", "0.5"),
                ("LARP_TEXTURE_DETAIL", "1"),
                ("LARP_FRAME_RATE", "30"),
                ("LARP_FRAME_GENERATION", "off"),
            ],
        }
    }
}

/// RAM/cache defaults shared by every tier of the Intel UMA profile.
pub const MEMORY_DEFAULTS: &[(&str, &str)] = &[
    ("LARP_PREWARM_TIER", "essential"),
    ("LARP_PRELOAD_THREADS", "2"),
    ("LARP_KEEP_DRAWN_PIPELINES", "1"),
    ("LARP_KEEP_LASTING_PIPELINES", "0"),
    ("LARP_INFLATE_CACHE_MB", "0"),
    ("LARP_TEX_UPLOAD_BOUND_MB", "32"),
    ("LARP_WC_KEEP", "8"),
    ("LARP_HEAP_SPARES", "1"),
    ("LARP_KEPT_MIPS_MB", "64"),
    ("LARP_KEPT_MIP_TTL_S", "10"),
    ("LARP_MEMORY_ORPHANS", "1"),
    ("LARP_ALIAS_SHARE", "1"),
    ("LARP_RR_ALIAS_SHARE", "1"),
    ("LARP_XMEM_LAZY_COMMIT", "1"),
    ("LARP_RAM_TRIM", "1"),
    ("LARP_DSTORAGE_WORKERS", "2"),
    ("MIMALLOC_PURGE_DELAY", "10"),
];

/// Concrete decision for one Intel host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntelUmaProfile {
    pub tier: IntelTier,
    pub ram_mib: u32,
    pub dedicated_vram_mib: u32,
    pub stream_budget_mb: u32,
    pub card_budget_mb: u32,
    pub forced: bool,
}

impl IntelUmaProfile {
    /// Decide whether the Intel UMA profile should run.
    ///
    /// Automatic activation requires an Intel vendor ID, no more than
    /// [`AUTO_MAX_RAM_MIB`] of system RAM, and less than
    /// [`AUTO_MAX_DEDICATED_VRAM_MIB`] of dedicated VRAM. `force` (from
    /// `LARP_INTEL_UMA_PROFILE=1`) opts in on larger Intel machines too.
    /// `LARP_INTEL_UMA_PROFILE=0` always opts out.
    pub fn decide(
        vendor_id: Option<u32>,
        device_id: Option<u32>,
        ram_mib: u32,
        dedicated_vram_mib: u32,
        force: bool,
        disabled: bool,
    ) -> Option<Self> {
        if disabled || vendor_id != Some(INTEL_VENDOR_ID) || ram_mib == 0 {
            return None;
        }
        let automatic =
            ram_mib <= AUTO_MAX_RAM_MIB && dedicated_vram_mib < AUTO_MAX_DEDICATED_VRAM_MIB;
        if !automatic && !force {
            return None;
        }
        let tier = device_id.map_or(IntelTier::Generic, IntelTier::from_device_id);
        let (mut stream, mut card) = tier.base_budgets();
        // 8 GiB laptops need a tighter texture budget than 16 GiB ones.
        if ram_mib <= 8 * 1024 {
            stream = (stream * 3) / 4;
            card = (card * 3) / 4;
        }
        // Never ask the title for more streamed memory than the card budget.
        stream = stream.min(card);
        // The GPU-side shared-memory envelope stays well inside the 12 GiB target.
        let gpu_cap = TARGET_RAM_BUDGET_MIB / 2;
        card = card.min(gpu_cap);
        stream = stream.min(card);
        Some(Self {
            tier,
            ram_mib,
            dedicated_vram_mib,
            stream_budget_mb: stream,
            card_budget_mb: card,
            forced: force,
        })
    }

    /// All defaults for this host, in application order.
    pub fn defaults(&self, skip_graphics: bool) -> Vec<(&'static str, &'static str)> {
        let mut out = MEMORY_DEFAULTS.to_vec();
        if !skip_graphics {
            out.extend_from_slice(self.tier.graphics_defaults());
        }
        out
    }

    /// Seed only variables that are not already set.
    ///
    /// Returns the `(name, value)` pairs that were actually applied, so the
    /// caller can log them. `get` reads the process environment (or a test
    /// map); `set` writes a single variable at single-threaded startup.
    pub fn apply<F, S>(&self, get: F, mut set: S) -> Vec<(&'static str, &'static str)>
    where
        F: Fn(&str) -> Option<String>,
        S: FnMut(&'static str, &'static str),
    {
        let skip_graphics = get("LARP_INTEL_UMA_SKIP_GRAPHICS")
            .is_some_and(|v| matches!(v.trim(), "1" | "on" | "true" | "yes"));
        let mut applied = Vec::new();
        for (key, value) in self.defaults(skip_graphics) {
            if get(key).is_none() {
                set(key, value);
                applied.push((key, value));
            }
        }
        applied
    }
}

impl fmt::Display for IntelUmaProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} MiB RAM, {} MiB dedicated VRAM, stream_budget={} MB, card_budget={} MB, target<={} MiB",
            self.tier.label(),
            self.ram_mib,
            self.dedicated_vram_mib,
            self.stream_budget_mb,
            self.card_budget_mb,
            TARGET_RAM_BUDGET_MIB
        )
    }
}

/// Parse the `LARP_INTEL_UMA_PROFILE` switch (`0` off, `1` force on, unset auto).
pub fn parse_profile_switch(raw: Option<&str>) -> (bool, bool) {
    match raw.map(str::trim) {
        Some("0" | "off" | "false" | "no") => (false, true),
        Some("1" | "on" | "true" | "yes") => (true, false),
        _ => (false, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn uhd_620_16gib_no_vram_gets_the_target_budget() {
        let p =
            IntelUmaProfile::decide(Some(0x8086), Some(0x5917), 16384, 0, false, false).unwrap();
        assert_eq!(p.tier, IntelTier::Uhd620);
        assert_eq!(p.stream_budget_mb, 1400);
        assert_eq!(p.card_budget_mb, 1792);
        assert!(p.stream_budget_mb <= p.card_budget_mb);
        assert!(p.card_budget_mb + 6 * 1024 <= TARGET_RAM_BUDGET_MIB);
        assert!(p.to_string().contains("UHD 620"));
        let defaults = p.defaults(false);
        assert!(defaults.contains(&("LARP_UPSCALER_SCALE", "0.333")));
        assert!(defaults.contains(&("LARP_TEXTURE_DETAIL", "2")));
        assert!(defaults.contains(&("LARP_KEPT_MIPS_MB", "64")));
    }

    #[test]
    fn vendor_gating_never_touches_nvidia_or_amd() {
        for vendor in [Some(0x10DE), Some(0x1002), Some(0x1AF4), None] {
            assert_eq!(
                IntelUmaProfile::decide(vendor, Some(0x5917), 16384, 0, false, false),
                None
            );
            assert_eq!(
                IntelUmaProfile::decide(vendor, Some(0x5917), 16384, 0, true, false),
                None
            );
        }
    }

    #[test]
    fn high_ram_or_discrete_vram_keeps_upstream_defaults_unless_forced() {
        assert_eq!(
            IntelUmaProfile::decide(Some(0x8086), Some(0x56A0), 32768, 16384, false, false),
            None
        );
        assert_eq!(
            IntelUmaProfile::decide(Some(0x8086), Some(0x56A0), 16384, 8192, false, false),
            None
        );
        assert_eq!(
            IntelUmaProfile::decide(Some(0x8086), Some(0x5917), 16384, 0, false, true),
            None
        );
        let forced =
            IntelUmaProfile::decide(Some(0x8086), Some(0x56A0), 32768, 16384, true, false).unwrap();
        assert_eq!(forced.tier, IntelTier::Arc);
        assert!(forced.forced);
    }

    #[test]
    fn tiers_scale_from_uhd_620_to_arc_and_fit_the_12_gib_envelope() {
        let mut previous = 0;
        for (device, expected) in [
            (0x5917, IntelTier::Uhd620),
            (0x3E92, IntelTier::Uhd6xx),
            (0x9A49, IntelTier::Uhd7xx),
            (0xA7A0, IntelTier::IrisXe),
            (0x56A0, IntelTier::Arc),
            (0xDEAD_BEEF, IntelTier::Generic),
        ] {
            let p = IntelUmaProfile::decide(Some(0x8086), Some(device), 16384, 0, false, false)
                .unwrap();
            assert_eq!(p.tier, expected, "device {device:#x}");
            assert!(p.card_budget_mb <= TARGET_RAM_BUDGET_MIB / 2);
            assert!(p.stream_budget_mb <= p.card_budget_mb);
            if expected != IntelTier::Generic {
                assert!(p.stream_budget_mb >= previous);
                previous = p.stream_budget_mb;
            }
        }
    }

    #[test]
    fn eight_gib_hosts_get_a_smaller_budget() {
        let low =
            IntelUmaProfile::decide(Some(0x8086), Some(0x5917), 8192, 0, false, false).unwrap();
        let normal =
            IntelUmaProfile::decide(Some(0x8086), Some(0x5917), 16384, 0, false, false).unwrap();
        assert!(low.stream_budget_mb < normal.stream_budget_mb);
        assert!(low.card_budget_mb < normal.card_budget_mb);
    }

    #[test]
    fn explicit_environment_or_launcher_values_are_never_overwritten() {
        let p =
            IntelUmaProfile::decide(Some(0x8086), Some(0x5917), 16384, 0, false, false).unwrap();
        let mut env = env_map(&[
            ("LARP_PREWARM_TIER", "full"),
            ("LARP_INFLATE_CACHE_MB", "192"),
            ("LARP_UPSCALER", "xess"),
            ("LARP_RESOLUTION", "1080p"),
        ]);
        let read = env.clone();
        let applied = p.apply(
            |k| read.get(k).cloned(),
            |k, v| {
                env.insert(k.to_owned(), v.to_owned());
            },
        );
        assert!(applied.iter().all(|(k, _)| !matches!(
            *k,
            "LARP_PREWARM_TIER" | "LARP_INFLATE_CACHE_MB" | "LARP_UPSCALER" | "LARP_RESOLUTION"
        )));
        assert_eq!(env["LARP_PREWARM_TIER"], "full");
        assert_eq!(env["LARP_INFLATE_CACHE_MB"], "192");
        assert_eq!(env["LARP_UPSCALER"], "xess");
        assert_eq!(env["LARP_RESOLUTION"], "1080p");
        assert_eq!(env["LARP_PRELOAD_THREADS"], "2");
    }

    #[test]
    fn graphics_defaults_can_be_skipped_without_losing_ram_defaults() {
        let p =
            IntelUmaProfile::decide(Some(0x8086), Some(0x5917), 16384, 0, false, false).unwrap();
        let mut env = env_map(&[("LARP_INTEL_UMA_SKIP_GRAPHICS", "1")]);
        let read = env.clone();
        let applied = p.apply(
            |k| read.get(k).cloned(),
            |k, v| {
                env.insert(k.to_owned(), v.to_owned());
            },
        );
        assert!(
            !applied
                .iter()
                .any(|(k, _)| k.starts_with("LARP_UPSCALER") || *k == "LARP_RESOLUTION")
        );
        assert!(applied.iter().any(|(k, _)| *k == "LARP_PREWARM_TIER"));
    }

    #[test]
    fn profile_switch_parsing() {
        assert_eq!(parse_profile_switch(None), (false, false));
        assert_eq!(parse_profile_switch(Some(" 0 ")), (false, true));
        assert_eq!(parse_profile_switch(Some("off")), (false, true));
        assert_eq!(parse_profile_switch(Some("1")), (true, false));
        assert_eq!(parse_profile_switch(Some("yes")), (true, false));
        assert_eq!(parse_profile_switch(Some("maybe")), (false, false));
    }

    #[test]
    fn americas_launcher_config_files_follow_the_cnf_contract() {
        let mut root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        for _ in 0..5 {
            if root.join("americas-launcher/runner/options.ini").is_file() {
                break;
            }
            root.pop();
        }
        assert!(root.join("americas-launcher/runner/options.ini").is_file());
        let root = root.join("americas-launcher");
        let options = std::fs::read_to_string(root.join("runner/options.ini")).unwrap();
        let mut keys = Vec::new();
        for line in options.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
                continue;
            }
            assert!(
                !trimmed.starts_with('['),
                "Americas Launcher CnfLaunchOptions ignores sections"
            );
            let (key, rest) = trimmed.split_once('=').expect("key = value");
            let key = key.trim();
            assert!(
                key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "{key}"
            );
            assert!(
                rest.contains(';'),
                "each options.ini key needs a value list comment: {key}"
            );
            keys.push(key);
        }
        for required in ["frame_rate", "stream_budget", "low_memory", "resolution"] {
            assert!(
                keys.contains(&required),
                "missing {required} in options.ini"
            );
        }

        let env_path = root.join("runner/env.ini");
        let env_text = std::fs::read_to_string(&env_path).unwrap();
        let mut env_keys = Vec::new();
        for line in env_text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
                continue;
            }
            let (key, _) = trimmed.split_once('=').expect("NAME = value");
            let key = key.trim();
            assert!(
                key.starts_with("LARP_") || key.starts_with("MIMALLOC_"),
                "unexpected key {key}"
            );
            env_keys.push(key);
        }
        for (key, _) in MEMORY_DEFAULTS {
            assert!(env_keys.contains(key), "env.ini should document {key}");
        }

        let options_text = std::fs::read_to_string(root.join("launch-options.env")).unwrap();
        for line in options_text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
                continue;
            }
            let (key, _) = trimmed.split_once('=').expect("NAME = value");
            assert!(
                env_keys.iter().any(|k| *k == key.trim()),
                "launch-options.env key {} is not in env.ini",
                key.trim()
            );
        }

        // Americas Launcher's LarpCityBuild.InstalledPlatform reads only the first line
        // of BUILD.txt and matches whole-word Linux / NVIDIA / AMD / Arc tokens.
        let build = std::fs::read_to_string(root.join("runner/BUILD.txt")).unwrap();
        let first = build
            .lines()
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        assert!(first.contains("arc"));
        assert!(!first.contains("linux") && !first.contains("nvidia") && !first.contains("amd"));
    }
}
