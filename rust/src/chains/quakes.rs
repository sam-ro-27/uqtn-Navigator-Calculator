// quakes.rs — earthquake chain (UQTN vessel, quake bindings).
//
// Port of the earthquake-cron bindings as rewritten Sep 30, 2026
// (calculator-first rebuild): in_ring() filter RESTORED verbatim; points
// = trailing scales 24h/48h/7d/14d/30d of the USGS raw catalog;
// per-scale INTERPRETIVE M/E/R (mass n/(2*base), energy maxmag/7,
// resistance 10/(n+10)); EMIT->YES, HOLD->NO.
//
// Cluster method + quake tiers (user GIVEN Oct 1, 2026; tiers his rulings
// Oct 24-25, 2026): scan smaller clusters first, then bigger ones;
// aftershocks are distinct from trigger earthquakes. Read ALL magnitudes
// 0-9/10 side-by-side — Tier 1 = 0-3.4, Tier 2 = 3.5-5.1, Tier 3 =
// 5.2-10.0. Tier 3 claim (his ruling Oct 31, 2026): any M5.2+ anywhere
// across all four rings, not just the weakest ring. Forward-only unless
// he orders a rescore.
//
// Seismology integration (Oct 28, 2026) is INTERPRETIVE, awaiting his
// ruling — see framework::SEISMOLOGY_INTEGRATION.
//
// Live USGS fetch: NOT IMPLEMENTED in this build (no socket; local-only
// stance). Pure bindings below; feed catalog data in from outside.

// TAGGING: GIVEN tiers/rings/cluster method / INTERPRETIVE per-scale M/E/R.

/// The four earthquake rings (framework::EARTHQUAKE_RINGS) + UNASSIGNED
/// (events matching no ring filter, first-match sort).
pub const RINGS: &[&str] = &[
    "Ring of Fire",
    "Dragon Ring",
    "North Pole ring",
    "South Pole ring",
    "UNASSIGNED",
];

/// Trailing scales probed simultaneously (hours).
pub const SCALES_HOURS: [u64; 5] = [24, 48, 168, 336, 720];

/// Ring of Fire lat/lon box (kept from the Part 1 stub — the ROF filter
/// as ported; the other rings' coordinate filters are not in the stub and
/// are NOT invented here: Dragon Ring boundaries are TBD by his ruling).
pub fn in_ring(lat: f64, lon: f64) -> bool {
    (-60.0 <= lat && lat <= 60.0 && 115.0 <= lon && lon <= 180.0)
        || (-60.0 <= lat && lat <= 65.0 && -180.0 <= lon && lon <= -70.0)
}

/// Magnitude tier (kept from the Part 1 stub; bounds as his rulings state
/// them: 1 = 0-3.4, 2 = 3.5-5.1, 3 = 5.2-10.0).
pub fn tier(mag: f64) -> u8 {
    if mag <= 3.4 {
        1
    } else if mag <= 5.1 {
        2
    } else {
        3
    }
}

/// INTERPRETIVE per-scale M/E/R (Sep 30, 2026 rebuild): mass = n/(2*base),
/// energy = maxmag/7, resistance = 10/(n+10). base = the scale's baseline
/// count. Returns (M, E, R).
pub fn scale_mer(n: f64, base: f64, maxmag: f64) -> (f64, f64, f64) {
    let m = if base > 0.0 { n / (2.0 * base) } else { 0.0 };
    let e = maxmag / 7.0;
    let r = 10.0 / (n + 10.0);
    (m, e, r)
}

/// Recorded Oct 26, 2026 ~14:14 CDT snapshot: 7d M4.5+ USGS, 182 events.
/// (ring, events, M5+ count). Fiji anchor holding: 0 events M2.5+ in a
/// 200 km circle over 7d.
pub const SNAPSHOT_7D: &[(&str, u32, u32)] = &[
    ("Ring of Fire", 128, 49),
    ("Dragon Ring", 30, 11),
    ("South Pole ring", 4, 3),
    ("North Pole ring", 0, 0),
    ("UNASSIGNED", 20, 4),
];

/// Live USGS catalog fetch is NOT IMPLEMENTED in this build.
pub fn fetch_catalog(_window_hours: u64) -> Result<String, &'static str> {
    Err("live USGS fetch not implemented in this build (no socket; local-only)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_match_his_rulings() {
        assert_eq!(tier(0.0), 1);
        assert_eq!(tier(3.4), 1);
        assert_eq!(tier(3.5), 2);
        assert_eq!(tier(5.1), 2);
        assert_eq!(tier(5.2), 3);
        assert_eq!(tier(9.0), 3);
    }

    #[test]
    fn scale_mer_shape() {
        let (m, e, r) = scale_mer(20.0, 10.0, 5.6);
        assert!((m - 1.0).abs() < 1e-12);
        assert!((e - 0.8).abs() < 1e-12);
        assert!((r - 10.0 / 30.0).abs() < 1e-12);
    }

    #[test]
    fn snapshot_counts_add_up() {
        let total: u32 = SNAPSHOT_7D.iter().map(|(_, n, _)| n).sum();
        assert_eq!(total, 182);
    }
}
