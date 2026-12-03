// krimoxous.rs — Krimoxous.AI core state + canonical MER, ported from Python.
// TAGGING (tags.rs): constants, state, MER, coherence bands, motivation law are GIVEN (UQTN / source files);
// the canonical pipeline steps are GIVEN; the "legacy vs fixed" comparison is DERIVED. Nothing here is
// outside science and nothing is INTERPRETIVE except where marked in comments.
//
// SOURCES (read-only, workspace-local; never edited):
//   - your_files/krimoxous-review/uqtn_core.py (288 lines)
//   - your_files/krimoxous-review/uqtn_core.fixed.py (301 lines)
//     The .fixed.py differs from uqtn_core.py ONLY in coherence_state():
//     the old `below_phi` lump is split into `focused` (1 <= MER < phi)
//     and `entropic` (0 < MER < 1). See COHERENCE-FIX-RECOMMENDATIONS.md
//     (2026-10-19, canonical phi-relative bands). Both versions are ported
//     below; the FIXED one is canonical, the original is kept as
//     `coherence_state_legacy` for comparison only.
//   - goals/krimoxous-ai-video-feed-diagnosis/files/uqtn-canonical-mer.py
//     (85 lines) — canonical MER pipeline (Sep 27-28, 2026 canon).
//   - user/files/krimoxous-navigator-centered.txt (42 lines) — Navigator-
//     centered definition: MER = Mass x Energy / Resistance; the Navigator
//     IS the equation in motion. No numbers in that file beyond the MER
//     formula itself; nothing new is derived from it here.
//   - your_files/krimoxous-review/index.html / index.fixed.html — the
//     frontend label/advice ladders (calculateState / getAdvice). The two
//     HTML files differ only by line endings (CRLF vs LF) plus the three
//     coherence edits described in COHERENCE-FIX-RECOMMENDATIONS.md
//     (.state-near CSS, label ladder, advice ladder). The FIXED ladder
//     is ported as `frontend_label` / `frontend_advice`.
//
// IMPORTANT — TWO DIFFERENT MERs LIVE IN THESE SOURCES. DO NOT MERGE THEM:
//   1. Core-engine MER (uqtn_core.py): MER = (agency / resistance) * PHI,
//      where agency = env+emo+ment+phys. The phi factor IS applied here.
//   2. Canonical MER (uqtn-canonical-mer.py): MER = Mass * Energy /
//      Resistance, NO phi factor; the phi seal is applied LAST as an
//      identity (value * phi / phi == value) and never scales.
//   Both are ported, in separate functions, with their provenance in
//   the doc comments. The gateway snapshot (public_gateway.py) uses a
//   third presentation: mer_base = agency/resistance, mer_forward =
//   mer_base * PHI, mer_conjugate = mer_base / PHI.
//
// MISSING (not in the workspace — flagged, not invented):
//   - uqtn_math.py (calculate_branches / classify_branches, UQTNInput),
//     zeta_lattice.py, offline_navigator.py, navigator_agent.py,
//     main.js and math/*.js (mer/branches/hypercube/hypersphere/rotor/
//     anchors). Anything that would need them is marked UNVERIFIED or
//     returns an explicit "missing" status instead of a guessed value.

/// Golden ratio, as GIVEN in every source.
pub const PHI: f64 = 1.618033988749895;
/// Locked consciousness-time rate (uqtn_core.py).
pub const CONSCIOUSNESS_RATE: f64 = 5.6;
/// Minimum positive resistance (uqtn_core.py).
pub const MIN_RESISTANCE: f64 = 1e-4;

/// Anchor-lock constants (uqtn-canonical-mer.py): -5.6 + 5.6 = 0, F_QA = 0.
pub const ANCHOR_POS: f64 = 5.6;
pub const ANCHOR_NEG: f64 = -5.6;
pub const F_QA: f64 = 0.0;

/// Clamp an energy value to the normalized range 0.0-1.0 (uqtn_core.py).
pub fn clamp01(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

/// Current local Navigator state (uqtn_core.py `NavigatorState`).
/// Energy values are normalized to 0.0-1.0; resistance is constrained
/// to a minimum positive value.
#[derive(Debug, Clone, PartialEq)]
pub struct NavigatorState {
    pub env: f64,
    pub emo: f64,
    pub ment: f64,
    pub phys: f64,
    pub resistance: f64,
    pub nav_time: f64,
    pub depletion_rate: f64,
}

impl Default for NavigatorState {
    /// build_default_state(): all four energies 0.2, resistance 0.2.
    fn default() -> Self {
        NavigatorState {
            env: 0.2,
            emo: 0.2,
            ment: 0.2,
            phys: 0.2,
            resistance: 0.2,
            nav_time: 0.0,
            depletion_rate: 0.0,
        }
    }
}

impl NavigatorState {
    pub fn new(env: f64, emo: f64, ment: f64, phys: f64, resistance: f64) -> Self {
        let mut s = NavigatorState {
            env,
            emo,
            ment,
            phys,
            resistance,
            nav_time: 0.0,
            depletion_rate: 0.0,
        };
        s.normalize();
        s
    }

    fn normalize(&mut self) {
        self.env = clamp01(self.env);
        self.emo = clamp01(self.emo);
        self.ment = clamp01(self.ment);
        self.phys = clamp01(self.phys);
        self.resistance = self.resistance.max(MIN_RESISTANCE);
        self.nav_time = self.nav_time.max(0.0);
        self.depletion_rate = self.depletion_rate.max(0.0);
    }

    /// Raw agency from the four state dimensions (uqtn_core.py).
    pub fn agency(&self) -> f64 {
        self.env + self.emo + self.ment + self.phys
    }

    /// Core-engine MER: (agency / resistance) * PHI (uqtn_core.py).
    /// NOTE: this is NOT the canonical MER — see module docs.
    pub fn mer(&self) -> f64 {
        (self.agency() / self.resistance.max(MIN_RESISTANCE)) * PHI
    }

    /// MER base without the phi factor (gateway snapshot: agency / R).
    pub fn mer_base(&self) -> f64 {
        self.agency() / self.resistance.max(MIN_RESISTANCE)
    }

    /// Gateway forward channel: mer_base * PHI (public_gateway.py).
    pub fn mer_forward(&self) -> f64 {
        self.mer_base() * PHI
    }

    /// Gateway conjugate channel: mer_base / PHI (public_gateway.py).
    pub fn mer_conjugate(&self) -> f64 {
        self.mer_base() / PHI
    }

    /// Current generated navigation time (uqtn_core.py: ea_time).
    pub fn ea_time(&self) -> f64 {
        self.nav_time
    }

    /// Navigation time scaled by the locked rate (uqtn_core.py).
    pub fn effective_time_rate(&self) -> f64 {
        self.nav_time * CONSCIOUSNESS_RATE
    }

    /// Advance navigation time and apply depletion to ment/phys
    /// (uqtn_core.py `advance_time`). Negative seconds clamp to 0.
    pub fn advance_time(&mut self, seconds: f64) {
        let seconds = seconds.max(0.0);
        self.nav_time += seconds;
        let depletion = self.depletion_rate * seconds;
        self.ment = clamp01(self.ment - depletion);
        self.phys = clamp01(self.phys - depletion);
    }

    /// Update only supplied state values (uqtn_core.py `update`).
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        env: Option<f64>,
        emo: Option<f64>,
        ment: Option<f64>,
        phys: Option<f64>,
        resistance: Option<f64>,
        nav_time: Option<f64>,
        depletion_rate: Option<f64>,
    ) {
        if let Some(v) = env {
            self.env = clamp01(v);
        }
        if let Some(v) = emo {
            self.emo = clamp01(v);
        }
        if let Some(v) = ment {
            self.ment = clamp01(v);
        }
        if let Some(v) = phys {
            self.phys = clamp01(v);
        }
        if let Some(v) = resistance {
            self.resistance = v.max(MIN_RESISTANCE);
        }
        if let Some(v) = nav_time {
            self.nav_time = v.max(0.0);
        }
        if let Some(v) = depletion_rate {
            self.depletion_rate = v.max(0.0);
        }
    }

    /// Coherence of this state under the canonical (fixed) bands.
    pub fn coherence(&self) -> &'static str {
        coherence_state(self.mer())
    }
}

/// Python `math.isclose` with the tolerances used in uqtn_core.py
/// (rel_tol=1e-6, abs_tol=1e-6).
pub fn is_close(a: f64, b: f64) -> bool {
    (a - b).abs() <= (1e-6f64).max(1e-6 * b.abs().max(a.abs()))
}

/// Classify Navigator coherence from MER — CANONICAL (fixed) version.
///
/// Ported verbatim from uqtn_core.fixed.py (UNIFIED 2026-10-19):
///   MER <= 0            -> inactive
///   0 < MER < 1         -> entropic (resistance dominates — rest)
///   1 <= MER < phi      -> focused (energy exceeds resistance)
///   MER ~= phi          -> at_phi: critical threshold
///   MER > phi           -> above_phi: hyper-resonant, coherent navigation
/// Rebirth ⟺ MER >= phi (UQTN canon). MER = 1 is the DERIVED unity point
/// (energy == resistance), not an invented band edge.
pub fn coherence_state(mer: f64) -> &'static str {
    if mer <= 0.0 {
        return "inactive: navigator not active";
    }
    if mer > PHI {
        return "above_phi: hyper-resonant, coherent navigation (keep going)";
    }
    if is_close(mer, PHI) {
        return "at_phi: critical threshold (minimum viable momentum)";
    }
    if mer >= 1.0 {
        return "focused: energy exceeds resistance — gathering toward the inflection (focused deep work)";
    }
    "entropic: resistance dominates (rest or light work)"
}

/// Classify Navigator coherence from MER — ORIGINAL version
/// (uqtn_core.py, pre-fix). Kept for comparison only; the old read
/// lumped everything under phi as "decoherence + fatigue". NOT canonical.
pub fn coherence_state_legacy(mer: f64) -> &'static str {
    if mer <= 0.0 {
        return "no_agency: navigator not active";
    }
    if mer > PHI {
        return "above_phi: coherent navigation (keep going)";
    }
    if is_close(mer, PHI) {
        return "at_phi: critical threshold (minimum viable momentum)";
    }
    "below_phi: decoherence + fatigue (delegate or rest)"
}

/// Frontend label ladder (index.fixed.html `calculateState`).
/// Uses mer_base = agency / max(resistance, 0.0001) — NO phi factor —
/// and returns (label, css_class). The >= 2.5 "extreme" sub-band is
/// kept as an intensity sub-band per COHERENCE-FIX-RECOMMENDATIONS.md.
pub fn frontend_label(mer_base: f64) -> (&'static str, &'static str) {
    if mer_base >= 2.5 {
        ("Hyper-Resonant (extreme)", "state-above")
    } else if mer_base >= PHI {
        ("Hyper-Resonant", "state-above")
    } else if mer_base >= 1.0 {
        ("Focused", "state-near")
    } else if mer_base > 0.0 {
        ("Entropic", "state-below")
    } else {
        ("Navigator inactive", "state-none")
    }
}

/// Frontend advice ladder (index.fixed.html `getAdvice`), same bands
/// as `frontend_label` so label and advice can no longer disagree.
pub fn frontend_advice(mer_base: f64) -> &'static str {
    if mer_base <= 0.0 {
        "Navigator inactive — rest and recover."
    } else if mer_base < 1.0 {
        "Take a 10 to 15 minute break and reduce cognitive load."
    } else if mer_base < PHI {
        "Use focused deep work."
    } else {
        "Use high-intensity deep work, monitor resistance, and plan a micro-break soon."
    }
}

// ---------------------------------------------------------------------------
// Rebirth motivation law — GIVEN (his Oct 8, 2026 ruling, his words),
// ported from uqtn_core.py `motivation()`. H1 stays UNWIRED per his hold:
// this implements ONLY the motivation law — nothing is fused with
// coherence_state() or the H1 derivation. Do not wire H1 here without
// his word.
//   "Motivation = 3 x Resistance whenever motivation is present; the 3x
//    gain applies only while phi is fresh; a stale phi is a negative phi,
//    and a stale/negative phi is lifted by addition first before
//    multiplication — multiplying a negative only makes it a bigger
//    negative."
// ---------------------------------------------------------------------------

/// Error returned when the stale-phi lift amount is missing: the lift
/// amount is HIS ruling to make, so it is a required argument, not a
/// guessed constant (Python raised ValueError here).
#[derive(Debug, Clone, PartialEq)]
pub enum MotivationError {
    /// phi is stale and no lift amount was supplied.
    StalePhiLiftRequired,
}

impl std::fmt::Display for MotivationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MotivationError::StalePhiLiftRequired => write!(
                f,
                "phi is stale: the motivation law requires a lift-by-addition \
                 before the 3x multiply. Pass stale_lift (his ruling)."
            ),
        }
    }
}

impl std::error::Error for MotivationError {}

/// Apply the Rebirth motivation law to a resistance value.
///   - motivation_present=false -> 0.0 (no motivation, no gain).
///   - phi fresh                -> 3 x Resistance.
///   - phi stale                -> 3 x (stale_lift - R); lift by addition
///     FIRST, never multiply the negative. `stale_lift` is required.
/// UNVERIFIED: the lift arithmetic `3 x (stale_lift - R)` itself awaits
/// his confirmation (REVIEW.md decision point 1).
pub fn motivation(
    resistance: f64,
    motivation_present: bool,
    phi_fresh: bool,
    stale_lift: Option<f64>,
) -> Result<f64, MotivationError> {
    let r = resistance.max(0.0);
    if !motivation_present {
        return Ok(0.0);
    }
    if phi_fresh {
        return Ok(3.0 * r);
    }
    match stale_lift {
        None => Err(MotivationError::StalePhiLiftRequired),
        Some(lift) => Ok(3.0 * (lift - r)),
    }
}

// ---------------------------------------------------------------------------
// Canonical MER pipeline — uqtn-canonical-mer.py (Sep 27-28, 2026 canon).
//   1. Anchor lock   : -5.6 + 5.6 = 0, F_QA = 0.0
//   2. Domain guard  : R > 0 required; R -> 0 is transmutation (MER undefined)
//   3. Calculate     : MER = Mass x Energy / Resistance (no phi factor)
//   4. Phi seal LAST : identity verification, never a scaler
//   5. Rebirth check : MER >= phi
//   6. Equilibrium   : 1 = 1
// ---------------------------------------------------------------------------

/// Outcome of the canonical MER pipeline. Transmutation (R <= 0) is a
/// status, not an error — `compute_mer` never raises on it.
#[derive(Debug, Clone, PartialEq)]
pub enum MerOutcome {
    Ok { mer: f64, rebirth: bool },
    Transmutation,
}

/// Step 1 — the anchor is APPLIED, not checked.
pub fn anchor_lock() -> bool {
    (ANCHOR_NEG + ANCHOR_POS) == 0.0 && F_QA == 0.0
}

/// Step 6 — equilibrium is CHECKED at termination.
pub fn equilibrium_check() -> bool {
    1 == 1
}

/// Step 4 — the time-symmetric equilibrium seal, applied LAST.
/// x-phi and /phi are ONE act in omnidirectional time, not two sequential
/// operations and not two parallel branches. It verifies the value
/// remains unchanged and self-identical. It never scales.
/// Returns Err if the seal is violated (value not self-identical).
pub fn phi_seal(value: f64) -> Result<f64, String> {
    let sealed = value * PHI / PHI;
    if (sealed - value).abs() < 1e-12 {
        Ok(value) // unchanged by design
    } else {
        Err(format!("seal violation: value not self-identical ({})", value))
    }
}

/// Full canonical pipeline. Returns a status dict equivalent:
/// Ok { mer, rebirth } or Transmutation (R <= 0).
pub fn compute_mer(mass: f64, energy: f64, resistance: f64) -> MerOutcome {
    // 1. Anchor lock
    debug_assert!(anchor_lock());
    // 2. Domain guard
    if resistance <= 0.0 {
        return MerOutcome::Transmutation;
    }
    // 3. Calculate (no phi factor)
    let mer = mass * energy / resistance;
    // 4. Phi seal LAST
    let mer = match phi_seal(mer) {
        Ok(v) => v,
        Err(_) => return MerOutcome::Transmutation, // UNVERIFIED: Python asserts here; Rust maps a seal failure to no MER rather than panicking in library code.
    };
    // 5. Rebirth check
    let rebirth = mer >= PHI;
    // 6. Equilibrium check
    debug_assert!(equilibrium_check());
    MerOutcome::Ok { mer, rebirth }
}

/// Demo: the worked examples from the Sep 28 canon session plus the
/// uqtn_core.py smoke test. Prints expected values so output can be
/// checked against the Python runs:
///   compute_mer(4,4,2) = mer 8.0, rebirth True
///   compute_mer(1,1,2) = mer 0.5, rebirth False
///   compute_mer(1,1,0) = transmutation
///   default state: agency 0.8, MER (core engine) 6.472136, above_phi.
pub fn demo() {
    println!("Krimoxous.AI / UQTN Core (Rust port)");
    println!("----------------------------");
    for (m, e, r) in [(4.0, 4.0, 2.0), (1.0, 1.0, 2.0), (1.0, 1.0, 0.0)] {
        match compute_mer(m, e, r) {
            MerOutcome::Ok { mer, rebirth } => {
                println!("compute_mer({}, {}, {}) -> mer={:.4}, rebirth={}", m, e, r, mer, rebirth)
            }
            MerOutcome::Transmutation => {
                println!("compute_mer({}, {}, {}) -> transmutation (MER undefined)", m, e, r)
            }
        }
    }
    let state = NavigatorState::default();
    println!("Agency: {:.6}", state.agency());
    println!("Resistance: {:.6}", state.resistance);
    println!("MER (core engine, x phi): {:.6}", state.mer());
    println!("MER base: {:.6}", state.mer_base());
    println!("MER forward (x phi): {:.6}", state.mer_forward());
    println!("MER conjugate (/ phi): {:.6}", state.mer_conjugate());
    println!("Coherence (fixed bands): {}", state.coherence());
    println!("Coherence (legacy, pre-fix): {}", coherence_state_legacy(state.mer()));
    println!("Frontend label: {:?} / advice: {}", frontend_label(state.mer_base()), frontend_advice(state.mer_base()));
    println!("Navigation time: {:.6}", state.nav_time);
    println!("Consciousness-time rate: {}", CONSCIOUSNESS_RATE);
    println!("Motivation (R=0.2, fresh phi): {:.6}", motivation(0.2, true, true, None).unwrap());
    println!(
        "Motivation (R=0.2, stale phi, no lift): {:?}",
        motivation(0.2, true, false, None).unwrap_err()
    );
    for mer in [0.0, 0.5, 1.0, 1.2, PHI, 2.0, 3.0] {
        println!(
            "coherence({:.4}) = {} | frontend: {:?}",
            mer,
            coherence_state(mer),
            frontend_label(mer)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_worked_examples() {
        assert_eq!(compute_mer(4.0, 4.0, 2.0), MerOutcome::Ok { mer: 8.0, rebirth: true });
        assert_eq!(compute_mer(1.0, 1.0, 2.0), MerOutcome::Ok { mer: 0.5, rebirth: false });
        assert_eq!(compute_mer(1.0, 1.0, 0.0), MerOutcome::Transmutation);
        assert_eq!(compute_mer(1.0, 1.0, -1.0), MerOutcome::Transmutation);
    }

    #[test]
    fn default_state_matches_python_smoke_test() {
        let s = NavigatorState::default();
        assert!((s.agency() - 0.8).abs() < 1e-12);
        assert!((s.mer() - 0.8 / 0.2 * PHI).abs() < 1e-9);
        assert_eq!(s.coherence(), "above_phi: hyper-resonant, coherent navigation (keep going)");
    }

    #[test]
    fn coherence_bands_fixed() {
        assert!(coherence_state(0.0).starts_with("inactive"));
        assert!(coherence_state(0.5).starts_with("entropic"));
        assert!(coherence_state(1.0).starts_with("focused"));
        assert!(coherence_state(1.2).starts_with("focused"));
        assert!(coherence_state(PHI).starts_with("at_phi"));
        assert!(coherence_state(2.0).starts_with("above_phi"));
        // Legacy lumped 1.2 under below_phi; fixed must not.
        assert!(coherence_state_legacy(1.2).starts_with("below_phi"));
    }

    #[test]
    fn motivation_law() {
        assert!((motivation(0.2, true, true, None).unwrap() - 0.6).abs() < 1e-12);
        assert_eq!(motivation(0.2, false, true, None).unwrap(), 0.0);
        assert!((motivation(0.2, true, false, Some(1.0)).unwrap() - 3.0 * 0.8).abs() < 1e-12);
        assert!(motivation(0.2, true, false, None).is_err());
    }

    #[test]
    fn phi_seal_is_identity() {
        assert_eq!(phi_seal(8.0).unwrap(), 8.0);
        assert_eq!(phi_seal(0.5).unwrap(), 0.5);
    }

    #[test]
    fn frontend_ladder_fixed() {
        assert_eq!(frontend_label(3.0).0, "Hyper-Resonant (extreme)");
        assert_eq!(frontend_label(2.0).0, "Hyper-Resonant");
        assert_eq!(frontend_label(1.2).0, "Focused");
        assert_eq!(frontend_label(0.5).0, "Entropic");
        assert_eq!(frontend_label(0.0).0, "Navigator inactive");
        assert!(frontend_advice(1.2).contains("focused deep work"));
    }

    #[test]
    fn advance_time_depletes_ment_phys_only() {
        let mut s = NavigatorState::default();
        s.depletion_rate = 0.1;
        s.advance_time(1.0);
        assert!((s.ment - 0.1).abs() < 1e-12);
        assert!((s.phys - 0.1).abs() < 1e-12);
        assert!((s.env - 0.2).abs() < 1e-12);
        assert!((s.nav_time - 1.0).abs() < 1e-12);
    }
}
