// dirac.rs — Dirac Internet Central hub, ported from Python.
//
// CORRECTION (Nov 8, 2026 — own it the same turn): the Part 1 report
// said the 15-module `dirac_internet_central/` package was "NOT in
// the workspace" and the hub degraded to missing. That was WRONG —
// the package was present all along at
// your_files/krimoxous-review/dirac_internet_central/ (15 modules +
// a draft temporal_ocean.py + README.md); Part 1 never listed the
// directory. This module now ports the real hub. The "missing" stub
// is deleted, not kept.
//
// SOURCES (all read, workspace-local):
//   - dirac_internet_central/__init__.py — GIVEN/INTERPRETIVE/UNRULED
//     statuses; vortex DORMANT.
//   - central.py — hub cycle: ingest -> fluid -> hemispheres ->
//     coupling -> ledger.
//   - dirac_packet.py — chiral split convention + spinor math
//     (density, chiral imbalance).
//   - ingest.py, ledger.py, fluid.py, coupling.py — intake, books,
//     flow field, corpus callosum.
//   - hemisphere.py, left_hemisphere.py, right_hemisphere.py —
//     analytic / holistic duties + confirm-mode live calls.
//   - config.py — defaults + env overrides.
//   - state.py — fluid_state_snapshot (exact keys ported).
//   - api.py — router: POST /api/dirac/ingest, GET /api/dirac/state.
//   - bridge.py — Krimoxous backend client (HTTP-dependent).
//   - vortex.py — UNRULED, DORMANT. Ported as a dormant type that
//     refuses to catch; never wired into the hub.
//   - temporal_ocean.py — DRAFT v0.1, not ruled, not wired into the
//     stack. NOT ported (needs live HTTP to Wayback / Wikipedia /
//     Wikimedia / USGS / Polymarket / Manifold; std-only Rust has no
//     HTTP client). Noted, not invented.
//   - dirac_server.py + api_server.py — the servers mounting the hub.
//
// TAGGING: the GIVEN parts are the fluid styling and the hemisphere
// duties (left = analytic, right = holistic). The spinor split,
// conserved current + ledger, corpus callosum coupling, and
// viscosity are INTERPRETIVE (per the package's own headers).
// Confirm-mode live model calls are real Python behaviour that this
// std-only build cannot perform — the heuristic fallback is what
// runs here, exactly as Python falls back when the model call fails.
//
// DIVERGENCES (recorded, not hidden):
//   - Packet ids: Python uuid4 hex[:12]; Rust uses a run-local
//     counter formatted as 12 hex chars (see outside_science.rs).
//     Unique within a run, not globally unique.
//   - Left analyze chars/words: Python counts over str(component),
//     the dict repr. Rust renders the same Python-style repr
//     ({'key': 'value'}) for ordinary text, so counts match for
//     normal inputs; exotic values (quotes, non-ASCII) may differ.
//   - Density uses character counts (Python len(str(v))), not bytes.
//   - Confirm mode: config default is live ("1"), but with no HTTP
//     client the live call can never succeed here, so heuristics
//     always apply. `live_calls_available()` is false; confirmed
//     counts stay 0. This matches Python's fallback outcome, not its
//     live path.

use std::collections::{HashMap, VecDeque};
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------------------
// Config — dirac_internet_central/config.py (defaults verbatim).
// ---------------------------------------------------------------------------

/// Tunable parameters for the hub. All GIVEN defaults, all overridable.
#[derive(Debug, Clone, PartialEq)]
pub struct DiracConfig {
    pub left_model: String,
    pub right_model: String,
    /// INTERPRETIVE fluid parameter.
    pub max_packets: usize,
    /// INTERPRETIVE: resistance to flow change.
    pub viscosity: f64,
    pub coupling_bandwidth: usize,
    /// Confirm mode default is live ("1") in Python. In this build
    /// the live call cannot run (no HTTP client) — see
    /// `live_calls_available()`.
    pub confirm_mode: bool,
    pub ollama_url: String,
    pub backend_url: String,
    /// Recorded but never wired: central.py never references it, and
    /// the vortex stays dormant until the user rules on it.
    pub vortex_enabled: bool,
}

impl Default for DiracConfig {
    fn default() -> Self {
        DiracConfig::from_env()
    }
}

impl DiracConfig {
    pub fn from_env() -> Self {
        DiracConfig {
            left_model: env::var("DIRAC_LEFT_MODEL")
                .unwrap_or_else(|_| "llama3.2:latest".to_string()),
            right_model: env::var("DIRAC_RIGHT_MODEL")
                .unwrap_or_else(|_| "llava".to_string()),
            max_packets: env::var("DIRAC_MAX_PACKETS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1000),
            viscosity: env::var("DIRAC_VISCOSITY")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.5),
            coupling_bandwidth: env::var("DIRAC_COUPLING_BANDWIDTH")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(10),
            confirm_mode: env::var("DIRAC_CONFIRM_MODE")
                .unwrap_or_else(|_| "1".to_string())
                == "1",
            ollama_url: env::var("DIRAC_OLLAMA_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:11434/api/generate".to_string()),
            backend_url: env::var("DIRAC_BACKEND_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8000".to_string()),
            vortex_enabled: env::var("DIRAC_VORTEX")
                .unwrap_or_else(|_| "0".to_string())
                == "1",
        }
    }

    /// Live model calls need an HTTP client. This std-only build has
    /// none, so the live path is never available — the heuristic
    /// fallback always applies, exactly as Python falls back when
    /// its model call returns "".
    pub fn live_calls_available(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// Packets — dirac_internet_central/dirac_packet.py
// ---------------------------------------------------------------------------

/// One chiral component: ordered (key, value) pairs, preserving the
/// Python dict's insertion order. Values are text; raw image bytes
/// are not carried in this build (Python carries them as bytes in
/// the component — see RightHemisphere notes).
pub type Component = Vec<(String, String)>;

/// Chiral-split key sets (GIVEN hemisphere duties).
pub const LEFT_KEYS: [&str; 6] = ["text", "data", "code", "sequence", "message", "prompt"];
pub const RIGHT_KEYS: [&str; 6] = ["image", "images", "frame", "pattern", "scene", "video"];

/// Split raw internet information into (left, right, meta).
/// Convention (GIVEN): text/data/code/sequence/message/prompt ->
/// left (analytic); image/images/frame/pattern/scene/video -> right
/// (holistic); everything else rides along in meta.
pub fn chiral_split(raw: &[(String, String)]) -> (Component, Component, Component) {
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut meta = Vec::new();
    for (key, value) in raw {
        let k = key.to_lowercase();
        if LEFT_KEYS.contains(&k.as_str()) {
            left.push((key.clone(), value.clone()));
        } else if RIGHT_KEYS.contains(&k.as_str()) {
            right.push((key.clone(), value.clone()));
        } else {
            meta.push((key.clone(), value.clone()));
        }
    }
    (left, right, meta)
}

/// Non-dict raw input -> left["text"] = raw (dirac_packet.py).
pub fn chiral_split_text(raw: &str) -> (Component, Component, Component) {
    (
        vec![("text".to_string(), raw.to_string())],
        Vec::new(),
        Vec::new(),
    )
}

/// Render a component the way Python's str(dict) does, for the
/// left hemisphere's chars/words counts: {'key': 'value', ...}.
/// Values are single-quote escaped as Python repr does for ordinary
/// text. (Divergence note in module docs.)
pub fn component_repr(component: &Component) -> String {
    let parts: Vec<String> = component
        .iter()
        .map(|(k, v)| {
            format!(
                "'{}': '{}'",
                k.replace('\\', "\\\\").replace('\'', "\\'"),
                v.replace('\\', "\\\\").replace('\'', "\\'")
            )
        })
        .collect();
    format!("{{{}}}", parts.join(", "))
}

/// Flatten a component to descriptive text (right hemisphere's
/// _describe_component): "key: value; key: value".
pub fn describe_component(component: &Component) -> String {
    component
        .iter()
        .map(|(k, v)| format!("{}: {}", k, v))
        .collect::<Vec<_>>()
        .join("; ")
}

fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// One unit of internet information (dirac_packet.py).
#[derive(Debug, Clone, PartialEq)]
pub struct DiracPacket {
    pub id: String,
    pub ts: f64,
    pub left: Component,
    pub right: Component,
    pub meta: Component,
}

impl DiracPacket {
    /// Scalar 'mass' of one component: its information content size
    /// (INTERPRETIVE). Sum of len(str(v)) over values — character
    /// counts, matching Python len().
    pub fn component_mass(component: &Component) -> usize {
        component.iter().map(|(_, v)| v.chars().count()).sum()
    }

    /// |psi|^2 analog: total information density of the packet.
    pub fn density(&self) -> usize {
        Self::component_mass(&self.left) + Self::component_mass(&self.right)
    }

    /// (L - R) / (L + R): +1 purely analytic, -1 purely holistic,
    /// 0 balanced (or empty).
    pub fn chiral_imbalance(&self) -> f64 {
        let l = Self::component_mass(&self.left) as f64;
        let r = Self::component_mass(&self.right) as f64;
        let total = l + r;
        if total == 0.0 {
            0.0
        } else {
            (l - r) / total
        }
    }
}

// ---------------------------------------------------------------------------
// Ingest + ledger — ingest.py, ledger.py
// ---------------------------------------------------------------------------

/// The ingestor: raw payloads -> packets (ingest.py).
#[derive(Debug, Default)]
pub struct Ingestor {
    pub ingested: usize,
    next_id: usize,
}

impl Ingestor {
    pub fn new() -> Self {
        Ingestor {
            ingested: 0,
            next_id: 0,
        }
    }

    fn next_packet_id(&mut self) -> String {
        // DIVERGENCE: Python uuid4 hex[:12]; Rust run-local counter
        // as 12 hex chars (outside_science.rs). Unique within a run.
        let id = format!("{:012x}", self.next_id);
        self.next_id += 1;
        id
    }

    pub fn ingest(&mut self, raw: &[(String, String)]) -> DiracPacket {
        let (left, right, meta) = chiral_split(raw);
        self.ingested += 1;
        DiracPacket {
            id: self.next_packet_id(),
            ts: now_secs(),
            left,
            right,
            meta,
        }
    }

    pub fn ingest_text(&mut self, raw: &str) -> DiracPacket {
        let (left, right, meta) = chiral_split_text(raw);
        self.ingested += 1;
        DiracPacket {
            id: self.next_packet_id(),
            ts: now_secs(),
            left,
            right,
            meta,
        }
    }
}

/// Double-entry books for the information current (ledger.py,
/// INTERPRETIVE). Balanced when total_in == total_out + resident.
#[derive(Debug, Default)]
pub struct ContinuityLedger {
    pub total_in: usize,
    pub total_out: usize,
    pub entries: usize,
}

impl ContinuityLedger {
    pub fn new() -> Self {
        ContinuityLedger::default()
    }

    pub fn record_in(&mut self, _packet: &DiracPacket) {
        self.total_in += 1;
        self.entries += 1;
    }

    pub fn record_out(&mut self, _packet: &DiracPacket) {
        self.total_out += 1;
        self.entries += 1;
    }

    pub fn balanced(&self, resident: usize) -> bool {
        self.total_in == self.total_out + resident
    }
}

// ---------------------------------------------------------------------------
// Fluid — fluid.py (GIVEN styling, INTERPRETIVE tracking)
// ---------------------------------------------------------------------------

/// The flow field: density and current over resident packets.
#[derive(Debug)]
pub struct DiracFluid {
    pub max_packets: usize,
    pub viscosity: f64,
    resident: HashMap<String, DiracPacket>,
    order: Vec<String>,
    pub ledger: ContinuityLedger,
}

impl DiracFluid {
    pub fn new(max_packets: usize, viscosity: f64) -> Self {
        DiracFluid {
            max_packets,
            viscosity,
            resident: HashMap::new(),
            order: Vec::new(),
            ledger: ContinuityLedger::new(),
        }
    }

    pub fn enter(&mut self, packet: DiracPacket) {
        if self.resident.len() >= self.max_packets {
            // Evict the oldest by timestamp (Python: min by ts).
            if let Some(oldest) = self
                .order
                .iter()
                .min_by(|a, b| {
                    let ta = self.resident.get(*a).map(|p| p.ts).unwrap_or(0.0);
                    let tb = self.resident.get(*b).map(|p| p.ts).unwrap_or(0.0);
                    ta.partial_cmp(&tb).unwrap_or(std::cmp::Ordering::Equal)
                })
                .cloned()
            {
                self.resident.remove(&oldest);
                self.order.retain(|id| *id != oldest);
            }
        }
        self.ledger.record_in(&packet);
        self.order.push(packet.id.clone());
        self.resident.insert(packet.id.clone(), packet);
    }

    pub fn leave(&mut self, packet_id: &str) -> Option<DiracPacket> {
        let packet = self.resident.remove(packet_id);
        if let Some(p) = packet {
            self.ledger.record_out(&p);
            self.order.retain(|id| id != packet_id);
            Some(p)
        } else {
            None
        }
    }

    /// Total information density currently in flow.
    pub fn density_field(&self) -> usize {
        self.resident.values().map(|p| p.density()).sum()
    }

    /// Net chiral imbalance: positive = analytic-heavy, negative =
    /// holistic-heavy. 0.0 when empty.
    pub fn chiral_field(&self) -> f64 {
        if self.resident.is_empty() {
            return 0.0;
        }
        let sum: f64 = self.resident.values().map(|p| p.chiral_imbalance()).sum();
        sum / self.resident.len() as f64
    }

    pub fn total_current(&self) -> (usize, usize, usize) {
        (
            self.ledger.total_in,
            self.ledger.total_out,
            self.resident.len(),
        )
    }

    pub fn continuity_holds(&self) -> bool {
        self.ledger.balanced(self.resident.len())
    }

    pub fn resident_count(&self) -> usize {
        self.resident.len()
    }
}

// ---------------------------------------------------------------------------
// Hemispheres — hemisphere.py, left_hemisphere.py, right_hemisphere.py
// ---------------------------------------------------------------------------

/// Analysis of the analytic component (left hemisphere).
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    pub confirmed: bool,
    pub chars: usize,
    pub words: usize,
    pub reading: Option<String>,
}

/// Left (analytic) output: {"analysis": ..., "terms": [...]}.
#[derive(Debug, Clone, PartialEq)]
pub struct LeftOutput {
    pub analysis: Analysis,
    pub terms: Vec<String>,
}

/// Whole-scene impression (right hemisphere).
#[derive(Debug, Clone, PartialEq)]
pub struct Impression {
    pub confirmed: bool,
    pub present: Vec<String>,
    pub count: usize,
    pub impression: Option<String>,
}

/// Right (holistic) output: {"impression": ..., "patterns": {...}}.
#[derive(Debug, Clone, PartialEq)]
pub struct RightOutput {
    pub impression: Impression,
    pub pattern_note: String,
    pub pattern_detail: String,
}

fn strip_term_chars(word: &str) -> String {
    // Python: w.strip(".,!?;:\"'()") — strip those chars at both ends.
    word.trim_matches(|c| ".,!?;:\"'()".contains(c))
        .to_lowercase()
}

/// Heuristic term extraction (left_hemisphere.py): words longer than
/// 4 chars, stripped + lowercased, deduped in order, first 20.
pub fn extract_terms(component: &Component) -> Vec<String> {
    let text = component_repr(component);
    let mut seen: Vec<String> = Vec::new();
    for w in text.split_whitespace() {
        let w = strip_term_chars(w);
        if w.chars().count() > 4 && !seen.contains(&w) {
            seen.push(w);
        }
        if seen.len() >= 20 {
            break;
        }
    }
    seen
}

/// One cognitive hemisphere (base counts + model name).
#[derive(Debug)]
pub struct Hemisphere {
    pub side: &'static str,
    pub duty: &'static str,
    pub model: String,
    pub confirm_mode: bool,
    pub processed: usize,
    pub confirmed: usize,
}

impl Hemisphere {
    pub fn new(side: &'static str, duty: &'static str, model: String, confirm_mode: bool) -> Self {
        Hemisphere {
            side,
            duty,
            model,
            confirm_mode,
            processed: 0,
            confirmed: 0,
        }
    }

    /// The live model call always fails in this std-only build (no
    /// HTTP client), so confirm-mode paths return "" exactly as
    /// Python does on any failure — the caller falls back to local
    /// heuristics. `confirmed` therefore stays 0 here.
    pub fn live_generate(&self, _prompt: &str) -> String {
        String::new()
    }
}

/// LEFT hemisphere: analytic (text, logic, sequence).
#[derive(Debug)]
pub struct LeftHemisphere {
    pub base: Hemisphere,
}

impl LeftHemisphere {
    pub fn new(model: String, confirm_mode: bool) -> Self {
        LeftHemisphere {
            base: Hemisphere::new("left", "analytic", model, confirm_mode),
        }
    }

    pub fn process(&mut self, component: &Component) -> LeftOutput {
        self.base.processed += 1;
        let text = component_repr(component);
        // Confirm mode: live model read — unavailable here, so the
        // heuristic fallback always applies (confirmed: false).
        let _ = self.base.live_generate(&text);
        let analysis = Analysis {
            confirmed: false,
            chars: text.chars().count(),
            words: text.split_whitespace().count(),
            reading: None,
        };
        LeftOutput {
            analysis,
            terms: extract_terms(component),
        }
    }
}

/// RIGHT hemisphere: holistic (vision, pattern, whole-scene).
#[derive(Debug)]
pub struct RightHemisphere {
    pub base: Hemisphere,
}

impl RightHemisphere {
    pub fn new(model: String, confirm_mode: bool) -> Self {
        RightHemisphere {
            base: Hemisphere::new("right", "holistic", model, confirm_mode),
        }
    }

    pub fn process(&mut self, component: &Component) -> RightOutput {
        self.base.processed += 1;
        // Heuristic fallback (fast scaffolding). Confirm-mode live
        // vision / impression calls are unavailable in this build.
        let _ = self.base.live_generate(&describe_component(component));
        let impression = if component.is_empty() {
            // Python: dict branch with no keys -> present [], count 0.
            // A non-dict component would give ["unstructured"], count 1;
            // components here are always dict-shaped, so empty -> 0.
            Impression {
                confirmed: false,
                present: Vec::new(),
                count: 0,
                impression: None,
            }
        } else {
            let present: Vec<String> = component.iter().map(|(k, _)| k.clone()).collect();
            let count = present.len();
            Impression {
                confirmed: false,
                present,
                count,
                impression: None,
            }
        };
        let desc = describe_component(component);
        let detail: String = desc.chars().take(200).collect();
        RightOutput {
            impression,
            pattern_note: "pattern pass complete".to_string(),
            pattern_detail: detail,
        }
    }
}

// ---------------------------------------------------------------------------
// Coupling — coupling.py (INTERPRETIVE: corpus callosum)
// ---------------------------------------------------------------------------

/// The fused whole-mind reading. Python shape:
/// {"analytic": left output, "holistic": right output,
///  "fused_note": "..."}.
#[derive(Debug, Clone, PartialEq)]
pub struct Fused {
    pub analytic: LeftOutput,
    pub holistic: RightOutput,
    pub fused_note: String,
}

/// Inter-hemisphere exchange, bandwidth-bounded (default 10).
#[derive(Debug)]
pub struct CorpusCallosum {
    pub bandwidth: usize,
    pub recent: VecDeque<Fused>,
    pub exchanges: usize,
}

impl CorpusCallosum {
    pub fn new(bandwidth: usize) -> Self {
        CorpusCallosum {
            bandwidth,
            recent: VecDeque::new(),
            exchanges: 0,
        }
    }

    pub fn exchange(&mut self, left: LeftOutput, right: RightOutput) -> Fused {
        let fused = Fused {
            analytic: left,
            holistic: right,
            fused_note: "analytic reading joined with holistic reading".to_string(),
        };
        self.recent.push_back(fused.clone());
        while self.recent.len() > self.bandwidth {
            self.recent.pop_front();
        }
        self.exchanges += 1;
        fused
    }
}

// ---------------------------------------------------------------------------
// Vortex — vortex.py (UNRULED, DORMANT). Never wired into the hub.
// ---------------------------------------------------------------------------

/// Attention vortex. DORMANT by default — flip only on user ruling.
/// Ported as a type that refuses to catch: `catch` returns false
/// and `turn` returns None while dormant, exactly like Python with
/// DORMANT = True.
#[derive(Debug)]
pub struct Vortex {
    pub topic: String,
    pub max_orbits: usize,
    pub dormant: bool,
    pub orbits: usize,
    pub caught: usize,
}

impl Vortex {
    pub fn new(topic: &str) -> Self {
        Vortex {
            topic: topic.to_string(),
            max_orbits: 3,
            dormant: true,
            orbits: 0,
            caught: 0,
        }
    }

    pub fn catch(&mut self, _packet_id: &str) -> bool {
        if self.dormant {
            return false;
        }
        self.caught += 1;
        true
    }

    pub fn turn(&mut self) -> Option<String> {
        if self.dormant || self.caught == 0 {
            return None;
        }
        self.orbits += 1;
        if self.orbits >= self.max_orbits {
            let released = format!(
                "topic {} released after {} orbits ({} packets)",
                self.topic, self.orbits, self.caught
            );
            self.caught = 0;
            self.orbits = 0;
            Some(released)
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Bridge — bridge.py (HTTP-dependent; honest stubs here)
// ---------------------------------------------------------------------------

/// Thin client over the Krimoxous backend (default 127.0.0.1:8000).
/// `alive` / `warmup` / `chat` need HTTP, which this std-only build
/// does not have — they report unavailability instead of raising,
/// matching the bridge's defensive style. `vision_observation` is a
/// stub in the Python itself ("wire to backend vision feed") and is
/// ported verbatim as such.
#[derive(Debug, Clone)]
pub struct KrimoxousBridge {
    pub backend_url: String,
    pub timeout_secs: f64,
}

impl KrimoxousBridge {
    pub fn new(backend_url: &str) -> Self {
        KrimoxousBridge {
            backend_url: backend_url.trim_end_matches('/').to_string(),
            timeout_secs: 90.0,
        }
    }

    pub fn alive(&self) -> bool {
        false // No HTTP client in this build; backend cannot be probed.
    }

    pub fn warmup(&self) -> (bool, String) {
        (
            false,
            "unavailable: no HTTP client in this std-only build".to_string(),
        )
    }

    pub fn vision_observation(&self) -> (String, String) {
        // Verbatim Python stub shape: {"image": "", "note": ...}.
        (
            String::new(),
            "wire to backend vision feed".to_string(),
        )
    }

    pub fn chat(&self, _text: &str) -> (String, String) {
        (
            String::new(),
            "unavailable: no HTTP client in this std-only build".to_string(),
        )
    }

    /// One chiral-split payload, ready for hub.cycle().
    pub fn hub_payload(text: &str, image: &str) -> Vec<(String, String)> {
        vec![
            ("text".to_string(), text.to_string()),
            ("image".to_string(), image.to_string()),
        ]
    }
}

// ---------------------------------------------------------------------------
// Hub — central.py
// ---------------------------------------------------------------------------

/// Dirac chat request (Pydantic model in both Python servers).
#[derive(Debug, Clone, PartialEq)]
pub struct DiracChatRequest {
    pub prompt: String,
    pub image: String,
}

impl DiracChatRequest {
    pub fn new(prompt: &str) -> Self {
        DiracChatRequest {
            prompt: prompt.to_string(),
            image: String::new(),
        }
    }

    /// The raw payload the hub cycle consumes.
    pub fn to_raw(&self) -> Vec<(String, String)> {
        vec![
            ("text".to_string(), self.prompt.clone()),
            ("image".to_string(), self.image.clone()),
        ]
    }
}

/// Dirac chat response (Pydantic model).
#[derive(Debug, Clone, PartialEq)]
pub struct DiracChatResponse {
    pub response: String,
    pub fused: Fused,
    pub continuity_holds: bool,
}

/// One hub cycle's result.
#[derive(Debug, Clone, PartialEq)]
pub struct CycleResult {
    pub packet_id: String,
    pub packet_density: usize,
    pub packet_chiral_imbalance: f64,
    pub fused: Fused,
    pub continuity_holds: bool,
}

/// Fluid snapshot — state.py `fluid_state_snapshot`, exact keys.
/// density rounded to 2dp, chiral field to 4dp, like Python.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidSnapshot {
    pub dirac_cycles: usize,
    pub fluid_density: f64,
    pub fluid_chiral_field: f64,
    pub fluid_viscosity: f64,
    pub current_in: usize,
    pub current_out: usize,
    pub current_resident: usize,
    pub continuity_holds: bool,
    pub left_processed: usize,
    pub right_processed: usize,
    pub coupling_exchanges: usize,
}

/// The central hub (central.py). Flow of one cycle:
/// ingestor -> fluid -> hemispheres -> coupling -> ledger.
#[derive(Debug)]
pub struct DiracHub {
    pub config: DiracConfig,
    pub ingestor: Ingestor,
    pub fluid: DiracFluid,
    pub left: LeftHemisphere,
    pub right: RightHemisphere,
    pub coupling: CorpusCallosum,
    pub cycles: usize,
}

impl DiracHub {
    pub fn new(config: DiracConfig) -> Self {
        let max_packets = config.max_packets;
        let viscosity = config.viscosity;
        let bandwidth = config.coupling_bandwidth;
        DiracHub {
            ingestor: Ingestor::new(),
            fluid: DiracFluid::new(max_packets, viscosity),
            left: LeftHemisphere::new(config.left_model.clone(), config.confirm_mode),
            right: RightHemisphere::new(config.right_model.clone(), config.confirm_mode),
            coupling: CorpusCallosum::new(bandwidth),
            cycles: 0,
            config,
        }
    }

    /// Run one full hub cycle on a raw payload.
    pub fn cycle(&mut self, raw: &[(String, String)]) -> CycleResult {
        let packet = self.ingestor.ingest(raw);
        let density = packet.density();
        let imbalance = packet.chiral_imbalance();
        let packet_id = packet.id.clone();
        self.fluid.enter(packet.clone());
        let left_result = self.left.process(&packet.left);
        let right_result = self.right.process(&packet.right);
        let fused = self.coupling.exchange(left_result, right_result);
        self.fluid.leave(&packet_id);
        self.cycles += 1;
        CycleResult {
            packet_id,
            packet_density: density,
            packet_chiral_imbalance: imbalance,
            fused,
            continuity_holds: self.fluid.continuity_holds(),
        }
    }

    /// Chat through the hub (dirac_server.py / api_server.py
    /// /api/dirac/chat): prompt -> chiral split -> hemispheres ->
    /// corpus callosum fusion -> composed reply.
    pub fn chat(&mut self, req: &DiracChatRequest) -> DiracChatResponse {
        let result = self.cycle(&req.to_raw());
        let response = compose_dirac_reply(&result.fused);
        DiracChatResponse {
            response,
            fused: result.fused,
            continuity_holds: result.continuity_holds,
        }
    }

    /// Raw internet information -> one hub cycle (/api/dirac/ingest).
    pub fn ingest(&mut self, raw: &[(String, String)]) -> CycleResult {
        self.cycle(raw)
    }

    /// Fluid snapshot: density, current, continuity, throughput
    /// (state.py).
    pub fn state_snapshot(&self) -> FluidSnapshot {
        let (cin, cout, resident) = self.fluid.total_current();
        FluidSnapshot {
            dirac_cycles: self.cycles,
            fluid_density: (self.fluid.density_field() as f64 * 100.0).round() / 100.0,
            fluid_chiral_field: (self.fluid.chiral_field() * 10_000.0).round() / 10_000.0,
            fluid_viscosity: self.fluid.viscosity,
            current_in: cin,
            current_out: cout,
            current_resident: resident,
            continuity_holds: self.fluid.continuity_holds(),
            left_processed: self.left.base.processed,
            right_processed: self.right.base.processed,
            coupling_exchanges: self.coupling.exchanges,
        }
    }
}

/// Reply composition (INTERPRETIVE — the Python docstring says so).
/// Ported verbatim from dirac_server.py `_compose_reply` /
/// api_server.py `_compose_dirac_reply`: left reading (analytic word
/// count + salient-term count), right reading (holistic element
/// count), then the fused note, joined with spaces, empty parts
/// dropped.
pub fn compose_dirac_reply(fused: &Fused) -> String {
    let mut parts: Vec<String> = Vec::new();
    let analysis = &fused.analytic.analysis;
    if analysis.words > 0 || !fused.analytic.terms.is_empty() {
        parts.push(format!(
            "Left reading (analytic): {} words, {} salient terms.",
            analysis.words,
            fused.analytic.terms.len()
        ));
    }
    if fused.holistic.impression.count > 0 {
        parts.push(format!(
            "Right reading (holistic): {} elements present.",
            fused.holistic.impression.count
        ));
    }
    if !fused.fused_note.is_empty() {
        parts.push(fused.fused_note.clone());
    }
    parts.join(" ")
}

/// Demo: a real hub cycle on the package README's example payload,
/// plus a snapshot, a vortex refusal, and the bridge stub.
pub fn demo() {
    let hub = DiracHub::new(DiracConfig::from_env());
    println!("dirac hub: vendored from dirac_internet_central/ (v0.1.0), heuristic mode (live model calls unavailable in this std-only build)");
    let mut hub = hub;
    let raw = vec![
        ("text".to_string(), "Markets are calm, volatility low.".to_string()),
        ("image".to_string(), "candlestick chart, tight range".to_string()),
    ];
    let result = hub.cycle(&raw);
    println!("cycle: packet {} density {} chiral_imbalance {:.4}", result.packet_id, result.packet_density, result.packet_chiral_imbalance);
    println!("fused note: {}", result.fused.fused_note);
    println!("composed reply: {}", compose_dirac_reply(&result.fused));
    println!("continuity_holds: {}", result.continuity_holds);
    let snap = hub.state_snapshot();
    println!(
        "snapshot: cycles={} density={:.2} chiral={:.4} viscosity={} in={} out={} resident={} continuity={} left={} right={} exchanges={}",
        snap.dirac_cycles, snap.fluid_density, snap.fluid_chiral_field, snap.fluid_viscosity,
        snap.current_in, snap.current_out, snap.current_resident, snap.continuity_holds,
        snap.left_processed, snap.right_processed, snap.coupling_exchanges
    );
    let chat = hub.chat(&DiracChatRequest::new("hello"));
    println!("dirac chat -> {} (continuity {})", chat.response, chat.continuity_holds);
    let mut vortex = Vortex::new("hard problem");
    println!("vortex catch (dormant, UNRULED): {}", vortex.catch("000000000001"));
    println!("vortex turn (dormant): {:?}", vortex.turn());
    let bridge = KrimoxousBridge::new("http://127.0.0.1:8000");
    println!("bridge alive (no HTTP client): {}", bridge.alive());
    println!("bridge vision_observation (Python stub, verbatim): {:?}", bridge.vision_observation());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_hub() -> DiracHub {
        DiracHub::new(DiracConfig {
            confirm_mode: false,
            ..DiracConfig::from_env()
        })
    }

    #[test]
    fn chiral_split_routes_keys_by_given_convention() {
        let raw = vec![
            ("text".to_string(), "hello".to_string()),
            ("image".to_string(), "scene".to_string()),
            ("weird".to_string(), "x".to_string()),
        ];
        let (l, r, m) = chiral_split(&raw);
        assert_eq!(l.len(), 1);
        assert_eq!(r.len(), 1);
        assert_eq!(m.len(), 1);
        let (l2, r2, _) = chiral_split_text("plain");
        assert_eq!(l2, vec![("text".to_string(), "plain".to_string())]);
        assert!(r2.is_empty());
    }

    #[test]
    fn packet_density_and_chiral_imbalance() {
        let (l, r, _) = chiral_split(&vec![
            ("text".to_string(), "abcd".to_string()),
            ("image".to_string(), "ab".to_string()),
        ]);
        let p = DiracPacket {
            id: "000000000001".to_string(),
            ts: 0.0,
            left: l,
            right: r,
            meta: Vec::new(),
        };
        assert_eq!(p.density(), 6);
        assert!((p.chiral_imbalance() - (4.0 - 2.0) / 6.0).abs() < 1e-12);
    }

    #[test]
    fn left_terms_heuristic_matches_python_rules() {
        let comp = vec![("text".to_string(), "Markets are calm, volatility low.".to_string())];
        let terms = extract_terms(&comp);
        // Python counts over str(component), the dict repr
        // "{'text': 'Markets are calm, volatility low.'}", and strips
        // only .,!?;:"'() at the ends — so the naive heuristic keeps
        // the repr artefacts too: "{'text" and "low.'}". Faithful, ugly
        // and all: the Python heuristic does exactly the same.
        // ("calm," -> "calm", 4 chars, excluded; "are" excluded.)
        assert_eq!(
            terms,
            vec![
                "{'text".to_string(),
                "markets".to_string(),
                "volatility".to_string(),
                "low.'}".to_string()
            ]
        );
    }

    #[test]
    fn hub_cycle_balances_and_fuses() {
        let mut hub = test_hub();
        let raw = vec![
            ("text".to_string(), "Markets are calm, volatility low.".to_string()),
            ("image".to_string(), "candlestick chart, tight range".to_string()),
        ];
        let result = hub.cycle(&raw);
        assert!(result.continuity_holds);
        assert_eq!(result.fused.fused_note, "analytic reading joined with holistic reading");
        assert_eq!(hub.cycles, 1);
        let snap = hub.state_snapshot();
        assert_eq!(snap.dirac_cycles, 1);
        assert_eq!(snap.current_in, 1);
        assert_eq!(snap.current_out, 1);
        assert_eq!(snap.current_resident, 0);
        assert!(snap.continuity_holds);
        assert_eq!(snap.left_processed, 1);
        assert_eq!(snap.right_processed, 1);
        assert_eq!(snap.coupling_exchanges, 1);
        // Packet left the fluid, so resident density/chiral are 0.
        assert_eq!(snap.fluid_density, 0.0);
        assert_eq!(snap.fluid_chiral_field, 0.0);
    }

    #[test]
    fn compose_reply_matches_python_format() {
        let mut hub = test_hub();
        let resp = hub.chat(&DiracChatRequest::new("hello world, this is a test"));
        assert!(resp.continuity_holds);
        assert!(resp.response.starts_with("Left reading (analytic):"));
        assert!(resp.response.contains("analytic reading joined with holistic reading"));
    }

    #[test]
    fn vortex_stays_dormant() {
        let mut v = Vortex::new("topic");
        assert!(v.dormant);
        assert!(!v.catch("000000000001"));
        assert_eq!(v.turn(), None);
    }

    #[test]
    fn ledger_balances() {
        let mut ledger = ContinuityLedger::new();
        let p = DiracPacket {
            id: "x".to_string(),
            ts: 0.0,
            left: Vec::new(),
            right: Vec::new(),
            meta: Vec::new(),
        };
        assert!(ledger.balanced(0));
        ledger.record_in(&p);
        assert!(!ledger.balanced(0));
        assert!(ledger.balanced(1));
        ledger.record_out(&p);
        assert!(ledger.balanced(0));
    }

    #[test]
    fn config_defaults_match_python() {
        let c = DiracConfig::from_env();
        assert_eq!(c.left_model, "llama3.2:latest");
        assert_eq!(c.right_model, "llava");
        assert_eq!(c.max_packets, 1000);
        assert!((c.viscosity - 0.5).abs() < 1e-12);
        assert_eq!(c.coupling_bandwidth, 10);
        assert!(!c.vortex_enabled);
        assert!(!c.live_calls_available());
    }
}
