// weather.rs — weather chain (UQTN vessel, weather bindings).
//
// Port of the weather-cron bindings as rewritten Sep 30, 2026
// (calculator-first rebuild, temporal_math_work_2026-09-29.md):
// points = trailing scales 1h/3h/6h/12h/24h of raw obs; per-scale
// INTERPRETIVE M/E/R (moisture 1/(1+depression), thermal (T-15)/25,
// cap ((P-1000)/30 + dep/10)/2); no-forecast-text rule kept.
//
// The Oct 26, 2026 ~14:14 CDT new-system snapshot used GIVEN bindings:
// M = pressure (inHg), E = wind (kt), R = temp (degC), giving recorded
// MERs KMFE 20.99, KHRL 34.83, KBRO 33.38. Those MERs are carried as
// RECORDED values (framework::SNAPSHOT_14_14), not recomputed here from
// the obs lines — the obs lines as logged do not reproduce them exactly
// (different pull times), and recomputing would invent a match.
//
// Zoom Earth rule (his ruling Oct 25, 2026): used EVERY time you look at
// weather, with FULL analysis of everything on it — not anchors only;
// side-by-side with the METAR vessel read; never rewrites a
// pre-registered test.
//
// Live METAR fetch: NOT IMPLEMENTED in this build (no socket; local-only
// stance). Pure bindings below; feed data in from outside.

// TAGGING: GIVEN bindings (14:14 snapshot) / INTERPRETIVE per-scale
// bindings (Sep 30 rebuild) / OUTSIDE SCIENCE: METAR observation format.

/// Trailing scales probed simultaneously (hours).
pub const SCALES_HOURS: [u32; 5] = [1, 3, 6, 12, 24];

/// MER for one point (kept from the Part 1 stub). None when R <= 0.
pub fn bind(m: f64, e: f64, r: f64) -> Option<f64> {
    if r <= 0.0 {
        return None;
    }
    Some(m * e / r)
}

/// GIVEN bindings (Oct 26, 2026 ~14:14 CDT snapshot): M = pressure inHg,
/// E = wind kt, R = temp degC. Returns MER or None when R <= 0.
pub fn snapshot_mer(pressure_inhg: f64, wind_kt: f64, temp_c: f64) -> Option<f64> {
    crate::framework::mer(pressure_inhg, wind_kt, temp_c)
}

/// INTERPRETIVE per-scale M/E/R (Sep 30, 2026 rebuild). depression =
/// dewpoint depression; t_c = temperature degC; pressure_hpa in hPa.
pub fn scale_mer(depression: f64, t_c: f64, pressure_hpa: f64) -> (f64, f64, f64) {
    let m = 1.0 / (1.0 + depression);
    let e = (t_c - 15.0) / 25.0;
    let r = ((pressure_hpa - 1000.0) / 30.0 + depression / 10.0) / 2.0;
    (m, e, r)
}

/// Recorded Oct 26, 2026 ~14:14 CDT station obs (one line per chain).
/// BIKF anchor not via NWS (Iceland, expected).
pub const SNAPSHOT_STATIONS: &[(&str, f64, f64, f64, &str)] = &[
    // (station, temp_c, pressure_inhg, wind_kt, conditions)
    ("KMFE", 31.0, 30.10, 22.0, "Mostly Cloudy"),
    ("KHRL", 28.0, 30.10, 32.0, "Mostly Cloudy"),
    ("KBRO", 26.0, 30.10, 29.0, "Light Rain, gust 43 kt"),
    ("BIKF", 2.0, 29.06, 7.0, "FEW/BKN, Q0980 (midday METAR, not via NWS)"),
];

/// Live METAR fetch is NOT IMPLEMENTED in this std-only local build.
pub fn fetch_metar(_station: &str) -> Result<String, &'static str> {
    Err("live METAR fetch not implemented in this build (no socket; local-only)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_bindings_compute() {
        // Binding shape only — snapshot MERs are recorded, not recomputed.
        assert!((snapshot_mer(30.10, 22.0, 31.0).unwrap() - 30.10 * 22.0 / 31.0).abs() < 1e-9);
        assert_eq!(snapshot_mer(30.0, 10.0, 0.0), None);
        assert_eq!(bind(2.0, 3.0, 0.0), None);
    }

    #[test]
    fn scale_mer_shape() {
        let (m, e, r) = scale_mer(5.0, 30.0, 1010.0);
        assert!((m - 1.0 / 6.0).abs() < 1e-12);
        assert!((e - 0.6).abs() < 1e-12);
        assert!((r - ((10.0 / 30.0 + 0.5) / 2.0)).abs() < 1e-12);
    }
}
