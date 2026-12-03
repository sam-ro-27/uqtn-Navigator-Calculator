// breakthroughs.rs — breakthrough chain (UQTN vessel, publication counts).
//
// Port of breakthrough_navigator.py v2 (PAPER ONLY). SOURCE ORDER v2
// (2026-11-03, user's order — "find another route"):
//   LAYER 1 — Crossref FIRST: journal articles, worldwide, rows=0
//             date-window counts (7d/14d/30d/90d). No paging, so no
//             arXiv-style paging 429.
//   LAYER 2 — arXiv SECOND, preprint-only fallback, per domain, ONLY for
//             domains where Crossref failed.
//   LAYER 3 — ScienceDaily RSS THIRD, news pickup only (level, not
//             velocity). A news-leg failure is DEGRADED, never fatal.
//   DROPPED as a primary: Semantic Scholar (keyless API returned 429 on
//             2026-11-03 testing). Phys.org RSS (400/404 on 2026-11-03).
//   STOP RULE: on a 429 from any source, stop calling that source (no
//             hammering, no retry loop on 429). If ALL count layers fail
//             for ALL domains, exit FAILED with no invented outlook.
//
// CORRECTION to the Part 1 stub: the stub listed SOURCE_ORDER as
// ["crossref", "semantic_scholar", "arxiv", "rss_backups"]. That was the
// v1 order; v2 (Nov 3, 2026) dropped Semantic Scholar as a primary and
// made arXiv the per-domain fallback. The v2 order below is correct.
//
// Bindings (INTERPRETIVE, counts-only Crossref data):
//   M = log(1 + c30) — mass: publication mass, 30d
//   E = |rate7 - rate30| / (rate30 + 0.5) — energy: velocity deviation
//   R = 1 + norm_entropy(window increments) — resistance: dispersion of
//       activity across disjoint windows 0-7d / 7-14d / 14-30d / 30-90d
//       (1 = all activity in one window, 2 = evenly spread)
// CONCENTRATION* = HHI of those same window increments (1 = monoculture).
//
// The scorer's old claims were baselined on arXiv, so the scorer must keep
// reading arXiv for those claims — NOT Crossref, whose counts are a
// different scale (claim_scorer.py compatibility note).
//
// Live Crossref/arXiv/RSS fetches: NOT IMPLEMENTED in this build (no
// socket; local-only stance). Pure bindings + verdict below.

// TAGGING: GIVEN source order (his Nov 3 order) / INTERPRETIVE bindings.

/// Source order v2 (corrects the Part 1 stub's v1 order).
pub const SOURCE_ORDER: [&str; 3] = ["crossref", "arxiv", "sciencedaily_rss"];

/// Six domains probed simultaneously (Crossref query, arXiv category,
/// news keywords).
pub const DOMAINS: &[(&str, &str, &str, &str, &[&str])] = &[
    (
        "quantum_computing",
        "Quantum computing",
        "quantum computing",
        "quant-ph",
        &["quantum"],
    ),
    (
        "nanofab_semi",
        "Nanofabrication / semiconductors",
        "semiconductor nanofabrication",
        "cond-mat.mes-hall",
        &["semiconductor", "transistor", "nanofab", "chip fabrication"],
    ),
    (
        "condensed_matter",
        "Condensed matter",
        "condensed matter graphene",
        "cond-mat.str-el",
        &["superconduct", "graphene", "topological"],
    ),
    (
        "ai_models",
        "AI models / agents",
        "AI agent",
        "cs.AI",
        &["AI model", "foundation model", "language model", "AI agent"],
    ),
    (
        "ai_hardware",
        "AI hardware",
        "AI chip neuromorphic",
        "cs.AR",
        &["AI chip", "accelerator", "neuromorphic", "NPU"],
    ),
    (
        "energy",
        "Energy",
        "battery fusion solar",
        "physics.app-ph",
        &["battery", "fusion", "solar cell", "perovskite"],
    ),
];

/// Windows (days) for count layers.
pub const WINDOWS: [u32; 4] = [7, 14, 30, 90];

/// Normalized Shannon entropy of the disjoint window increments
/// (0-7d, 7-14d, 14-30d, 30-90d). 0 = all in one window, 1 = even spread.
pub fn norm_entropy_increments(counts: (u32, u32, u32, u32)) -> f64 {
    let (c7, c14, c30, c90) = (
        counts.0 as f64,
        counts.1 as f64,
        counts.2 as f64,
        counts.3 as f64,
    );
    let inc = [
        c7,
        (c14 - c7).max(0.0),
        (c30 - c14).max(0.0),
        (c90 - c30).max(0.0),
    ];
    let tot: f64 = inc.iter().sum();
    if tot == 0.0 || inc.iter().filter(|x| **x > 0.0).count() < 2 {
        return 0.0;
    }
    let h: f64 = -inc
        .iter()
        .filter(|x| **x > 0.0)
        .map(|n| (n / tot) * (n / tot).ln())
        .sum::<f64>();
    h / (inc.len() as f64).ln()
}

/// INTERPRETIVE vessel bindings from window counts (c7, c14, c30, c90).
/// Returns (M, E, R).
pub fn vessel_bindings(counts: (u32, u32, u32, u32)) -> (f64, f64, f64) {
    let (c7, _c14, c30, _c90) = (
        counts.0 as f64,
        counts.1 as f64,
        counts.2 as f64,
        counts.3 as f64,
    );
    let rate7 = c7 / 7.0;
    let rate30 = c30 / 30.0;
    let m = (1.0 + c30).ln();
    let e = (rate7 - rate30).abs() / (rate30 + 0.5);
    let r = 1.0 + norm_entropy_increments(counts);
    (m, e, r)
}

/// Velocity*: 7d rate vs trailing-90d baseline. Acceleration*: (c7 -
/// prior-7d) / (prior-7d + 1). Concentration*: HHI of window increments.
pub fn overlay_metrics(counts: (u32, u32, u32, u32)) -> (Option<f64>, f64, f64) {
    let (c7, c14, c30, c90) = (
        counts.0 as f64,
        counts.1 as f64,
        counts.2 as f64,
        counts.3 as f64,
    );
    let base90 = if c90 > 0.0 { Some(c90 / 90.0) } else { None };
    let vel = base90.map(|b| (c7 / 7.0) / b);
    let c_prior7 = c14 - c7;
    let acc = (c7 - c_prior7) / (c_prior7 + 1.0);
    let inc = [
        c7,
        (c14 - c7).max(0.0),
        (c30 - c14).max(0.0),
        (c90 - c30).max(0.0),
    ];
    let tot: f64 = inc.iter().sum::<f64>().max(1.0);
    let hhi: f64 = inc.iter().map(|n| (n / tot).powi(2)).sum();
    (vel, acc, hhi)
}

/// Pure scoring rule (claim_scorer.py verdict_breakthrough): current 7d
/// announcement rate vs the claim's trailing-90d baseline. None when the
/// baseline is unknown (UNVERIFIABLE).
pub fn verdict_breakthrough(
    baseline_value: Option<f64>,
    rate7_now: Option<f64>,
) -> Option<&'static str> {
    let base = baseline_value?;
    let rate = rate7_now?;
    Some(if rate > base { "HIT" } else { "MISS" })
}

/// Live source fetches are NOT IMPLEMENTED in this build.
pub fn fetch_counts(_domain: &str) -> Result<String, &'static str> {
    Err("live Crossref/arXiv fetch not implemented in this build (no socket; local-only)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_order_v2_corrects_stub() {
        assert_eq!(SOURCE_ORDER, ["crossref", "arxiv", "sciencedaily_rss"]);
        assert_eq!(DOMAINS.len(), 6);
        assert_eq!(DOMAINS[0].0, "quantum_computing");
        assert_eq!(DOMAINS[4].3, "cs.AR");
    }

    #[test]
    fn norm_entropy_bounds() {
        // All activity in one window -> 0.
        assert!((norm_entropy_increments((10, 10, 10, 10)) - 0.0).abs() < 1e-12);
        // Even spread across 4 windows -> 1.
        assert!((norm_entropy_increments((10, 20, 30, 40)) - 1.0).abs() < 1e-9);
        // Empty -> 0.
        assert!((norm_entropy_increments((0, 0, 0, 0)) - 0.0).abs() < 1e-12);
    }

    #[test]
    fn vessel_bindings_shape() {
        let (m, e, r) = vessel_bindings((70, 140, 300, 900));
        assert!((m - (301.0f64).ln()).abs() < 1e-12);
        assert!((e - (10.0f64 - 10.0).abs() / 10.5).abs() < 1e-12);
        assert!(r >= 1.0 && r <= 2.0);
    }

    #[test]
    fn verdict_breakthrough_rules() {
        assert_eq!(
            verdict_breakthrough(Some(10.0), Some(12.0)),
            Some("HIT")
        );
        assert_eq!(
            verdict_breakthrough(Some(10.0), Some(9.0)),
            Some("MISS")
        );
        assert_eq!(verdict_breakthrough(None, Some(9.0)), None);
    }
}
