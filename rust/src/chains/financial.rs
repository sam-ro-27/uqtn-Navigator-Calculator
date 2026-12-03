// financial.rs — financial chain (UQTN vessel, market bindings).
//
// Port of financial_navigator.py (stdlib only, PAPER ONLY — no orders, no
// brokerage, no money). Phase 1: VESSEL (calculator first, his Sep-30
// ruling). Phase 2: OVERLAY (his GIVEN Business Logic Core + Accounting
// Fundamentals, INTERPRETIVE mappings onto market data; user permits
// "overlay"). Phase 3: READBACK (outlook; never overrides Phase 1).
//
// Real-economy prices category (his order, Oct 25, 2026): housing prices
// AND grocery prices, read side by side via FRED (keyless graph CSV),
// never collapsed into one number. Monthly series — values update on
// release, not intraday. UNVERIFIED when the source is unreachable.
// Grocery series corrected Oct 25, 2026: CPIUFDSL is food OVERALL, not
// food at home — food-at-home is CUSR0000SAF11.
//
// Live Yahoo/FRED/Wikimedia fetches: NOT IMPLEMENTED in this build (no
// socket; local-only stance). Pure bindings + overlay below; feed market
// data in from outside.

// TAGGING: GIVEN Business Logic Core / INTERPRETIVE bindings + layers /
// OUTSIDE SCIENCE: Yahoo/FRED series ids, log returns, z-scores.

/// Trailing windows probed simultaneously (days).
pub const WINDOWS: [u32; 5] = [1, 3, 7, 14, 30];

/// Flow direction (kept from the Part 1 stub).
pub fn flow_direction(flow: f64) -> &'static str {
    if flow < 0.0 {
        "out"
    } else if flow > 0.0 {
        "in"
    } else {
        "flat"
    }
}

/// INTERPRETIVE vessel bindings per window (financial_navigator.py):
/// M = max(0.1, 1 + |spy_vol_z|) — mass: participation in the move;
/// E = max(0.05, mean(|spy_vol_z|, |vix_z|)) — energy: volatility;
/// R = max(0.05, 1 + chop_z) — resistance: choppiness.
pub fn vessel_bindings(spy_vol_z: f64, vix_z: f64, chop_z: f64) -> (f64, f64, f64) {
    let m = (1.0 + spy_vol_z.abs()).max(0.1);
    let e = ((spy_vol_z.abs() + vix_z.abs()) / 2.0).max(0.05);
    let r = (1.0 + chop_z).max(0.05);
    (m, e, r)
}

/// Business Logic Core overlay (his GIVEN core; mappings INTERPRETIVE).
/// notionals = close x volume per day; rets = daily log returns.
/// Returns (notional, flow, roi_star, balance, liquidity, solvency,
/// net_margin, cagr). balance-sheet ratios (current/debt-to-equity on
/// books), EPS, P/E, EV, DSO, turnover: N/A to index price data
/// [honest null].
pub fn business_overlay(
    closes: &[f64],
    volumes: &[f64],
    rets: &[f64],
    window_days: f64,
) -> Option<(f64, f64, f64, f64, f64, f64, f64, f64)> {
    if closes.len() < 2 || closes.len() != volumes.len() || rets.is_empty() {
        return None;
    }
    let n = closes.len().min(volumes.len()).min(rets.len());
    let notionals: Vec<f64> = (0..n).map(|i| closes[i] * volumes[i]).collect();
    let notional: f64 = notionals.iter().sum();
    let flow: f64 = notionals
        .iter()
        .zip(rets.iter())
        .map(|(no, r)| no * if *r >= 0.0 { 1.0 } else { -1.0 })
        .sum();
    let wret = (closes[n - 1] / closes[0]).ln();
    let wvol = crate::framework::stdev(rets) * window_days.sqrt();
    let roi_star = if wvol > 0.0 { wret.abs() / wvol } else { 0.0 };
    let up_n: f64 = notionals
        .iter()
        .zip(rets.iter())
        .filter(|(_, r)| **r >= 0.0)
        .map(|(no, _)| no)
        .sum();
    let dn_n: f64 = notionals
        .iter()
        .zip(rets.iter())
        .filter(|(_, r)| **r < 0.0)
        .map(|(no, _)| no)
        .sum();
    let balance = if notional > 0.0 {
        (up_n - dn_n) / notional
    } else {
        0.0
    };
    let liquidity = if dn_n > 0.0 { up_n / dn_n } else { f64::INFINITY };
    let solvency = if up_n > 0.0 { dn_n / up_n } else { f64::INFINITY };
    let net_margin = if up_n + dn_n > 0.0 {
        (up_n - dn_n) / (up_n + dn_n)
    } else {
        0.0
    };
    let cagr = if closes[0] > 0.0 {
        (closes[n - 1] / closes[0]).powf(365.25 / window_days) - 1.0
    } else {
        0.0
    };
    Some((
        notional, flow, roi_star, balance, liquidity, solvency, net_margin, cagr,
    ))
}

/// Physics layer (econophysics state; mappings INTERPRETIVE) on trailing
/// daily log returns. Returns (temp_star, entropy, autocorr, diffusion).
/// temp_star = annualized variance (stdev^2 * 252); entropy = Shannon
/// entropy of the return distribution over 10 bins, 0..1; autocorr =
/// lag-1 autocorrelation (<0 mean-reverting); diffusion = mean(x^2)/2.
pub fn physics_layer(rets: &[f64]) -> Option<(f64, f64, f64, f64)> {
    let r: Vec<f64> = if rets.len() >= 30 {
        rets[rets.len() - 30..].to_vec()
    } else {
        rets.to_vec()
    };
    if r.len() < 5 {
        return None;
    }
    let temp_star = crate::framework::stdev(&r).powi(2) * 252.0;
    let lo = r.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = r.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = (hi - lo).max(1e-9);
    let mut bins = [0usize; 10];
    for x in &r {
        let idx = (((x - lo) / span * 10.0) as usize).min(9);
        bins[idx] += 1;
    }
    let mut entropy = 0.0;
    for b in bins {
        if b > 0 {
            let p = b as f64 / r.len() as f64;
            entropy -= p * p.ln();
        }
    }
    entropy /= 10.0f64.ln();
    let m = crate::framework::mean(&r);
    let num: f64 = (1..r.len()).map(|i| (r[i] - m) * (r[i - 1] - m)).sum();
    let den: f64 = r.iter().map(|x| (x - m).powi(2)).sum();
    let autocorr = if den > 0.0 { num / den } else { 0.0 };
    let diffusion = r.iter().map(|x| x * x).sum::<f64>() / r.len() as f64 / 2.0;
    Some((temp_star, entropy, autocorr, diffusion))
}

/// Market regime from lag-1 autocorrelation (financial_navigator.py).
pub fn regime(autocorr: f64) -> &'static str {
    if autocorr < -0.1 {
        "MEAN-REVERTING"
    } else if autocorr > 0.1 {
        "TRENDING"
    } else {
        "RANDOM-WALK"
    }
}

/// Psychology layer (crowd fear/attention; mappings INTERPRETIVE):
/// psych = mean([vix_z] + [crowd_z if crowd_ok]); label via
/// framework::psychology_label (FEARFUL > 1.0, ELEVATED > 0.3,
/// COMPLACENT < -0.5, else NEUTRAL). crowd_z = (latest
/// "Stock_market_crash" Wikipedia views - mean(trailing)) / stdev(trailing).
pub fn psychology_layer(vix_z: f64, crowd_z: Option<f64>) -> (f64, &'static str) {
    let mut parts = vec![vix_z];
    if let Some(cz) = crowd_z {
        parts.push(cz);
    }
    let psych = crate::framework::mean(&parts);
    (psych, crate::framework::psychology_label(psych))
}

/// Real-economy prices, side by side, never merged (his Oct 25 order).
/// FRED keyless graph CSV series: housing = CSUSHPISA (Case-Shiller
/// national home price index), grocery = CUSR0000SAF11 (CPI food at home).
pub const FRED_HOUSING_SERIES: &str = "CSUSHPISA";
pub const FRED_GROCERY_SERIES: &str = "CUSR0000SAF11";

/// Percent change over `months` (None when history too short).
pub fn pct_change(rows: &[(String, f64)], months: usize) -> Option<f64> {
    if rows.len() < months + 1 {
        return None;
    }
    let old = rows[rows.len() - 1 - months].1;
    let new = rows[rows.len() - 1].1;
    if old == 0.0 {
        return None;
    }
    Some((new - old) / old * 100.0)
}

/// Live market/FRED fetches are NOT IMPLEMENTED in this build.
pub fn fetch_daily(_symbol: &str) -> Result<String, &'static str> {
    Err("live market fetch not implemented in this build (no socket; local-only)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bindings_shape() {
        let (m, e, r) = vessel_bindings(0.5, -0.3, 0.2);
        assert!((m - 1.5).abs() < 1e-12);
        assert!((e - 0.4).abs() < 1e-12);
        assert!((r - 1.2).abs() < 1e-12);
        // Floors hold.
        let (m2, e2, r2) = vessel_bindings(0.0, 0.0, -5.0);
        assert!((m2 - 1.0).abs() < 1e-12);
        assert!((e2 - 0.05).abs() < 1e-12);
        assert!((r2 - 0.05).abs() < 1e-12);
    }

    #[test]
    fn psychology_labels_match_script() {
        assert_eq!(psychology_layer(2.16, Some(0.0)).1, "FEARFUL");
        assert_eq!(psychology_layer(-0.12, None).1, "NEUTRAL");
        assert_eq!(psychology_layer(0.63, None).1, "ELEVATED");
        assert_eq!(psychology_layer(-0.95, None).1, "COMPLACENT");
    }

    #[test]
    fn physics_layer_shape() {
        let rets = vec![0.01, -0.02, 0.015, -0.005, 0.02, -0.01, 0.005, 0.012];
        let (t, e, a, d) = physics_layer(&rets).unwrap();
        assert!(t > 0.0 && e >= 0.0 && e <= 1.0 && d > 0.0);
        assert_eq!(regime(-0.2), "MEAN-REVERTING");
        assert_eq!(regime(0.2), "TRENDING");
        assert_eq!(regime(0.0), "RANDOM-WALK");
    }

    #[test]
    fn pct_change_shape() {
        let rows = vec![
            ("2026-01".to_string(), 100.0),
            ("2026-02".to_string(), 110.0),
        ];
        assert!((pct_change(&rows, 1).unwrap() - 10.0).abs() < 1e-9);
        assert_eq!(pct_change(&rows, 12), None);
    }
}
