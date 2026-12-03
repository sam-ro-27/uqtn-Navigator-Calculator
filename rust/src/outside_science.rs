// outside_science.rs — the shelf BESIDE the framework.
//
// GROUNDING RULE (Sam): UQTN comes FIRST. Anything else the build
// needs is drawn from the other sciences the way the theory itself
// does — but real outside science is used as real science, kept
// BESIDE the framework and labeled as such, never merged into UQTN
// as if it were canon, and never invented.
//
// This module is that shelf. It registers every piece of outside
// science / engineering this build actually uses, with its real
// source. Anything not registered here is not used. In particular:
//
//   - NO psychology model is wired to any leg. No valence/arousal,
//     no affect grid, no Big Five, no Ekman labels, nothing. None is
//     GIVEN in the wrapper or the Krimoxous sources, so none is
//     invented here. If a feeling-leg mapping is ever ruled, it must
//     be registered HERE first — with its real source (e.g. the
//     named psychology model and where it comes from) — and it still
//     must never be presented as UQTN canon. The four-leg assessment
//     (four_legs.rs) refuses to compute a leg until that happens.
//   - NO physics model beyond UQTN is wired either. The Dirac fluid,
//     hemispheres, and MER are UQTN-internal (GIVEN / INTERPRETIVE
//     per their own files), not imported physics.
//
// What IS on the shelf (all Tag::OutsideScience):
//   1. PGM (P5) binary grayscale image format — a public standard
//      (Netpbm). Used by vision.rs as the frame container.
//   2. Elementary arithmetic/statistics — mean brightness, mean
//      absolute per-pixel difference. Used by vision.rs as a
//      measurement helper, labeled NEW/INTERPRETIVE there.
//   3. Constant-time byte comparison — standard engineering practice
//      for token checks (the Python uses hmac.compare_digest).
//      Used by gateway.rs.
//   4. UUID-style packet ids — Python uses uuid4 hex; this build
//      uses a run-local counter formatted as 12 hex chars (see
//      dirac.rs). An implementation detail, not a scientific claim.

use crate::tags::{Tag, Tagged};

/// One registered use of outside science / engineering.
#[derive(Debug, Clone, PartialEq)]
pub struct OutsideScienceUse {
    pub name: &'static str,
    pub what_it_is: &'static str,
    pub real_source: &'static str,
    pub used_for: &'static str,
}

impl OutsideScienceUse {
    pub fn tag(&self) -> Tag {
        Tag::OutsideScience
    }
}

/// The complete registry: every outside-science item this build
/// uses. Deliberately short — if it is not listed here, the build
/// does not use it.
pub fn registry() -> Vec<OutsideScienceUse> {
    vec![
        OutsideScienceUse {
            name: "PGM (P5) binary grayscale image format",
            what_it_is: "Public Netpbm standard: magic 'P5', width, height, maxval 255, raw raster bytes.",
            real_source: "Netpbm PGM specification (public standard)",
            used_for: "vision.rs frame container (stdin / directory frame sources)",
        },
        OutsideScienceUse {
            name: "Mean brightness / mean absolute frame difference",
            what_it_is: "Elementary arithmetic over pixel bytes; no model, no inference.",
            real_source: "Arithmetic (no external source needed)",
            used_for: "vision.rs frame steadiness helper — NEW/INTERPRETIVE, not Python behaviour",
        },
        OutsideScienceUse {
            name: "Constant-time byte comparison",
            what_it_is: "Compare every byte and fold differences, so timing does not leak the token.",
            real_source: "Standard engineering practice; Python equivalent is hmac.compare_digest",
            used_for: "gateway.rs Bearer token check",
        },
        OutsideScienceUse {
            name: "Run-local counter packet ids",
            what_it_is: "A per-process counter formatted as 12 hex chars, standing in for uuid4 hex[:12].",
            real_source: "Implementation detail (Python uses uuid.uuid4().hex[:12])",
            used_for: "dirac.rs DiracPacket ids — unique within a run, not globally unique",
        },
    ]
}

/// Explicitly NOT used: psychology models that a reader might expect
/// behind a 'feeling' leg. Listed so the absence is visible, not
/// silent. Each entry names what would have to be GIVEN before it
/// could be registered.
pub fn explicitly_not_used() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Valence/arousal (affect) models",
            "No mapping from panel emo/ment values to valence/arousal is GIVEN in the wrapper or sources.",
        ),
        (
            "Facial-expression / emotion-recognition labels",
            "The vision prompt describes posture/focus/fatigue in words; no label set or mapping to M/E/R is GIVEN.",
        ),
        (
            "Any physics model beyond UQTN",
            "MER, the Dirac fluid, and the hemispheres are UQTN-internal; no outside physics is imported as canon.",
        ),
    ]
}

/// Print the shelf: what is used, and what is explicitly not used.
pub fn print_registry() {
    println!("Outside science — kept BESIDE the framework, never canon:");
    for item in registry() {
        println!("  [{}] {}", item.tag(), item.name);
        println!("      what: {}", item.what_it_is);
        println!("      source: {}", item.real_source);
        println!("      used for: {}", item.used_for);
    }
    println!("Explicitly NOT used (no GIVEN mapping; nothing invented):");
    for (name, reason) in explicitly_not_used() {
        println!("  - {}: {}", name, reason);
    }
}

/// A value tagged as outside science, with its registry source.
pub fn tag_outside<T>(value: T, source: &'static str) -> Tagged<T> {
    Tagged::new(value, Tag::OutsideScience, source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_nonempty_and_tagged_outside() {
        let r = registry();
        assert!(!r.is_empty());
        for item in &r {
            assert_eq!(item.tag(), Tag::OutsideScience);
        }
        assert!(!explicitly_not_used().is_empty());
    }
}
