// space.rs — space chain (UQTN vessel, solar bindings).
//
// Port of space_navigator.py (PAPER ONLY). Windows [1, 3, 7, 27] days,
// probed simultaneously. Claims are event-occurrence claims on a fixed
// 72h window ("an M+ flare occurs" / "quiet"), so the scorer grades only
// claims whose 72h window has fully closed (claim_scorer.py).
//
// M_FLARE = 1.0e-5 W/m^2, GOES 0.1-0.8nm peak flux: M-class threshold
// [GIVEN]. CLAIM_HOURS = 72.
//
// Live SWPC GOES/Kp fetches: NOT IMPLEMENTED in this build (no socket;
// local-only stance). Pure bindings + verdict below; feed data in.

// TAGGING: GIVEN M_FLARE / INTERPRETIVE composite + E/R bindings.

/// Trailing windows probed simultaneously (days).
pub const WINDOWS: [u32; 4] = [1, 3, 7, 27];

/// M-class flare threshold, W/m^2, GOES 0.1-0.8nm peak flux. GIVEN.
pub const M_FLARE: f64 = 1.0e-5;

/// Claim horizon, hours. The scorer grades only closed windows.
pub const CLAIM_HOURS: u64 = 72;

/// Quiet when the peak flux is below the M-class line (kept from the
/// Part 1 stub).
pub fn is_quiet(peak_flux: f64) -> bool {
    peak_flux < M_FLARE
}

/// NOAA G-scale (space_navigator.py G_SCALE).
pub const G_SCALE: &[(f64, &str)] = &[
    (9.0, "G5 Extreme"),
    (8.0, "G4 Severe"),
    (7.0, "G3 Strong"),
    (6.0, "G2 Moderate"),
    (5.0, "G1 Minor"),
];

/// G label for a Kp value; "below storm" under 5.
pub fn g_label(kp: f64) -> &'static str {
    for (thr, name) in G_SCALE {
        if kp >= *thr {
            return name;
        }
    }
    "below storm"
}

/// Daily composite solar-activity index 0..1 [INTERPRETIVE].
/// xray_norm maps log10 flux 1e-8 (A-class background) .. 1e-5 (M-flare)
/// onto 0..1; kp_norm = Kp/9. Flare-weighted 0.6/0.4 because the scored
/// claim is on the flare leg (the driver); Kp is the response.
pub fn composite(xray_max: Option<f64>, kp_max: Option<f64>) -> f64 {
    let xn = match xray_max {
        Some(x) => ((x.log10() + 8.0) / 3.0).clamp(0.0, 1.0),
        None => 0.0,
    };
    let kn = match kp_max {
        Some(k) => (k / 9.0).clamp(0.0, 1.0),
        None => 0.0,
    };
    0.6 * xn + 0.4 * kn
}

/// INTERPRETIVE E/R bindings on a trailing window of the composite.
/// E: breakout amplitude (max-mean)/mean (peakiness). R: 1 + coefficient
/// of variation (noisy windows resist clean reads). M is set by the
/// caller against the longest covered baseline.
/// Returns (E, R, mean, max, n).
pub fn bind_window(days: &[(Option<f64>, Option<f64>)]) -> (f64, f64, f64, f64, usize) {
    let vals: Vec<f64> = days.iter().map(|(x, k)| composite(*x, *k)).collect();
    if vals.is_empty() {
        return (0.05, 1.0, 0.0, 0.0, 0);
    }
    let m = crate::framework::mean(&vals);
    let max = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let e = ((max - m) / (m + 0.05)).max(0.05);
    let r = 1.0
        + if m > 0.0 {
            crate::framework::stdev(&vals) / m
        } else {
            0.0
        };
    (e, r, m, max, vals.len())
}

/// Pure scoring rule (claim_scorer.py verdict_space): any GOES 0.1-0.8nm
/// peak flux >= M_FLARE inside the closed 72h window. EMIT claims the
/// event; HOLD claims quiet. None when max_flux is unknown (UNVERIFIABLE).
pub fn verdict_space(gate: &str, max_flux: Option<f64>) -> Option<&'static str> {
    let flux = max_flux?;
    let hit = flux >= M_FLARE;
    Some(match gate {
        "EMIT" => {
            if hit {
                "HIT"
            } else {
                "MISS"
            }
        }
        _ => {
            if !hit {
                "HIT"
            } else {
                "MISS"
            }
        }
    })
}

/// Live SWPC fetch is NOT IMPLEMENTED in this build.
pub fn fetch_xray() -> Result<String, &'static str> {
    Err("live SWPC fetch not implemented in this build (no socket; local-only)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flare_threshold_given() {
        assert!((M_FLARE - 1.0e-5).abs() < 1e-12);
        assert!(is_quiet(1.15e-6)); // Oct 26 14:14 pull: C1.15 class
        assert!(!is_quiet(3.60e-5)); // Nov 5 flare peak: M3.6 class
        assert_eq!(CLAIM_HOURS, 72);
    }

    #[test]
    fn composite_shape() {
        // A-class background 1e-8, Kp 0 -> 0. M-flare 1e-5, Kp 9 -> 1.
        assert!((composite(Some(1e-8), Some(0.0)) - 0.0).abs() < 1e-12);
        assert!((composite(Some(1e-5), Some(9.0)) - 1.0).abs() < 1e-12);
        // C1.15 (1.15e-6), Kp 5.33 (Nov 8 morning read): xn = (log10(1.15e-6)+8)/3.
        let c = composite(Some(1.15e-6), Some(5.33));
        assert!(c > 0.0 && c < 1.0);
    }

    #[test]
    fn verdict_space_rules() {
        assert_eq!(verdict_space("EMIT", Some(3.60e-5)), Some("HIT"));
        assert_eq!(verdict_space("EMIT", Some(1.15e-6)), Some("MISS"));
        assert_eq!(verdict_space("HOLD", Some(1.15e-6)), Some("HIT"));
        assert_eq!(verdict_space("HOLD", Some(3.60e-5)), Some("MISS"));
        assert_eq!(verdict_space("EMIT", None), None);
        assert_eq!(g_label(5.33), "G1 Minor");
        assert_eq!(g_label(2.0), "below storm");
    }
}
