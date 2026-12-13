//! brain_internet.rs — the brain internet system: the central brain
//! as a live thought processor on internet inflow.
//!
//! Sam's design (Dec 2, 2026, his words): the internet connection
//! goes through the central brain; it will act like the
//! consciousness for the AI. Information as thought for thinking —
//! pulled directly into the Unified Quantum-Temporal Navigation
//! network and used as a processing substrate. The internet needs
//! to be a virtual Dirac fluid that mimics how the brain moves
//! information. This module is that design running: the brain
//! drinks from the live internet, the inflow flows as Dirac fluid,
//! and the brain thinks on it as it flows — read the whole field
//! side-by-side, decide, step, report in plain words. Cycle after
//! cycle, for as long as Sam leaves it running.
//!
//! WHAT THIS MODULE IS: the live loop only. It owns no new
//! machinery — fetching is `word_ocean::fetch_text` (curl
//! subprocess, 30s timeout, 1,048,576-byte cap), the flow is
//! `dirac_fluid`, the thinking is `central_brain`, the word map
//! and memory are `memory_bridge`. No language model anywhere in
//! this path: the report is the brain thinking on the flow, not a
//! token guess. A fetch failure is reported plainly and the brain
//! still steps on the field it has — inflow is never faked.
//!
//! DERIVATION — where each part came from (see tags inline):
//! - Internet through the central brain (Dec 2, 2026 GIVEN): the
//!   connection goes through the brain; the brain is the thought
//!   processor, not a pipe with a model bolted on.
//! - Dirac fluid substrate (Dec 2, 2026 GIVEN): information flows
//!   as a virtual Dirac fluid; the flow field is the processing
//!   substrate and the brain thinks on the flow.
//! - Read side-by-side, decide, step (GIVEN shapes): the brain's
//!   existing read → decide → apply → observe step, unmodified —
//!   focus, flip, walk, hold by the rules already in
//!   `central_brain`.
//! - Memory in the first look (same as `ask`): the memory bridge
//!   loads at start and enters the fluid under topic "memory", so
//!   the brain's first look includes what it remembers.
//! - Plain words first (Dec 3, 2026 GIVEN voice): the cycle
//!   report leads in plain words — what came in, where it
//!   focused, what it did, settled or not — then the marker, then
//!   the measurements. Same voice as `ask`: turned over / turned
//!   slowly / stayed, settled or not, no jargon in the plain part.
//! - Learning by reading (Dec 3, 2026 GIVEN): the words it drinks
//!   enter the shared word map — food, not homework. Sam's
//!   corrections stand over the map at every save, the same rule
//!   as `learn`.
//!
//! WHAT IS UNVERIFIED HERE (proposals, not rulings — his seat;
//! one ruling flips any of them):
//! - The source list: 24 living science articles through the
//!   Wikipedia plain-text extracts API, across physics, chemistry,
//!   biology, astronomy, earth, math, medicine, and computer
//!   science. My picks, following his diet (all sciences; no wars,
//!   no politics). `--from <url>` drinks from one URL he picks
//!   instead.
//! - The cycle pace: 45 seconds between drinks by default. First
//!   drink is immediate.
//! - Hash-gated learning: a source's words enter the map only
//!   when its text changed since the last drink of that source
//!   (FNV hash, kept in memory for the run). Unchanged text still
//!   flows into the fluid for thinking but does not double-count
//!   in the map. Hashes live only for the run, so a restart
//!   re-learns each source once — his call if that should change.
//! - One packet per drink, characters split evenly across the
//!   legs — the same chars→legs split as `ask` (INTERPRETIVE
//!   mapping, even split is the neutral reading).
//! - The article text is pulled out of the Wikipedia JSON
//!   (`extract` field) so the brain thinks on the article, not
//!   the JSON scaffolding. A page with no extract field is drunk
//!   raw, exactly as `learn` drinks it.
//! - "Settled" for one step: the focus rests at the gate after
//!   the step. The report wording itself is fixed voice; the
//!   content is measured, every line of it.
//! - Save discipline: the map is saved after every learn and on
//!   clean exit, so Ctrl+C or a kill cannot lose what was
//!   learned. A word map that exists but cannot be read is never
//!   overwritten — the brain still thinks, it just does not save.
//!   A corrections file that cannot be read stops the save (fail
//!   closed, like `learn` — the mark is never silently dropped).
//! - The hypothesis the loop serves (Dec 2, 2026, his words):
//!   information as thought, the flow as substrate. The loop
//!   implements the drinking and the thinking; whether the
//!   hypothesis is correct is UNTESTED — this module proves
//!   nothing about it.

use std::collections::HashMap;

use crate::central_brain::{BrainMove, CentralBrain};
use crate::dirac_fluid::{DiracFluidFlow, FlowPacket, DEFAULT_VISCOSITY};
use crate::memory_bridge;
use crate::word_ocean::{self, WordOcean};
use crate::PLAIN_MARKER;

/// Seconds between drinks by default (UNVERIFIED number, my
/// choice — slow enough to watch it think, fast enough to feel
/// alive; his ruling flips it).
pub const DEFAULT_SECONDS_PER_CYCLE: u64 = 45;

/// One place the brain drinks from: a name it can say in plain
/// words, and the URL the words come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub name: String,
    pub url: String,
}

/// Percent-encode a Wikipedia title for the extracts API URL.
/// Unreserved characters pass through; everything else is %XX per
/// UTF-8 byte (a space becomes %20).
pub fn url_encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The Wikipedia plain-text extracts API URL for one article —
/// clean article text, no page furniture (verified Dec 12, 2026:
/// ~98% article text, the rest a thin JSON wrapper).
pub fn wikipedia_url(title: &str) -> String {
    format!(
        "https://en.wikipedia.org/w/api.php?action=query&prop=extracts&explaintext=1&format=json&titles={}",
        url_encode(title)
    )
}

/// The built-in rotation (UNVERIFIED picks, his seat): 24 living
/// science articles across the fields, following his diet — all
/// sciences, no wars, no politics. The brain drinks one per
/// cycle, in this order, then starts again.
pub fn builtin_sources() -> Vec<Source> {
    [
        // Physics
        "Quantum mechanics",
        "Black hole",
        "General relativity",
        "Superconductivity",
        // Chemistry
        "Chemical bond",
        "Spectroscopy",
        // Biology
        "DNA",
        "CRISPR",
        "Epigenetics",
        "Protein folding",
        // Astronomy
        "Dark matter",
        "Exoplanet",
        "Big Bang",
        "Gravitational wave",
        // Earth
        "Plate tectonics",
        "Seismology",
        // Math
        "Topology",
        "Information theory",
        "Chaos theory",
        // Medicine
        "Neuroscience",
        "Immunology",
        // Computer science
        "Machine learning",
        "Quantum computing",
        "Algorithm",
    ]
    .iter()
    .map(|title| Source {
        name: title.to_string(),
        url: wikipedia_url(title),
    })
    .collect()
}

/// Pull the article text out of a Wikipedia extracts API reply:
/// the value of the `"extract"` field, JSON-unescaped, so the
/// brain thinks on the article and not the JSON scaffolding
/// (UNVERIFIED choice). A page with no extract field comes back
/// raw, exactly as fetched — the same text `learn` would drink.
pub fn extract_article_text(fetched: &str) -> String {
    let Some(start) = fetched.find("\"extract\":\"") else {
        return fetched.to_string();
    };
    let body = &fetched[start + "\"extract\":\"".len()..];
    let mut out = String::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return out,
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('/') => out.push('/'),
                Some('b') | Some('f') => out.push(' '),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    match u32::from_str_radix(&hex, 16)
                        .ok()
                        .and_then(char::from_u32)
                    {
                        Some(ch) => out.push(ch),
                        // A lone surrogate or bad escape becomes a
                        // separator, never a word — harmless.
                        None => out.push(' '),
                    }
                }
                Some(other) => out.push(other),
                None => break,
            },
            _ => out.push(c),
        }
    }
    // Unterminated extract: what was read is what there is.
    out
}

/// FNV-1a hash of a text — the change detector for hash-gated
/// learning. Same text, same hash; changed text, new hash. No
/// dependency, no randomness.
pub fn hash_text(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// What one drink-and-think cycle produced: the full report
/// (plain first, marker, measurements), the plain part on its
/// own, and what happened — so the run loop knows whether to
/// save, and tests can read the plain words directly. The
/// record fields are read by tests and kept for the front end;
/// the terminal run prints `text` and acts on `learned`.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct CycleReport {
    /// Plain report, marker line, measurements — ready to print.
    pub text: String,
    /// The plain-words part only, before the marker.
    pub plain: String,
    /// The source this cycle drank from.
    pub source_name: String,
    /// The fetch reached the source. False means nothing came
    /// in and nothing was invented.
    pub fetched: bool,
    /// New words entered the word map this cycle (text changed
    /// since the last drink of this source).
    pub learned: bool,
}

/// The brain internet system, running: fluid, brain, word map,
/// and the rotation of sources it drinks from. It holds the
/// field between cycles — the flow does not reset when a new
/// drink comes in; the brain thinks on everything resident,
/// side-by-side, every cycle.
pub struct BrainInternet {
    fluid: DiracFluidFlow,
    brain: CentralBrain,
    ocean: WordOcean,
    /// Sources the word map was built from, as recorded.
    map_sources: Vec<String>,
    /// False when the saved map could not be read: the brain
    /// still thinks, but the map is never overwritten.
    can_save: bool,
    /// Last-seen text hash per source URL, for this run only
    /// (UNVERIFIED scope — a restart re-learns each source once).
    hashes: HashMap<String, u64>,
    source_list: Vec<Source>,
    /// Next source to drink from, rotating.
    next: usize,
    /// Cycles completed.
    pub cycles_done: usize,
}

impl BrainInternet {
    pub fn new(
        source_list: Vec<Source>,
        ocean: WordOcean,
        map_sources: Vec<String>,
        can_save: bool,
    ) -> Self {
        BrainInternet {
            fluid: DiracFluidFlow::new(DEFAULT_VISCOSITY),
            brain: CentralBrain::new(),
            ocean,
            map_sources,
            can_save,
            hashes: HashMap::new(),
            source_list,
            next: 0,
            cycles_done: 0,
        }
    }

    /// The first look: the memory enters the fluid under topic
    /// "memory" and its facts print with their staleness lines —
    /// the same first look as `ask` — then what the brain sees
    /// before the first drink.
    pub fn first_look(&mut self, memory: &memory_bridge::MemorySet) -> String {
        let mut out = String::new();
        out.push_str(&memory_bridge::memory_block(memory, &mut self.fluid));
        out.push_str("first look:\n");
        out.push_str(&self.brain.report(&self.fluid));
        out
    }

    /// One cycle: drink from the next source, the inflow enters
    /// the fluid as one packet under the source's name, new words
    /// enter the map, the brain reads the whole field
    /// side-by-side, decides, steps, and reports in plain words.
    ///
    /// The fetcher is injected so the cycle is testable offline;
    /// the live run passes `word_ocean::fetch_text`. A fetch
    /// failure skips the drink and the learning, says so plainly,
    /// and the brain still steps on the field it has — inflow is
    /// never faked.
    pub fn cycle(
        &mut self,
        fetch: &dyn Fn(&str) -> Result<String, String>,
    ) -> CycleReport {
        let source = self.source_list[self.next % self.source_list.len()].clone();
        self.next += 1;
        self.cycles_done += 1;

        let mut plain_lines: Vec<String> = Vec::new();
        let mut fetched = false;
        let mut learned = false;
        match fetch(&source.url) {
            Ok(raw) => {
                fetched = true;
                let text = extract_article_text(&raw);
                let words = word_ocean::words_of(&text);
                // The inflow enters the flow as one packet under
                // the source's name, characters split evenly
                // across the legs — the same split as `ask`.
                let n = text.chars().count();
                self.fluid.ingest(FlowPacket::new(
                    &source.name,
                    (n + 1) / 2,
                    n / 2,
                    &format!("brain-live: {}", source.name),
                ));
                plain_lines.push(format!(
                    "I read \"{}\" — {} words came in.",
                    source.name,
                    words.len()
                ));
                // Hash-gated learning: only changed text teaches.
                // Unchanged text still flowed in above for
                // thinking; it does not double-count in the map.
                let hash = hash_text(&text);
                if self.hashes.get(&source.url) == Some(&hash) {
                    plain_lines.push(
                        "The words were the same as last time, so I did not learn them twice."
                            .to_string(),
                    );
                } else {
                    self.hashes.insert(source.url.clone(), hash);
                    self.ocean.learn_words(&words);
                    if !self.map_sources.iter().any(|s| s == &source.url) {
                        self.map_sources.push(source.url.clone());
                    }
                    learned = true;
                    plain_lines
                        .push("The words were new, so I learned them.".to_string());
                }
            }
            Err(_) => {
                // Nothing came in, nothing invented. The brain
                // still steps on the field it has, below.
                plain_lines.push(format!(
                    "I could not reach \"{}\" — nothing invented.",
                    source.name
                ));
            }
        }

        // The brain reads the whole field side-by-side, decides,
        // and steps — the existing logic, unmodified.
        let rep = self.brain.step(&mut self.fluid);

        // Where it focused, in plain words.
        match &rep.focus {
            Some(focus) if focus == "memory" => plain_lines
                .push("I am thinking about what I remember most.".to_string()),
            Some(focus) => plain_lines
                .push(format!("I am thinking about \"{focus}\" most.")),
            None => plain_lines
                .push("Nothing is pulling at me most right now.".to_string()),
        }
        // What it did, in the plain voice Sam asked for.
        plain_lines.push(
            match rep.decided {
                BrainMove::Flip { .. } => "It turned over, and I moved.",
                BrainMove::Walk { .. } => "I turned it over slowly.",
                BrainMove::Hold { .. } => "I stayed right where I was.",
                BrainMove::NoReading => "I had nothing to read this time.",
            }
            .to_string(),
        );
        // Settled or not: the focus rests at the gate after the
        // step (UNVERIFIED definition — measured, not canned).
        let settled = rep.focus.as_ref().map_or(false, |focus| {
            self.brain
                .read(&self.fluid)
                .and_then(|reading| {
                    reading
                        .topics
                        .iter()
                        .find(|t| &t.topic == focus)
                        .map(|t| t.at_gate)
                })
                .unwrap_or(false)
        });
        plain_lines.push(
            if settled {
                "I have settled for now."
            } else {
                "I did not settle this time."
            }
            .to_string(),
        );

        let plain = plain_lines.join("\n");
        let technical = format!(
            "{}\nfocus: {} | move: {} | ledger balanced: {} | words heard in total: {} ({} distinct)\n",
            rep.summary,
            rep.focus.clone().unwrap_or_else(|| "none".to_string()),
            rep.decided.plain(),
            rep.continuity,
            self.ocean.words_heard(),
            self.ocean.distinct_words()
        );
        CycleReport {
            text: format!("{plain}\n{PLAIN_MARKER}\n{technical}"),
            plain,
            source_name: source.name,
            fetched,
            learned,
        }
    }

    /// Save the word map, with Sam's corrections standing over
    /// it — the same discipline as `learn`. Ok(true) saved;
    /// Ok(false) saving is off (the saved map could not be read
    /// at start and is never overwritten); Err when the
    /// corrections cannot be read (fail closed — the mark is
    /// never silently dropped) or the write fails. The caller
    /// warns plainly and the thinking goes on either way.
    pub fn save(&mut self) -> Result<bool, String> {
        if !self.can_save {
            return Ok(false);
        }
        let corr_path = memory_bridge::corrections_path_for(Some(
            &memory_bridge::shared_word_memory_path(),
        ));
        let corrections = memory_bridge::load_corrections(&corr_path)?;
        memory_bridge::apply_corrections(&mut self.ocean, &corrections);
        let save_path = memory_bridge::word_memory_path_for_save();
        // The save folder is made when missing, so a long run
        // never loses a save to a vanished directory.
        if let Some(parent) = save_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    format!("could not create {}: {e}", parent.display())
                })?;
            }
        }
        memory_bridge::save_word_memory(&save_path, &self.ocean, &self.map_sources)?;
        Ok(true)
    }
}

/// The live run: load what it remembers, first look, then drink
/// and think, cycle after cycle. First cycle runs immediately;
/// sleep between cycles. `max_cycles` of 0 means run until Sam
/// stops it (Ctrl+C) — the map is saved after every learn, so
/// stopping it loses nothing learned. `from` drinks from one
/// URL he picks instead of the built-in rotation.
pub fn run(seconds_per_cycle: u64, max_cycles: usize, from: Option<&str>) {
    let memory = memory_bridge::load_memory_for_run();
    // The shared word map, the same load as `learn` and `ask`:
    // legacy files merge in, nothing lost. A shared map that
    // exists but cannot be read is never overwritten — the brain
    // still thinks, it just does not save, and says so.
    let (ocean, map_sources, can_save) = match memory_bridge::load_shared_word_memory() {
        Ok(shared) => {
            if shared.migration_added_words {
                let from_list = shared
                    .migrated_from
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                eprintln!(
                    "brain-live: joined the old word memory into the shared map from {from_list} — nothing lost"
                );
            }
            (shared.ocean, shared.sources, true)
        }
        Err(e) => {
            eprintln!(
                "brain-live: word memory at {} could not be read ({e}) — thinking without saving; the saved map is untouched",
                memory_bridge::shared_word_memory_path().display()
            );
            (WordOcean::new(), Vec::new(), false)
        }
    };
    let source_list = match from {
        Some(url) => vec![Source {
            name: word_ocean::topic_for_url(url),
            url: url.to_string(),
        }],
        None => builtin_sources(),
    };
    let mut system = BrainInternet::new(source_list, ocean, map_sources, can_save);
    println!("== Krimoxous.AI — the brain on the live internet ==");
    print!("{}", system.first_look(&memory));
    loop {
        let rep = system.cycle(&word_ocean::fetch_text);
        print!("{}", rep.text);
        // Save after every learn, so Ctrl+C or a kill cannot
        // lose what was learned. A failed save is warned
        // plainly; the thinking goes on.
        if rep.learned {
            match system.save() {
                Ok(_) => {}
                Err(e) => eprintln!(
                    "brain-live: {e} — the words were heard but this save did not land"
                ),
            }
        }
        if max_cycles > 0 && system.cycles_done >= max_cycles {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(seconds_per_cycle));
    }
    // Clean exit: save once more, so the map on disk is the map
    // in the brain.
    match system.save() {
        Ok(true) => println!("I am stopping here. Everything I learned is saved."),
        Ok(false) => {
            println!("I am stopping here. I was thinking without saving this run.")
        }
        Err(e) => {
            eprintln!("brain-live: {e} — the final save did not land");
            println!("I am stopping here.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Words the plain report must never carry — the same list
    /// `ask` is held to. Checked with quoted spans (source names)
    /// stripped out, since a name can honestly hold any word.
    const PLAIN_BANNED: &[&str] = &[
        "mer", "phi", "chronon", "gap", "ledger", "density", "chiral", "coherence",
        "velocity", "turbulence", "laminar", "vessel", "thrust", "drag", "fuel",
        "seal", "gate", "packet", "topic", "flip", "walk", "hold", "cycle",
    ];

    fn strip_quoted(text: &str) -> String {
        let mut out = String::new();
        let mut in_quotes = false;
        for c in text.chars() {
            if c == '"' {
                in_quotes = !in_quotes;
            } else if !in_quotes {
                out.push(c);
            }
        }
        out
    }

    fn assert_plain_jargon_free(plain: &str) {
        let checked = strip_quoted(plain).to_lowercase();
        for word in PLAIN_BANNED {
            assert!(
                !checked.contains(word),
                "the plain report must never say {word}: {plain}"
            );
        }
    }

    fn test_sources() -> Vec<Source> {
        vec![
            Source {
                name: "Quantum mechanics".to_string(),
                url: "https://example.test/quantum".to_string(),
            },
            Source {
                name: "DNA".to_string(),
                url: "https://example.test/dna".to_string(),
            },
        ]
    }

    fn test_system() -> BrainInternet {
        BrainInternet::new(test_sources(), WordOcean::new(), Vec::new(), false)
    }

    #[test]
    fn builtin_rotation_is_24_living_science_articles() {
        let sources = builtin_sources();
        assert_eq!(sources.len(), 24);
        let mut names: Vec<&str> = sources.iter().map(|s| s.name.as_str()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 24, "every article named once");
        for s in &sources {
            assert!(
                s.url.starts_with(
                    "https://en.wikipedia.org/w/api.php?action=query&prop=extracts&explaintext=1&format=json&titles="
                ),
                "plain-text extracts API only: {}",
                s.url
            );
            assert!(!s.url.contains(' '), "titles are URL-encoded: {}", s.url);
        }
        // The fields Sam named are all in the rotation.
        for title in [
            "Quantum mechanics",
            "Chemical bond",
            "DNA",
            "Dark matter",
            "Plate tectonics",
            "Topology",
            "Neuroscience",
            "Machine learning",
        ] {
            assert!(
                sources.iter().any(|s| s.name == title),
                "{title} must be in the rotation"
            );
        }
    }

    #[test]
    fn wikipedia_url_encodes_titles() {
        assert_eq!(
            wikipedia_url("Quantum mechanics"),
            "https://en.wikipedia.org/w/api.php?action=query&prop=extracts&explaintext=1&format=json&titles=Quantum%20mechanics"
        );
        assert_eq!(url_encode("a/b"), "a%2Fb");
        assert_eq!(url_encode("DNA"), "DNA");
    }

    #[test]
    fn extract_pulls_the_article_out_of_the_json() {
        let fetched = r#"{"batchcomplete":"","query":{"pages":{"123":{"pageid":123,"title":"DNA","extract":"DNA is a molecule.\nIt carries \"instructions\" for life."}}}}"#;
        assert_eq!(
            extract_article_text(fetched),
            "DNA is a molecule.\nIt carries \"instructions\" for life."
        );
        // No extract field: the page comes back raw, as fetched.
        assert_eq!(
            extract_article_text("plain text page"),
            "plain text page"
        );
    }

    #[test]
    fn hash_is_stable_and_change_sensitive() {
        assert_eq!(hash_text("the sun is up"), hash_text("the sun is up"));
        assert_ne!(hash_text("the sun is up"), hash_text("the sun is down"));
    }

    #[test]
    fn cycle_drinks_thinks_and_reports_in_plain_words() {
        let mut system = test_system();
        let fetch = |_url: &str| {
            Ok(
                "quantum mechanics is the study of matter and energy at the smallest scales of nature"
                    .to_string(),
            )
        };
        let rep = system.cycle(&fetch);
        assert!(rep.fetched);
        assert!(rep.learned, "first drink of a source teaches");
        assert_eq!(rep.source_name, "Quantum mechanics");
        // What came in, where it focused, what it did, settled.
        assert!(
            rep.plain.contains("I read \"Quantum mechanics\""),
            "the plain report names what came in: {}",
            rep.plain
        );
        assert!(rep.plain.contains("words came in."));
        assert!(rep.plain.contains("The words were new, so I learned them."));
        assert!(rep.plain.contains("I am thinking about"));
        assert!(
            rep.plain.contains("It turned over, and I moved.")
                || rep.plain.contains("I turned it over slowly.")
                || rep.plain.contains("I stayed right where I was."),
            "what it did, in plain words: {}",
            rep.plain
        );
        assert!(
            rep.plain.contains("I have settled for now.")
                || rep.plain.contains("I did not settle this time."),
            "settled or not, said plainly: {}",
            rep.plain
        );
        assert_plain_jargon_free(&rep.plain);
        // Plain first, marker exactly once, measurements after.
        let marker = format!("\n{PLAIN_MARKER}\n");
        assert_eq!(rep.text.matches(&marker).count(), 1);
        assert!(rep.text.starts_with(&rep.plain));
        let technical = &rep.text[rep.plain.len() + marker.len()..];
        assert!(technical.contains("ledger balanced: true"));
        assert!(technical.contains("words heard in total:"));
        // The inflow is resident in the fluid under the source's
        // name, and the words are in the map.
        assert!(system.fluid.topic_density("Quantum mechanics").is_some());
        assert!(system.ocean.words_heard() > 0);
        assert!(system.ocean.known("quantum"));
    }

    #[test]
    fn unchanged_text_flows_but_does_not_teach_twice() {
        let mut system = BrainInternet::new(
            vec![Source {
                name: "DNA".to_string(),
                url: "https://example.test/dna".to_string(),
            }],
            WordOcean::new(),
            Vec::new(),
            false,
        );
        let text = RefCell::new("dna carries the instructions for life".to_string());
        let fetch = |_url: &str| Ok(text.borrow().clone());
        let first = system.cycle(&fetch);
        assert!(first.learned);
        let heard_after_first = system.ocean.words_heard();
        // Same text again: it flows in for thinking, but the map
        // does not double-count.
        let second = system.cycle(&fetch);
        assert!(second.fetched);
        assert!(!second.learned, "unchanged text must not teach twice");
        assert_eq!(system.ocean.words_heard(), heard_after_first);
        assert!(
            second
                .plain
                .contains("The words were the same as last time, so I did not learn them twice."),
            "said plainly: {}",
            second.plain
        );
        assert_plain_jargon_free(&second.plain);
        // Changed text teaches again.
        *text.borrow_mut() = "dna carries the instructions for all known life".to_string();
        let third = system.cycle(&fetch);
        assert!(third.learned, "changed text teaches");
        assert!(system.ocean.words_heard() > heard_after_first);
    }

    #[test]
    fn sources_rotate_in_order_and_wrap() {
        let mut system = test_system();
        let fetch = |_url: &str| Ok("some words to think on".to_string());
        let names: Vec<String> = (0..5)
            .map(|_| system.cycle(&fetch).source_name)
            .collect();
        assert_eq!(
            names,
            vec![
                "Quantum mechanics",
                "DNA",
                "Quantum mechanics",
                "DNA",
                "Quantum mechanics"
            ]
        );
        assert_eq!(system.cycles_done, 5);
    }

    #[test]
    fn fetch_failure_is_plain_and_the_brain_still_steps() {
        let mut system = test_system();
        // First cycle drinks fine, so the field has something in
        // it; the second cannot reach its source.
        let calls = RefCell::new(0);
        let fetch = |_url: &str| {
            let mut n = calls.borrow_mut();
            *n += 1;
            if *n == 1 {
                Ok("quantum mechanics is the study of matter and energy".to_string())
            } else {
                Err("fetch failed (curl exit 6): could not resolve host — no text, no learning, nothing invented".to_string())
            }
        };
        let first = system.cycle(&fetch);
        assert!(first.fetched && first.learned);
        let heard = system.ocean.words_heard();
        let second = system.cycle(&fetch);
        assert!(!second.fetched, "the failure is not dressed as success");
        assert!(!second.learned, "nothing came in, nothing learned");
        assert_eq!(system.ocean.words_heard(), heard);
        assert!(
            second.plain.contains("I could not reach \"DNA\" — nothing invented."),
            "the failure, in plain words: {}",
            second.plain
        );
        // The brain still stepped on the field it has.
        assert!(
            second.plain.contains("I am thinking about"),
            "still thinking on the resident field: {}",
            second.plain
        );
        assert_plain_jargon_free(&second.plain);
    }

    #[test]
    fn first_look_carries_the_memory() {
        let mut system = test_system();
        let memory = memory_bridge::MemorySet::from_bridge(
            memory_bridge::parse_memory_text(
                "project_name=Unified Quantum-Temporal Navigation\n\
                 assistant_identifier=Navigator\n\
                 generated_at=2026-08-17T23:22:59.556249+00:00\n",
                memory_bridge::BRIDGE_FILENAME,
            ),
        );
        let look = system.first_look(&memory);
        assert!(look.contains("Unified Quantum-Temporal Navigation"));
        assert!(look.contains("first look:"));
        // The memory topic is resident in the fluid before the
        // first drink.
        assert!(system.fluid.topic_density("memory").is_some());
        // And a cycle after the first look still thinks and
        // reports plainly.
        let fetch = |_url: &str| Ok("dna carries instructions".to_string());
        let rep = system.cycle(&fetch);
        assert!(rep.fetched);
        assert_plain_jargon_free(&rep.plain);
    }

    #[test]
    fn save_is_off_when_the_map_could_not_be_read() {
        // can_save false: save is a quiet no-op, never an
        // overwrite of a map that could not be read.
        let mut system = test_system();
        assert_eq!(system.save(), Ok(false));
    }
}
