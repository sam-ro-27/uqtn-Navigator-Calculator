// tags.rs — claim tagging discipline for the whole build.
//
// GROUNDING RULE (Sam): everything in this build comes from the
// Unified Quantum Temporal Navigation Theory (UQTN) FIRST. Anything
// else the build needs is drawn from the other sciences — psychology,
// physics, anything — the way the theory itself does (his GIVEN:
// each symbol is in every scientific field; it is unification of
// science itself). Real outside science is used as real science,
// kept BESIDE the framework and labeled as such — never merged into
// UQTN as if it were canon, and never invented.
//
// TAGS (from the wrapper, muse-wrapper-for-michael-martin.md):
//   GIVEN        — he gave it, or it comes straight from his notes /
//                  the source files. (Wrapper: "GIVEN — he gave it,
//                  or it comes straight from his notes.")
//   DERIVED      — worked out from GIVEN terms, steps shown.
//   INTERPRETIVE — a reading of it, not his words.
//   UNVERIFIED   — no source found yet; do not present as fact.
//   INTERNAL     — part of his own working system, not established
//                  outside it.
//   OUTSIDE_SCIENCE — NOT a wrapper tag. This build's extra shelf:
//                  real science / engineering from outside UQTN,
//                  used as real science beside the framework. See
//                  outside_science.rs. Never presented as UQTN canon.
//
// Every value that carries a claim in this build should be wrapped
// in `Tagged<T>` (or carry a `Tag` field) so a reader can always tell
// which shelf it sits on. A value with no source is UNVERIFIED, and
// an unmapped leg (four_legs.rs) never produces a number at all.

/// Claim tag. See module docs for the shelf each tag means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag {
    /// Stated in UQTN or the source files, verbatim.
    Given,
    /// Worked out from GIVEN terms, steps shown.
    Derived,
    /// A reading of GIVEN material, not his words.
    Interpretive,
    /// No source found yet; do not present as fact.
    Unverified,
    /// Part of his own working system, not established outside it.
    Internal,
    /// Real outside science / engineering, kept beside the framework.
    /// Never UQTN canon. See outside_science.rs.
    OutsideScience,
}

impl Tag {
    pub fn label(self) -> &'static str {
        match self {
            Tag::Given => "GIVEN",
            Tag::Derived => "DERIVED",
            Tag::Interpretive => "INTERPRETIVE",
            Tag::Unverified => "UNVERIFIED",
            Tag::Internal => "INTERNAL",
            Tag::OutsideScience => "OUTSIDE SCIENCE",
        }
    }
}

impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// A value together with its tag and the source it rests on.
/// `source` is a citation: a file path + section, or a named
/// standard for OUTSIDE_SCIENCE items. Never empty for GIVEN.
#[derive(Debug, Clone, PartialEq)]
pub struct Tagged<T> {
    pub value: T,
    pub tag: Tag,
    pub source: &'static str,
}

impl<T> Tagged<T> {
    pub fn new(value: T, tag: Tag, source: &'static str) -> Self {
        Tagged { value, tag, source }
    }

    /// A GIVEN value, with its source citation.
    pub fn given(value: T, source: &'static str) -> Self {
        Tagged::new(value, Tag::Given, source)
    }

    /// An UNVERIFIED value — no source; must not be presented as fact.
    pub fn unverified(value: T, source: &'static str) -> Self {
        Tagged::new(value, Tag::Unverified, source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_label_correctly() {
        assert_eq!(Tag::Given.label(), "GIVEN");
        assert_eq!(Tag::Derived.label(), "DERIVED");
        assert_eq!(Tag::Interpretive.label(), "INTERPRETIVE");
        assert_eq!(Tag::Unverified.label(), "UNVERIFIED");
        assert_eq!(Tag::Internal.label(), "INTERNAL");
        assert_eq!(Tag::OutsideScience.label(), "OUTSIDE SCIENCE");
    }
}
