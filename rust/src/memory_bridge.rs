//! memory_bridge.rs — the brain remembers across runs, and can
//! talk about the project.
//!
//! Sam's words (Dec 2, 2026): "memory_bridge.txt is the fix." The
//! kernel held no memory between runs — `learn` and `speak` as
//! separate runs shared nothing — so the brain could not remember
//! what it had heard, and could not talk about the project it
//! serves. This module wires Sam's own portable continuity packet
//! (`memory_bridge.txt`) into the kernel, and persists the
//! toddler's learned words in the same plain KEY=VALUE format
//! `memory.py` uses, so the Python and Rust sides agree on the
//! format. No model, no tokens, no Ollama anywhere in this module.
//!
//! WHAT THIS MODULE DOES:
//! - Reads the bridge file and parses it into key-value memory.
//!   The file holds the bridge TWICE — once as `key=value` lines,
//!   once as `- key: value` bullets — and both formats are read.
//!   Duplicate keys dedupe first-wins (UNVERIFIED choice, my
//!   rule — his seat): the first block is the generated packet
//!   (`generated_at` 2026-08-17) and the second block is the older
//!   scaffold (session delta `last_updated` 2026-08-11), so the
//!   first occurrence is the newer fact. Keys compare
//!   case-insensitively (`CURRENT_FOCUS` and `current_focus` are
//!   the same key); a key that appears only in the second block
//!   is still found. Section headers, blank lines, and `#`
//!   comments are ignored; a line with no usable key/value is
//!   skipped and counted, never fatal.
//! - Resolves the bridge path the way the server resolves the
//!   kernel exe: env var `UQTN_MEMORY_BRIDGE` first, else
//!   `memory_bridge.txt` beside the kernel binary, else
//!   `memory_bridge.txt` in the current directory. First existing
//!   file wins. A missing bridge is reported honestly — no memory
//!   loaded, nothing invented — never a faked bridge.
//! - Feeds the bridge into the fluid as packets under topic
//!   "memory" (one packet per fact, characters split evenly
//!   across the legs, the same as `ask`), and prints the bridge's
//!   key facts — project name, identifier Navigator, current
//!   focus, current build — in the brain's first look, so the
//!   brain can speak from what it remembers.
//! - Persists the toddler's word map in `word_memory.txt`, in
//!   `memory.py`'s plain KEY=VALUE format. `learn` merges new
//!   words into the saved map and writes it back; `speak` loads
//!   the saved map FIRST, so learning survives between runs. A
//!   remembered map always takes precedence over a fresh fetch —
//!   never silently mixed: when both exist, the fetch is not run
//!   and the report says so.
//! - Does NOT rewrite, refresh, or "update" the bridge content.
//!   Sam owns the bridge; this module only reads it.
//!
//! STALENESS — read this first (GIVEN, from the build record):
//! the bridge packet was generated 2026-08-17. It predates the
//! Dirac stack, the ocean runs, the VALIDATED ruling, and the Dec
//! 2 builds (fluid, brain, engine, wiring, toddler). Its facts
//! are the bridge's own, not the present — and this module never
//! presents them as current: every report that prints a bridge
//! fact prints the staleness line beside it, with the generation
//! date as read from the file. The staleness is flagged, not
//! fixed silently.
//!
//! DIVERGENCE FROM memory.py (deliberate, recorded): `memory.py`
//! raises on a line without `=`; this module's loaders skip such
//! a line and count it instead. A hand-edited bridge or word
//! memory with one bad line must not wipe the toddler's memory
//! or refuse the whole packet — the bad line is skipped, counted,
//! and reported, never fatal, never silent.
//!
//! WHAT IS UNVERIFIED HERE (proposals, not rulings — his seat):
//! - Dedupe first-wins, and the key comparison case-insensitive.
//! - The bridge path resolution order (env, exe dir, cwd).
//! - The word-memory path resolution order (env, current
//!   directory, exe dir — the memory file is the toddler's
//!   notebook, so it belongs where the work is run, not inside
//!   the build output directory that `cargo clean` wipes).
//! - The word-memory format: `WORD_SOURCES`, `WORDS_HEARD`,
//!   `WORD_TOTAL_<word>`, `WORD_FOLLOW_<word>` as
//!   `follower:count,...`; sources joined with " | ".
//! - `speak` prefers remembered words over a fresh fetch; `learn`
//!   refuses to overwrite a memory file it cannot read, rather
//!   than destroying it silently.
//! - The staleness list (what the bridge predates) is from the
//!   build record, not from the file itself; the generation date
//!   is read from the file (GIVEN).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::dirac_fluid::{DiracFluidFlow, FlowPacket};
use crate::word_ocean::WordOcean;

/// Env var naming the bridge file (checked first).
pub const BRIDGE_ENV: &str = "UQTN_MEMORY_BRIDGE";

/// The bridge file's name, looked for beside the kernel binary and
/// in the current directory.
pub const BRIDGE_FILENAME: &str = "memory_bridge.txt";

/// Env var naming the toddler's word-memory file (checked first).
pub const WORD_MEMORY_ENV: &str = "UQTN_WORD_MEMORY";

/// The toddler's word-memory file.
pub const WORD_MEMORY_FILENAME: &str = "word_memory.txt";

/// The bridge packet, parsed into key-value memory. Keys compare
/// case-insensitively; the first occurrence of a key wins.
#[derive(Debug, Default, Clone)]
pub struct MemoryBridge {
    /// Facts in first-seen order, key as written.
    pub items: Vec<(String, String)>,
    /// Lowercased key -> position in `items`.
    index: HashMap<String, usize>,
    /// Facts read.
    pub parsed: usize,
    /// Duplicate keys skipped (first wins).
    pub duplicates: usize,
    /// Lines with no usable key/value, skipped and counted.
    pub skipped: usize,
}

impl MemoryBridge {
    /// One fact in, first-wins: a duplicate key is counted and
    /// dropped, never overwriting the newer first occurrence.
    fn insert(&mut self, key: &str, value: &str) {
        let norm = key.to_lowercase();
        if self.index.contains_key(&norm) {
            self.duplicates += 1;
            return;
        }
        self.index.insert(norm, self.items.len());
        self.items.push((key.to_string(), value.to_string()));
        self.parsed += 1;
    }

    /// A fact by key, case-insensitive. `None` when the bridge
    /// never said it — never an invented value.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.index
            .get(&key.to_lowercase())
            .map(|&i| self.items[i].1.as_str())
    }

    /// Project name (GIVEN): "Unified Quantum-Temporal
    /// Navigation".
    pub fn project_name(&self) -> Option<&str> {
        self.get("project_name")
    }

    /// Assistant identifier (GIVEN): "Navigator".
    pub fn assistant_identifier(&self) -> Option<&str> {
        self.get("assistant_identifier")
    }

    /// Current focus, as the bridge states it.
    pub fn current_focus(&self) -> Option<&str> {
        self.get("current_focus")
    }

    /// Current build: the first block's key, else the second
    /// block's longer key — whichever the bridge holds.
    pub fn current_build(&self) -> Option<&str> {
        self.get("current_build")
            .or_else(|| self.get("current_build_target"))
    }

    /// Generation timestamp as written in the packet, if any.
    pub fn generated_at(&self) -> Option<&str> {
        self.get("generated_at")
    }

    /// The staleness line, printed beside every bridge fact: the
    /// generation date as read from the file, and the plain fact
    /// that the packet predates the work since. Never presented
    /// as current.
    pub fn staleness_note(&self) -> String {
        match self.generated_at() {
            Some(g) => {
                let date = g.get(..10).unwrap_or(g);
                format!(
                    "memory bridge: generated {date} — STALE. It predates the Dirac stack, the ocean runs, the VALIDATED ruling, and the Dec 2 builds. Its facts are the bridge's own, not the present — never presented as current."
                )
            }
            None => "memory bridge: no generation date on the packet — treat its contents as unverified, not current."
                .to_string(),
        }
    }
}

/// A key is usable when it is non-empty and holds only letters,
/// digits, `_`, or `-`. A key with anything else (a prose
/// fragment, a header, an underline) is not a key.
fn usable_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

/// Parse bridge text into key-value memory. Both formats the
/// packet holds are read: `key=value` lines, and `- key: value`
/// bullets (checked first, so a value holding `=` — like
/// `MER=Mass*Energy/Resistance` — is never split as a key). A
/// line with no usable key/value — a header, an underline, a
/// prose sentence, "(none recorded)" — is skipped and counted,
/// never fatal.
pub fn parse_bridge_text(text: &str) -> MemoryBridge {
    let mut bridge = MemoryBridge::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // "- key: value" bullets first.
        if let Some(rest) = line.strip_prefix("- ") {
            if let Some(colon) = rest.find(':') {
                let key = rest[..colon].trim();
                let value = rest[colon + 1..].trim();
                if usable_key(key) {
                    bridge.insert(key, value);
                    continue;
                }
            }
            bridge.skipped += 1;
            continue;
        }
        // "key=value" lines.
        if let Some(eq) = line.find('=') {
            let key = line[..eq].trim();
            let value = line[eq + 1..].trim();
            if usable_key(key) {
                bridge.insert(key, value);
                continue;
            }
        }
        bridge.skipped += 1;
    }
    bridge
}

/// Read and parse the bridge at a path. An unreadable file is an
/// honest error — never a faked bridge.
pub fn load_bridge_at(path: &Path) -> Result<MemoryBridge, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("could not read bridge at {}: {e}", path.display()))?;
    Ok(parse_bridge_text(&text))
}

/// The bridge path resolution order (UNVERIFIED choice): env var
/// first, then beside the kernel binary, then the current
/// directory. First existing file wins; `None` when no bridge
/// file exists anywhere. Pure over its inputs, so tests can drive
/// it without touching the process environment.
pub fn resolve_bridge_path_with(
    env: Option<String>,
    exe_dir: Option<PathBuf>,
    cwd: PathBuf,
) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(e) = env {
        let e = e.trim();
        if !e.is_empty() {
            candidates.push(PathBuf::from(e));
        }
    }
    if let Some(d) = exe_dir {
        candidates.push(d.join(BRIDGE_FILENAME));
    }
    candidates.push(cwd.join(BRIDGE_FILENAME));
    candidates.into_iter().find(|p| p.is_file())
}

/// Resolve the bridge path from the real environment.
pub fn resolve_bridge_path() -> Option<PathBuf> {
    let env = std::env::var(BRIDGE_ENV).ok();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    resolve_bridge_path_with(env, exe_dir, cwd)
}

/// How the bridge load went — found, not found, or found but
/// unreadable. A missing bridge is a plain fact, not an error:
/// the brain runs without memory and says so.
#[derive(Debug)]
pub enum BridgeLoad {
    Found(MemoryBridge),
    NotFound,
    Unreadable(String),
}

/// Resolve and load the bridge for this run.
pub fn load_bridge_for_run() -> BridgeLoad {
    match resolve_bridge_path() {
        None => BridgeLoad::NotFound,
        Some(path) => match load_bridge_at(&path) {
            Ok(b) => BridgeLoad::Found(b),
            Err(e) => BridgeLoad::Unreadable(e),
        },
    }
}

/// Feed the bridge into the fluid as packets under topic "memory":
/// one packet per fact, its characters split evenly across the
/// legs, the same as `ask`. The brain then reads the memory topic
/// in its first look, like any other inflow.
pub fn feed_bridge(fluid: &mut DiracFluidFlow, bridge: &MemoryBridge) {
    for (key, value) in &bridge.items {
        let text = format!("{key}={value}");
        let n = text.chars().count();
        fluid.ingest(FlowPacket::new(
            "memory",
            (n + 1) / 2,
            n / 2,
            "memory-bridge: a fact remembered",
        ));
    }
}

/// The memory block for the brain's first look: the bridge's key
/// facts, the staleness line beside them, and the memory topic's
/// read in the flow. When there is no bridge, one honest line —
/// no memory loaded, nothing invented. The bridge's facts are
/// printed with their staleness line, never as the present.
pub fn memory_block(load: &BridgeLoad, fluid: &mut DiracFluidFlow) -> String {
    match load {
        BridgeLoad::NotFound => {
            "memory bridge: not found — no memory loaded, nothing invented\n".to_string()
        }
        BridgeLoad::Unreadable(e) => {
            format!("memory bridge: found but could not be read ({e}) — no memory loaded, nothing invented\n")
        }
        BridgeLoad::Found(b) => {
            feed_bridge(fluid, b);
            let mut out = String::new();
            out.push_str("memory: I remember the project from the bridge —\n");
            out.push_str(&format!(
                "  project: {}\n",
                b.project_name().unwrap_or("not in the bridge")
            ));
            out.push_str(&format!(
                "  identifier: {}\n",
                b.assistant_identifier().unwrap_or("not in the bridge")
            ));
            out.push_str(&format!(
                "  focus: {}\n",
                b.current_focus().unwrap_or("not in the bridge")
            ));
            out.push_str(&format!(
                "  build: {}\n",
                b.current_build().unwrap_or("not in the bridge")
            ));
            out.push_str(&format!("  {}\n", b.staleness_note()));
            out.push_str(&format!(
                "  bridge: {} facts read ({} duplicates skipped, {} lines skipped)\n",
                b.parsed, b.duplicates, b.skipped
            ));
            match (fluid.topic_density("memory"), fluid.mer("memory")) {
                (Some(d), Some(m)) => out.push_str(&format!(
                    "  memory topic in the flow: density {d:.0}, MER {m:.4} (phi-sealed)\n"
                )),
                (Some(d), None) => out.push_str(&format!(
                    "  memory topic in the flow: density {d:.0}, MER no read\n"
                )),
                _ => out.push_str("  memory topic in the flow: no read\n"),
            }
            out
        }
    }
}

/// --- The toddler's word memory: `word_memory.txt` ---
///
/// The same plain KEY=VALUE format `memory.py` uses, so the
/// Python and Rust sides agree on the format. One fact per line:
///
/// ```text
/// # word_memory.txt — the toddler's remembered words (UQTN Rust kernel)
/// # format: KEY=VALUE, one per line; blank lines and # comments ignored
/// WORDS_HEARD=30423
/// WORD_SOURCES=<url> | <url>
/// WORD_TOTAL_the=1234
/// WORD_FOLLOW_the=dog:5,sun:4
/// ```
///
/// `WORDS_HEARD` is the total words heard; `WORD_SOURCES` is the
/// sources the words came from, joined with " | ". `WORD_TOTAL_<w>`
/// is how many times the word was heard anywhere;
/// `WORD_FOLLOW_<w>` is its followers as `follower:count` pairs.
/// Lines are written sorted, so the file is deterministic. On
/// load, the totals are trusted and `WORDS_HEARD` is recomputed
/// from them — a mismatch is reported, never silently trusted.

/// Find an existing word-memory file: env var first, then the
/// current directory (where the work is run), then beside the
/// kernel binary. First existing file wins; `None` when the
/// toddler has remembered nothing yet.
pub fn find_word_memory() -> Option<PathBuf> {
    if let Ok(v) = std::env::var(WORD_MEMORY_ENV) {
        let v = v.trim();
        if !v.is_empty() {
            let p = PathBuf::from(v);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let in_cwd = cwd.join(WORD_MEMORY_FILENAME);
    if in_cwd.is_file() {
        return Some(in_cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join(WORD_MEMORY_FILENAME);
            if beside.is_file() {
                return Some(beside);
            }
        }
    }
    None
}

/// Where a new word-memory file goes: the env var when set, the
/// file already remembered when one exists, else the current
/// directory. Never inside the build output directory — `cargo
/// clean` must not wipe the toddler's memory.
pub fn word_memory_path_for_save() -> PathBuf {
    if let Ok(v) = std::env::var(WORD_MEMORY_ENV) {
        let v = v.trim();
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    if let Some(p) = find_word_memory() {
        return p;
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(WORD_MEMORY_FILENAME)
}

/// What saving the word memory wrote.
#[derive(Debug)]
pub struct WordMemorySave {
    pub path: PathBuf,
    pub words: usize,
    pub distinct: usize,
    pub lines: usize,
}

/// Save the toddler's word map in `memory.py`'s format. The
/// sources list is written as `WORD_SOURCES`, joined with " | ".
pub fn save_word_memory(
    path: &Path,
    ocean: &WordOcean,
    sources: &[String],
) -> Result<WordMemorySave, String> {
    let mut lines: Vec<String> = vec![
        "# word_memory.txt — the toddler's remembered words (UQTN Rust kernel)".to_string(),
        "# format: KEY=VALUE, one per line; blank lines and # comments ignored".to_string(),
    ];
    lines.push(format!("WORDS_HEARD={}", ocean.words_heard()));
    lines.push(format!(
        "WORD_SOURCES={}",
        if sources.is_empty() {
            "none recorded".to_string()
        } else {
            sources.join(" | ")
        }
    ));
    for (word, total) in ocean.all_totals() {
        lines.push(format!("WORD_TOTAL_{word}={total}"));
    }
    for (word, followers) in ocean.all_followers() {
        if followers.is_empty() {
            continue;
        }
        let parts: Vec<String> = followers
            .iter()
            .map(|(f, c)| format!("{f}:{c}"))
            .collect();
        lines.push(format!("WORD_FOLLOW_{word}={}", parts.join(",")));
    }
    let content = lines.join("\n") + "\n";
    std::fs::write(path, &content)
        .map_err(|e| format!("could not write word memory to {}: {e}", path.display()))?;
    Ok(WordMemorySave {
        path: path.to_path_buf(),
        words: ocean.words_heard(),
        distinct: ocean.distinct_words(),
        lines: lines.len(),
    })
}

/// What loading the word memory found.
#[derive(Debug)]
pub struct WordMemoryLoad {
    /// Sources the remembered words came from.
    pub sources: Vec<String>,
    /// Lines with no usable key/value, skipped and counted.
    pub skipped: usize,
    /// The file's `WORDS_HEARD` claim vs the totals as read,
    /// when they disagree — the totals are trusted, the claim is
    /// reported, never silently trusted.
    pub heard_mismatch: Option<(usize, usize)>,
}

/// Load the toddler's word memory: rebuild the word map from the
/// saved totals and follower counts. A line with no usable
/// key/value is skipped and counted (the deliberate divergence
/// from `memory.py`, which raises — a bad line must not wipe the
/// memory). An unreadable file is an honest error.
pub fn load_word_memory(path: &Path) -> Result<(WordOcean, WordMemoryLoad), String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("could not read word memory at {}: {e}", path.display()))?;
    let mut ocean = WordOcean::new();
    let mut sources: Vec<String> = Vec::new();
    let mut skipped = 0usize;
    let mut heard_claim: Option<usize> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(eq) = line.find('=') else {
            skipped += 1;
            continue;
        };
        let key = line[..eq].trim();
        let value = line[eq + 1..].trim();
        if key == "WORDS_HEARD" {
            heard_claim = value.parse().ok();
            continue;
        }
        if key == "WORD_SOURCES" {
            sources = value
                .split('|')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && s != "none recorded")
                .collect();
            continue;
        }
        if let Some(word) = key.strip_prefix("WORD_TOTAL_") {
            if word.is_empty() {
                skipped += 1;
                continue;
            }
            match value.parse::<usize>() {
                Ok(n) => ocean.merge_counts(word, n, &[]),
                Err(_) => skipped += 1,
            }
            continue;
        }
        if let Some(word) = key.strip_prefix("WORD_FOLLOW_") {
            if word.is_empty() {
                skipped += 1;
                continue;
            }
            let mut followers: Vec<(String, usize)> = Vec::new();
            let mut bad = false;
            if !value.is_empty() {
                for part in value.split(',') {
                    match part.rsplit_once(':') {
                        Some((f, c)) if !f.is_empty() => match c.parse::<usize>() {
                            Ok(n) => followers.push((f.to_string(), n)),
                            Err(_) => {
                                bad = true;
                                break;
                            }
                        },
                        _ => {
                            bad = true;
                            break;
                        }
                    }
                }
            }
            if bad {
                skipped += 1;
                continue;
            }
            ocean.merge_counts(word, 0, &followers);
            continue;
        }
        skipped += 1;
    }
    let heard_mismatch = match heard_claim {
        Some(claim) if claim != ocean.words_heard() => {
            Some((claim, ocean.words_heard()))
        }
        _ => None,
    };
    Ok((
        ocean,
        WordMemoryLoad {
            sources,
            skipped,
            heard_mismatch,
        },
    ))
}

/// What the toddler will speak from, and where it came from —
/// said plainly in the report, never silently mixed.
#[derive(Debug)]
pub struct SpeakSetup {
    pub ocean: WordOcean,
    /// Where the words came from, in plain words.
    pub heard_from: String,
    /// A note when a source was set aside (a `--from` URL not
    /// fetched because remembered words take precedence, or a
    /// memory file that could not be used).
    pub note: Option<String>,
}

/// Decide what `speak` speaks from. Remembered words take
/// precedence: when a word-memory file exists and holds words,
/// that is the source — a `--from` URL given at the same time is
/// NOT fetched, and the report says so. No mixing, no silence.
/// When there is no usable memory file, a `--from` URL is
/// fetched, else the toddler speaks from its first words. A
/// memory file that exists but cannot be read falls through to a
/// fresh learn with a loud note — `speak` only reads, so falling
/// through cannot destroy anything (contrast `learn`, which
/// refuses to overwrite an unreadable memory file).
pub fn setup_speak_ocean(
    memory_path: Option<&Path>,
    from_url: Option<&str>,
) -> Result<SpeakSetup, String> {
    if let Some(path) = memory_path {
        match load_word_memory(path) {
            Ok((ocean, load)) if ocean.distinct_words() > 0 => {
                let sources = if load.sources.is_empty() {
                    "no source recorded".to_string()
                } else {
                    load.sources.join(" | ")
                };
                let heard_from = format!(
                    "remembered words from {} ({} words heard, {} distinct; sources: {})",
                    path.display(),
                    ocean.words_heard(),
                    ocean.distinct_words(),
                    sources
                );
                let note = from_url.map(|u| {
                    format!(
                        "note: --from {u} was not fetched this run — remembered words take precedence, no mixing"
                    )
                });
                return Ok(SpeakSetup {
                    ocean,
                    heard_from,
                    note,
                });
            }
            Ok(_) => {
                // An empty memory file: nothing remembered yet.
                // Fall through to a fresh learn, and say so.
                let note = Some(format!(
                    "note: word memory at {} holds no words — learning fresh this run",
                    path.display()
                ));
                return fresh_speak_ocean(from_url, note);
            }
            Err(e) => {
                let note = Some(format!(
                    "note: word memory at {} could not be read ({e}) — learning fresh this run",
                    path.display()
                ));
                return fresh_speak_ocean(from_url, note);
            }
        }
    }
    fresh_speak_ocean(from_url, None)
}

/// Fresh learning for one `speak` run: from `--from <url>` when
/// given, else the toddler's first words — and the report says
/// which.
fn fresh_speak_ocean(
    from_url: Option<&str>,
    note: Option<String>,
) -> Result<SpeakSetup, String> {
    match from_url {
        Some(url) => {
            let text = crate::word_ocean::fetch_text(url)?;
            let mut ocean = WordOcean::new();
            ocean.learn_text(&text);
            Ok(SpeakSetup {
                ocean,
                heard_from: format!("the internet: {url}"),
                note,
            })
        }
        None => {
            let mut ocean = WordOcean::new();
            ocean.learn_text(crate::word_ocean::DEMO_TEXT);
            Ok(SpeakSetup {
                ocean,
                heard_from: "the toddler's first words (built-in demo text — give --from <url> to learn from the internet)"
                    .to_string(),
                note,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dirac_fluid::DiracFluidFlow;
    use crate::word_ocean::{self, WordOcean};

    /// The bridge in miniature: both formats, a duplicate key
    /// with a different value, a value holding `=`, prose, headers,
    /// underlines, "(none recorded)". Counted by hand: 9 facts,
    /// 2 duplicates, 17 skipped lines.
    const MINI_BRIDGE: &str = "KRIMOXOUS.AI / UQTN MEMORY BRIDGE\n\
         ==============================\n\
         \n\
         PROJECT\n\
         -------\n\
         project_name=Unified Quantum-Temporal Navigation\n\
         assistant_identifier=Navigator\n\
         generated_at=2026-08-17T23:22:59.556249+00:00\n\
         \n\
         CORE MEMORY\n\
         -----------\n\
         - PROJECT: UQTN\n\
         - CORE_EQUATION: MER=Mass*Energy/Resistance\n\
         \n\
         ACTIVE STATE\n\
         ------------\n\
         - CURRENT_FOCUS: microsized memory recall algorithm\n\
         - CURRENT_BUILD: lightweight recall layer\n\
         \n\
         SESSION DELTA\n\
         -------------\n\
         (none recorded)\n\
         \n\
         REHYDRATION NOTE\n\
         ----------------\n\
         Use this packet as the current external context for UQTN work.\n\
         Preserve UQTN as Sam's independent theory.\n\
         \n\
         CORE MEMORY\n\
         -----------\n\
         - project_name: Unified Quantum-Temporal Navigation\n\
         - current_focus: Implement and test the local-first memory bridge\n\
         - current_build_target: memory.py, main.py, source memory files\n\
         - only_in_second: second block only\n";

    /// A fresh temp directory per test, removed afterwards.
    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir()
            .join(format!("uqtn-mem-bridge-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("temp dir");
        d
    }

    #[test]
    fn bridge_parses_both_formats_and_dedupes_first_wins() {
        let b = parse_bridge_text(MINI_BRIDGE);
        assert_eq!(b.parsed, 9, "9 facts: {:?}", b.items);
        assert_eq!(b.duplicates, 2, "the second block repeats two keys");
        assert_eq!(b.skipped, 17, "headers, underlines, prose, (none recorded)");
        // Key facts, case-insensitive.
        assert_eq!(
            b.project_name(),
            Some("Unified Quantum-Temporal Navigation")
        );
        assert_eq!(b.assistant_identifier(), Some("Navigator"));
        // First-wins: the generated packet (2026-08-17) beats the
        // older scaffold (2026-08-11) in the second block.
        assert_eq!(
            b.current_focus(),
            Some("microsized memory recall algorithm"),
            "first block wins over the second block's different value"
        );
        assert_eq!(b.current_build(), Some("lightweight recall layer"));
        // A key only in the second block is still found.
        assert_eq!(
            b.get("current_build_target"),
            Some("memory.py, main.py, source memory files")
        );
        assert_eq!(b.get("only_in_second"), Some("second block only"));
        // A value holding '=' is kept whole, never split as a key.
        assert_eq!(
            b.get("core_equation"),
            Some("MER=Mass*Energy/Resistance")
        );
        // "project" and "project_name" are different keys.
        assert_eq!(b.get("project"), Some("UQTN"));
        assert_eq!(b.get("missing"), None, "never an invented value");
        assert_eq!(b.generated_at(), Some("2026-08-17T23:22:59.556249+00:00"));
    }

    #[test]
    fn bridge_lines_with_no_key_are_skipped_not_fatal() {
        let text = "HEADER\n====\nkey=value\n(none recorded)\n- : no key here\n- also no colon\nplain prose, no equals.\n";
        let b = parse_bridge_text(text);
        assert_eq!(b.parsed, 1);
        assert_eq!(b.get("key"), Some("value"));
        // HEADER, ====, (none recorded), "- : no key here",
        // "- also no colon", the prose line: 6 skipped.
        assert_eq!(b.skipped, 6);
        // Comments and blank lines are ignored, not counted.
        let b2 = parse_bridge_text("# a comment\n\nkey=value\n");
        assert_eq!(b2.parsed, 1);
        assert_eq!(b2.skipped, 0);
    }

    #[test]
    fn staleness_is_always_named_beside_the_facts() {
        let b = parse_bridge_text(MINI_BRIDGE);
        let note = b.staleness_note();
        assert!(note.contains("2026-08-17"), "the date as read: {note}");
        assert!(note.contains("STALE"), "flagged, never current: {note}");
        assert!(note.contains("Dirac stack"), "what it predates is named: {note}");
        // No generation date: unverified, not current.
        let undated = parse_bridge_text("project_name=Unified Quantum-Temporal Navigation\n");
        assert!(undated
            .staleness_note()
            .contains("no generation date"));
        // The memory block carries the staleness line with the facts.
        let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
        let block = memory_block(&BridgeLoad::Found(b), &mut fluid);
        assert!(block.contains("Unified Quantum-Temporal Navigation"));
        assert!(block.contains("Navigator"));
        assert!(block.contains("microsized memory recall algorithm"));
        assert!(block.contains("STALE"));
        assert!(block.contains("memory topic in the flow"));
    }

    #[test]
    fn missing_bridge_is_reported_honestly() {
        let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
        let block = memory_block(&BridgeLoad::NotFound, &mut fluid);
        assert!(block.contains("not found"));
        assert!(block.contains("nothing invented"));
        assert!(
            !fluid.topic_names().contains(&"memory".to_string()),
            "no bridge means no memory topic in the flow"
        );
        let block = memory_block(
            &BridgeLoad::Unreadable("permission denied".to_string()),
            &mut fluid,
        );
        assert!(block.contains("could not be read"));
        assert!(block.contains("nothing invented"));
        // A missing file is an honest error, never a faked bridge.
        let dir = temp_dir("missing");
        let err = load_bridge_at(&dir.join("no-such-file.txt"))
            .expect_err("a missing bridge file must error");
        assert!(err.contains("could not read"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bridge_path_resolution_order_is_env_then_exe_then_cwd() {
        let dir = temp_dir("resolve");
        let exe_dir = dir.join("exe");
        let cwd = dir.join("cwd");
        std::fs::create_dir_all(&exe_dir).unwrap();
        std::fs::create_dir_all(&cwd).unwrap();
        let env_path = dir.join("env-bridge.txt");
        std::fs::write(&env_path, "project_name=X\n").unwrap();
        std::fs::write(exe_dir.join(BRIDGE_FILENAME), "project_name=Y\n").unwrap();
        std::fs::write(cwd.join(BRIDGE_FILENAME), "project_name=Z\n").unwrap();
        // Env var wins over both.
        assert_eq!(
            resolve_bridge_path_with(
                Some(env_path.to_string_lossy().into_owned()),
                Some(exe_dir.clone()),
                cwd.clone()
            ),
            Some(env_path.clone())
        );
        // Without the env var, the exe directory wins.
        assert_eq!(
            resolve_bridge_path_with(None, Some(exe_dir.clone()), cwd.clone()),
            Some(exe_dir.join(BRIDGE_FILENAME))
        );
        // Without either, the current directory.
        assert_eq!(
            resolve_bridge_path_with(None, None, cwd.clone()),
            Some(cwd.join(BRIDGE_FILENAME))
        );
        // Nowhere: no bridge.
        let empty = dir.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert_eq!(resolve_bridge_path_with(None, None, empty), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn feed_bridge_puts_the_memory_topic_in_the_flow() {
        let b = parse_bridge_text(MINI_BRIDGE);
        let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
        feed_bridge(&mut fluid, &b);
        assert!(fluid.topic_names().contains(&"memory".to_string()));
        // One packet per fact: 9 packets in.
        assert_eq!(fluid.snapshot(0.05).in_packets, 9);
        assert!(fluid.topic_density("memory").unwrap() > 0.0);
        assert!(fluid.mer("memory").is_some(), "the memory topic has a sealed MER");
    }

    #[test]
    fn word_memory_round_trips_and_speaking_remembers() {
        let dir = temp_dir("roundtrip");
        let path = dir.join(WORD_MEMORY_FILENAME);
        let mut ocean = WordOcean::new();
        ocean.learn_text(word_ocean::DEMO_TEXT);
        let before = ocean
            .speak("the")
            .expect("the demo text must speak");
        let save = save_word_memory(&path, &ocean, &["https://example.com/alice.txt".to_string()])
            .expect("saving must work");
        assert_eq!(save.words, 38);
        assert_eq!(save.distinct, 14);
        // The file is memory.py's format: KEY=VALUE lines a plain
        // reader can read back.
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("WORDS_HEARD=38"));
        assert!(text.contains("WORD_SOURCES=https://example.com/alice.txt"));
        assert!(text.contains("WORD_TOTAL_the=9"));
        assert!(text.contains("WORD_FOLLOW_the=dog:5,sun:4"));
        // A fresh ocean loads it and speaks the same sentence.
        let (loaded, load) = load_word_memory(&path).expect("loading must work");
        assert_eq!(load.sources, vec!["https://example.com/alice.txt".to_string()]);
        assert_eq!(load.skipped, 0);
        assert_eq!(load.heard_mismatch, None);
        assert_eq!(loaded.words_heard(), 38);
        assert_eq!(loaded.distinct_words(), 14);
        let after = loaded
            .speak("the")
            .expect("the remembered words must speak");
        assert_eq!(
            after.sentence, before.sentence,
            "the remembered sentence is the same sentence"
        );
        assert_eq!(after, before, "the walk itself is remembered, step for step");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn word_memory_skips_bad_lines_and_reports_a_mismatch() {
        let dir = temp_dir("badlines");
        let path = dir.join(WORD_MEMORY_FILENAME);
        let mut ocean = WordOcean::new();
        ocean.learn_text("the sun sets");
        save_word_memory(&path, &ocean, &[]).unwrap();
        // A bad line and a lying WORDS_HEARD, added by hand.
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str("this line has no equals\n");
        text = text.replacen("WORDS_HEARD=3", "WORDS_HEARD=99", 1);
        std::fs::write(&path, text).unwrap();
        let (loaded, load) = load_word_memory(&path).expect("loading must not fail");
        assert_eq!(load.skipped, 1, "the bad line is skipped and counted");
        assert_eq!(
            load.heard_mismatch,
            Some((99, 3)),
            "the claim is reported, the totals trusted"
        );
        assert_eq!(loaded.words_heard(), 3);
        assert_eq!(
            loaded.speak("the").unwrap().sentence,
            "the sun sets",
            "the words still speak despite the bad line"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn speak_setup_prefers_remembered_words_and_says_so() {
        let dir = temp_dir("speak-setup");
        let path = dir.join(WORD_MEMORY_FILENAME);
        let mut ocean = WordOcean::new();
        ocean.learn_text(word_ocean::DEMO_TEXT);
        save_word_memory(&path, &ocean, &["https://example.com/alice.txt".to_string()]).unwrap();
        // Remembered words: the source is named, no fetch runs.
        let setup = setup_speak_ocean(Some(&path), Some("https://example.com/other.txt"))
            .expect("remembered words must set up");
        assert!(
            setup.heard_from.contains("remembered words from"),
            "says where the words came from: {}",
            setup.heard_from
        );
        assert!(setup.heard_from.contains("alice.txt"));
        assert!(
            setup
                .note
                .as_deref()
                .unwrap_or("")
                .contains("was not fetched"),
            "says the --from URL was not fetched: {:?}",
            setup.note
        );
        // The remembered ocean speaks the demo sentence — not a
        // fetch, not the demo text re-learned silently.
        assert_eq!(
            setup.ocean.speak("the").unwrap().sentence,
            "the sun i am here the sun i am here the sun i am here the sun i am here"
        );
        // No memory file, no --from: the first words, said plainly.
        let setup = setup_speak_ocean(None, None).expect("the demo must set up");
        assert!(
            setup.heard_from.contains("first words"),
            "says the words are the demo text: {}",
            setup.heard_from
        );
        assert!(setup.note.is_none());
        // A memory path that cannot be read falls through with a
        // loud note, and still speaks.
        let setup = setup_speak_ocean(Some(&dir.join("no-such-file.txt")), None)
            .expect("an unreadable memory file must fall through");
        assert!(
            setup.note.as_deref().unwrap_or("").contains("could not be read"),
            "the fall-through is loud: {:?}",
            setup.note
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
