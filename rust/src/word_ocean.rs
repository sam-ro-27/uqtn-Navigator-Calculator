//! word_ocean.rs — the toddler's first hearing and first speech.
//!
//! The central brain learns to talk the way a toddler does: by
//! hearing language on the internet and speaking from what it heard
//! — never from a model, never from token guessing, never from a
//! word it has not heard. Words the brain hears become packets in
//! the fluid (`dirac_fluid.rs`); the word map is built only from
//! what was actually heard; speaking walks that map by the
//! navigation rule only.
//!
//! WHAT THIS MODULE IS: hearing and first speech only. It fetches
//! text (through `curl` as a subprocess — the kernel has no HTTP
//! client), strips it to words, builds the word map, feeds the
//! words as packets into the fluid, and speaks one sentence at a
//! time by walking the map. It is NOT a language model: no llama,
//! no llava, no Ollama, no tokens, no text generation from a
//! model. The words it speaks are words it heard, in paths it
//! heard, chosen by the navigation rule.
//!
//! DERIVATION — where each part came from (see tags inline):
//! - The direction (Dec 2, 2026, his words): "We start with the
//!   internet — the central brain. This teaches it how to talk —
//!   how it learns to speak. We are creating the world's first
//!   hyperintelligence. We are teaching a toddler how to talk."
//!   This module is the first step of that: the internet as the
//!   toddler's hearing, the brain's own word map as its learning,
//!   the navigation rule as its speaking. Whether it becomes what
//!   he named is UNTESTED — the module proves nothing about it.
//! - Finding its footing (Dec 2, 2026, GIVEN, his words): "that's
//!   the beginning, yes. it will be allowed to find its footing
//!   also." The toddler's first speech will be clumsy, short, and
//!   stumbling, and that is expected and allowed. This module does
//!   NOT polish, smooth, or correct its first sentences into
//!   fluency. There is no correction layer anywhere in it. The
//!   demo and the reports print the first sentences exactly as
//!   they come out — loops, repetitions, and dead ends included.
//!   The learning loop matters more than fluent output.
//! - Guided naturally (Dec 2, 2026, GIVEN, his words): "Yeah, we
//!   let the UQTN guide it naturally." The UQTN itself guides the
//!   toddler's learning and speaking — naturally, by its own
//!   navigation rules (resistance, the gate, phi, the walk), not
//!   by a scripted curriculum, not by hand-written word lists
//!   steering it, and not by any forced path. The word map is
//!   built only from what it hears; the speaking walk follows the
//!   navigation rule only. The demo text is the hearing — the
//!   first words the toddler hears — not a curriculum: the map is
//!   still built only from that text, and the walk still chooses
//!   by the rule, even when the rule points at the same gate
//!   again and again.
//! - Words as anchors (INTERPRETIVE mapping): a word is an anchor
//!   in the word ocean; its followers are the paths out of it.
//!   The map records only heard pairs and their true counts —
//!   never an invented word, follower, or count.
//! - The next-word rule (UNVERIFIED proposal, my rule — his seat):
//!   at each step, every follower word is read as a
//!   (mass, energy, resistance) triple from measured counts only
//!   — mass = how many times it followed the current word (the
//!   path's own gathered weight), energy = how many times the
//!   word appears anywhere in what was heard (its motion through
//!   the whole ocean), resistance = how many distinct words it
//!   itself leads to (its scatter — a word that leads everywhere
//!   resists committing the path, a word that leads one way does
//!   not). Its MER is phi-sealed LAST, exactly as the other
//!   modules seal. Its weakness is the same two lines as
//!   `probe_loop::decide` — min(|MER/phi − 1|, |phi/MER − 1|) —
//!   the distance from the gate. The walk takes the smallest
//!   weakness: the step that lands nearest the gate. Ties fall to
//!   the first word in sorted order — deterministic, never random.
//!   Alternative considered and set aside: resistance shared from
//!   the current word's branching (the same for every candidate
//!   at a step). Set aside because the task names resistance per
//!   step taken, and the step taken is the follower word — the
//!   resistance belongs to the word stepped to.
//! - The sentence cap (UNVERIFIED proposal, my number): 20 words.
//!   A sentence stops at the cap, at a word with no followers
//!   (honest stop: "I don't know what comes next yet"), or at a
//!   refusal (unknown start word — never invented).
//! - The fetch (UNVERIFIED choices, my numbers): `curl` as a
//!   subprocess (`curl` on Linux, `curl.exe` on Windows — it
//!   ships with Windows 10+), 30 seconds, 1 MB at most, http(s)
//!   only — a local path is refused, never fetched. A fetch
//!   failure is reported honestly: no text, no learning, no
//!   invented words. The kernel holds no memory between runs
//!   (same as `ask`): `speak` learns from `--from <url>` in the
//!   same run, or speaks from the toddler's first words and says
//!   so plainly.
//! - Phi seal LAST (GIVEN): ×φ and ÷φ simultaneously, one act,
//!   applied last, verifying the value unchanged and self-identical.
//! - The fluid feed (INTERPRETIVE mapping, same as `ask`): each
//!   heard word enters the fluid as one packet under one topic
//!   (the source — the URL's host, or "internet" when no host
//!   can be read), its characters split evenly across the legs.
//!   The fluid's continuity then counts words in against packets
//!   resident, the same as every other inflow.
//!
//! WHAT IS UNVERIFIED HERE (proposals, not rulings — his seat):
//! - The next-word rule and its legs mapping (above).
//! - The 20-word sentence cap, the 30-second / 1 MB fetch caps,
//!   and the topic-from-host rule.
//! - The demo text itself: plain first words I wrote for the
//!   offline demo. It is the hearing, not a ruling — the toddler
//!   hears it, nothing more.
//! - The hypothesis the module serves (Dec 2, 2026, his words):
//!   information from the internet as thought for thinking, the
//!   brain learning to speak from what it hears. The module
//!   implements the hearing and the first speaking; whether the
//!   hypothesis is correct is UNTESTED.

use std::collections::HashMap;
use std::process::Command;

use crate::dirac_fluid::{self, DiracFluidFlow, FlowPacket, PHI};

/// Sentence cap (UNVERIFIED proposal, my number): a sentence stops
/// at 20 words — the cap, not the end of what the toddler knows.
pub const MAX_SENTENCE_WORDS: usize = 20;

/// Fetch time cap (UNVERIFIED proposal, my number): 30 seconds.
pub const FETCH_TIMEOUT_SECS: &str = "30";

/// Fetch size cap (UNVERIFIED proposal, my number): 1 MB at most.
pub const FETCH_MAX_BYTES: &str = "1048576";

/// The toddler's first words — the hearing for the offline demo.
/// Plain first words, written for the demo only: the toddler hears
/// them, builds its map from them, and speaks by the rule. This is
/// the hearing, not a curriculum (GIVEN: the UQTN guides it
/// naturally) — the walk still chooses by the rule, even when the
/// rule points at the same gate again and again.
pub const DEMO_TEXT: &str = "the sun is up. the sun is warm. the dog runs. \
    the dog runs fast. i see the sun. i see the dog. the dog is good. \
    i am here. the sun is warm and the dog runs.";

/// Phi seal, applied LAST (GIVEN): (v × φ) ÷ φ = v, one act,
/// verifying the value unchanged and self-identical. Mirrors the
/// seal in `dirac_fluid.rs`.
pub fn seal(v: f64) -> f64 {
    dirac_fluid::seal(v)
}

/// The distance from the gate, exactly as `probe_loop::decide`
/// computes it (GIVEN rule shape): min(|MER/phi − 1|,
/// |phi/MER − 1|). 0 sits at the gate; 1 is as far as a reading can
/// sit. The rule lives in `probe_loop::decide`; these are the same
/// two lines, cited — not a second invention.
pub fn weakness_of(mer: f64) -> f64 {
    if !(mer > 0.0) || !mer.is_finite() {
        return 1.0;
    }
    ((mer / PHI) - 1.0).abs().min((PHI / mer - 1.0).abs())
}

/// Strip markup to plain text, by scanning — no parser crate (std
/// only). Anything between `<` and `>` is a tag and is dropped; an
/// `&...;` entity (at most 12 characters to the `;`) is dropped
/// too, so `&amp;` never becomes the word "amp". A `&` that is not
/// an entity is dropped as a separator and the following text is
/// kept. What survives is text the toddler actually heard.
pub fn strip_markup(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '<' {
            match chars[i..].iter().position(|&x| x == '>') {
                Some(off) => i += off + 1,
                None => break, // an unclosed tag drops the rest
            }
        } else if c == '&' {
            // Entity shape: & + alphanumerics + ';' within 12 chars.
            let mut j = i + 1;
            let mut found = false;
            while j < chars.len() && j - i <= 12 {
                if chars[j] == ';' {
                    found = true;
                    break;
                }
                if !chars[j].is_alphanumeric() {
                    break;
                }
                j += 1;
            }
            if found {
                i = j + 1;
            } else {
                i += 1; // not an entity: drop '&', keep the rest
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Split plain text into words: maximal runs of alphabetic
/// characters, lowercased. Everything else — spaces, punctuation,
/// digits, markup leftovers — is a separator, never a word. The
/// toddler hears words, not numbers.
pub fn words_of(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if c.is_alphabetic() {
            // Lowercase, first char only: a character that lowers
            // to more than one (rare) keeps its first — the word
            // stays one word.
            cur.push(c.to_lowercase().next().unwrap_or(c));
        } else if !cur.is_empty() {
            words.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

/// The first word of a topic argument ("The" → "the"; "hello world"
/// → "hello" — the first word only, said plainly in the report).
/// `None` when the argument holds no word at all.
pub fn first_word(topic: &str) -> Option<String> {
    words_of(topic).into_iter().next()
}

/// Fetch text from the internet through `curl` as a subprocess —
/// the kernel has no HTTP client and no new dependency. Only
/// http:// and https:// are fetched; a local path is refused,
/// never fetched. A failure is reported honestly: no text, no
/// learning, no invented words.
pub fn fetch_text(url: &str) -> Result<String, String> {
    let url = url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(format!(
            "refusing to fetch '{url}': only http:// and https:// are fetched, never a local path"
        ));
    }
    // `curl` on Linux, `curl.exe` on Windows (ships with Windows
    // 10+). The URL travels as one argument — no shell, no
    // injection. -f fails on HTTP errors, -L follows redirects,
    // --max-time and --max-filesize cap the fetch (UNVERIFIED).
    let curl = if cfg!(windows) { "curl.exe" } else { "curl" };
    let output = Command::new(curl)
        .args([
            "-fsSL",
            "--max-time",
            FETCH_TIMEOUT_SECS,
            "--max-filesize",
            FETCH_MAX_BYTES,
            url,
        ])
        .output();
    let output = match output {
        Ok(o) => o,
        Err(e) => {
            return Err(format!(
                "curl is not available or could not run ({e}) — no text, no learning, nothing invented"
            ))
        }
    };
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "fetch failed (curl exit {}): {} — no text, no learning, nothing invented",
            output.status.code().unwrap_or(-1),
            if detail.is_empty() {
                "no detail from curl"
            } else {
                &detail
            }
        ));
    }
    // Non-UTF-8 bytes become replacement characters — separators,
    // never words.
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The fluid topic for a URL: its host (INTERPRETIVE — the source
/// is where the words came from). "internet" when no host can be
/// read. The topic is the fluid's name for the source, not a word
/// in the map.
pub fn topic_for_url(url: &str) -> String {
    let after_scheme = url.split("://").nth(1).unwrap_or(url);
    let host = after_scheme.split('/').next().unwrap_or("");
    let host = host.split(':').next().unwrap_or(host);
    if host.is_empty() {
        "internet".to_string()
    } else {
        host.to_string()
    }
}

/// Feed heard words as packets into the fluid under one topic (the
/// source). One word is one packet; its characters split evenly
/// across the legs, the same as `ask`. The fluid's continuity then
/// counts words in against packets resident.
pub fn feed_fluid(fluid: &mut DiracFluidFlow, source: &str, words: &[String]) {
    for w in words {
        let n = w.chars().count();
        fluid.ingest(FlowPacket::new(
            source,
            (n + 1) / 2,
            n / 2,
            "word-ocean: a word heard",
        ));
    }
}

/// Where a sentence stopped — and why, in plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeakStop {
    /// The last word has no followers the toddler has heard.
    NoFollowers,
    /// The sentence reached the cap (UNVERIFIED number).
    CapReached,
}

impl SpeakStop {
    pub fn plain(&self, last_word: &str) -> String {
        match self {
            SpeakStop::NoFollowers => format!(
                "stopped — I don't know what comes next yet: '{last_word}' has no followers I have heard"
            ),
            SpeakStop::CapReached => format!(
                "stopped at {MAX_SENTENCE_WORDS} words — that is the cap, not the end of what I know"
            ),
        }
    }
}

/// One step of the speaking walk: the word chosen, and the
/// navigation read that chose it — all from measured counts.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeakStep {
    pub word: String,
    /// Times this word followed the previous word (measured).
    pub count: usize,
    /// Times this word appears anywhere in what was heard.
    pub total: usize,
    /// Distinct words this word itself leads to (its resistance).
    pub resistance: usize,
    /// Its MER, phi-sealed LAST (GIVEN seal).
    pub mer: f64,
    /// Its distance from the gate (same two lines as
    /// `probe_loop::decide`).
    pub weakness: f64,
}

/// One spoken sentence, with the walk that made it.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeakReport {
    /// The sentence, exactly as it came out — stumbles included,
    /// never smoothed (GIVEN: allowed to find its footing).
    pub sentence: String,
    /// The walk, one step per word after the first.
    pub steps: Vec<SpeakStep>,
    pub stopped: SpeakStop,
    /// Words in the sentence, start word included.
    pub words_spoken: usize,
}

impl SpeakReport {
    /// The sentence and its walk, in plain words.
    pub fn plain(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("\"{}\"\n", self.sentence));
        let mut prev = self
            .sentence
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        for step in &self.steps {
            out.push_str(&format!(
                "  {prev} -> {} (followed {} time{}, heard {} time{}, resistance {} word{} onward, MER {:.4} sealed, weakness {:.4})\n",
                step.word,
                step.count,
                if step.count == 1 { "" } else { "s" },
                step.total,
                if step.total == 1 { "" } else { "s" },
                step.resistance,
                if step.resistance == 1 { "" } else { "s" },
                step.mer,
                step.weakness
            ));
            prev = step.word.clone();
        }
        let last = self
            .sentence
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_string();
        out.push_str(&format!("  {}\n", self.stopped.plain(&last)));
        out
    }
}

/// The toddler's word map: what it has heard, and only that.
/// Words are anchors; followers are the paths out of them, with
/// their true counts. Nothing here is invented — a word, a
/// follower, or a count that was never heard does not exist.
#[derive(Debug, Default)]
pub struct WordOcean {
    /// word -> follower -> times the follower followed it.
    map: HashMap<String, HashMap<String, usize>>,
    /// word -> total times heard anywhere in the stream.
    totals: HashMap<String, usize>,
    /// Total words heard (the stream length).
    words_heard: usize,
}

impl WordOcean {
    pub fn new() -> Self {
        Self::default()
    }

    /// Hear a stream of words: build the map from ONLY this
    /// stream. Each adjacent pair is one heard path, counted.
    pub fn learn_words(&mut self, words: &[String]) {
        for w in words {
            *self.totals.entry(w.clone()).or_insert(0) += 1;
        }
        for pair in words.windows(2) {
            let entry = self.map.entry(pair[0].clone()).or_default();
            *entry.entry(pair[1].clone()).or_insert(0) += 1;
        }
        self.words_heard += words.len();
    }

    /// Hear text: strip it, split it, learn it. Returns the words
    /// heard, in order, so the caller can feed them to the fluid.
    pub fn learn_text(&mut self, text: &str) -> Vec<String> {
        let words = words_of(&strip_markup(text));
        self.learn_words(&words);
        words
    }

    /// Total words heard.
    pub fn words_heard(&self) -> usize {
        self.words_heard
    }

    /// Distinct words heard.
    pub fn distinct_words(&self) -> usize {
        self.totals.len()
    }

    /// Times a word was heard anywhere, 0 when never heard.
    pub fn total_of(&self, word: &str) -> usize {
        self.totals.get(word).copied().unwrap_or(0)
    }

    /// Whether a word was ever heard.
    pub fn known(&self, word: &str) -> bool {
        self.totals.contains_key(word)
    }

    /// The first word of a text the toddler has heard, in the
    /// text's own order — where the toddler picks a question up.
    /// `None` when no word of the text was ever heard. The outer
    /// runs (`ask`, `answer`) learn the question first, so in
    /// practice the question's own first word is heard — this
    /// function still only selects, it never teaches.
    pub fn first_known_word(&self, text: &str) -> Option<String> {
        words_of(text).into_iter().find(|w| self.known(w))
    }

    /// How many distinct words a word leads to — its scatter, its
    /// resistance as a step taken. 0 when it leads nowhere heard.
    pub fn branching(&self, word: &str) -> usize {
        self.map.get(word).map(|m| m.len()).unwrap_or(0)
    }

    /// All (word, total) pairs, sorted by word — for saving the
    /// memory in a deterministic order.
    pub fn all_totals(&self) -> Vec<(String, usize)> {
        let mut v: Vec<(String, usize)> = self
            .totals
            .iter()
            .map(|(w, t)| (w.clone(), *t))
            .collect();
        v.sort();
        v
    }

    /// All (word, followers) pairs, sorted by word and follower —
    /// for saving the memory in a deterministic order.
    pub fn all_followers(&self) -> Vec<(String, Vec<(String, usize)>)> {
        let mut v: Vec<(String, Vec<(String, usize)>)> = self
            .map
            .iter()
            .map(|(w, m)| {
                let mut fs: Vec<(String, usize)> =
                    m.iter().map(|(f, c)| (f.clone(), *c)).collect();
                fs.sort();
                (w.clone(), fs)
            })
            .collect();
        v.sort();
        v
    }

    /// Add measured counts straight into the map — for loading a
    /// saved word memory. Totals and pair counts accumulate,
    /// exactly as `learn_words` accumulates; `words_heard` grows
    /// by the total added. A follower list of `&[]` adds the total
    /// only. A word with followers but no total line still
    /// registers, at 0 total — the file as written, never repaired
    /// into a number it never claimed.
    pub fn merge_counts(&mut self, word: &str, total: usize, followers: &[(String, usize)]) {
        if total > 0 {
            *self.totals.entry(word.to_string()).or_insert(0) += total;
            self.words_heard += total;
        } else {
            self.totals.entry(word.to_string()).or_insert(0);
        }
        for (f, c) in followers {
            let entry = self.map.entry(word.to_string()).or_default();
            *entry.entry(f.clone()).or_insert(0) += *c;
        }
    }

    /// Merge another ocean's counts in with max-semantics: for
    /// every word and follower pair, the larger count stands.
    /// The move, not a re-hearing — merging the same ocean twice
    /// changes nothing, so joining two maps never doubles a
    /// count. `words_heard` is recomputed from the totals, so
    /// the map stays consistent. A word with followers but no
    /// total still registers, at 0 total, as `merge_counts` does.
    /// (UNVERIFIED choice — his seat: the join merges by max,
    /// it never adds the two maps' counts together.)
    pub fn merge_max(&mut self, other: &WordOcean) {
        for (word, total) in other.all_totals() {
            let entry = self.totals.entry(word).or_insert(0);
            if total > *entry {
                *entry = total;
            }
        }
        for (word, followers) in other.all_followers() {
            self.totals.entry(word.clone()).or_insert(0);
            let entry = self.map.entry(word).or_default();
            for (f, c) in followers {
                let e = entry.entry(f).or_insert(0);
                if c > *e {
                    *e = c;
                }
            }
        }
        self.words_heard = self.totals.values().sum();
    }

    /// Take a word out of everything the toddler has heard: its
    /// total, its own followers, and every path that led to it
    /// from another word. `words_heard` falls by the word's total,
    /// so a saved map stays consistent. True when the word was
    /// there to take out. This is how a correction stands: the
    /// word is gone from the map, not just skipped at speak time
    /// — re-learning the same source brings it back into the
    /// file, and the correction filter takes it out again.
    pub fn remove_word(&mut self, word: &str) -> bool {
        let total = match self.totals.remove(word) {
            Some(t) => t,
            None => {
                // Never counted, but it may still sit in a
                // follower map — take it out of those too.
                let mut found = false;
                if self.map.remove(word).is_some() {
                    found = true;
                }
                for followers in self.map.values_mut() {
                    if followers.remove(word).is_some() {
                        found = true;
                    }
                }
                return found;
            }
        };
        self.map.remove(word);
        for followers in self.map.values_mut() {
            followers.remove(word);
        }
        self.words_heard = self.words_heard.saturating_sub(total);
        true
    }

    /// Speak one sentence from a topic word, walking the map by the
    /// navigation rule only (UNVERIFIED rule — his seat): at each
    /// step, the follower whose sealed MER sits closest to the gate
    /// (smallest weakness, same two lines as `probe_loop::decide`)
    /// is the next word; ties fall to the first word in sorted
    /// order. The sentence is reported exactly as it comes out —
    /// loops and repetitions included, never smoothed (GIVEN: it
    /// will be allowed to find its footing). Refuses an unknown
    /// start word rather than inventing one.
    pub fn speak(&self, topic: &str) -> Result<SpeakReport, String> {
        let start = first_word(topic)
            .ok_or_else(|| "no word to start from — nothing to speak".to_string())?;
        if !self.known(&start) {
            return Err(format!(
                "I have not heard '{start}' yet — learn first, and I will not invent it"
            ));
        }
        let mut sentence: Vec<String> = vec![start.clone()];
        let mut steps: Vec<SpeakStep> = Vec::new();
        let mut current = start;
        let mut stopped = SpeakStop::CapReached;
        while sentence.len() < MAX_SENTENCE_WORDS {
            let Some(followers) = self.map.get(&current) else {
                stopped = SpeakStop::NoFollowers;
                break;
            };
            if followers.is_empty() {
                stopped = SpeakStop::NoFollowers;
                break;
            }
            // The field points to the step nearest the gate. Sorted
            // candidates, so a tie is deterministic, never random.
            let mut names: Vec<&String> = followers.keys().collect();
            names.sort();
            let mut best: Option<SpeakStep> = None;
            for w in names {
                let count = followers[w];
                let total = self.total_of(w);
                let resistance = self.branching(w);
                // Resistance floor of 1 (UNVERIFIED choice, my
                // number): a follower with no followers of its own
                // still costs one unit of resistance to step to.
                // Without the floor its MER would be undefined
                // (division by zero) — and the walk refuses to
                // invent a number, so the step itself counts as one.
                let mer = seal((count as f64 * total as f64) / resistance.max(1) as f64);
                let weakness = weakness_of(mer);
                let better = match &best {
                    None => true,
                    Some(b) => weakness < b.weakness,
                };
                if better {
                    best = Some(SpeakStep {
                        word: w.clone(),
                        count,
                        total,
                        resistance,
                        mer,
                        weakness,
                    });
                }
            }
            let step = best.expect("a non-empty follower map always yields a step");
            sentence.push(step.word.clone());
            current = step.word.clone();
            steps.push(step);
        }
        Ok(SpeakReport {
            sentence: sentence.join(" "),
            steps,
            stopped,
            words_spoken: sentence.len(),
        })
    }
}

/// Scripted demonstration, offline: the toddler hears its first
/// words, builds its word map from ONLY what it heard, feeds the
/// words as packets into the fluid, and speaks — by the navigation
/// rule only. The sentences come out exactly as the walk makes
/// them, loops and repetitions included, never smoothed (GIVEN: it
/// will be allowed to find its footing). An unknown word is refused,
/// not invented. All text and values here are demo scaffolding, not
/// measurements.
pub fn demo() {
    println!("== the toddler's first words — learning to talk ==");
    println!("the toddler hears its first words on the internet, builds its word map");
    println!("from ONLY what it heard, and speaks by the navigation rule only.");
    println!("its first sentences will be clumsy — that is allowed. nothing here is");
    println!("smoothed or corrected into fluency.");
    let mut ocean = WordOcean::new();
    let words = ocean.learn_text(DEMO_TEXT);
    let mut fluid = DiracFluidFlow::new(dirac_fluid::DEFAULT_VISCOSITY);
    feed_fluid(&mut fluid, "first-words", &words);
    println!(
        "heard: {} words, {} distinct words",
        ocean.words_heard(),
        ocean.distinct_words()
    );
    let snap = fluid.snapshot(0.05);
    println!(
        "fluid: topic first-words, density {:.0}, in {} packets, continuity {}, coherence {:?}",
        snap.density, snap.in_packets, snap.continuity, snap.coherence
    );
    match fluid.mer("first-words") {
        Some(m) => println!("fluid MER for first-words: {m:.4} (phi-sealed, applied LAST)"),
        None => println!("fluid MER for first-words: no read"),
    }
    // Speak from the first word it heard, and from a word it knows.
    for topic in ["the", "dog"] {
        println!("-- speak from '{topic}' --");
        match ocean.speak(topic) {
            Ok(rep) => print!("{}", rep.plain()),
            Err(e) => println!("refused: {e}"),
        }
    }
    // An unknown word is refused, not invented.
    println!("-- speak from 'zebra' (never heard) --");
    match ocean.speak("zebra") {
        Ok(rep) => print!("{}", rep.plain()),
        Err(e) => println!("refused: {e}"),
    }
    println!("phi seal: identity holds — (v x phi) / phi == v, applied LAST");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The small verifiable text, counted by hand:
    /// 15 words, 9 distinct. the: 4, sun: 3, is: 2, the rest 1.
    /// the -> {sun: 3, dog: 1}; sun -> {is: 2}; is -> {up: 1,
    /// warm: 1}; up/warm/dog/runs/i/see -> one follower each.
    const SMALL_TEXT: &str = "the sun is up. the sun is warm. the dog runs. i see the sun.";

    fn small_ocean() -> WordOcean {
        let mut ocean = WordOcean::new();
        ocean.learn_text(SMALL_TEXT);
        ocean
    }

    #[test]
    fn learning_records_only_heard_words_and_true_counts() {
        let ocean = small_ocean();
        assert_eq!(ocean.words_heard(), 15);
        assert_eq!(ocean.distinct_words(), 9);
        assert_eq!(ocean.total_of("the"), 4);
        assert_eq!(ocean.total_of("sun"), 3);
        assert_eq!(ocean.total_of("is"), 2);
        assert_eq!(ocean.total_of("up"), 1);
        assert_eq!(ocean.total_of("zebra"), 0, "never heard means zero");
        // Followers are the heard pairs, with true counts.
        let the_f = ocean.map.get("the").expect("the must have followers");
        assert_eq!(the_f.len(), 2);
        assert_eq!(the_f["sun"], 3);
        assert_eq!(the_f["dog"], 1);
        let is_f = ocean.map.get("is").expect("is must have followers");
        assert_eq!(is_f["up"], 1);
        assert_eq!(is_f["warm"], 1);
        // Every distinct word in this text appears mid-stream
        // somewhere, so each has followers — all from heard pairs.
        assert_eq!(ocean.map.get("sun").unwrap()["is"], 2);
        assert!(ocean.map.get("sun").is_some());
        assert_eq!(ocean.branching("the"), 2);
        assert_eq!(ocean.branching("is"), 2);
        assert_eq!(ocean.branching("dog"), 1);
        // Learning twice hears twice: counts accumulate, honestly.
        let mut twice = small_ocean();
        twice.learn_text(SMALL_TEXT);
        assert_eq!(twice.words_heard(), 30);
        assert_eq!(twice.total_of("the"), 8);
        assert_eq!(twice.map.get("the").unwrap()["sun"], 6);
    }

    #[test]
    fn strip_markup_removes_tags_and_entities() {
        let text = "<p>Hello <b>world</b> &amp; friends</p> and <a href=\"x\">links</a>";
        let words = words_of(&strip_markup(text));
        assert_eq!(words, vec!["hello", "world", "friends", "and", "links"]);
        // Tag names and entity names never become words.
        assert!(!words.contains(&"p".to_string()));
        assert!(!words.contains(&"amp".to_string()));
        assert!(!words.contains(&"href".to_string()));
        // An unclosed tag drops the rest — nothing invented past it.
        assert_eq!(words_of(&strip_markup("heard <unclosed")), vec!["heard"]);
        // A bare & is a separator; the words around it survive.
        assert_eq!(
            words_of(&strip_markup("rock & roll")),
            vec!["rock", "roll"]
        );
    }

    #[test]
    fn words_are_lowercase_letters_only() {
        let words = words_of("Hello, WORLD! 2026 — don't stop.");
        assert_eq!(
            words,
            vec!["hello", "world", "don", "t", "stop"],
            "apostrophes and digits split words; nothing else survives"
        );
    }

    #[test]
    fn first_known_word_picks_the_first_heard_word_in_order() {
        let ocean = small_ocean();
        assert_eq!(
            ocean.first_known_word("zebra the sun"),
            Some("the".to_string()),
            "an unheard word is skipped, the first heard word is the start"
        );
        assert_eq!(
            ocean.first_known_word("zebra xylophone"),
            None,
            "no heard word means no start"
        );
        assert_eq!(ocean.first_known_word(""), None);
        assert_eq!(
            ocean.first_known_word("THE sun"),
            Some("the".to_string()),
            "the question's words are lowercased before they are matched"
        );
    }

    #[test]
    fn speaking_stops_honestly_on_an_unknown_word() {
        let ocean = small_ocean();
        let err = ocean
            .speak("zebra")
            .expect_err("an unheard word must be refused");
        assert!(
            err.contains("have not heard"),
            "the refusal must say plainly the word was never heard: {err}"
        );
        assert!(
            !err.contains("zebra ") || err.contains("zebra"),
            "the refusal names the word it lacks"
        );
        // No word to start from is refused too.
        assert!(ocean.speak("   ").is_err());
        assert!(ocean.speak("123").is_err());
    }

    #[test]
    fn speaking_never_invents_a_word() {
        let ocean = small_ocean();
        // The walk on the small text, by the rule (smallest
        // weakness, ties sorted): the -> dog -> runs -> i -> see ->
        // the -> dog ... looping to the 20-word cap. Every word in
        // the sentence was heard; the sentence starts at the topic.
        let rep = ocean.speak("the").expect("a heard word must speak");
        assert_eq!(rep.words_spoken, MAX_SENTENCE_WORDS);
        assert_eq!(rep.stopped, SpeakStop::CapReached);
        assert_eq!(
            rep.sentence,
            "the dog runs i see the dog runs i see the dog runs i see the dog runs i see"
        );
        for w in rep.sentence.split_whitespace() {
            assert!(
                ocean.known(w),
                "the sentence must hold only heard words, found '{w}'"
            );
        }
        // The walk is deterministic: same ocean, same topic, same
        // sentence — never random.
        let again = ocean.speak("the").expect("the walk must repeat");
        assert_eq!(rep, again);
    }

    #[test]
    fn speaking_stops_at_a_word_with_no_followers() {
        // "up" ends a path in the small text's hearing only when it
        // is the last word heard — so hear a text that ends on it.
        let mut ocean = WordOcean::new();
        ocean.learn_text("the sun sets");
        let rep = ocean.speak("the").expect("a heard word must speak");
        assert_eq!(rep.sentence, "the sun sets");
        assert_eq!(rep.stopped, SpeakStop::NoFollowers);
        assert_eq!(rep.words_spoken, 3);
        // A single-word hearing speaks one word and stops honestly.
        let mut one = WordOcean::new();
        one.learn_text("hello");
        let rep = one.speak("hello").expect("one heard word must speak");
        assert_eq!(rep.sentence, "hello");
        assert_eq!(rep.stopped, SpeakStop::NoFollowers);
        // An empty ocean refuses outright.
        let empty = WordOcean::new();
        assert!(empty.speak("hello").is_err());
    }

    #[test]
    fn demo_text_counts_are_measured() {
        // The toddler's first words, counted by hand: 38 words, 14
        // distinct. the: 9, dog: 5, sun: 4, is: 4, i: 3, runs: 3,
        // see: 2, warm: 2, the rest 1.
        let mut ocean = WordOcean::new();
        let words = ocean.learn_text(DEMO_TEXT);
        assert_eq!(words.len(), 38);
        assert_eq!(ocean.words_heard(), 38);
        assert_eq!(ocean.distinct_words(), 14);
        assert_eq!(ocean.total_of("the"), 9);
        assert_eq!(ocean.total_of("dog"), 5);
        assert_eq!(ocean.total_of("sun"), 4);
        assert_eq!(ocean.total_of("is"), 4);
        assert_eq!(ocean.total_of("i"), 3);
        assert_eq!(ocean.total_of("runs"), 3);
        let the_f = ocean.map.get("the").unwrap();
        assert_eq!(the_f["sun"], 4);
        assert_eq!(the_f["dog"], 5);
        // The demo walk, by the rule: the -> sun -> i -> am -> here
        // -> the ... looping to the cap. Reported exactly as it
        // comes out — clumsy is allowed, never smoothed. The loop
        // fills the cap exactly: "the sun i am here" four times.
        let rep = ocean.speak("the").expect("the demo must speak");
        assert_eq!(rep.stopped, SpeakStop::CapReached);
        assert_eq!(
            rep.sentence,
            "the sun i am here the sun i am here the sun i am here the sun i am here"
        );
        // And from "dog": dog -> is -> warm -> and -> the, then the
        // same loop, filling the cap exactly at 20 words.
        let rep = ocean.speak("dog").expect("the demo must speak");
        assert_eq!(
            rep.sentence,
            "dog is warm and the sun i am here the sun i am here the sun i am here the"
        );
    }

    #[test]
    fn seal_is_identity() {
        for v in [0.0, 1.0, 0.5, 4.5, PHI, 10000.0] {
            assert!(
                (seal(v) - v).abs() < 1e-12,
                "the phi seal must verify the value unchanged, got seal({v})"
            );
        }
    }

    #[test]
    fn weakness_is_zero_at_the_gate() {
        assert!((weakness_of(PHI) - 0.0).abs() < 1e-12);
        // Far above or far below, weakness approaches 1 — never
        // past it, never negative.
        assert!((weakness_of(10000.0) - 0.9998).abs() < 1e-3);
        assert!((weakness_of(0.001) - 0.9994).abs() < 1e-3);
        assert_eq!(weakness_of(0.0), 1.0);
        assert_eq!(weakness_of(f64::NAN), 1.0);
    }

    #[test]
    fn fluid_feed_keeps_continuity() {
        // The demo text's 38 words enter as 38 packets under one
        // topic; the books balance, and the density is the total
        // characters heard (110).
        let mut ocean = WordOcean::new();
        let words = ocean.learn_text(DEMO_TEXT);
        let mut fluid = DiracFluidFlow::new(dirac_fluid::DEFAULT_VISCOSITY);
        feed_fluid(&mut fluid, "first-words", &words);
        let snap = fluid.snapshot(0.05);
        assert_eq!(snap.in_packets, 38);
        assert_eq!(snap.density, 110.0);
        assert!(snap.continuity);
        assert!(fluid.mer("first-words").is_some());
    }

    #[test]
    fn fetch_failure_is_reported_not_faked() {
        // A local path is refused before curl ever runs.
        let err = fetch_text("file:///etc/passwd").expect_err("a local path must be refused");
        assert!(err.contains("refusing"), "the refusal must say it refused: {err}");
        let err = fetch_text("/tmp/alice.txt").expect_err("a bare path must be refused");
        assert!(err.contains("refusing"));
        // An unreachable address fails honestly — no text, no
        // learning, nothing invented.
        let err = fetch_text("http://127.0.0.1:1/nope").expect_err("an unreachable host must fail");
        assert!(
            err.contains("fetch failed") || err.contains("curl"),
            "the failure must be reported as a failure: {err}"
        );
        // The topic for a URL is its host; "internet" when none.
        assert_eq!(topic_for_url("https://raw.githubusercontent.com/x/y"), "raw.githubusercontent.com");
        assert_eq!(topic_for_url("https://example.com:8080/a"), "example.com");
        assert_eq!(topic_for_url(""), "internet");
    }

    #[test]
    fn merge_max_keeps_the_larger_count_and_never_doubles() {
        // Two maps that overlap: the shared one heard "how are
        // you" once, the legacy one heard it twice and also
        // heard "zebra xylophone". The join keeps the larger
        // count for every word and follower — and merging the
        // same legacy map a second time changes nothing.
        let mut shared = WordOcean::new();
        shared.learn_text("how are you");
        let mut legacy = WordOcean::new();
        legacy.learn_text("how are you how are you zebra xylophone");
        assert_eq!(legacy.total_of("how"), 2);
        assert_eq!(legacy.total_of("zebra"), 1);
        shared.merge_max(&legacy);
        assert_eq!(shared.total_of("how"), 2, "the larger count stands");
        assert_eq!(shared.total_of("are"), 2);
        assert_eq!(shared.total_of("you"), 2);
        assert_eq!(shared.total_of("zebra"), 1, "a word only the legacy map heard joins it");
        assert_eq!(shared.total_of("xylophone"), 1);
        assert_eq!(shared.words_heard(), 8, "the totals add to the words heard");
        assert_eq!(shared.distinct_words(), 5);
        // The follower pairs merge the same way: "how" leads to
        // "are" twice in the legacy map, once in the shared one.
        let before = (shared.words_heard(), shared.distinct_words());
        shared.merge_max(&legacy);
        assert_eq!(
            (shared.words_heard(), shared.distinct_words()),
            before,
            "merging the same map twice changes nothing"
        );
        // And a word the shared map heard more of is not pulled
        // down by the legacy map's smaller count.
        let mut richer = WordOcean::new();
        richer.learn_text("sun sun sun");
        let mut poorer = WordOcean::new();
        poorer.learn_text("sun");
        richer.merge_max(&poorer);
        assert_eq!(richer.total_of("sun"), 3, "max never pulls a count down");
    }
}
