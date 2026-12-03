// gateway.rs — public read-only gateway, ported from Python.
// TAGGING (tags.rs): token gate, rate limit, uniform 404s, snapshot numbers are GIVEN (source files);
// the empty branches map is UNVERIFIED-by-absence (uqtn_math.py missing — no numbers invented);
// constant-time comparison is OUTSIDE SCIENCE (engineering; see outside_science.rs).
//
// SOURCES:
//   - your_files/krimoxous-public/public_gateway.py (205 lines)
//   - your_files/krimoxous-public/SETUP.md (71 lines)
//
// BEHAVIOUR PORTED EXACTLY:
//   - Fail-closed: refuses to start without KRIMOXOUS_PUBLIC_TOKEN.
//   - Endpoints (GET only, Bearer token required except /robots.txt):
//     /api/public/state, /api/public/branches, /api/public/brief,
//     /robots.txt ("User-agent: *\nDisallow: /\n"). Everything else
//     -> uniform 404 {"detail": "not found"} (no hints about what
//     exists or why it failed). No POST, no chat, no vision, no file
//     reads, no raw memory dumps, no /docs, no /openapi.json, no
//     version banner. X-Robots-Tag: noindex, nofollow on responses.
//   - Rate limiting: 60 requests/minute per IP, in-memory sliding
//     window; over-limit -> 429 with the same uniform "not found" body.
//   - Binds 127.0.0.1:8001 ONLY in the Python; exposure is by an
//     OUTBOUND tunnel only (e.g. cloudflared), never router
//     port-forwarding, never point the tunnel at port 8000 (chat +
//     vision + memory files live there).
//   - Snapshot is the BASELINE Navigator state (0.2 defaults), numbers
//     only: agency, resistance, mer_base, mer_forward, mer_conjugate,
//     coherence, branches + branch labels, phi.
//
// LOCAL-ONLY STANCE: the user rejected cloud exposure for this app.
// This port keeps the gateway local-only by construction: it never
// opens a socket at all (see api.rs — this module is a contract +
// pure logic), and the documented deployment stays 127.0.0.1:8001
// behind an outbound tunnel only if the user ever chooses to expose
// it. Nothing here adds network exposure beyond what the sources do.
//
// UNVERIFIED / MISSING — branch values:
// public_gateway.py imports `calculate_branches` / `classify_branches`
// from uqtn_math.py, which is NOT in the workspace (nor are the five
// parallel branch definitions it computes). The snapshot below
// therefore returns NO branch numbers — `branches_available: false`
// and empty maps — rather than inventing values. The SETUP.md "five
// parallel branch values" claim cannot be reproduced from the
// workspace sources. The mer_base/forward/conjugate numbers and the
// coherence label ARE reproducible from uqtn_core.py and are ported.

use std::collections::HashMap;
use std::env;
use std::time::{Duration, Instant};

use crate::krimoxous::{self, NavigatorState};

/// Gateway bind address (public_gateway.py: 127.0.0.1 only).
pub const GATEWAY_HOST: &str = "127.0.0.1";
/// Gateway port (public_gateway.py: 8001).
pub const GATEWAY_PORT: u16 = 8001;
/// Rate limit: 60 requests/minute per IP (public_gateway.py).
pub const RATE_LIMIT: usize = 60;
pub const RATE_WINDOW_SECS: u64 = 60;
/// robots.txt body (public_gateway.py).
pub const ROBOTS_TXT: &str = "User-agent: *\nDisallow: /\n";

/// Error starting the gateway: fail-closed without a token.
#[derive(Debug, Clone, PartialEq)]
pub enum GatewayError {
    MissingToken,
}

impl std::fmt::Display for GatewayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GatewayError::MissingToken => write!(
                f,
                "KRIMOXOUS_PUBLIC_TOKEN is not set. Generate one with \
                 'python -c \"import secrets; print(secrets.token_urlsafe(32))\"' \
                 and set it before starting. Refusing to run without a token."
            ),
        }
    }
}

impl std::error::Error for GatewayError {}

/// Gateway configuration. `from_env` fails closed when the token is
/// missing or empty, exactly like the Python module-level check.
#[derive(Debug, Clone)]
pub struct GatewayConfig {
    pub host: String,
    pub port: u16,
    /// The secret token. Held in memory only; never printed or logged.
    token: String,
}

impl GatewayConfig {
    pub fn from_env() -> Result<Self, GatewayError> {
        match env::var("KRIMOXOUS_PUBLIC_TOKEN") {
            Ok(t) if !t.trim().is_empty() => Ok(GatewayConfig {
                host: GATEWAY_HOST.to_string(),
                port: GATEWAY_PORT,
                token: t,
            }),
            _ => Err(GatewayError::MissingToken),
        }
    }

    /// Constant-time token comparison (Python: hmac.compare_digest).
    /// std-only manual implementation: always compares every byte.
    pub fn token_matches(&self, presented: &str) -> bool {
        constant_time_eq(self.token.as_bytes(), presented.as_bytes())
    }

    /// Check an `Authorization` header value. Must start with
    /// "Bearer " and match the token (Python `_authed`).
    pub fn authed(&self, authorization_header: &str) -> bool {
        match authorization_header.strip_prefix("Bearer ") {
            Some(t) => self.token_matches(t.trim()),
            None => false,
        }
    }
}

/// Constant-time byte equality (hmac.compare_digest equivalent).
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

// ---------------------------------------------------------------------------
// Rate limiting — public_gateway.py `_rate_ok` (60/min per IP).
// ---------------------------------------------------------------------------

/// In-memory per-IP sliding-window limiter.
#[derive(Debug, Default)]
pub struct RateLimiter {
    hits: HashMap<String, Vec<Instant>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        RateLimiter {
            hits: HashMap::new(),
        }
    }

    /// Port of `_rate_ok`: drop hits older than the window; deny when
    /// already at the limit; otherwise record this hit and allow.
    pub fn rate_ok(&mut self, ip: &str) -> bool {
        let window = Duration::from_secs(RATE_WINDOW_SECS);
        let now = Instant::now();
        let hits = self.hits.entry(ip.to_string()).or_default();
        hits.retain(|t| now.duration_since(*t) < window);
        if hits.len() >= RATE_LIMIT {
            return false;
        }
        hits.push(now);
        true
    }
}

// ---------------------------------------------------------------------------
// Uniform denial + hardening headers (public_gateway.py `_deny`/`_scrub`).
// ---------------------------------------------------------------------------

/// Uniform 404 body: no hints about what exists or why it failed.
pub const DENY_BODY: &str = "{\"detail\": \"not found\"}";

#[derive(Debug, Clone, PartialEq)]
pub struct GatewayResponse {
    pub status: u16,
    pub body: String,
    pub content_type: &'static str,
    /// X-Robots-Tag added by the hardening middleware.
    pub x_robots_tag: &'static str,
}

pub fn deny() -> GatewayResponse {
    GatewayResponse {
        status: 404,
        body: DENY_BODY.to_string(),
        content_type: "application/json",
        x_robots_tag: "noindex, nofollow",
    }
}

pub fn rate_limited() -> GatewayResponse {
    // Python returns 429 with the SAME uniform "not found" body.
    GatewayResponse {
        status: 429,
        body: DENY_BODY.to_string(),
        content_type: "application/json",
        x_robots_tag: "noindex, nofollow",
    }
}

pub fn robots() -> GatewayResponse {
    GatewayResponse {
        status: 200,
        body: ROBOTS_TXT.to_string(),
        content_type: "text/plain",
        x_robots_tag: "noindex, nofollow",
    }
}

// ---------------------------------------------------------------------------
// Public snapshot — public_gateway.py `_snapshot` (baseline state).
// ---------------------------------------------------------------------------

/// Baseline Navigator snapshot (numbers only — no files, no names).
/// `branches_available` is false in this build: uqtn_math.py is
/// MISSING, so no branch values are computed or claimed.
#[derive(Debug, Clone, PartialEq)]
pub struct PublicSnapshot {
    pub source: &'static str,
    pub agency: f64,
    pub resistance: f64,
    pub mer_base: f64,
    pub mer_forward: f64,
    pub mer_conjugate: f64,
    pub coherence: &'static str,
    pub branches: HashMap<String, f64>,
    pub branch_labels: HashMap<String, String>,
    pub branches_available: bool,
    pub phi: f64,
}

pub fn public_snapshot() -> PublicSnapshot {
    // Baseline 0.2 state, same as the UI defaults.
    let state = NavigatorState::default();
    PublicSnapshot {
        source: "baseline",
        agency: round4(state.agency()),
        resistance: round4(state.resistance),
        mer_base: round4(state.mer_base()),
        mer_forward: round4(state.mer_forward()),
        mer_conjugate: round4(state.mer_conjugate()),
        coherence: krimoxous::coherence_state(state.mer()),
        // UNVERIFIED/MISSING: uqtn_math.calculate_branches is not in
        // the workspace. Empty maps, flagged — never invented numbers.
        branches: HashMap::new(),
        branch_labels: HashMap::new(),
        branches_available: false,
        phi: krimoxous::PHI,
    }
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

/// GET /api/public/state — agency, resistance, mer_base, mer_forward,
/// mer_conjugate, coherence.
pub fn public_state_body(snap: &PublicSnapshot) -> String {
    format!(
        "{{\"agency\": {}, \"resistance\": {}, \"mer_base\": {}, \"mer_forward\": {}, \"mer_conjugate\": {}, \"coherence\": \"{}\"}}",
        fmt4(snap.agency),
        fmt4(snap.resistance),
        fmt4(snap.mer_base),
        fmt4(snap.mer_forward),
        fmt4(snap.mer_conjugate),
        snap.coherence
    )
}

/// GET /api/public/branches — branches + labels. In this build the
/// maps are empty and the body says so honestly (see module docs).
pub fn public_branches_body(snap: &PublicSnapshot) -> String {
    if !snap.branches_available {
        "{\"branches\": {}, \"labels\": {}, \"branches_available\": false, \"note\": \"uqtn_math.py not in workspace; branch values unavailable\"}".to_string()
    } else {
        "{\"branches\": {}, \"labels\": {}}".to_string()
    }
}

/// GET /api/public/brief — short plain-language status paragraph
/// (template verbatim from public_gateway.py).
pub fn public_brief_body(snap: &PublicSnapshot) -> String {
    format!(
        "Krimoxous.AI public status\nAgency {}, Resistance {}, MER forward {} / conjugate {}. Coherence: {}. Read-only public gateway. No chat, no vision, no file access.",
        fmt4(snap.agency),
        fmt4(snap.resistance),
        fmt4(snap.mer_forward),
        fmt4(snap.mer_conjugate),
        snap.coherence
    )
}

fn fmt4(v: f64) -> String {
    // Python round(x, 4) prints shortest repr; Rust {:.4} prints
    // fixed 4 decimals — same value, different trailing zeros.
    format!("{:.4}", v)
}

/// Minimal request router for the gateway (pure logic, no sockets):
/// GET-only, Bearer token required except /robots.txt, everything
/// else -> uniform 404. Mirrors the `_hardening` middleware + routes.
pub fn handle_request(
    cfg: &GatewayConfig,
    limiter: &mut RateLimiter,
    method: &str,
    path: &str,
    authorization: &str,
    client_ip: &str,
) -> GatewayResponse {
    if path == "/robots.txt" {
        return robots();
    }
    if method != "GET" || !cfg.authed(authorization) {
        return deny();
    }
    if !limiter.rate_ok(client_ip) {
        return rate_limited();
    }
    let snap = public_snapshot();
    match path {
        "/api/public/state" => GatewayResponse {
            status: 200,
            body: public_state_body(&snap),
            content_type: "application/json",
            x_robots_tag: "noindex, nofollow",
        },
        "/api/public/branches" => GatewayResponse {
            status: 200,
            body: public_branches_body(&snap),
            content_type: "application/json",
            x_robots_tag: "noindex, nofollow",
        },
        "/api/public/brief" => GatewayResponse {
            status: 200,
            body: public_brief_body(&snap),
            content_type: "text/plain",
            x_robots_tag: "noindex, nofollow",
        },
        _ => deny(),
    }
}

/// Demo: fail-closed without a token, then a token-gated walkthrough
/// with a demo token (never a real one).
pub fn demo() {
    match GatewayConfig::from_env() {
        Ok(_) => println!("gateway: KRIMOXOUS_PUBLIC_TOKEN is set (not shown)."),
        Err(e) => println!("gateway: fail-closed — {}", e),
    }
    // Demo config with an obviously fake token for the walkthrough.
    let cfg = GatewayConfig {
        host: GATEWAY_HOST.to_string(),
        port: GATEWAY_PORT,
        token: "demo-token-do-not-use".to_string(),
    };
    let mut limiter = RateLimiter::new();
    let cases = [
        ("GET", "/robots.txt", "", "203.0.113.1"),
        ("GET", "/api/public/state", "", "203.0.113.1"),
        ("GET", "/api/public/state", "Bearer wrong", "203.0.113.1"),
        ("GET", "/api/public/state", "Bearer demo-token-do-not-use", "203.0.113.1"),
        ("GET", "/api/public/branches", "Bearer demo-token-do-not-use", "203.0.113.1"),
        ("GET", "/api/public/brief", "Bearer demo-token-do-not-use", "203.0.113.1"),
        ("POST", "/api/chat", "Bearer demo-token-do-not-use", "203.0.113.1"),
        ("GET", "/docs", "Bearer demo-token-do-not-use", "203.0.113.1"),
    ];
    for (m, p, auth, ip) in cases {
        let r = handle_request(&cfg, &mut limiter, m, p, auth, ip);
        println!("{} {} -> {} {}", m, p, r.status, r.body);
    }
    let snap = public_snapshot();
    println!(
        "snapshot: agency={} resistance={} mer_base={} forward={} conjugate={} coherence={} branches_available={}",
        snap.agency, snap.resistance, snap.mer_base, snap.mer_forward, snap.mer_conjugate, snap.coherence, snap.branches_available
    );
    println!("gateway binds {}:{} only; exposure is outbound-tunnel-only (cloudflared), never port-forwarding, never port 8000.", GATEWAY_HOST, GATEWAY_PORT);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo_cfg() -> GatewayConfig {
        GatewayConfig {
            host: GATEWAY_HOST.to_string(),
            port: GATEWAY_PORT,
            token: "tok123".to_string(),
        }
    }

    #[test]
    fn fail_closed_without_token() {
        std::env::remove_var("KRIMOXOUS_PUBLIC_TOKEN");
        assert!(matches!(
            GatewayConfig::from_env(),
            Err(GatewayError::MissingToken)
        ));
    }

    #[test]
    fn auth_requires_bearer_and_constant_time_match() {
        let cfg = demo_cfg();
        assert!(cfg.authed("Bearer tok123"));
        assert!(!cfg.authed("Bearer tok124"));
        assert!(!cfg.authed("tok123"));
        assert!(!cfg.authed(""));
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"abcd"));
    }

    #[test]
    fn robots_public_everything_else_denied() {
        let cfg = demo_cfg();
        let mut limiter = RateLimiter::new();
        let r = handle_request(&cfg, &mut limiter, "GET", "/robots.txt", "", "1.2.3.4");
        assert_eq!(r.status, 200);
        assert_eq!(r.body, ROBOTS_TXT);
        for (m, p) in [
            ("GET", "/api/public/state"),
            ("POST", "/api/public/state"),
            ("GET", "/api/chat"),
            ("GET", "/docs"),
            ("GET", "/openapi.json"),
        ] {
            let r = handle_request(&cfg, &mut limiter, m, p, "", "1.2.3.4");
            assert_eq!(r.status, 404, "{} {}", m, p);
            assert_eq!(r.body, DENY_BODY);
        }
        let r = handle_request(
            &cfg,
            &mut limiter,
            "GET",
            "/api/public/state",
            "Bearer tok123",
            "1.2.3.4",
        );
        assert_eq!(r.status, 200);
        assert!(r.body.contains("\"mer_forward\": 6.4721"));
    }

    #[test]
    fn rate_limit_60_per_minute() {
        let mut limiter = RateLimiter::new();
        for _ in 0..60 {
            assert!(limiter.rate_ok("9.9.9.9"));
        }
        assert!(!limiter.rate_ok("9.9.9.9"));
        assert!(limiter.rate_ok("8.8.8.8")); // per-IP
    }

    #[test]
    fn baseline_snapshot_numbers_match_python() {
        // agency 0.8, R 0.2, mer_base 4.0, forward 4*phi=6.4721,
        // conjugate 4/phi=2.4721 (rounded to 4 dp).
        let s = public_snapshot();
        assert_eq!(s.agency, 0.8);
        assert_eq!(s.resistance, 0.2);
        assert_eq!(s.mer_base, 4.0);
        assert_eq!(s.mer_forward, 6.4721);
        assert_eq!(s.mer_conjugate, 2.4721);
        assert!(!s.branches_available);
    }
}
