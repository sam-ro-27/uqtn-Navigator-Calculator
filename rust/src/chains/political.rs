// political.rs — political chain (UQTN vessel, political board).
//
// Port of political_navigator.py + political_weather.py (windows
// 1/3/7/14/30d, probed simultaneously). Phase 1: VESSEL (calculator
// first). Phase 2: OVERLAY (his GIVEN political science & public choice
// equations; mappings onto climate data are INTERPRETIVE; user permits
// "overlay"). Phase 3: READBACK (trend only after the calculator).
//
// The 12-equation board itself lives in framework::POLITICAL_BOARD
// (GIVEN, his paste Oct 2, 2026). Worked Oct 2, 12:28 CDT run: vessel
// weakest 7d (MER 4.2406), strongest anchor 30d, phi gate EMIT;
// MOBILIZATION* 0.558 -> PRIMED; FRAGMENTATION* 1.539 -> FOCUSED;
// outlook turbulence HIGH, attention TOWARD_UNREST (INTERPRETIVE).
// Honest nulls (2 of 12): Fair (needs 2028 election-year Q2/Q3 GDP +
// inflation + calibrated coefficients) and spatial voting (needs voter
// ideal points; legislator scores alone do not fill Y_i).
//
// Live wiki/RSS fetches: NOT IMPLEMENTED in this build (no socket;
// local-only stance). Pure overlay below; feed climate data in from outside.

// TAGGING: GIVEN board / INTERPRETIVE mappings / OUTSIDE SCIENCE: wiki/RSS.

/// Trailing windows probed simultaneously (days).
pub const WINDOWS: [u32; 5] = [1, 3, 7, 14, 30];

/// Weakest window by value (kept from the Part 1 stub).
pub fn weakest_window(windows: &[(u32, f64)]) -> Option<(u32, f64)> {
    windows
        .iter()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .cloned()
}

/// MOBILIZATION* (Riker & Ordeshook turnout, board #1): R = (P*B) - C + D.
/// B (stakes) from protest-attention; P (pivotal perception) rises with
/// attention; C, D as documented INTERPRETIVE constants (C=0.5, D=0.3).
/// B = max(0, unrest_ratio_z + 1); P = clamp(0.5 + 0.25*wiki_politics_z).
/// Note: PRIMED if > 0.5, QUIET if < 0, else IDLE.
pub fn mobilization(wiki_politics_z: f64, unrest_ratio_z: f64) -> (f64, &'static str) {
    let b = (unrest_ratio_z + 1.0).max(0.0);
    let p = (0.5 + 0.25 * wiki_politics_z).clamp(0.0, 1.0);
    let r = (p * b) - 0.5 + 0.3;
    let note = if r > 0.5 {
        "PRIMED"
    } else if r < 0.0 {
        "QUIET"
    } else {
        "IDLE"
    };
    (r, note)
}

/// FRAGMENTATION* (ENP, board #6): N = 1/sum(p_i^2) over attention shares
/// across {politics, protest, news} (latest day). Note: FOCUSED if enp <
/// 1.8, SPLIT if < 2.4, else SCATTERED. Returns (enp, note, protest_share).
pub fn fragmentation(shares: &[f64]) -> Option<(f64, &'static str, f64)> {
    let enp = crate::framework::effective_parties(shares)?;
    let note = if enp < 1.8 {
        "FOCUSED"
    } else if enp < 2.4 {
        "SPLIT"
    } else {
        "SCATTERED"
    };
    let protest_share = shares.get(1).copied().unwrap_or(0.0);
    Some((enp, note, protest_share))
}

/// Live wiki/RSS fetches are NOT IMPLEMENTED in this build.
pub fn fetch_climate() -> Result<String, &'static str> {
    Err("live wiki/RSS fetch not implemented in this build (no socket; local-only)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobilization_oct2_shape() {
        // Oct 2 run: MOBILIZATION* 0.558 -> PRIMED. Direct checks of the
        // formula and the note boundaries:
        // P=0.5, B=2.0 -> R = 0.8 -> PRIMED.
        let (r2, n2) = mobilization(0.0, 1.0);
        assert!((r2 - 0.8).abs() < 1e-12);
        assert_eq!(n2, "PRIMED");
        // P=0.5, B=0.0 -> R = -0.2 -> QUIET.
        let (r3, n3) = mobilization(0.0, -1.0);
        assert!((r3 + 0.2).abs() < 1e-12);
        assert_eq!(n3, "QUIET");
    }

    #[test]
    fn fragmentation_oct2_shape() {
        // Oct 2 run: FRAGMENTATION* 1.539 -> FOCUSED. ENP 1.539 needs
        // concentrated shares, e.g. [0.8, 0.15, 0.05] -> 1/(0.64+0.0225+0.0025)=1.5038.
        let (enp, note, _) = fragmentation(&[0.8, 0.15, 0.05]).unwrap();
        assert!((enp - 1.5038).abs() < 1e-3);
        assert_eq!(note, "FOCUSED");
        let (_, note2, _) = fragmentation(&[0.55, 0.32, 0.13]).unwrap();
        assert_eq!(note2, "SPLIT"); // ENP = 1/0.4218 = 2.371
        let (_, note3, _) = fragmentation(&[0.34, 0.33, 0.33]).unwrap();
        assert_eq!(note3, "SCATTERED");
    }
}
