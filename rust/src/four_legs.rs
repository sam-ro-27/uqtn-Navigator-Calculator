// four_legs.rs — the four-leg MER assessment (Sam's top requirement).
//
// The program must run MER values (Mass x Energy / Resistance, per
// the UQTN canon) on FOUR legs:
//   1. The PERSON in the live feed.
//   2. The PLACE / environment around them.
//   3. How they are LOOKING (visual state from the feed).
//   4. How they are FEELING (emotional/mental state — the Krimoxous
//      state panel is the source for the feeling leg).
//
// HONESTY RULE (hard, Sam's order): use ONLY operand mappings that
// are GIVEN in the wrapper file
// (your_files/muse-wrapper-for-michael-martin.md) or the Krimoxous
// source files. The MER formula itself is GIVEN. But where the files
// do NOT define how a person, a place, a look, or a feeling maps onto
// Mass, Energy, or Resistance, do NOT invent the mapping — flag it as
// an open gap, and leave that leg UNCOMPUTED. A leg with no GIVEN
// mapping must never produce a number.
//
// AUDIT RESULT (this file implements it — read the per-leg reasons):
// all four legs are UNMAPPED. No leg produces a number. The audit
// that supports this is in each leg's `reason` / `needed_ruling`
// fields and in the report below. The companion DERIVED reading —
// the panel-fed overall Navigator MER — is reported BESIDE the legs,
// clearly labeled as NOT any single leg's MER.
//
// Tagging (tags.rs): every operand would have to be Tag::Given with
// a source citation before a leg may compute. Anything from outside
// science (e.g. a psychology state model for the feeling leg) must
// be registered in outside_science.rs and labeled OUTSIDE SCIENCE —
// never presented as UQTN canon — and it still cannot make a leg
// compute unless the mapping itself is GIVEN by his ruling.

use crate::krimoxous::{self, NavigatorState};
use crate::tags::Tag;

/// The four legs, in Sam's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LegKind {
    /// 1. The person in the live feed.
    Person,
    /// 2. The place / environment around them.
    Place,
    /// 3. How they are looking (visual state from the feed).
    Looking,
    /// 4. How they are feeling (state panel: emo / ment / resistance).
    Feeling,
}

impl LegKind {
    pub fn name(self) -> &'static str {
        match self {
            LegKind::Person => "1. PERSON (in the live feed)",
            LegKind::Place => "2. PLACE (environment around them)",
            LegKind::Looking => "3. LOOKING (visual state from the feed)",
            LegKind::Feeling => "4. FEELING (emotional/mental state, state panel)",
        }
    }
}

/// The three MER operands, each tagged with its source. A leg may
/// only be Computed when all three operands are Tag::Given.
#[derive(Debug, Clone, PartialEq)]
pub struct LegOperands {
    pub mass: f64,
    pub mass_source: &'static str,
    pub energy: f64,
    pub energy_source: &'static str,
    pub resistance: f64,
    pub resistance_source: &'static str,
}

/// Outcome for one leg. Computed carries a real MER from GIVEN
/// operands; Unmapped carries NO number — only the reason, the ruling
/// that would unblock it, and the observations that were actually
/// seen (inputs, not operands).
#[derive(Debug, Clone, PartialEq)]
pub enum LegResult {
    Computed {
        kind: LegKind,
        operands: LegOperands,
        mer: f64,
        rebirth: bool,
        coherence: &'static str,
    },
    Unmapped {
        kind: LegKind,
        reason: &'static str,
        needed_ruling: &'static str,
        /// Observations actually seen for this leg (panel values,
        /// vision text, frame presence). Carried as evidence, never
        /// fed into a formula.
        inputs_observed: Vec<(&'static str, String)>,
    },
}

impl LegResult {
    pub fn kind(&self) -> LegKind {
        match self {
            LegResult::Computed { kind, .. } => *kind,
            LegResult::Unmapped { kind, .. } => *kind,
        }
    }

    pub fn is_computed(&self) -> bool {
        matches!(self, LegResult::Computed { .. })
    }

    /// The leg's MER, if and only if it computed. Unmapped legs
    /// have no number to return — by construction.
    pub fn mer(&self) -> Option<f64> {
        match self {
            LegResult::Computed { mer, .. } => Some(*mer),
            LegResult::Unmapped { .. } => None,
        }
    }
}

/// Inputs to the assessment. The panel is the live Krimoxous state
/// (NavigatorState); the vision text and frame facts come from the
/// feed. Nothing here is an operand until a GIVEN mapping says so.
#[derive(Debug, Clone)]
pub struct FourLegInputs {
    /// The Krimoxous state panel (env/emo/ment/phys/resistance).
    pub panel: NavigatorState,
    /// Latest vision description text, if the feed produced one.
    pub vision_description: Option<String>,
    /// Whether a frame was actually seen from the feed.
    pub frame_present: bool,
    /// Mean frame brightness, if measured (vision.rs helper — NEW).
    pub frame_brightness: Option<f64>,
    /// Mean frame-to-frame delta, if measured (vision.rs helper — NEW).
    pub frame_delta: Option<f64>,
}

impl FourLegInputs {
    pub fn from_panel(panel: NavigatorState) -> Self {
        FourLegInputs {
            panel,
            vision_description: None,
            frame_present: false,
            frame_brightness: None,
            frame_delta: None,
        }
    }
}

/// Companion reading, DERIVED — NOT a leg. The panel-fed overall
/// Navigator MER from the core engine (uqtn_core.py):
/// MER = (agency / resistance) x phi, agency = env+emo+ment+phys.
/// It is the Navigator's overall reading, not the PERSON's, PLACE's,
/// LOOKING's, or FEELING's MER. Reported beside the legs so the
/// panel's numbers are still visible without pretending they are a
/// leg result.
#[derive(Debug, Clone, PartialEq)]
pub struct NavigatorOverall {
    pub agency: f64,
    pub mer_core: f64,
    pub mer_base: f64,
    pub coherence: &'static str,
    pub tag: Tag,
    pub note: &'static str,
}

/// The full four-leg assessment.
#[derive(Debug, Clone)]
pub struct FourLegAssessment {
    pub legs: [LegResult; 4],
    pub navigator_overall: NavigatorOverall,
}

impl FourLegAssessment {
    pub fn computed_count(&self) -> usize {
        self.legs.iter().filter(|l| l.is_computed()).count()
    }

    pub fn unmapped_count(&self) -> usize {
        4 - self.computed_count()
    }

    pub fn print_report(&self) {
        println!("Four-leg MER assessment — UQTN canon: MER = Mass x Energy / Resistance (GIVEN)");
        println!("Tagging: GIVEN / DERIVED / INTERPRETIVE / UNVERIFIED / INTERNAL + OUTSIDE SCIENCE (beside the framework)");
        for leg in &self.legs {
            match leg {
                LegResult::Computed {
                    kind,
                    operands,
                    mer,
                    rebirth,
                    coherence,
                } => {
                    println!("{}: COMPUTED [GIVEN operands]", kind.name());
                    println!(
                        "  M={} ({}), E={} ({}), R={} ({})",
                        operands.mass,
                        operands.mass_source,
                        operands.energy,
                        operands.energy_source,
                        operands.resistance,
                        operands.resistance_source
                    );
                    println!("  MER={:.6} rebirth={} coherence={}", mer, rebirth, coherence);
                }
                LegResult::Unmapped {
                    kind,
                    reason,
                    needed_ruling,
                    inputs_observed,
                } => {
                    println!("{}: UNMAPPED — no number (UNVERIFIED mapping)", kind.name());
                    println!("  reason: {}", reason);
                    println!("  ruling needed: {}", needed_ruling);
                    if inputs_observed.is_empty() {
                        println!("  inputs observed: none");
                    } else {
                        for (k, v) in inputs_observed {
                            println!("  inputs observed: {} = {}", k, v);
                        }
                    }
                }
            }
        }
        let o = &self.navigator_overall;
        println!(
            "Companion ({} — NOT a leg): panel-fed overall Navigator MER: agency={:.4} mer_core={:.4} mer_base={:.4} coherence={}",
            o.tag, o.agency, o.mer_core, o.mer_base, o.coherence
        );
        println!("  note: {}", o.note);
        println!(
            "Summary: {} of 4 legs computed, {} unmapped.",
            self.computed_count(),
            self.unmapped_count()
        );
    }
}

// ---------------------------------------------------------------------------
// The audit. Each leg's reason cites the exact source that was
// checked and what it does / does not say. Nothing here is a guess.
// ---------------------------------------------------------------------------

fn unmapped_person(inputs: &FourLegInputs) -> LegResult {
    let mut observed: Vec<(&'static str, String)> =
        vec![("frame_present", inputs.frame_present.to_string())];
    if let Some(b) = inputs.frame_brightness {
        observed.push(("frame_brightness", format!("{:.2}", b)));
    }
    LegResult::Unmapped {
        kind: LegKind::Person,
        reason: "No GIVEN mapping from a person in the feed to Mass, Energy, or Resistance. \
            The wrapper gives O x E = N (Observer x Energy = Navigator; wrapper section 4) — the Observer is a \
            factor in a product, not an M/E/R operand — and the Big Equation carries H_obs, the observer-dependent \
            Hamiltonian, with no numeric mapping to M/E/R. The Navigator-centred definition \
            (krimoxous-navigator-centered.txt) defines the operands only in general terms \
            (Mass = workload/magnitude of the situation; Energy = available drive/capacity; \
            Resistance = friction/difficulty/opposition) — it does not say how a person measures as any of them.",
        needed_ruling: "His ruling stating, per leg, what Mass, Energy, and Resistance ARE for the person \
            (e.g. which measurable property of the person in the feed is Mass, which is Energy, which is Resistance, and in what units/range).",
        inputs_observed: observed,
    }
}

fn unmapped_place(inputs: &FourLegInputs) -> LegResult {
    LegResult::Unmapped {
        kind: LegKind::Place,
        reason: "No GIVEN mapping from the place/environment to Mass, Energy, or Resistance. \
            The Big Equation names H_env, the environment Hamiltonian (wrapper section 3: \
            H_total = H_base + H_env + H_obs), but gives no numeric mapping from a room or \
            surroundings to M/E/R. The state panel's 'env' dimension (uqtn_core.py NavigatorState.env, \
            index.html Environmental slider) is the Navigator's own environmental energy value (0.0-1.0, \
            self-set or keyword-adjusted), not a measurement of the place — using it as the place's operand \
            would be an invented mapping.",
        needed_ruling: "His ruling stating what Mass, Energy, and Resistance ARE for the place \
            (e.g. which measurable property of the environment is each operand, and how it is read from the feed or sensors).",
        inputs_observed: vec![(
            "panel.env (Navigator's environmental energy, NOT the place's operand)",
            format!("{:.3}", inputs.panel.env),
        )],
    }
}

fn unmapped_looking(inputs: &FourLegInputs) -> LegResult {
    let mut observed: Vec<(&'static str, String)> = vec![(
        "frame_present",
        inputs.frame_present.to_string(),
    )];
    if let Some(d) = inputs.vision_description.as_ref() {
        observed.push(("latest_vision_description", d.clone()));
    }
    if let Some(b) = inputs.frame_brightness {
        observed.push(("frame_brightness (NEW interpretive helper, not a GIVEN operand)", format!("{:.2}", b)));
    }
    if let Some(d) = inputs.frame_delta {
        observed.push(("frame_delta (NEW interpretive helper, not a GIVEN operand)", format!("{:.2}", d)));
    }
    LegResult::Unmapped {
        kind: LegKind::Looking,
        reason: "No GIVEN mapping from how someone looks to Mass, Energy, or Resistance. \
            The vision prompt (api_server.py vision_endpoint; vision_steadiness_patch.py) asks the model to \
            describe posture, apparent focus or fatigue, lighting, and room environment in ONE SHORT SENTENCE of \
            words — it returns text, not numbers, and no source converts those words into M/E/R. \
            Frame brightness / frame delta (vision.rs) are NEW interpretive measurement helpers, not GIVEN operands.",
        needed_ruling: "His ruling stating what Mass, Energy, and Resistance ARE for how someone looks \
            (e.g. which visible property maps to each operand, and how words like posture/fatigue convert to numbers, if at all).",
        inputs_observed: observed,
    }
}

fn unmapped_feeling(inputs: &FourLegInputs) -> LegResult {
    LegResult::Unmapped {
        kind: LegKind::Feeling,
        reason: "No GIVEN mapping isolates feeling into Mass, Energy, or Resistance — even though the panel \
            supplies the numbers. The panel gives emo, ment, and resistance as 0.0-1.0 values \
            (uqtn_core.py NavigatorState; index.html Emotional/Mental sliders), and the core engine combines ALL FOUR \
            dimensions into agency (env+emo+ment+phys) for ONE overall Navigator MER — it never defines a \
            feeling-only M/E/R. The record confirms this gap: the Sep 29, 2026 Navigator run found 'binding M/E/R \
            to Krimoxous's state values is required before the Rebirth threshold can fire in the app', and \
            'the state panel's Mass and emotional value also have no clean bindings — that binding decision is \
            still owed to the user.' No psychology model is substituted here (see outside_science.rs): none is GIVEN.",
        needed_ruling: "His ruling binding the panel values to M/E/R for the feeling leg \
            (e.g. which of emo/ment/resistance — or what combination — is Mass, which is Energy, which is Resistance), \
            or a named outside-science model registered in outside_science.rs with its real source.",
        inputs_observed: vec![
            ("panel.emo", format!("{:.3}", inputs.panel.emo)),
            ("panel.ment", format!("{:.3}", inputs.panel.ment)),
            ("panel.resistance", format!("{:.3}", inputs.panel.resistance)),
        ],
    }
}

/// Run the four-leg assessment. Every leg is assessed against the
/// GIVEN mappings only. Today all four are Unmapped; a leg becomes
/// Computed only when a GIVEN mapping exists for all three operands.
pub fn assess_four_legs(inputs: &FourLegInputs) -> FourLegAssessment {
    let panel = &inputs.panel;
    // DERIVED companion: panel-fed overall Navigator MER (core engine).
    // Steps shown: agency = env+emo+ment+phys (GIVEN, uqtn_core.py);
    // mer_core = (agency / resistance) x phi (GIVEN, uqtn_core.py).
    let overall = NavigatorOverall {
        agency: panel.agency(),
        mer_core: panel.mer(),
        mer_base: panel.mer_base(),
        coherence: krimoxous::coherence_state(panel.mer()),
        tag: Tag::Derived,
        note: "DERIVED from GIVEN panel values + GIVEN core formula. This is the Navigator's OVERALL reading — \
            it is NOT the person, place, looking, or feeling leg's MER, and must never be quoted as one.",
    };
    FourLegAssessment {
        legs: [
            unmapped_person(inputs),
            unmapped_place(inputs),
            unmapped_looking(inputs),
            unmapped_feeling(inputs),
        ],
        navigator_overall: overall,
    }
}

/// Demo: default panel (all 0.2), a sample vision description, and a
/// frame present — showing that even with live inputs, no leg
/// computes without a GIVEN mapping.
pub fn demo() {
    let mut inputs = FourLegInputs::from_panel(NavigatorState::default());
    inputs.frame_present = true;
    inputs.vision_description = Some(
        "A person sitting at a desk in a dim room.".to_string(),
    );
    inputs.frame_brightness = Some(127.5);
    inputs.frame_delta = Some(15.5);
    let assessment = assess_four_legs(&inputs);
    assessment.print_report();
    println!();
    crate::outside_science::print_registry();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_inputs() -> FourLegInputs {
        let mut inputs = FourLegInputs::from_panel(NavigatorState::default());
        inputs.frame_present = true;
        inputs.vision_description = Some("A person sitting at a desk.".to_string());
        inputs
    }

    #[test]
    fn all_four_legs_unmapped_no_number() {
        let a = assess_four_legs(&sample_inputs());
        assert_eq!(a.computed_count(), 0);
        assert_eq!(a.unmapped_count(), 4);
        for leg in &a.legs {
            assert!(!leg.is_computed());
            assert_eq!(leg.mer(), None);
        }
        assert_eq!(
            a.legs.map(|l| l.kind()),
            [
                LegKind::Person,
                LegKind::Place,
                LegKind::Looking,
                LegKind::Feeling
            ]
        );
    }

    #[test]
    fn unmapped_reasons_cite_sources_and_rulings() {
        let a = assess_four_legs(&sample_inputs());
        for leg in &a.legs {
            if let LegResult::Unmapped {
                reason,
                needed_ruling,
                ..
            } = leg
            {
                assert!(!reason.is_empty());
                assert!(!needed_ruling.is_empty());
            } else {
                panic!("expected Unmapped");
            }
        }
    }

    #[test]
    fn feeling_leg_carries_panel_values_as_inputs_not_operands() {
        let a = assess_four_legs(&sample_inputs());
        if let LegResult::Unmapped {
            inputs_observed, ..
        } = &a.legs[3]
        {
            assert!(inputs_observed.iter().any(|(k, _)| *k == "panel.emo"));
            assert!(inputs_observed.iter().any(|(k, _)| *k == "panel.ment"));
            assert!(inputs_observed
                .iter()
                .any(|(k, _)| *k == "panel.resistance"));
        } else {
            panic!("expected Unmapped feeling leg");
        }
    }

    #[test]
    fn companion_overall_is_derived_not_a_leg() {
        let a = assess_four_legs(&sample_inputs());
        assert_eq!(a.navigator_overall.tag, Tag::Derived);
        assert!((a.navigator_overall.agency - 0.8).abs() < 1e-12);
        assert!((a.navigator_overall.mer_core - 0.8 / 0.2 * krimoxous::PHI).abs() < 1e-9);
        assert!(a.navigator_overall.note.contains("NOT the person"));
    }
}
