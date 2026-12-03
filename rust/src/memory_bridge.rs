//! memory_bridge.rs — the brain remembers across runs, and can
//! talk about the project.
//!
//! Sam's words (Dec 2, 2026): "memory_bridge.txt is the fix." The
//! kernel held no memory between runs — `learn` and `speak` as
//! separate runs shared nothing — so the brain could not remember
//! what it had heard, and could not talk about the project it
//! serves. This module wires Sam's own memory files into the
//! kernel, and persists the toddler's learned words in the same
//! plain KEY=VALUE format `memory.py` uses, so the Python and Rust
//! sides agree on the format. No model, no tokens, no Ollama
//! anywhere in this module.
//!
//! THE MEMORY SET — two kinds of file, one merged memory:
//! - `memory_bridge.txt` — the portable continuity packet, the
//!   bridge. It holds the bridge TWICE (once as `key=value`
//!   lines, once as `- key: value` bullets); both formats are
//!   read. Generated 2026-08-17.
//! - The standing trio `memory.py` loads from one directory:
//!   `core_memory.txt` (the standing core — identity, equation,
//!   daemons), `active_state.txt` (the current state — focus,
//!   build, targets), `session_delta.txt` (the latest session
//!   handoff — what the last session did, its open question).
//!   Sam's words (Dec 2, 2026): "i forgot this one also" — the
//!   core was uploaded after the bridge build, and the trio are
//!   designed in now so no third build round is needed.
//!
//! MERGE ORDER (UNVERIFIED choice, my rule — his seat): the
//! first occurrence of a key wins, in this order —
//! core > active > delta > bridge packet > bridge scaffold.
//! Why: the trio are the living source files `memory.py` loads
//! at runtime; the bridge is a generated snapshot (2026-08-17)
//! made from them. The active state's content also describes a
//! more advanced build than the packet ("Integrated offline
//! Navigator ... verified independently" vs the packet's
//! "lightweight recall layer for session continuity"), so the
//! living files beat the snapshot. The bridge still contributes
//! everything the trio lack (project name, identifier, the
//! generation date, the scaffold's extra keys) — the merge is
//! additive, and every duplicate key's winner is recorded and
//! printed, so Sam can rule the order the other way. Within the
//! bridge, the generated packet beats the older scaffold
//! (2026-08-11), as before. Keys compare case-insensitively.
//! A key that appears only in a later file is still found.
//!
//! WHAT THIS MODULE DOES:
//! - Reads the bridge and the trio into one key-value memory.
//!   Section headers, blank lines, and `#` comments are ignored;
//!   a line with no usable key/value is skipped and counted,
//!   never fatal.
//! - Resolves the bridge path the way the server resolves the
//!   kernel exe: env var `UQTN_MEMORY_BRIDGE` first, else
//!   `memory_bridge.txt` beside the kernel binary, else
//!   `memory_bridge.txt` in the current directory. The trio
//!   resolve from the same directory as the bridge when one is
//!   found (they are a set — `memory.py` loads them from one
//!   directory), else beside the kernel binary, else the current
//!   directory; each trio file also has its own env var
//!   (`UQTN_CORE_MEMORY`, `UQTN_ACTIVE_STATE`,
//!   `UQTN_SESSION_DELTA`), checked first. First existing file
//!   wins, per file. A missing file is reported honestly — no
//!   memory faked from it — never a faked file.
//! - Feeds the merged memory into the fluid as packets under
//!   topic "memory" (one packet per fact, characters split
//!   evenly across the legs, the same as `ask`), and prints the
//!   key facts — project name, identifier Navigator, current
//!   focus, current build — in the brain's first look, with the
//!   file each fact came from beside it, so the brain can speak
//!   from what it remembers.
//! - Persists the toddler's word map in `word_memory.txt`, in
//!   `memory.py`'s plain KEY=VALUE format. `learn` merges new
//!   words into the saved map and writes it back; `speak` loads
//!   the saved map FIRST, so learning survives between runs. A
//!   remembered map always takes precedence over a fresh fetch —
//!   never silently mixed: when both exist, the fetch is not run
//!   and the report says so.
//! - Does NOT rewrite, refresh, or "update" any of the user's
//!   memory files. Sam owns them; this module only reads them.
//!
//! STALENESS — read this first (GIVEN, from the build record):
//! the bridge packet was generated 2026-08-17, and the session
//! delta was last updated 2026-08-17. Both predate the Dirac
//! stack, the ocean runs, the VALIDATED ruling, and the Dec 2
//! builds (fluid, brain, engine, wiring, toddler). Their facts
//! are their own, not the present — and this module never
//! presents them as current: every report that prints a fact
//! prints the staleness line beside it, with the date as read
//! from the file. The core and the active state carry NO
//! generation date — that is said plainly for them, never
//! invented, and the bridge's date is never copied onto them.
//! The staleness is flagged, not fixed silently.
//!
//! DIVERGENCE FROM memory.py (deliberate, recorded): `memory.py`
//! raises on a line without `=` and keeps the trio as three
//! separate dicts (it never merges them, so it never has to
//! choose a winner for a key that appears in two files); this
//! module's loaders skip such a line and count it instead, and
//! merge the four files into one store with the order above. A
//! hand-edited file with one bad line must not wipe the
//! toddler's memory or refuse the whole packet — the bad line is
//! skipped, counted, and reported, never fatal, never silent.
//!
//! WHAT IS UNVERIFIED HERE (proposals, not rulings — his seat):
//! - Dedupe first-wins, and the key comparison case-insensitive.
//! - The merge order core > active > delta > bridge, and inside
//!   the bridge the generated packet over the scaffold.
//! - The bridge path resolution order (env, exe dir, cwd) and
//!   the trio path resolution order (per-file env, the bridge's
//!   directory, exe dir, cwd).
//! - The name fallbacks: `project_name` falls back to the
//!   core's `expansion`; `assistant_identifier` falls back to
//!   `identifier`, then `current_assistant` — the trio name the
//!   same facts under different keys than the bridge.
//! - The staleness date rule: a file dated before 2026-12-02 is
//!   STALE (it predates the Dec 2 builds); a file dated on or
//!   after that is reported as dated, still to be verified
//!   against the present, never assumed current.
//! - The word-memory path: ONE shared map — the env var when
//!   set, else the Documents folder
//!   (`krimoxous_word_memory.txt`), read and written by both the
//!   server path and the command line (GIVEN: his yes, Dec 3,
//!   2026 — join them into one map; and his yes the same day —
//!   move it out of the temp folder into Documents, where a disk
//!   cleanup cannot wipe it). A word memory left in the temp
//!   folder, the current directory, or beside the binary, from
//!   before the move, is merged in with max-semantics and left
//!   in place as a backup, never written again. The shared file
//!   is outside the project folder, so a chat run writing it
//!   never trips Live Server into reloading the page; and never
//!   inside the build output directory, so `cargo clean` cannot
//!   wipe it.
//! - The word-memory format: `WORD_SOURCES`, `WORDS_HEARD`,
//!   `WORD_TOTAL_<word>`, `WORD_FOLLOW_<word>` as
//!   `follower:count,...`; sources joined with " | ".
//! - `speak` prefers remembered words over a fresh fetch; `learn`
//!   refuses to overwrite a memory file it cannot read, rather
//!   than destroying it silently.
//! - The staleness list (what the files predate) is from the
//!   build record, not from the files themselves; the generation
//!   date is read from the file (GIVEN).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::dirac_fluid::{DiracFluidFlow, FlowPacket};
use crate::word_ocean::WordOcean;

/// Env var naming the bridge file (checked first).
pub const BRIDGE_ENV: &str = "UQTN_MEMORY_BRIDGE";

/// The bridge file's name, looked for beside the kernel binary and
/// in the current directory.
pub const BRIDGE_FILENAME: &str = "memory_bridge.txt";

/// Env vars naming the trio files (checked first, one each).
pub const CORE_ENV: &str = "UQTN_CORE_MEMORY";
pub const ACTIVE_ENV: &str = "UQTN_ACTIVE_STATE";
pub const DELTA_ENV: &str = "UQTN_SESSION_DELTA";

/// The trio files' names — the standing memory `memory.py` loads
/// from one directory: core, active, delta.
pub const CORE_FILENAME: &str = "core_memory.txt";
pub const ACTIVE_FILENAME: &str = "active_state.txt";
pub const DELTA_FILENAME: &str = "session_delta.txt";

/// The date the Dec 2 builds landed: a memory file dated before
/// this is STALE (it predates the fluid, brain, engine, wiring,
/// and toddler); a file dated on or after it is reported as
/// dated, still to be verified, never assumed current.
pub const STALE_BEFORE: &str = "2026-12-02";

/// Env var naming the toddler's word-memory file (checked first).
pub const WORD_MEMORY_ENV: &str = "UQTN_WORD_MEMORY";

/// The toddler's word-memory file.
pub const WORD_MEMORY_FILENAME: &str = "word_memory.txt";

/// The one shared word-memory file, in the Documents folder.
/// The server already writes this name there (it sets
/// `UQTN_WORD_MEMORY` to it for the kernel subprocess); the
/// command line defaults to the same file, so the two paths
/// share one map.
pub const SHARED_WORD_MEMORY_FILENAME: &str = "krimoxous_word_memory.txt";

/// Env var naming the corrections file (checked first).
pub const WORD_CORRECTIONS_ENV: &str = "UQTN_WORD_CORRECTIONS";

/// The corrections file: one word per line, lowercased. A word
/// here is one Sam has said is wrong — it stands over everything
/// the toddler has heard, and stays out of what it says even if
/// a later reading teaches it again.
pub const WORD_CORRECTIONS_FILENAME: &str = "word_corrections.txt";

/// The memory, parsed into key-value memory. Keys compare
/// case-insensitively; the first occurrence of a key wins. One
/// parsed file fills this struct; the merged set is built by
/// merging four of them in order (core > active > delta >
/// bridge), so `parsed` on the merged store is the count of
/// unique facts, `duplicates` the cross-file duplicates resolved
/// at merge time, and `skipped` the sum of the files' skipped
/// lines.
#[derive(Debug, Default, Clone)]
pub struct MemoryBridge {
    /// Facts in first-seen order, key as written.
    pub items: Vec<(String, String)>,
    /// Lowercased key -> position in `items`.
    index: HashMap<String, usize>,
    /// The file this store was parsed from ("" for a merged
    /// store or a test-built one).
    pub source: &'static str,
    /// Lowercased key -> the file that supplied the winning fact.
    sources: HashMap<String, &'static str>,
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
    /// The winning fact's source file is recorded beside it.
    fn insert(&mut self, key: &str, value: &str, source: &'static str) {
        let norm = key.to_lowercase();
        if self.index.contains_key(&norm) {
            self.duplicates += 1;
            return;
        }
        self.index.insert(norm.clone(), self.items.len());
        self.sources.insert(norm, source);
        self.items.push((key.to_string(), value.to_string()));
        self.parsed += 1;
    }

    /// Merge another file's facts into this store, first-wins:
    /// a key already held keeps its fact, and the clash is
    /// recorded as (key as the winner wrote it, winning file,
    /// losing file) in `conflicts`, in first-seen order.
    pub fn merge_from(
        &mut self,
        other: &MemoryBridge,
        conflicts: &mut Vec<(String, &'static str, &'static str)>,
    ) {
        for (key, value) in &other.items {
            let norm = key.to_lowercase();
            if let Some(&winner) = self.sources.get(&norm) {
                conflicts.push((key.clone(), winner, other.source));
                self.duplicates += 1;
                continue;
            }
            self.sources.insert(norm.clone(), other.source);
            self.index.insert(norm, self.items.len());
            self.items.push((key.clone(), value.clone()));
            self.parsed += 1;
        }
        self.skipped += other.skipped;
    }

    /// The file that supplied the winning fact for a key, if any.
    pub fn source_of(&self, key: &str) -> Option<&'static str> {
        self.sources.get(&key.to_lowercase()).copied()
    }

    /// A fact by key, case-insensitive. `None` when the memory
    /// never said it — never an invented value.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.index
            .get(&key.to_lowercase())
            .map(|&i| self.items[i].1.as_str())
    }

    /// Project name (GIVEN): "Unified Quantum-Temporal
    /// Navigation" — the bridge's `project_name`, else the
    /// core's `expansion`, which names the same project.
    pub fn project_name(&self) -> Option<&str> {
        self.get("project_name").or_else(|| self.get("expansion"))
    }

    /// Assistant identifier (GIVEN): "Navigator" — the bridge's
    /// `assistant_identifier`, else the core's `identifier`,
    /// else the active state's `current_assistant`.
    pub fn assistant_identifier(&self) -> Option<&str> {
        self.get("assistant_identifier")
            .or_else(|| self.get("identifier"))
            .or_else(|| self.get("current_assistant"))
    }

    /// Current focus, as the memory states it.
    pub fn current_focus(&self) -> Option<&str> {
        self.get("current_focus")
    }

    /// Current build: the first block's key, else the second
    /// block's longer key — whichever the memory holds.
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

/// Parse memory text into key-value memory. Both formats the
/// packet holds are read: `key=value` lines, and `- key: value`
/// bullets (checked first, so a value holding `=` — like
/// `MER=Mass*Energy/Resistance` — is never split as a key). The
/// trio files hold plain `key=value` lines only, so the same
/// parser reads them. A line with no usable key/value — a header,
/// an underline, a prose sentence, "(none recorded)" — is skipped
/// and counted, never fatal. `source` is the file the facts came
/// from, recorded beside each winning fact.
pub fn parse_memory_text(text: &str, source: &'static str) -> MemoryBridge {
    let mut bridge = MemoryBridge::default();
    bridge.source = source;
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
                    bridge.insert(key, value, source);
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
                bridge.insert(key, value, source);
                continue;
            }
        }
        bridge.skipped += 1;
    }
    bridge
}

/// Read and parse one memory file at a path. An unreadable file
/// is an honest error — never a faked file.
pub fn load_memory_at(path: &Path, source: &'static str) -> Result<MemoryBridge, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("could not read {source} at {}: {e}", path.display()))?;
    Ok(parse_memory_text(&text, source))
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

/// Resolve one trio file's path (UNVERIFIED choice): its env
/// var first, then the bridge's directory (the files are a set —
/// `memory.py` loads them from one directory), then beside the
/// kernel binary, then the current directory. First existing file
/// wins; `None` when the file exists nowhere. Pure over its
/// inputs, so tests can drive it without touching the process
/// environment.
pub fn resolve_trio_path_with(
    env: Option<String>,
    filename: &'static str,
    bridge_dir: Option<PathBuf>,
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
    if let Some(d) = bridge_dir {
        candidates.push(d.join(filename));
    }
    if let Some(d) = exe_dir {
        candidates.push(d.join(filename));
    }
    candidates.push(cwd.join(filename));
    candidates.into_iter().find(|p| p.is_file())
}

/// Resolve all three trio paths from the real environment, given
/// the resolved bridge path (its directory is where the set
/// lives). Returns (core, active, delta).
pub fn resolve_trio_paths(
    bridge_path: Option<&Path>,
) -> (Option<PathBuf>, Option<PathBuf>, Option<PathBuf>) {
    let bridge_dir = bridge_path.and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    (
        resolve_trio_path_with(
            std::env::var(CORE_ENV).ok(),
            CORE_FILENAME,
            bridge_dir.clone(),
            exe_dir.clone(),
            cwd.clone(),
        ),
        resolve_trio_path_with(
            std::env::var(ACTIVE_ENV).ok(),
            ACTIVE_FILENAME,
            bridge_dir.clone(),
            exe_dir.clone(),
            cwd.clone(),
        ),
        resolve_trio_path_with(
            std::env::var(DELTA_ENV).ok(),
            DELTA_FILENAME,
            bridge_dir,
            exe_dir,
            cwd,
        ),
    )
}

/// How one memory file's load went — found, not found, or found
/// but unreadable — with its own counts and its own date, if it
/// carries one. A missing file is a plain fact, not an error:
/// the brain runs without that file and says so.
#[derive(Debug, Default, Clone)]
pub struct FileReport {
    /// The file's name, as the memory set knows it.
    pub filename: &'static str,
    /// Where it was found, if anywhere.
    pub path: Option<PathBuf>,
    pub found: bool,
    /// Facts read from it.
    pub parsed: usize,
    /// Duplicate keys inside it, skipped (first wins).
    pub duplicates: usize,
    /// Lines with no usable key/value, skipped and counted.
    pub skipped: usize,
    /// Why it could not be read, when it was found but unreadable.
    pub error: Option<String>,
    /// The date as read from the file itself, if it carries one:
    /// `generated_at` for the bridge, `last_updated` for the
    /// delta; the core and the active state carry none.
    pub date: Option<String>,
}

impl FileReport {
    /// No such file anywhere it was looked for.
    pub fn missing(filename: &'static str) -> Self {
        FileReport {
            filename,
            ..Default::default()
        }
    }

    /// Found but unreadable — reported, never faked.
    pub fn unreadable(filename: &'static str, path: PathBuf, error: String) -> Self {
        FileReport {
            filename,
            path: Some(path),
            found: true,
            error: Some(error),
            ..Default::default()
        }
    }

    /// Found and parsed: the file's own counts and date.
    fn from_parsed(
        filename: &'static str,
        path: PathBuf,
        parsed: &MemoryBridge,
        date: Option<String>,
    ) -> Self {
        FileReport {
            filename,
            path: Some(path),
            found: true,
            parsed: parsed.parsed,
            duplicates: parsed.duplicates,
            skipped: parsed.skipped,
            date,
            ..Default::default()
        }
    }
}

/// The brain's whole memory for this run: the bridge and the
/// trio merged into one store, with each file's own report and
/// every cross-file duplicate's winner recorded.
#[derive(Debug, Default)]
pub struct MemorySet {
    /// All facts, deduped in merge order (core > active > delta
    /// > bridge). Empty when no file was found or none held a fact.
    pub merged: MemoryBridge,
    pub core: FileReport,
    pub active: FileReport,
    pub delta: FileReport,
    pub bridge: FileReport,
    /// Cross-file duplicates, in first-seen order: (key as the
    /// winner wrote it, winning file, losing file).
    pub conflicts: Vec<(String, &'static str, &'static str)>,
}

impl MemorySet {
    /// True when no memory file was found anywhere.
    pub fn nothing_found(&self) -> bool {
        !self.core.found && !self.active.found && !self.delta.found && !self.bridge.found
    }

    /// A set built from one parsed bridge alone (no trio) — the
    /// shape the old bridge-only runs had. For tests.
    #[cfg(test)]
    pub fn from_bridge(bridge: MemoryBridge) -> Self {
        let mut set = MemorySet::empty();
        let date = bridge.generated_at().map(|s| s.to_string());
        set.bridge = FileReport {
            filename: BRIDGE_FILENAME,
            found: true,
            parsed: bridge.parsed,
            duplicates: bridge.duplicates,
            skipped: bridge.skipped,
            date,
            ..Default::default()
        };
        set.merged.merge_from(&bridge, &mut set.conflicts);
        set
    }

    /// A set with nothing found anywhere. For tests.
    pub fn empty() -> Self {
        MemorySet {
            core: FileReport::missing(CORE_FILENAME),
            active: FileReport::missing(ACTIVE_FILENAME),
            delta: FileReport::missing(DELTA_FILENAME),
            bridge: FileReport::missing(BRIDGE_FILENAME),
            ..Default::default()
        }
    }
}

/// Load one memory file into the merged store and report it. A
/// missing file is reported, never faked; an unreadable file is
/// reported and skipped — it never stops the other files loading.
/// `date_key` is the key holding the file's own date, if it has
/// one (`generated_at` for the bridge, `last_updated` for the
/// delta, none for the core and the active state).
fn load_one(
    path: Option<PathBuf>,
    filename: &'static str,
    date_key: Option<&str>,
    merged: &mut MemoryBridge,
    conflicts: &mut Vec<(String, &'static str, &'static str)>,
) -> FileReport {
    match path {
        None => FileReport::missing(filename),
        Some(p) => match load_memory_at(&p, filename) {
            Ok(parsed) => {
                let date = date_key
                    .and_then(|k| parsed.get(k))
                    .map(|s| s.to_string());
                let report = FileReport::from_parsed(filename, p, &parsed, date);
                merged.merge_from(&parsed, conflicts);
                report
            }
            Err(e) => FileReport::unreadable(filename, p, e),
        },
    }
}

/// Resolve and load the whole memory set for this run: the trio
/// first (core, active, delta), then the bridge — merged in that
/// order, first-wins, every duplicate's winner recorded.
pub fn load_memory_for_run() -> MemorySet {
    let bridge_path = resolve_bridge_path();
    let (core_path, active_path, delta_path) = resolve_trio_paths(bridge_path.as_deref());
    let mut set = MemorySet::empty();
    let mut conflicts = Vec::new();
    set.core = load_one(core_path, CORE_FILENAME, None, &mut set.merged, &mut conflicts);
    set.active = load_one(
        active_path,
        ACTIVE_FILENAME,
        None,
        &mut set.merged,
        &mut conflicts,
    );
    set.delta = load_one(
        delta_path,
        DELTA_FILENAME,
        Some("last_updated"),
        &mut set.merged,
        &mut conflicts,
    );
    set.bridge = load_one(
        bridge_path,
        BRIDGE_FILENAME,
        Some("generated_at"),
        &mut set.merged,
        &mut conflicts,
    );
    set.conflicts = conflicts;
    set
}

/// Feed the merged memory into the fluid as packets under topic
/// "memory": one packet per fact, its characters split evenly
/// across the legs, the same as `ask`. The brain then reads the
/// memory topic in its first look, like any other inflow.
pub fn feed_memory(fluid: &mut DiracFluidFlow, memory: &MemoryBridge) {
    for (key, value) in &memory.items {
        let text = format!("{key}={value}");
        let n = text.chars().count();
        fluid.ingest(FlowPacket::new(
            "memory",
            (n + 1) / 2,
            n / 2,
            "memory: a fact remembered",
        ));
    }
}

/// The staleness line for one memory file's own date, as read
/// from the file (UNVERIFIED rule — his seat): a file dated
/// before 2026-12-02 is STALE — it predates the Dirac stack, the
/// ocean runs, the VALIDATED ruling, and the Dec 2 builds. A
/// file dated on or after that is reported as dated, still to be
/// verified against the present, never assumed current. A file
/// with no date says so plainly — no date is invented for it,
/// and no other file's date is copied onto it.
pub fn staleness_for_date(date: Option<&str>) -> String {
    match date {
        None => "no generation date on the file — undated, never presented as current".to_string(),
        Some(d) => {
            let day = d.get(..10).unwrap_or(d);
            if day < STALE_BEFORE {
                format!(
                    "dated {day} — STALE. It predates the Dirac stack, the ocean runs, the VALIDATED ruling, and the Dec 2 builds. Its facts are its own, not the present — never presented as current."
                )
            } else {
                format!(
                    "dated {day} — after the Dec 2 builds; still verify against the present, never assume current."
                )
            }
        }
    }
}

/// One file's line in the memory report: found (where, how many
/// facts, its own date line), not found, or found but unreadable.
/// A missing file is a plain fact, never a faked one.
fn file_line(report: &FileReport) -> String {
    if !report.found {
        return format!("  {}: not found — nothing from it, nothing invented\n", report.filename);
    }
    if let Some(e) = &report.error {
        return format!(
            "  {}: found but could not be read ({e}) — nothing from it, nothing invented\n",
            report.filename
        );
    }
    let at = match &report.path {
        Some(p) => format!(" found at {}", p.display()),
        None => " found".to_string(),
    };
    format!(
        "  {}:{at} — {} facts ({} duplicates skipped, {} lines skipped); {}\n",
        report.filename,
        report.parsed,
        report.duplicates,
        report.skipped,
        staleness_for_date(report.date.as_deref())
    )
}

/// The memory block for the brain's first look: the merged
/// memory's key facts (with the file each came from beside it),
/// one honest line per file — found or missing, how many facts
/// each gave, its own date line — the merged total, and every
/// duplicate key's winner. When no memory file was found
/// anywhere, one honest line — no memory loaded, nothing
/// invented — the same refusal as before. The facts are printed
/// with their staleness lines, never as the present.
pub fn memory_block(set: &MemorySet, fluid: &mut DiracFluidFlow) -> String {
    if set.nothing_found() {
        return "memory bridge: not found — no memory loaded, nothing invented\n".to_string();
    }
    let m = &set.merged;
    feed_memory(fluid, m);
    let mut out = String::new();
    out.push_str("memory: I remember the project from the standing memory and the bridge —\n");
    let project = m.project_name().unwrap_or("not in the memory");
    let project_from = m
        .source_of("project_name")
        .or_else(|| m.source_of("expansion"))
        .map(|s| format!(" (from {s})"))
        .unwrap_or_default();
    out.push_str(&format!("  project: {project}{project_from}\n"));
    let ident = m
        .assistant_identifier()
        .unwrap_or("not in the memory");
    let ident_from = m
        .source_of("assistant_identifier")
        .or_else(|| m.source_of("identifier"))
        .or_else(|| m.source_of("current_assistant"))
        .map(|s| format!(" (from {s})"))
        .unwrap_or_default();
    out.push_str(&format!("  identifier: {ident}{ident_from}\n"));
    let focus = m.current_focus().unwrap_or("not in the memory");
    let focus_from = m
        .source_of("current_focus")
        .map(|s| format!(" (from {s})"))
        .unwrap_or_default();
    out.push_str(&format!("  focus: {focus}{focus_from}\n"));
    let build = m.current_build().unwrap_or("not in the memory");
    let build_from = m
        .source_of("current_build")
        .or_else(|| m.source_of("current_build_target"))
        .map(|s| format!(" (from {s})"))
        .unwrap_or_default();
    out.push_str(&format!("  build: {build}{build_from}\n"));
    out.push_str(&format!("  {}\n", m.staleness_note()));
    out.push_str(&file_line(&set.core));
    out.push_str(&file_line(&set.active));
    out.push_str(&file_line(&set.delta));
    out.push_str(&file_line(&set.bridge));
    out.push_str(&format!(
        "  merged: {} facts ({} duplicate keys resolved across files)\n",
        m.parsed, m.duplicates
    ));
    if !set.conflicts.is_empty() {
        let winners: Vec<String> = set
            .conflicts
            .iter()
            .map(|(key, winner, _)| format!("{key}→{winner}"))
            .collect();
        out.push_str(&format!(
            "  duplicate keys, winner first: {}\n",
            winners.join(", ")
        ));
    }
    match (fluid.topic_density("memory"), fluid.mer("memory")) {
        (Some(d), Some(mer)) => out.push_str(&format!(
            "  memory topic in the flow: density {d:.0}, MER {mer:.4} (phi-sealed)\n"
        )),
        (Some(d), None) => out.push_str(&format!(
            "  memory topic in the flow: density {d:.0}, MER no read\n"
        )),
        _ => out.push_str("  memory topic in the flow: no read\n"),
    }
    out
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

/// The folder the one shared word map lives in: the Documents
/// folder — durable, outside the project folder, so a chat run
/// writing it never trips Live Server into reloading the page,
/// and a disk cleanup cannot wipe it the way the temp folder
/// could. Resolved from the environment, in order:
///
/// 1. `OneDrive` + `Documents` — on his machine Documents
///    lives under OneDrive, and the OneDrive folder is where
///    the system says it is, never a guessed username or path.
/// 2. `USERPROFILE\OneDrive\Documents` — the default OneDrive
///    location, when the OneDrive variable itself is missing.
/// 3. `USERPROFILE\Documents` — plain Documents on Windows.
/// 4. `HOME\Documents` — Linux and macOS.
///
/// The lookup is a parameter so the resolution is testable
/// without touching the process environment (tests run in
/// parallel; the process env is shared). Returns `None` when
/// no Documents folder exists anywhere — the caller falls back
/// to the temp folder, so the kernel never fails for lack of
/// one.
fn resolve_documents_dir(get_env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(onedrive) = get_env("OneDrive") {
        let docs = PathBuf::from(&onedrive).join("Documents");
        if docs.is_dir() {
            return Some(docs);
        }
    }
    if let Some(profile) = get_env("USERPROFILE") {
        let onedrive_docs = PathBuf::from(&profile)
            .join("OneDrive")
            .join("Documents");
        if onedrive_docs.is_dir() {
            return Some(onedrive_docs);
        }
        let docs = PathBuf::from(&profile).join("Documents");
        if docs.is_dir() {
            return Some(docs);
        }
    }
    if let Some(home) = get_env("HOME") {
        let docs = PathBuf::from(&home).join("Documents");
        if docs.is_dir() {
            return Some(docs);
        }
    }
    None
}

/// The Documents folder on this machine, or the temp folder
/// when there is no Documents folder anywhere (the kernel must
/// never fail for lack of one — the map still has to live
/// somewhere, and the temp folder is the honest fallback).
pub fn documents_dir() -> PathBuf {
    resolve_documents_dir(&|k| std::env::var(k).ok())
        .unwrap_or_else(|| std::env::temp_dir())
}

/// The one shared word-memory path: the env var when set, else
/// the Documents folder. This is the ONLY place a word memory
/// is written — never the current directory, never beside the
/// binary, never inside the project folder — so the command line
/// and the server share one map, and a chat run writing it never
/// trips Live Server into reloading the page. The Documents
/// folder here is the same one the server computes (it passes
/// the explicit path for the kernel subprocess), so the server's
/// path and this default are the same file; when no Documents
/// folder exists, both fall back to the temp folder together.
pub fn shared_word_memory_path() -> PathBuf {
    if let Ok(v) = std::env::var(WORD_MEMORY_ENV) {
        let v = v.trim();
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    documents_dir().join(SHARED_WORD_MEMORY_FILENAME)
}

/// Find the word-memory file to read: the one shared map when
/// it exists, else a legacy file from before the join (the
/// current directory, then beside the kernel binary) — the
/// caller loads it, and the next save moves it into the shared
/// map. `None` when the toddler has remembered nothing yet.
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
    let shared = shared_word_memory_path();
    if shared.is_file() {
        return Some(shared);
    }
    legacy_word_memory_paths().into_iter().next()
}

/// The word-memory files from before the move: the old shared
/// map's home in the temp folder, then a `word_memory.txt` in
/// the current directory or beside the kernel binary. The temp
/// file holds everything learned since the join until the first
/// run after this move merges it into Documents. These are
/// backups now — the one shared map lives in Documents. The
/// shared path itself is never legacy, even when the env var
/// points at it — so on a machine with no Documents folder,
/// where the shared map falls back to the temp folder, the temp
/// file is the live map, not a legacy one.
pub fn legacy_word_memory_paths() -> Vec<PathBuf> {
    let shared = shared_word_memory_path();
    let mut out: Vec<PathBuf> = Vec::new();
    let old_shared = std::env::temp_dir().join(SHARED_WORD_MEMORY_FILENAME);
    if old_shared.is_file() && old_shared != shared && !out.contains(&old_shared) {
        out.push(old_shared);
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let in_cwd = cwd.join(WORD_MEMORY_FILENAME);
    if in_cwd.is_file() && in_cwd != shared && !out.contains(&in_cwd) {
        out.push(in_cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let beside = dir.join(WORD_MEMORY_FILENAME);
            if beside.is_file() && beside != shared && !out.contains(&beside) {
                out.push(beside);
            }
        }
    }
    out
}

/// Where a word-memory file goes: the one shared map, always.
/// Never the current directory, never beside the binary, never
/// inside the project folder — a chat run saving here must not
/// trip Live Server into reloading the page. Never inside the
/// build output directory either — `cargo clean` must not wipe
/// the toddler's memory.
pub fn word_memory_path_for_save() -> PathBuf {
    shared_word_memory_path()
}

/// Merge the legacy word memories into the ocean, with
/// max-semantics: for every word and follower pair, the larger
/// count stands. The move, not a re-hearing — merging the same
/// legacy file twice changes nothing, so the join never doubles
/// a count and it is safe to run on every load. Returns the
/// legacy files merged and whether any word was actually added
/// (so callers only report the join when something moved).
/// A legacy file that cannot be read is warned on stderr and
/// skipped — it is a backup, not the live map; a bad backup
/// must not stop the run. The legacy files are left in place
/// as backups, never written again. A corrections file beside
/// a legacy memory is carried into the shared corrections file
/// the same way, so a word Sam already marked wrong stays
/// marked after the move. (UNVERIFIED choice — his seat: the
/// join merges by max, it never adds the two maps' counts
/// together; and a legacy file that cannot be read is skipped
/// with a warning, not a failed run.)
pub fn merge_legacy_word_memory(
    ocean: &mut WordOcean,
    sources: &mut Vec<String>,
) -> (Vec<PathBuf>, bool) {
    let shared_corr = corrections_path_for(Some(&shared_word_memory_path()));
    merge_legacy_word_memory_from(
        &legacy_word_memory_paths(),
        &shared_corr,
        ocean,
        sources,
    )
}

/// The merge with the paths and the corrections target given
/// outright — the half `merge_legacy_word_memory` discovers.
/// Kept separate so the join is testable without depending on
/// the process's working directory or binary location.
pub fn merge_legacy_word_memory_from(
    legacy_paths: &[PathBuf],
    shared_corrections: &Path,
    ocean: &mut WordOcean,
    sources: &mut Vec<String>,
) -> (Vec<PathBuf>, bool) {
    let mut merged: Vec<PathBuf> = Vec::new();
    let mut added = false;
    for legacy in legacy_paths {
        match load_word_memory(legacy) {
            Ok((other, load)) => {
                let before = (ocean.words_heard(), ocean.distinct_words());
                ocean.merge_max(&other);
                for s in load.sources {
                    if !sources.iter().any(|x| x == &s) {
                        sources.push(s);
                    }
                }
                if (ocean.words_heard(), ocean.distinct_words()) != before {
                    added = true;
                }
                merged.push(legacy.clone());
                // A corrections file beside the legacy memory
                // joins the shared corrections file — word for
                // word, never twice.
                let legacy_corr = legacy.with_file_name(WORD_CORRECTIONS_FILENAME);
                if legacy_corr.is_file() {
                    match load_corrections(&legacy_corr) {
                        Ok(words) => {
                            for w in words {
                                if let Err(e) = record_correction(shared_corrections, &w) {
                                    eprintln!(
                                        "word memory: could not carry the correction {w} to the shared file ({e})"
                                    );
                                }
                            }
                        }
                        Err(e) => eprintln!(
                            "word memory: legacy corrections at {} could not be read ({e}) — skipped",
                            legacy_corr.display()
                        ),
                    }
                }
            }
            Err(e) => eprintln!(
                "word memory: legacy file at {} could not be read ({e}) — skipped",
                legacy.display()
            ),
        }
    }
    (merged, added)
}

/// What loading the one shared word map found.
pub struct SharedWordMemory {
    /// The map: the shared file's words, with the legacy files
    /// merged in.
    pub ocean: WordOcean,
    /// Sources the map was built from, as recorded.
    pub sources: Vec<String>,
    /// Legacy files merged into this load, if any.
    pub migrated_from: Vec<PathBuf>,
    /// Whether the merge actually added any word.
    pub migration_added_words: bool,
    /// The shared file existed and was read.
    pub had_shared_file: bool,
}

/// Load the one shared word map for a run: the shared file when
/// it exists, else a fresh map — and in both cases the legacy
/// files are merged in, so not one word is lost. An unreadable
/// SHARED file is an honest error (the live map is never
/// silently dropped — the caller decides, as `learn` refuses
/// and `ask` warns); an unreadable legacy file is warned and
/// skipped inside the merge, never an error here. This load
/// never writes the map itself — the caller's save persists
/// it.
pub fn load_shared_word_memory() -> Result<SharedWordMemory, String> {
    let shared = shared_word_memory_path();
    let (mut ocean, mut sources, had_shared_file) = if shared.is_file() {
        let (ocean, load) = load_word_memory(&shared)?;
        (ocean, load.sources, true)
    } else {
        (WordOcean::new(), Vec::new(), false)
    };
    let (migrated_from, migration_added_words) =
        merge_legacy_word_memory(&mut ocean, &mut sources);
    Ok(SharedWordMemory {
        ocean,
        sources,
        migrated_from,
        migration_added_words,
        had_shared_file,
    })
}

// ---------------------------------------------------------------------
// Corrections — Sam's word standing over what was learned.
//
// The toddler learns by reading, and what it reads shapes what
// it can say. When Sam says a word is wrong, that word is
// written here, and it stands: the word is taken out of the
// word map wherever it is loaded, and taken out of the saved
// map when the correction is made — so even re-reading the same
// source does not bring it back. The correction is the living
// word; the learned map is the old snapshot. Word-level only
// (UNVERIFIED scope, his seat): a whole phrase is not blocked
// by this — one word at a time.
// ---------------------------------------------------------------------

/// Where the corrections file lives: the env var when set, else
/// beside the word-memory file the run actually loaded, else
/// beside where a new word memory would be saved. Callers pass
/// the shared map's path after the join, so there is one
/// corrections file beside the one shared map.
pub fn corrections_path_for(loaded_word_memory: Option<&Path>) -> PathBuf {
    if let Ok(v) = std::env::var(WORD_CORRECTIONS_ENV) {
        let v = v.trim();
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    match loaded_word_memory {
        Some(p) => p.with_file_name(WORD_CORRECTIONS_FILENAME),
        None => word_memory_path_for_save().with_file_name(WORD_CORRECTIONS_FILENAME),
    }
}

/// Read the corrections: one word per line, lowercased,
/// de-duplicated in first-seen order. A missing file means no
/// corrections yet — never an error. A file that exists but
/// cannot be read is an honest error: a correction must never
/// be silently dropped.
pub fn load_corrections(path: &Path) -> Result<Vec<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let mut out: Vec<String> = Vec::new();
            for raw in text.lines() {
                let line = raw.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let word = line.to_lowercase();
                if !out.contains(&word) {
                    out.push(word);
                }
            }
            Ok(out)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!(
            "could not read corrections at {}: {e}",
            path.display()
        )),
    }
}

/// Record one correction: append the word to the corrections
/// file (created when missing), lowercased. True when the word
/// was newly added; false when it was already there — the mark
/// already stood, so nothing is written twice.
pub fn record_correction(path: &Path, word: &str) -> Result<bool, String> {
    let word = word.to_lowercase();
    let existing = load_corrections(path)?;
    if existing.contains(&word) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| {
                format!("could not create {}: {e}", parent.display())
            })?;
        }
    }
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("could not write corrections to {}: {e}", path.display()))?;
    writeln!(file, "{word}")
        .map_err(|e| format!("could not write corrections to {}: {e}", path.display()))?;
    Ok(true)
}

/// Take every corrected word out of the ocean. The correction
/// stands over the map, whatever the map was learned from.
pub fn apply_corrections(ocean: &mut WordOcean, corrections: &[String]) {
    for word in corrections {
        ocean.remove_word(word);
    }
}

/// What saving the word memory wrote.
#[derive(Debug)]
pub struct WordMemorySave {
    pub path: PathBuf,
    pub words: usize,
    pub distinct: usize,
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
    /// Sources the ocean was built from, as recorded in the word
    /// memory (or the fetch URL / the demo text, for a fresh
    /// ocean) — so a run that learns more can save the map back
    /// with its sources intact.
    pub sources: Vec<String>,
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
/// refuses to overwrite an unreadable memory file). Sam's
/// corrections are applied to the ocean before it is returned:
/// a word he has marked wrong is out, whatever the ocean was
/// learned from. A corrections file that exists but cannot be
/// read stops the run — his word is never silently spoken past.
pub fn setup_speak_ocean(
    memory_path: Option<&Path>,
    from_url: Option<&str>,
) -> Result<SpeakSetup, String> {
    let mut setup = setup_speak_ocean_unfiltered(memory_path, from_url)?;
    let corrections = load_corrections(&corrections_path_for(memory_path))?;
    apply_corrections(&mut setup.ocean, &corrections);
    Ok(setup)
}

/// The ocean before corrections: remembered words first, else a
/// fresh learn — the half `setup_speak_ocean` filters.
fn setup_speak_ocean_unfiltered(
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
                    sources: load.sources,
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
                sources: vec![url.to_string()],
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
                sources: vec![
                    "the toddler's first words (built-in demo text)".to_string()
                ],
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
        let b = parse_memory_text(MINI_BRIDGE, BRIDGE_FILENAME);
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
        let b = parse_memory_text(text, BRIDGE_FILENAME);
        assert_eq!(b.parsed, 1);
        assert_eq!(b.get("key"), Some("value"));
        // HEADER, ====, (none recorded), "- : no key here",
        // "- also no colon", the prose line: 6 skipped.
        assert_eq!(b.skipped, 6);
        // Comments and blank lines are ignored, not counted.
        let b2 = parse_memory_text("# a comment\n\nkey=value\n", BRIDGE_FILENAME);
        assert_eq!(b2.parsed, 1);
        assert_eq!(b2.skipped, 0);
    }

    #[test]
    fn staleness_is_always_named_beside_the_facts() {
        let b = parse_memory_text(MINI_BRIDGE, BRIDGE_FILENAME);
        let note = b.staleness_note();
        assert!(note.contains("2026-08-17"), "the date as read: {note}");
        assert!(note.contains("STALE"), "flagged, never current: {note}");
        assert!(note.contains("Dirac stack"), "what it predates is named: {note}");
        // No generation date: unverified, not current.
        let undated = parse_memory_text("project_name=Unified Quantum-Temporal Navigation\n", BRIDGE_FILENAME);
        assert!(undated
            .staleness_note()
            .contains("no generation date"));
        // The memory block carries the staleness line with the facts.
        let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
        let block = memory_block(&MemorySet::from_bridge(b), &mut fluid);
        assert!(block.contains("Unified Quantum-Temporal Navigation"));
        assert!(block.contains("Navigator"));
        assert!(block.contains("microsized memory recall algorithm"));
        assert!(block.contains("STALE"));
        assert!(block.contains("memory topic in the flow"));
    }

    #[test]
    fn missing_bridge_is_reported_honestly() {
        let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
        let block = memory_block(&MemorySet::empty(), &mut fluid);
        assert!(block.contains("not found"));
        assert!(block.contains("nothing invented"));
        assert!(
            !fluid.topic_names().contains(&"memory".to_string()),
            "no memory means no memory topic in the flow"
        );
        // A bridge that exists but cannot be read: reported, and
        // the other files' absence is reported too — nothing
        // invented from any of them.
        let mut set = MemorySet::empty();
        set.bridge = FileReport::unreadable(
            BRIDGE_FILENAME,
            PathBuf::from("memory_bridge.txt"),
            "permission denied".to_string(),
        );
        let block = memory_block(&set, &mut fluid);
        assert!(block.contains("could not be read"));
        assert!(block.contains("nothing invented"));
        assert!(block.contains("core_memory.txt: not found"));
        // A missing file is an honest error, never a faked bridge.
        let dir = temp_dir("missing");
        let err = load_memory_at(&dir.join("no-such-file.txt"), BRIDGE_FILENAME)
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
    fn feed_memory_puts_the_memory_topic_in_the_flow() {
        let b = parse_memory_text(MINI_BRIDGE, BRIDGE_FILENAME);
        let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
        feed_memory(&mut fluid, &b);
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

    /// The trio in miniature, shaped like Sam's real files: the
    /// core's standing facts, the active state's current focus
    /// and build, the delta's dated handoff, the bridge packet's
    /// older focus and constraint. Counted by hand.
    const MINI_CORE: &str = "PROJECT=UQTN\n\
         EXPANSION=Unified Quantum-Temporal Navigation\n\
         IDENTIFIER=Navigator\n\
         CORE_EQUATION=MER=Mass*Energy/Resistance\n\
         CONSTRAINT=Local-first, no paid upgrade, no required cloud API key\n\
         ZETA_ROLE=Anchor nodes and computational gaps\n";
    const MINI_ACTIVE: &str = "CURRENT_FOCUS=Connect Krimoxous.AI to the local UQTN Navigator API and memory system\n\
         CURRENT_BUILD=Integrated offline Navigator\n\
         OPEN_QUESTION=How should the browser input synchronize\n";
    const MINI_DELTA: &str = "# Latest UQTN session handoff\n\
         \n\
         last_updated=2026-08-17\n\
         focus=Connect local memory, NavigatorAgent, and the browser interface\n\
         open_question=Complete and test the browser bridge\n";
    const MINI_BRIDGE_SMALL: &str = "project_name=Unified Quantum-Temporal Navigation\n\
         assistant_identifier=Navigator\n\
         generated_at=2026-08-17T23:22:59.556249+00:00\n\
         - CURRENT_FOCUS: microsized memory recall algorithm\n\
         - CONSTRAINT: Local-first, no paid upgrade, microsized recall\n\
         - open_question: Decide whether to enable the optional file watcher\n";

    /// Merge four mini files in order, the way
    /// `load_memory_for_run` does, with per-file reports.
    fn merge_all(core: &str, active: &str, delta: &str, bridge: &str) -> MemorySet {
        let mut set = MemorySet::empty();
        let mut conflicts = Vec::new();
        let c = parse_memory_text(core, CORE_FILENAME);
        let a = parse_memory_text(active, ACTIVE_FILENAME);
        let d = parse_memory_text(delta, DELTA_FILENAME);
        let b = parse_memory_text(bridge, BRIDGE_FILENAME);
        set.core = FileReport::from_parsed(
            CORE_FILENAME,
            PathBuf::from(CORE_FILENAME),
            &c,
            None,
        );
        set.active = FileReport::from_parsed(
            ACTIVE_FILENAME,
            PathBuf::from(ACTIVE_FILENAME),
            &a,
            None,
        );
        set.delta = FileReport::from_parsed(
            DELTA_FILENAME,
            PathBuf::from(DELTA_FILENAME),
            &d,
            d.get("last_updated").map(|s| s.to_string()),
        );
        set.bridge = FileReport::from_parsed(
            BRIDGE_FILENAME,
            PathBuf::from(BRIDGE_FILENAME),
            &b,
            b.get("generated_at").map(|s| s.to_string()),
        );
        set.merged.merge_from(&c, &mut conflicts);
        set.merged.merge_from(&a, &mut conflicts);
        set.merged.merge_from(&d, &mut conflicts);
        set.merged.merge_from(&b, &mut conflicts);
        set.conflicts = conflicts;
        set
    }

    #[test]
    fn trio_merge_order_is_core_then_active_then_delta_then_bridge() {
        let set = merge_all(MINI_CORE, MINI_ACTIVE, MINI_DELTA, MINI_BRIDGE_SMALL);
        // 6 core + 3 active + 2 delta (open_question repeats
        // active) + 3 bridge (project_name, assistant_identifier,
        // generated_at are new; focus, constraint, open_question
        // repeat) = 14 unique facts, 4 cross-file duplicates.
        assert_eq!(set.merged.parsed, 14, "unique facts: {:?}", set.merged.items);
        assert_eq!(set.merged.duplicates, 4);
        assert_eq!(set.conflicts.len(), 4);
        // The living files beat the snapshot: the active state's
        // focus and build win over the packet's older ones.
        assert_eq!(
            set.merged.current_focus(),
            Some("Connect Krimoxous.AI to the local UQTN Navigator API and memory system"),
            "the active state's focus wins over the bridge packet's"
        );
        assert_eq!(
            set.merged.current_build(),
            Some("Integrated offline Navigator")
        );
        assert_eq!(
            set.merged.source_of("current_focus"),
            Some(ACTIVE_FILENAME)
        );
        // The core's constraint wins over the packet's version.
        assert_eq!(
            set.merged.get("constraint"),
            Some("Local-first, no paid upgrade, no required cloud API key"),
            "the core's constraint wins over the bridge packet's"
        );
        assert_eq!(set.merged.source_of("constraint"), Some(CORE_FILENAME));
        // The active state's open question wins over both the
        // delta's and the packet's.
        assert_eq!(
            set.merged.get("open_question"),
            Some("How should the browser input synchronize")
        );
        assert_eq!(set.merged.source_of("open_question"), Some(ACTIVE_FILENAME));
        // The delta's own date wins over the scaffold's older one.
        assert_eq!(set.merged.get("last_updated"), Some("2026-08-17"));
        assert_eq!(set.merged.source_of("last_updated"), Some(DELTA_FILENAME));
        // The bridge still contributes what the trio lack.
        assert_eq!(
            set.merged.project_name(),
            Some("Unified Quantum-Temporal Navigation")
        );
        assert_eq!(set.merged.source_of("project_name"), Some(BRIDGE_FILENAME));
        assert_eq!(set.merged.generated_at(), Some("2026-08-17T23:22:59.556249+00:00"));
        // The name fallbacks: the core's IDENTIFIER stands in
        // for the bridge's assistant_identifier.
        assert_eq!(set.merged.assistant_identifier(), Some("Navigator"));
        // Every duplicate's winner is recorded.
        let winners: Vec<(&str, &str)> = set
            .conflicts
            .iter()
            .map(|(k, w, _)| (k.as_str(), *w))
            .collect();
        assert!(
            winners.contains(&("CURRENT_FOCUS", ACTIVE_FILENAME)),
            "winners: {winners:?}"
        );
        assert!(winners.contains(&("CONSTRAINT", CORE_FILENAME)));
        assert!(winners.contains(&("open_question", ACTIVE_FILENAME)));
    }

    #[test]
    fn memory_block_reports_each_file_and_each_winner() {
        let set = merge_all(MINI_CORE, MINI_ACTIVE, MINI_DELTA, MINI_BRIDGE_SMALL);
        let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
        let block = memory_block(&set, &mut fluid);
        // Each file's line: found, how many facts, its own date.
        assert!(block.contains("core_memory.txt: found"));
        assert!(block.contains("6 facts"), "the core's count: {block}");
        assert!(block.contains("active_state.txt: found"));
        assert!(block.contains("session_delta.txt: found"));
        assert!(block.contains("memory_bridge.txt: found"));
        // The core and the active state carry no date — said
        // plainly, never invented, never the bridge's date.
        assert!(
            block.contains("no generation date on the file"),
            "undated files say so: {block}"
        );
        // The delta's own date is its own, not the bridge's.
        assert!(block.contains("dated 2026-08-17 — STALE"));
        // The key facts name the file they came from — the
        // focus and build from the active state, the project and
        // identifier from the bridge. (The core's facts are none
        // of these four lines; the core shows in its per-file
        // line and in the winners list below.)
        assert!(block.contains("(from active_state.txt)"));
        assert!(block.contains("(from memory_bridge.txt)"));
        // The merged total and every duplicate's winner.
        assert!(block.contains("merged: 14 facts (4 duplicate keys resolved across files)"));
        assert!(block.contains("CURRENT_FOCUS→active_state.txt"));
        assert!(block.contains("CONSTRAINT→core_memory.txt"));
        assert!(block.contains("open_question→active_state.txt"));
        assert!(block.contains("memory topic in the flow"));
        // A bridge-only set reports the trio as missing, honestly.
        let bridge_only = MemorySet::from_bridge(parse_memory_text(MINI_BRIDGE, BRIDGE_FILENAME));
        let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
        let block = memory_block(&bridge_only, &mut fluid);
        assert!(block.contains("core_memory.txt: not found"));
        assert!(block.contains("active_state.txt: not found"));
        assert!(block.contains("session_delta.txt: not found"));
        assert!(block.contains("nothing invented"));
    }

    #[test]
    fn trio_path_resolution_follows_env_then_bridge_dir_then_exe_then_cwd() {
        let dir = temp_dir("trio-resolve");
        let bridge_dir = dir.join("bridge");
        let exe_dir = dir.join("exe");
        let cwd = dir.join("cwd");
        std::fs::create_dir_all(&bridge_dir).unwrap();
        std::fs::create_dir_all(&exe_dir).unwrap();
        std::fs::create_dir_all(&cwd).unwrap();
        let env_path = dir.join("env-core.txt");
        std::fs::write(&env_path, "PROJECT=X\n").unwrap();
        std::fs::write(bridge_dir.join(CORE_FILENAME), "PROJECT=Y\n").unwrap();
        std::fs::write(exe_dir.join(CORE_FILENAME), "PROJECT=Z\n").unwrap();
        std::fs::write(cwd.join(CORE_FILENAME), "PROJECT=W\n").unwrap();
        // The env var wins over all three directories.
        assert_eq!(
            resolve_trio_path_with(
                Some(env_path.to_string_lossy().into_owned()),
                CORE_FILENAME,
                Some(bridge_dir.clone()),
                Some(exe_dir.clone()),
                cwd.clone()
            ),
            Some(env_path.clone())
        );
        // Without it, the bridge's directory wins — the files are a set.
        assert_eq!(
            resolve_trio_path_with(
                None,
                CORE_FILENAME,
                Some(bridge_dir.clone()),
                Some(exe_dir.clone()),
                cwd.clone()
            ),
            Some(bridge_dir.join(CORE_FILENAME))
        );
        // Without a bridge directory, the exe directory wins.
        assert_eq!(
            resolve_trio_path_with(None, CORE_FILENAME, None, Some(exe_dir.clone()), cwd.clone()),
            Some(exe_dir.join(CORE_FILENAME))
        );
        // Without either, the current directory.
        assert_eq!(
            resolve_trio_path_with(None, CORE_FILENAME, None, None, cwd.clone()),
            Some(cwd.join(CORE_FILENAME))
        );
        // Nowhere: no file.
        let empty = dir.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert_eq!(
            resolve_trio_path_with(None, CORE_FILENAME, None, None, empty),
            None
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn staleness_for_date_names_old_new_and_undated() {
        assert!(staleness_for_date(None).contains("no generation date"));
        let old = staleness_for_date(Some("2026-08-17"));
        assert!(old.contains("2026-08-17"), "the date as read: {old}");
        assert!(old.contains("STALE"), "old means stale: {old}");
        assert!(old.contains("Dirac stack"), "what it predates is named: {old}");
        // A full timestamp: the first ten characters are the date.
        assert!(
            staleness_for_date(Some("2026-08-17T23:22:59.556249+00:00")).contains("STALE")
        );
        // On or after the Dec 2 builds: dated, still to verify,
        // never assumed current — and never called STALE.
        let new = staleness_for_date(Some("2026-12-03"));
        assert!(new.contains("2026-12-03"), "the date as read: {new}");
        assert!(!new.contains("STALE"), "newer is not stale: {new}");
        assert!(new.contains("verify against the present"));
    }

    #[test]
    fn corrections_stand_over_what_was_learned() {
        let dir = temp_dir("corrections");
        let mem_path = dir.join(WORD_MEMORY_FILENAME);
        let corr_path = corrections_path_for(Some(&mem_path));
        // No file yet: no corrections, and the path sits beside
        // the word memory.
        assert_eq!(corr_path, dir.join(WORD_CORRECTIONS_FILENAME));
        assert!(load_corrections(&corr_path).unwrap().is_empty());
        // The toddler learns the demo text, which speaks "the sun
        // i am here ..." — then Sam says "sun" is wrong.
        let mut ocean = WordOcean::new();
        ocean.learn_text(word_ocean::DEMO_TEXT);
        assert!(ocean.known("sun"));
        assert!(record_correction(&corr_path, "Sun").unwrap(), "newly added");
        assert!(!record_correction(&corr_path, "sun").unwrap(), "already stood");
        assert_eq!(load_corrections(&corr_path).unwrap(), vec!["sun".to_string()]);
        // The correction stands over the map: the word is gone
        // from the totals and from every follower list — and the
        // walk no longer steps to it.
        apply_corrections(&mut ocean, &load_corrections(&corr_path).unwrap());
        assert!(!ocean.known("sun"), "the word is out of the map");
        assert_eq!(ocean.total_of("sun"), 0);
        let sentence = ocean.speak("the").unwrap().sentence;
        assert!(!sentence.split_whitespace().any(|w| w == "sun"), "the walk never steps to a corrected word: {sentence}");
        // The saved map is stripped too, and a fresh load still
        // filters it: re-learning the same source does not bring
        // the word back.
        save_word_memory(&mem_path, &ocean, &[]).unwrap();
        let (reloaded, _) = load_word_memory(&mem_path).unwrap();
        assert!(!reloaded.known("sun"));
        let mut relearned = reloaded;
        relearned.learn_text(word_ocean::DEMO_TEXT);
        assert!(relearned.known("sun"), "re-learning re-teaches the word");
        apply_corrections(&mut relearned, &load_corrections(&corr_path).unwrap());
        assert!(!relearned.known("sun"), "the correction takes it out again");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn speak_setup_filters_corrected_words() {
        let dir = temp_dir("corrections-setup");
        let mem_path = dir.join(WORD_MEMORY_FILENAME);
        let mut ocean = WordOcean::new();
        ocean.learn_text(word_ocean::DEMO_TEXT);
        save_word_memory(&mem_path, &ocean, &[]).unwrap();
        record_correction(&corrections_path_for(Some(&mem_path)), "sun").unwrap();
        let setup = setup_speak_ocean(Some(&mem_path), None)
            .expect("the setup must work with a corrections file beside the memory");
        assert!(!setup.ocean.known("sun"), "the setup filters the corrected word");
        assert!(
            setup.ocean.speak("the").is_ok(),
            "the toddler still speaks from what is left"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn shared_word_memory_path_defaults_to_the_documents_folder() {
        // The default only applies when the env var is not set;
        // when it is, the env var is the path by design. The
        // default is the resolved Documents folder — the temp
        // folder only when no Documents folder exists anywhere.
        if std::env::var(WORD_MEMORY_ENV).is_err() {
            assert_eq!(
                shared_word_memory_path(),
                documents_dir().join(SHARED_WORD_MEMORY_FILENAME)
            );
        }
    }

    /// A fake environment for the Documents resolution: the
    /// lookup the real code gets from `std::env`, without
    /// touching the process environment (tests run in
    /// parallel; the process env is shared).
    fn fake_env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k: &str| map.get(k).cloned()
    }

    #[test]
    fn documents_dir_prefers_onedrive_documents() {
        let dir = temp_dir("docs-onedrive");
        let onedrive_docs = dir.join("OneDrive").join("Documents");
        std::fs::create_dir_all(&onedrive_docs).unwrap();
        let profile_docs = dir.join("Profile").join("Documents");
        std::fs::create_dir_all(&profile_docs).unwrap();
        let env = fake_env(&[
            ("OneDrive", dir.join("OneDrive").to_str().unwrap()),
            ("USERPROFILE", dir.join("Profile").to_str().unwrap()),
        ]);
        assert_eq!(resolve_documents_dir(&env), Some(onedrive_docs));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn documents_dir_falls_back_to_profile_onedrive_documents() {
        let dir = temp_dir("docs-profile-onedrive");
        let onedrive_docs = dir.join("Profile").join("OneDrive").join("Documents");
        std::fs::create_dir_all(&onedrive_docs).unwrap();
        let env = fake_env(&[("USERPROFILE", dir.join("Profile").to_str().unwrap())]);
        assert_eq!(resolve_documents_dir(&env), Some(onedrive_docs));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn documents_dir_falls_back_to_profile_documents() {
        let dir = temp_dir("docs-profile");
        let profile_docs = dir.join("Profile").join("Documents");
        std::fs::create_dir_all(&profile_docs).unwrap();
        let env = fake_env(&[("USERPROFILE", dir.join("Profile").to_str().unwrap())]);
        assert_eq!(resolve_documents_dir(&env), Some(profile_docs));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn documents_dir_falls_back_to_home_documents() {
        let dir = temp_dir("docs-home");
        let home_docs = dir.join("Home").join("Documents");
        std::fs::create_dir_all(&home_docs).unwrap();
        let env = fake_env(&[("HOME", dir.join("Home").to_str().unwrap())]);
        assert_eq!(resolve_documents_dir(&env), Some(home_docs));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn documents_dir_returns_none_without_any_documents() {
        let env = fake_env(&[]);
        assert_eq!(resolve_documents_dir(&env), None);
        let dir = temp_dir("docs-none");
        let env = fake_env(&[
            ("OneDrive", dir.join("NoOneDrive").to_str().unwrap()),
            ("USERPROFILE", dir.join("NoProfile").to_str().unwrap()),
            ("HOME", dir.join("NoHome").to_str().unwrap()),
        ]);
        assert_eq!(
            resolve_documents_dir(&env),
            None,
            "a named folder that does not exist is not Documents"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_paths_never_include_the_shared_map() {
        // The shared path itself is never legacy — even when
        // the shared map falls back to the temp folder, a file
        // there is the live map, not a backup.
        let shared = shared_word_memory_path();
        assert!(
            !legacy_word_memory_paths().contains(&shared),
            "the live map must never be listed as its own legacy backup"
        );
    }

    #[test]
    fn legacy_merge_keeps_every_word_and_never_doubles() {
        let dir = temp_dir("legacy-join");
        // The legacy map: the book as the command line knew it.
        let legacy_dir = dir.join("legacy");
        std::fs::create_dir_all(&legacy_dir).unwrap();
        let legacy_path = legacy_dir.join(WORD_MEMORY_FILENAME);
        let mut legacy = WordOcean::new();
        legacy.learn_text("how are you how are you zebra xylophone");
        save_word_memory(
            &legacy_path,
            &legacy,
            &["https://example.com/book.txt".to_string()],
        )
        .unwrap();
        // A corrections file beside it: "sun" was marked wrong.
        let legacy_corr = legacy_path.with_file_name(WORD_CORRECTIONS_FILENAME);
        record_correction(&legacy_corr, "sun").unwrap();
        // The shared map, as the server path knew it: fewer
        // words of the same sentences.
        let mut shared = WordOcean::new();
        shared.learn_text("how are you");
        let mut sources = vec!["conversation".to_string()];
        let shared_corr = dir.join("shared").join(WORD_CORRECTIONS_FILENAME);
        let (merged, added) = merge_legacy_word_memory_from(
            &[legacy_path.clone()],
            &shared_corr,
            &mut shared,
            &mut sources,
        );
        assert_eq!(merged, vec![legacy_path.clone()]);
        assert!(added, "the legacy words were not all in the shared map");
        assert_eq!(shared.total_of("how"), 2, "the larger count stands");
        assert_eq!(shared.total_of("are"), 2);
        assert_eq!(shared.total_of("you"), 2);
        assert_eq!(
            shared.total_of("zebra"),
            1,
            "a word only the legacy map heard joins it"
        );
        assert_eq!(shared.total_of("xylophone"), 1);
        assert_eq!(shared.words_heard(), 8, "the totals add to the words heard");
        assert_eq!(shared.distinct_words(), 5);
        assert!(
            sources.contains(&"https://example.com/book.txt".to_string()),
            "the legacy source joins the sources"
        );
        // The correction came along: "sun" stands marked wrong
        // in the shared corrections file.
        assert_eq!(
            load_corrections(&shared_corr).unwrap(),
            vec!["sun".to_string()]
        );
        // Merging the same legacy file again changes nothing.
        let (merged_again, added_again) = merge_legacy_word_memory_from(
            &[legacy_path.clone()],
            &shared_corr,
            &mut shared,
            &mut sources,
        );
        assert_eq!(merged_again, vec![legacy_path]);
        assert!(!added_again, "a second merge must add nothing");
        assert_eq!(shared.words_heard(), 8);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_merge_skips_a_file_it_cannot_read() {
        let dir = temp_dir("legacy-missing");
        let mut ocean = WordOcean::new();
        ocean.learn_text("how are you");
        let mut sources = Vec::new();
        let missing = dir.join("no-such-memory.txt");
        let shared_corr = dir.join(WORD_CORRECTIONS_FILENAME);
        let (merged, added) = merge_legacy_word_memory_from(
            &[missing],
            &shared_corr,
            &mut ocean,
            &mut sources,
        );
        assert!(merged.is_empty(), "nothing merged from a file that is not there");
        assert!(!added);
        assert_eq!(ocean.words_heard(), 3, "the ocean is untouched");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn correcting_one_word_does_not_resurrect_another() {
        // The exact sequence the `correct` command runs: the
        // shared map has already had "waaa" corrected out of
        // it, but the legacy file still holds "waaa" — merging
        // it back in must not resurrect the word, because the
        // corrections stand over the merged map before anything
        // is saved.
        let dir = temp_dir("correct-no-resurrect");
        let legacy_dir = dir.join("legacy");
        std::fs::create_dir_all(&legacy_dir).unwrap();
        let legacy_path = legacy_dir.join(WORD_MEMORY_FILENAME);
        let mut legacy = WordOcean::new();
        legacy.learn_text("waaa waab waac");
        save_word_memory(&legacy_path, &legacy, &[]).unwrap();
        // "waaa" was already marked wrong, in the shared file.
        let shared_corr = dir.join("shared").join(WORD_CORRECTIONS_FILENAME);
        record_correction(&shared_corr, "waaa").unwrap();
        // The shared map as it stands: "waaa" already out,
        // "waab" still in.
        let mut shared = WordOcean::new();
        shared.learn_text("waab waac");
        let mut sources = Vec::new();
        // The join merges the legacy file — "waaa" comes back in.
        let (merged, _) = merge_legacy_word_memory_from(
            &[legacy_path],
            &shared_corr,
            &mut shared,
            &mut sources,
        );
        assert_eq!(merged.len(), 1);
        assert!(shared.known("waaa"), "the merge brings the corrected word back in");
        // The corrections stand over the merged map, before saving.
        let corrections = load_corrections(&shared_corr).unwrap();
        apply_corrections(&mut shared, &corrections);
        assert!(!shared.known("waaa"), "the correction takes it back out");
        // Now correct "waab": it goes out too, and "waaa" stays out.
        assert!(shared.remove_word("waab"));
        let shared_path = dir.join("shared").join(WORD_MEMORY_FILENAME);
        save_word_memory(&shared_path, &shared, &[]).unwrap();
        let (reloaded, _) = load_word_memory(&shared_path).unwrap();
        assert!(!reloaded.known("waaa"), "correcting waab must not resurrect waaa");
        assert!(!reloaded.known("waab"));
        assert!(reloaded.known("waac"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
