// attention.rs — attention chain (UQTN vessel, attention bindings).
//
// Port of attention_navigator.py (PAPER ONLY). Topics probed
// simultaneously; windows [3, 7, 14, 30] days. Claim: trailing-7d
// attention share of the named topic, direction from the vessel's
// velocity sign; flat (equal) counts as MISS per the navigator's own
// falsification rule (claim_scorer.py verdict_attention). Horizon 7d.
//
// The electron-hydrodynamics leg has been thin / DEGRADED; the Dirac
// fluid internet draft (framework::DIRAC_FLUID_INTERNET, Oct 30, 2026)
// proposes a candidate model for it — INTERPRETIVE, not canon.
//
// Live Wikimedia/Google News fetches: NOT IMPLEMENTED in this build (no
// socket; local-only stance). Pure bindings + verdict below.

// TAGGING: INTERPRETIVE bindings / OUTSIDE SCIENCE: wiki pageviews, news counts.

/// Trailing windows probed simultaneously (days).
pub const WINDOWS: [u32; 4] = [3, 7, 14, 30];

/// Topics: (label, Wikipedia article or None, news query).
pub const TOPICS: &[(&str, Option<&str>, &str)] = &[
    ("quantum computing", Some("Quantum_computing"), "quantum computing"),
    ("nanofabrication", Some("Nanotechnology"), "nanofabrication"),
    ("Dirac/graphene materials", Some("Graphene"), "graphene"),
    ("AI hardware", Some("AI_accelerator"), "AI accelerator"),
    (
        "electron hydrodynamics",
        None,
        "electron hydrodynamics",
    ),
];

/// Attention share (kept from the Part 1 stub). None when total <= 0.
pub fn share(count: f64, total: f64) -> Option<f64> {
    if total <= 0.0 {
        None
    } else {
        Some(count / total)
    }
}

/// INTERPRETIVE M/E/R bindings on a daily-count series (scale-free).
/// M: attention mass — trailing-14d level relative to own baseline
/// (max(0.1, m14/mbase)). E: attention velocity — strongest |z| across
/// simultaneous windows (max(0.05, |zbest|) when ok). R: topic dispersion
/// — coefficient of variation resists clean reads (max(0.05, 1+cv)).
/// thin = mean(series) < 1.0. Returns (M, E, R, zbest, best_window, thin).
pub fn bind_topic(series: &[f64]) -> (f64, f64, f64, f64, u32, bool) {
    let n = series.len();
    let m14 = if n >= 14 {
        crate::framework::mean(&series[n - 14..])
    } else {
        crate::framework::mean(series)
    };
    let mbase = crate::framework::mean(series);
    let m = if mbase > 0.0 {
        (m14 / mbase).max(0.1)
    } else {
        0.1
    };
    let mut best_z = 0.0f64;
    let mut best_w = WINDOWS[0];
    let mut best_ok = false;
    for w in WINDOWS {
        let (z, ok) = crate::framework::window_z(series, w as usize, 45);
        if ok && (!best_ok || z.abs() > best_z.abs()) {
            best_z = z;
            best_w = w;
            best_ok = true;
        }
    }
    let e = if best_ok { best_z.abs().max(0.05) } else { 0.05 };
    let tail = if n >= 30 { &series[n - 30..] } else { series };
    let tail_mean = crate::framework::mean(tail);
    let cv = if tail_mean > 0.0 {
        crate::framework::stdev(tail) / tail_mean
    } else {
        0.0
    };
    let r = (1.0 + cv).max(0.05);
    let thin = crate::framework::mean(series) < 1.0;
    (m, e, r, best_z, best_w, thin)
}

/// Pure scoring rule (claim_scorer.py verdict_attention): trailing-7d
/// attention share of the named topic, direction from the vessel's
/// velocity sign. Flat (equal) counts as MISS. None when either share is
/// unknown (UNVERIFIABLE).
pub fn verdict_attention(
    direction: &str,
    share_at_run: Option<f64>,
    share_now: Option<f64>,
) -> Option<&'static str> {
    let at_run = share_at_run?;
    let now = share_now?;
    Some(match direction {
        "rises" => {
            if now > at_run {
                "HIT"
            } else {
                "MISS"
            }
        }
        _ => {
            if now < at_run {
                "HIT"
            } else {
                "MISS"
            }
        }
    })
}

/// Live wiki/news fetches are NOT IMPLEMENTED in this build.
pub fn fetch_wiki_daily(_article: &str) -> Result<String, &'static str> {
    Err("live wiki fetch not implemented in this build (no socket; local-only)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_carried() {
        assert_eq!(TOPICS.len(), 5);
        assert_eq!(TOPICS[4].0, "electron hydrodynamics");
        assert_eq!(TOPICS[4].1, None); // no wiki article — thin leg
    }

    #[test]
    fn bind_topic_shape() {
        // Flat series: M=1, E=0.05 (no z), R=1, thin=false.
        let flat = vec![10.0; 60];
        let (m, e, r, _, _, thin) = bind_topic(&flat);
        assert!((m - 1.0).abs() < 1e-12);
        assert!((e - 0.05).abs() < 1e-12);
        assert!((r - 1.0).abs() < 1e-12);
        assert!(!thin);
        // Thin series: mean < 1.
        let thin_series = vec![0.5; 60];
        assert!(bind_topic(&thin_series).5);
        assert_eq!(share(3.0, 12.0), Some(0.25));
        assert_eq!(share(3.0, 0.0), None);
    }

    #[test]
    fn verdict_attention_rules() {
        assert_eq!(
            verdict_attention("rises", Some(0.2), Some(0.3)),
            Some("HIT")
        );
        assert_eq!(
            verdict_attention("rises", Some(0.3), Some(0.3)),
            Some("MISS")
        ); // flat counts as MISS
        assert_eq!(
            verdict_attention("falls", Some(0.3), Some(0.2)),
            Some("HIT")
        );
        assert_eq!(verdict_attention("rises", None, Some(0.3)), None);
    }
}
