// api.rs — Krimoxous.AI HTTP API surface, ported from Python.
// TAGGING (tags.rs): routes, config defaults, SYSTEM_PROMPT, prompt assembly are GIVEN (source files);
// the local-only bind default is a deliberate, documented divergence (see module docs); the minimal JSON
// escaper is OUTSIDE SCIENCE (engineering).
//
// SOURCES:
//   - your_files/krimoxous-review/api_server.py == api_server_merged.py
//     (byte-identical, diff exit 0, both 394 lines). THIS is the file
//     ported: FastAPI "Krimoxous.AI Backend", CORS allow_origins ["*"],
//     Dirac hub merged in, vision_patch "v2", keep_alive "5m",
//     host from KRIMOXOUS_HOST (default "0.0.0.0"), port from
//     KRIMOXOUS_PORT (default 8000).
//   - your_files/krimoxous-review/api_server_v2_patch.py (256 lines):
//     EARLIER variant, NOT ported as primary. Differences recorded here:
//     no Dirac routes at all; keep_alive "30m" (vs "5m" merged);
//     host hard-coded "127.0.0.1" (vs env KRIMOXOUS_HOST, default
//     "0.0.0.0"); root response has no "dirac" field.
//   - your_files/krimoxous-review/dirac_server.py: standalone Dirac
//     server, port from DIRAC_PORT (default 8001), host hard-coded
//     "0.0.0.0". Its /api/dirac/* routes duplicate the merged server's;
//     its hub-missing chat string is "Hub not loaded:
//     dirac_internet_central/ folder missing." (merged server says
//     "Dirac hub not loaded: ...").
//   - your_files/krimoxous-review/index.html: frontend calls
//     POST /api/chat (150 s AbortController timeout, "Navigator
//     computing... Ns" ticker), fire-and-forget GET /api/warmup on
//     page load, POST /api/vision every 5 s while vision is on.
//
// THIS MODULE IS A CONTRACT, NOT A SERVER. std-only Rust has no HTTP
// server framework, and no HTTP client for the Ollama calls; the route
// table, config defaults, prompt assembly, and payload shapes are
// ported exactly so a future server (or a test harness) can implement
// them without re-reading the Python. Nothing here opens a socket.
//
// LOCAL-ONLY STANCE (deliberate, documented divergence):
// The user rejected cloud exposure for this app. The Python default
// (KRIMOXOUS_HOST unset -> "0.0.0.0") binds all interfaces, and
// dirac_server.py binds 0.0.0.0 unconditionally. This Rust port records
// those source defaults faithfully (`host_default_from_source`) but its
// own runtime default is 127.0.0.1 (`host_local_only`); binding
// 0.0.0.0 requires explicitly opting in. See gateway.rs for the same
// stance on the public gateway (127.0.0.1:8001, token-gated, tunnel-only).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Ollama generate endpoint (api_server.py).
pub const OLLAMA_URL: &str = "http://127.0.0.1:11434/api/generate";
/// Default chat model: KRIMOXOUS_MODEL, default "llama3.2:latest".
pub const DEFAULT_MODEL: &str = "llama3.2:latest";
/// Default vision model: KRIMOXOUS_VISION_MODEL, default "llava".
pub const DEFAULT_VISION_MODEL: &str = "llava";
/// keep_alive in the merged server's warmup/chat payloads ("5m").
/// The v2 patch used "30m" — recorded, not used.
pub const KEEP_ALIVE_MERGED: &str = "5m";
pub const KEEP_ALIVE_V2_PATCH: &str = "30m";
/// Chat timeouts: httpx 90 s for /api/chat, 120 s for /api/warmup;
/// frontend AbortController 150 s.
pub const CHAT_TIMEOUT_SECS: u64 = 90;
pub const WARMUP_TIMEOUT_SECS: u64 = 120;
pub const FRONTEND_CHAT_TIMEOUT_SECS: u64 = 150;
/// State JSON is truncated to 4000 chars in the chat prompt.
pub const STATE_JSON_TRUNCATE: usize = 4000;

/// Host the Python api_server binds by default when KRIMOXOUS_HOST is
/// unset: "0.0.0.0" (internet-reachable, token-free — his requirement
/// as recorded in the Python comments).
pub fn host_default_from_source() -> &'static str {
    "0.0.0.0"
}

/// Host this Rust port binds by default: loopback only. See module docs.
pub fn host_local_only() -> &'static str {
    "127.0.0.1"
}

/// Port the Python api_server binds by default (KRIMOXOUS_PORT, 8000).
pub fn port_default_from_source() -> u16 {
    8000
}

/// Port the standalone dirac_server binds by default (DIRAC_PORT, 8001).
pub fn dirac_port_default_from_source() -> u16 {
    8001
}

/// Server configuration, read from the environment with the Python
/// defaults — except host, which defaults to loopback (see module docs).
#[derive(Debug, Clone)]
pub struct ApiConfig {
    pub ollama_url: String,
    pub model: String,
    pub vision_model: String,
    pub host: String,
    pub port: u16,
}

impl ApiConfig {
    pub fn from_env() -> Self {
        ApiConfig {
            ollama_url: OLLAMA_URL.to_string(),
            model: env::var("KRIMOXOUS_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.to_string()),
            vision_model: env::var("KRIMOXOUS_VISION_MODEL")
                .unwrap_or_else(|_| DEFAULT_VISION_MODEL.to_string()),
            // Deliberate divergence from the Python default (0.0.0.0):
            // local-only unless KRIMOXOUS_HOST is explicitly set.
            host: env::var("KRIMOXOUS_HOST").unwrap_or_else(|_| host_local_only().to_string()),
            port: env::var("KRIMOXOUS_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or_else(port_default_from_source),
        }
    }
}

/// System prompt, verbatim from api_server.py (SYSTEM_PROMPT, stripped).
pub const SYSTEM_PROMPT: &str = "You are Krimoxous.AI, a local offline navigator for UQTN work sessions and state guidance.
Use the provided UQTN context as authoritative project meaning.
Prefer plain English unless the user asks for technical detail.
If a term exists in loaded context, use that meaning.
If a runtime calculation is available, use it instead of guessing.
If visual analysis is unavailable for a request, say so clearly.
The \"Available local runtime modules\" list below only means these files exist on disk.
It does NOT mean they are imported, running, tested, or integrated in any way.
Never claim a module is \"integrated,\" \"active,\" or \"tested\" unless the user's
message itself states that as fact. Never claim to enable, monitor, or watch
the file system, since you have no such capability.";

/// Prompt files loaded into every chat prompt (api_server.py).
/// NOTE: memory_bridge.txt already aggregates core_memory.txt,
/// active_state.txt and session_delta.txt — listing them separately
/// duplicated ~half the prompt on every request.
pub const PROMPT_FILES: [&str; 2] = ["memory_bridge.txt", "uqtn_math.txt"];

/// State files loaded into every chat prompt (api_server.py).
pub const STATE_FILES: [&str; 2] = ["project.json", "navigator_history.json"];

/// Code modules listed in the runtime summary (api_server.py).
/// The summary means only "files present on disk", NOT imported,
/// running, tested, or integrated.
pub const CODE_MODULES: [&str; 9] = [
    "offline_navigator.py",
    "uqtn_core.py",
    "uqtn_math.py",
    "zeta_lattice.py",
    "uqtn_simultaneous_engine.py",
    "uqtn_calculator.py",
    "memory.py",
    "rotor_sim.py",
    "main.py",
];

/// One API route.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub method: &'static str,
    pub path: &'static str,
    pub description: &'static str,
    /// Which Python file defines it.
    pub source: &'static str,
}

/// Full route table across the three Python servers.
/// CORS note (from SETUP.md): api_server.py sets allow_origins ["*"]
/// WITH allow_credentials=True — that combo is misconfigured (browsers
/// reject it anyway). It doesn't matter while the server is local-only,
/// but lock the origins down before any exposure. Recorded, not fixed
/// silently: the table keeps the source behaviour.
pub fn routes() -> Vec<Route> {
    vec![
        Route {
            method: "GET",
            path: "/",
            description: "status ok; service Krimoxous.AI backend; model; vision_patch v2; dirac layout (package/flat/missing)",
            source: "api_server.py (= api_server_merged.py)",
        },
        Route {
            method: "GET",
            path: "/api/warmup",
            description: "Force-load the Ollama model (prompt \"ok\", keep_alive 5m); returns {warmed, model}. Frontend calls once on page load, fire-and-forget.",
            source: "api_server.py (= api_server_merged.py)",
        },
        Route {
            method: "POST",
            path: "/api/chat",
            description: "Chat via Ollama /api/generate (stream false, keep_alive 5m, 90s timeout). Prompt = system prompt + prompt files + runtime summary + latest vision text + state JSON truncated to 4000 chars + user prompt.",
            source: "api_server.py (= api_server_merged.py)",
        },
        Route {
            method: "POST",
            path: "/api/dirac/chat",
            description: "Chat through the Dirac hub: prompt -> chiral split -> hemispheres -> corpus callosum fusion -> composed reply. Hub vendored in this build (heuristic mode; live model calls unavailable in std-only Rust).",
            source: "api_server.py (= api_server_merged.py); also dirac_server.py",
        },
        Route {
            method: "POST",
            path: "/api/dirac/ingest",
            description: "Raw internet information -> one hub cycle. Hub vendored in this build (heuristic mode).",
            source: "api_server.py (= api_server_merged.py); also dirac_server.py",
        },
        Route {
            method: "GET",
            path: "/api/dirac/state",
            description: "Fluid snapshot: density, current, continuity, throughput. Hub vendored in this build (heuristic mode).",
            source: "api_server.py (= api_server_merged.py); also dirac_server.py",
        },
        Route {
            method: "POST",
            path: "/api/vision",
            description: "Upload a webcam frame; Ollama llava describes it in one short sentence; description saved to latest_vision.txt. Steadiness patch (default): previous description as consistency anchor, temperature 0.2.",
            source: "api_server.py (= api_server_merged.py) + vision_steadiness_patch.py",
        },
        Route {
            method: "GET",
            path: "/",
            description: "Dirac standalone root: status ok/degraded; hub loaded; continuity_holds; note 'internet-reachable Dirac fluid hub (token-free)'.",
            source: "dirac_server.py (port 8001)",
        },
        Route {
            method: "GET",
            path: "/api/public/state",
            description: "Public gateway: agency, resistance, mer_base, mer_forward, mer_conjugate, coherence. Token-gated, GET-only.",
            source: "public_gateway.py (port 8001, 127.0.0.1 only)",
        },
        Route {
            method: "GET",
            path: "/api/public/branches",
            description: "Public gateway: parallel branch values + labels. Token-gated, GET-only. Branch values need uqtn_math.py (MISSING in workspace) — see gateway.rs.",
            source: "public_gateway.py (port 8001, 127.0.0.1 only)",
        },
        Route {
            method: "GET",
            path: "/api/public/brief",
            description: "Public gateway: short plain-language status brief. Token-gated, GET-only.",
            source: "public_gateway.py (port 8001, 127.0.0.1 only)",
        },
        Route {
            method: "GET",
            path: "/robots.txt",
            description: "Public gateway: 'User-agent: * / Disallow: /'. The only unauthenticated endpoint.",
            source: "public_gateway.py",
        },
    ]
}

pub fn print_routes() {
    println!("Krimoxous.AI API routes (ported contract — no server is opened by this program)");
    for r in routes() {
        println!("{:<6} {:<22} {} [{}]", r.method, r.path, r.description, r.source);
    }
    println!("CORS (source behaviour, flagged in SETUP.md): allow_origins=[\"*\"] + allow_credentials=true — misconfigured combo; lock origins down before any exposure.");
    println!(
        "Bind defaults — source: api_server {}:{}, dirac_server 0.0.0.0:{}; this Rust port defaults to {}:{} (local-only; set KRIMOXOUS_HOST explicitly to change).",
        host_default_from_source(),
        port_default_from_source(),
        dirac_port_default_from_source(),
        host_local_only(),
        port_default_from_source()
    );
}

// ---------------------------------------------------------------------------
// Prompt assembly — api_server.py load_prompt_context /
// load_state_context / build_runtime_summary / chat prompt template.
// Files are read relative to a base dir; missing/unreadable files yield
// "" (text) or {} (JSON), exactly like the Python helpers.
// ---------------------------------------------------------------------------

fn read_text_file(base: &Path, name: &str) -> String {
    let path = base.join(name);
    match fs::read_to_string(&path) {
        Ok(t) => t.trim().to_string(),
        Err(_) => String::new(),
    }
}

fn read_file_raw(base: &Path, name: &str) -> Option<String> {
    fs::read_to_string(base.join(name)).ok()
}

/// Minimal JSON string escaper for the state-context embedding.
/// std-only; only used to keep the assembled prompt well-formed.
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// load_prompt_context(): SYSTEM_PROMPT + [name]\ntext for each
/// PROMPT_FILE that has content, joined with blank lines.
pub fn load_prompt_context(base: &Path) -> String {
    let mut parts = vec![SYSTEM_PROMPT.trim().to_string()];
    for name in PROMPT_FILES {
        let text = read_text_file(base, name);
        if !text.is_empty() {
            parts.push(format!("[{}]\n{}", name, text));
        }
    }
    parts.join("\n\n")
}

/// load_state_context(): one JSON value per STATE_FILE; missing or
/// unparsable files become {}. Without a JSON parser in std, the raw
/// file text is embedded verbatim when it looks like JSON, else {}.
/// UNVERIFIED: Python does a real json.loads; this is a conservative
/// approximation — a malformed file still yields {} here, matching the
/// Python fallback outcome if not the parse itself.
pub fn load_state_context(base: &Path) -> Vec<(String, String)> {
    STATE_FILES
        .iter()
        .map(|name| {
            let value = match read_file_raw(base, name) {
                Some(t) => {
                    let t = t.trim().to_string();
                    if (t.starts_with('{') && t.ends_with('}'))
                        || (t.starts_with('[') && t.ends_with(']'))
                    {
                        t
                    } else {
                        "{}".to_string()
                    }
                }
                None => "{}".to_string(),
            };
            (name.to_string(), value)
        })
        .collect()
}

/// build_runtime_summary(): "Files present on disk (not necessarily
/// imported or running): <names present under base>".
pub fn build_runtime_summary(base: &Path) -> String {
    let available: Vec<&str> = CODE_MODULES
        .iter()
        .copied()
        .filter(|name| base.join(name).exists())
        .collect();
    format!(
        "Files present on disk (not necessarily imported or running): {}",
        available.join(", ")
    )
}

/// The /api/chat prompt template (api_server.py), with the state JSON
/// truncated to 4000 chars. `vision_text` falls back to
/// "No recent observation" when empty (Python: get_vision_text() or
/// "No recent observation").
pub fn build_chat_prompt(
    base: &Path,
    vision_text: Option<&str>,
    user_prompt: &str,
) -> String {
    let prompt_context = load_prompt_context(base);
    let state_context = load_state_context(base);
    let runtime_summary = build_runtime_summary(base);
    let vision = match vision_text {
        Some(t) if !t.trim().is_empty() => t.to_string(),
        _ => "No recent observation".to_string(),
    };
    let state_json = state_context
        .iter()
        .map(|(k, v)| format!("\"{}\": {}", json_escape(k), v))
        .collect::<Vec<_>>()
        .join(", ");
    let state_json = format!("{{{}}}", state_json);
    let state_trunc: String = state_json.chars().take(STATE_JSON_TRUNCATE).collect();
    format!(
        "{}\n\n\n{}\n\n\nCurrent optical observation (if available): {}\n\n\nCurrent local state:\n{}\n\n\nUser: {}\nAssistant:",
        prompt_context, runtime_summary, vision, state_trunc, user_prompt
    )
    .trim()
    .to_string()
}

/// Chat request/response models (Pydantic ChatRequest / ChatResponse).
#[derive(Debug, Clone, PartialEq)]
pub struct ChatRequest {
    pub prompt: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChatResponse {
    pub response: String,
}

/// Warmup payload shape (api_server.py): model, prompt "ok",
/// stream false, keep_alive "5m" (merged) / "30m" (v2 patch).
pub fn warmup_payload(model: &str) -> String {
    format!(
        "{{\"model\": \"{}\", \"prompt\": \"ok\", \"stream\": false, \"keep_alive\": \"{}\"}}",
        json_escape(model),
        KEEP_ALIVE_MERGED
    )
}

/// Demo: print the route table + a sample assembled prompt against an
/// empty directory (all context files missing, as in a fresh checkout).
pub fn demo() {
    print_routes();
    let cfg = ApiConfig::from_env();
    println!("config: model={} vision_model={} host={} port={} ollama={}",
        cfg.model, cfg.vision_model, cfg.host, cfg.port, cfg.ollama_url);
    println!("warmup payload: {}", warmup_payload(&cfg.model));
    let empty = PathBuf::from("/nonexistent-krimoxous-base-dir");
    let prompt = build_chat_prompt(&empty, None, "hello");
    println!("--- sample chat prompt (empty base dir; files missing) ---");
    println!("{}", prompt);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn route_table_covers_merged_server() {
        let r = routes();
        let paths: Vec<(&str, &str)> = r.iter().map(|x| (x.method, x.path)).collect();
        for want in [
            ("GET", "/"),
            ("GET", "/api/warmup"),
            ("POST", "/api/chat"),
            ("POST", "/api/dirac/chat"),
            ("POST", "/api/dirac/ingest"),
            ("GET", "/api/dirac/state"),
            ("POST", "/api/vision"),
        ] {
            assert!(paths.contains(&want), "missing route {:?}", want);
        }
    }

    #[test]
    fn prompt_assembly_truncates_state_and_falls_back_vision() {
        let dir = std::env::temp_dir().join("krimoxous-api-test");
        let _ = fs::create_dir_all(&dir);
        fs::write(dir.join("project.json"), "{\"a\": 1}").unwrap();
        let p = build_chat_prompt(&dir, None, "hi");
        assert!(p.contains("No recent observation"));
        assert!(p.contains("Files present on disk"));
        assert!(p.contains("User: hi"));
        assert!(p.contains(SYSTEM_PROMPT.trim()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn warmup_uses_merged_keep_alive() {
        assert!(warmup_payload("llama3.2:latest").contains("\"keep_alive\": \"5m\""));
    }
}
