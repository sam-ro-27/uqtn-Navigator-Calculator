// vision.rs — live-feed frame sources + vision steadiness, ported from Python.
// TAGGING (tags.rs): prompts, store behaviour, cadence are GIVEN (source files); the PGM container and the
// mean brightness / frame-delta helpers are OUTSIDE SCIENCE (see outside_science.rs) / NEW-INTERPRETIVE;
// the webcam stub is an honest NOT IMPLEMENTED, not a claim.
//
// SOURCES:
//   - your_files/krimoxous-review/api_server.py (and the byte-identical
//     api_server_merged.py): `vision_endpoint` (POST /api/vision),
//     `save_vision_text` / `get_vision_text`, latest_vision.txt.
//     NOTE: api_server.py and api_server_merged.py are byte-identical
//     (diff exit 0); this ports that shared content. api_server_v2_patch.py
//     is an earlier variant WITHOUT the Dirac hub (no /api/dirac/* routes,
//     keep_alive "30m" instead of "5m", host hard-coded 127.0.0.1:8000);
//     its differences are recorded in api.rs, not duplicated here.
//   - your_files/krimoxous-review/vision_steadiness_patch.py (59 lines):
//     drop-in replacement for `vision_endpoint`. It reads the previous
//     description BEFORE overwriting it, passes it as a consistency anchor,
//     and lowers sampling temperature to 0.2. The patch was explicitly
//     "Your call, nothing applied anywhere" — so BOTH the base endpoint
//     and the patched endpoint are ported, and the patched one is the
//     default used by the demo. Nothing else changes.
//   - your_files/krimoxous-review/index.html: the frontend vision loop
//     (VISION_INTERVAL_MS = 5000, POSTs a frame to /api/vision every
//     5 s while enabled; vision toggle on/off). No frame bytes are ever
//     stored by the frontend; only the description text persists.
//
// WEBCAM CAPTURE: NOT IMPLEMENTED in this std-only build. See
// `WebcamCapture` below for the exact reason and what would unblock it.
// This program never fakes a live feed: frames come from a real
// `FrameSource` (PGM file, stdin PGM, or a directory of PGM files), and
// the synthetic source is labelled DEMO-ONLY and never presented as a
// camera.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Default vision model name (api_server.py: KRIMOXOUS_VISION_MODEL, default "llava").
pub const DEFAULT_VISION_MODEL: &str = "llava";
/// Frontend vision cadence (index.html): one frame every 5000 ms.
pub const VISION_INTERVAL_MS: u64 = 5000;
/// Steadiness-patch sampling temperature (vision_steadiness_patch.py).
pub const STEADINESS_TEMPERATURE: f64 = 0.2;

/// Base vision prompt, verbatim from api_server.py `vision_endpoint`.
pub const VISION_PROMPT_BASE: &str = "Describe this webcam scene in one short sentence. \
Note posture, apparent focus or fatigue, lighting, and room environment if visible. \
Do not invent details you cannot see.";

fn is_blank(s: &str) -> bool {
    s.trim().is_empty()
}

/// A single grayscale frame. Raw bytes only — no decoding is invented:
/// real sources supply PGM (P5) data (see `parse_pgm`).
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    /// One byte per pixel, row-major, 0 = black, 255 = white.
    pub gray: Vec<u8>,
}

impl Frame {
    pub fn new(width: u32, height: u32, gray: Vec<u8>) -> Option<Self> {
        if gray.len() as u64 != width as u64 * height as u64 {
            return None;
        }
        Some(Frame { width, height, gray })
    }

    /// Mean brightness 0.0-255.0.
    pub fn mean_brightness(&self) -> f64 {
        if self.gray.is_empty() {
            return 0.0;
        }
        self.gray.iter().map(|&b| b as f64).sum::<f64>() / self.gray.len() as f64
    }
}

/// Error type for frame sources.
#[derive(Debug, Clone, PartialEq)]
pub enum FrameError {
    /// Webcam capture is not implemented in this build (see WebcamCapture).
    WebcamNotImplemented(String),
    /// The source ended / has no more frames.
    EndOfFrames,
    /// The input bytes are not a readable frame.
    InvalidFrame(String),
    /// An I/O failure reading the source.
    Io(String),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::WebcamNotImplemented(m) => write!(f, "webcam not implemented: {}", m),
            FrameError::EndOfFrames => write!(f, "no more frames"),
            FrameError::InvalidFrame(m) => write!(f, "invalid frame: {}", m),
            FrameError::Io(m) => write!(f, "I/O error: {}", m),
        }
    }
}

impl std::error::Error for FrameError {}

/// Source of live-feed frames. Implementations: files/stdin/directory
/// (real), webcam (stub), synthetic (demo-only).
pub trait FrameSource {
    fn next_frame(&mut self) -> Result<Frame, FrameError>;
    fn name(&self) -> &str;
}

/// Parse a binary PGM (P5, maxval 255) into a Frame.
/// PGM is a real, standard grayscale format — no invented container.
/// Returns None on any malformed input.
pub fn parse_pgm(bytes: &[u8]) -> Option<Frame> {
    // Tokeniser: magic "P5", width, height, maxval, then raw bytes.
    let mut pos = 0usize;
    let next_token = |pos: &mut usize| -> Option<String> {
        loop {
            // Skip whitespace and '#' comments.
            while *pos < bytes.len() && (bytes[*pos] as char).is_ascii_whitespace() {
                *pos += 1;
            }
            if *pos < bytes.len() && bytes[*pos] == b'#' {
                while *pos < bytes.len() && bytes[*pos] != b'\n' {
                    *pos += 1;
                }
                continue;
            }
            break;
        }
        let start = *pos;
        while *pos < bytes.len() && !(bytes[*pos] as char).is_ascii_whitespace() {
            *pos += 1;
        }
        if start == *pos {
            return None;
        }
        std::str::from_utf8(&bytes[start..*pos]).ok().map(|s| s.to_string())
    };
    if next_token(&mut pos)? != "P5" {
        return None;
    }
    let width: u32 = next_token(&mut pos)?.parse().ok()?;
    let height: u32 = next_token(&mut pos)?.parse().ok()?;
    let maxval: u32 = next_token(&mut pos)?.parse().ok()?;
    if maxval != 255 || width == 0 || height == 0 {
        return None;
    }
    // Exactly one whitespace byte separates the header from the raster.
    if pos >= bytes.len() {
        return None;
    }
    pos += 1;
    let need = width as usize * height as usize;
    if bytes.len() - pos < need {
        return None;
    }
    Frame::new(width, height, bytes[pos..pos + need].to_vec())
}

/// One PGM frame from stdin (e.g. `cat frame.pgm | krimoxous vision-stdin`).
pub struct StdinFrameSource {
    done: bool,
}

impl StdinFrameSource {
    pub fn new() -> Self {
        StdinFrameSource { done: false }
    }
}

impl Default for StdinFrameSource {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameSource for StdinFrameSource {
    fn next_frame(&mut self) -> Result<Frame, FrameError> {
        if self.done {
            return Err(FrameError::EndOfFrames);
        }
        self.done = true;
        let mut buf = Vec::new();
        std::io::stdin()
            .read_to_end(&mut buf)
            .map_err(|e| FrameError::Io(e.to_string()))?;
        parse_pgm(&buf).ok_or_else(|| {
            FrameError::InvalidFrame("stdin did not contain a P5 PGM frame (maxval 255)".into())
        })
    }
    fn name(&self) -> &str {
        "stdin (PGM P5)"
    }
}

/// Frames from a directory of *.pgm files, in sorted filename order.
/// One file = one frame; unreadable files are skipped with a note on
/// stderr, mirroring the Python habit of tolerating a bad frame rather
/// than crashing the feed loop.
pub struct DirectoryFrameSource {
    files: Vec<PathBuf>,
    index: usize,
}

impl DirectoryFrameSource {
    pub fn new(dir: &Path) -> Result<Self, FrameError> {
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .map_err(|e| FrameError::Io(e.to_string()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map(|x| x == "pgm").unwrap_or(false))
            .collect();
        files.sort();
        Ok(DirectoryFrameSource { files, index: 0 })
    }
}

impl FrameSource for DirectoryFrameSource {
    fn next_frame(&mut self) -> Result<Frame, FrameError> {
        while self.index < self.files.len() {
            let path = self.files[self.index].clone();
            self.index += 1;
            match fs::read(&path) {
                Ok(bytes) => match parse_pgm(&bytes) {
                    Some(f) => return Ok(f),
                    None => {
                        eprintln!("vision: skipping unreadable frame {:?}", path);
                        continue;
                    }
                },
                Err(e) => {
                    eprintln!("vision: skipping {:?}: {}", path, e);
                    continue;
                }
            }
        }
        Err(FrameError::EndOfFrames)
    }
    fn name(&self) -> &str {
        "directory of PGM files"
    }
}

/// DEMO-ONLY synthetic frames. Deterministic grayscale gradients; used
/// by `vision-demo` so the steadiness math can be exercised with no
/// camera and no files. NEVER presented as a camera feed.
pub struct SyntheticFrameSource {
    index: usize,
    count: usize,
}

impl SyntheticFrameSource {
    pub fn new(count: usize) -> Self {
        SyntheticFrameSource { index: 0, count }
    }
}

impl FrameSource for SyntheticFrameSource {
    fn next_frame(&mut self) -> Result<Frame, FrameError> {
        if self.index >= self.count {
            return Err(FrameError::EndOfFrames);
        }
        // Frame n: a vertical gradient shifted by n*8 grey levels, so
        // consecutive frames differ by a known, small amount.
        let (w, h) = (16u32, 16u32);
        let shift = (self.index as u8).wrapping_mul(8);
        let mut gray = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                gray.push(((x * 16 + y) as u8).wrapping_add(shift));
            }
        }
        self.index += 1;
        Ok(Frame::new(w, h, gray).unwrap())
    }
    fn name(&self) -> &str {
        "synthetic DEMO-ONLY frames (not a camera)"
    }
}

/// Webcam capture backend — NOT IMPLEMENTED in this std-only build.
///
/// What was tried (Nov 8, 2026, this VM):
///   - crates.io IS reachable (index + static.crates.io both HTTP 200).
///   - `nokhwa 0.9` does NOT resolve: its mozjpeg 0.8.24 is yanked.
///   - `nokhwa 0.10.11` (default features) DOES build, but on Linux it
///     has no capture backend enabled, so camera query fails with
///     "No suitable Backends available ... enable one of the backends
///     such as `input-v4l`".
///   - `nokhwa 0.10` with feature `input-v4l` does NOT build here:
///     bindgen needs libclang, and this VM has no libclang / clang
///     installed (ldconfig finds nothing). The scratch build failed
///     with "Unable to find libclang".
///   - There is also no camera device in this VM: /dev/video* absent.
///
/// So a real webcam backend needs, on the target machine: the `nokhwa`
/// crate with the `input-v4l` feature AND a system libclang for bindgen
/// (or a prebuilt V4L binding), plus a real /dev/video* device. Until
/// then this returns a clear error instead of pretending to capture.
/// The Ollama vision call itself is also out of scope for std-only Rust
/// (it needs an HTTP client); see api.rs for the endpoint contract.
pub struct WebcamCapture;

impl FrameSource for WebcamCapture {
    fn next_frame(&mut self) -> Result<Frame, FrameError> {
        Err(FrameError::WebcamNotImplemented(
            "no webcam backend in this std-only build: nokhwa 0.10 needs the \
             `input-v4l` feature and system libclang (absent in this VM), and \
             no /dev/video* device exists here. Use a PGM file, stdin PGM, \
             or a directory of PGM files instead."
                .into(),
        ))
    }
    fn name(&self) -> &str {
        "webcam (NOT IMPLEMENTED)"
    }
}

// ---------------------------------------------------------------------------
// Vision text store — api_server.py save_vision_text / get_vision_text.
// In-memory latest text + latest_vision.txt beside the binary's working
// directory. Writes fail silently (Python: try/except pass); reads fall
// back to the file when memory is empty.
// ---------------------------------------------------------------------------

pub struct VisionStore {
    text: Option<String>,
    file: PathBuf,
}

impl VisionStore {
    pub fn new(file: PathBuf) -> Self {
        VisionStore { text: None, file }
    }

    /// latest_vision.txt in the current working directory (mirrors
    /// BASE_DIR / "latest_vision.txt" when run from the project folder).
    pub fn default_file() -> PathBuf {
        PathBuf::from("latest_vision.txt")
    }

    pub fn save(&mut self, text: &str) {
        self.text = Some(text.to_string());
        let _ = fs::write(&self.file, text); // silent on failure, like Python
    }

    pub fn get(&self) -> Option<String> {
        if let Some(t) = &self.text {
            if !t.is_empty() {
                return Some(t.clone());
            }
        }
        match fs::read_to_string(&self.file) {
            Ok(t) => {
                let t = t.trim().to_string();
                if t.is_empty() {
                    None
                } else {
                    Some(t)
                }
            }
            Err(_) => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Prompt building — base endpoint vs steadiness patch.
// ---------------------------------------------------------------------------

/// Base endpoint prompt (api_server.py): no previous description, no
/// temperature override. Returns (prompt, temperature: None).
pub fn base_vision_prompt() -> (String, Option<f64>) {
    (VISION_PROMPT_BASE.to_string(), None)
}

/// Steadiness-patch prompt (vision_steadiness_patch.py): reads the
/// previous description BEFORE overwriting it and passes it as a
/// consistency anchor; temperature 0.2. This is the default.
pub fn steadiness_vision_prompt(previous: Option<&str>) -> (String, f64) {
    let mut prompt = String::from(
        "Describe this webcam scene in one short sentence. \
         Note posture, apparent focus or fatigue, lighting, and room \
         environment if visible. Do not invent details you cannot see. \
         Be consistent: if clothing, posture, or the room look the same as \
         usual, say so the same way each time instead of rewording it.",
    );
    if let Some(prev) = previous {
        if !is_blank(prev) {
            prompt.push_str(&format!(
                "\n\nPrevious description of this same scene: {}\n\
                 If the scene is essentially unchanged, keep your description \
                 consistent with it rather than inventing new details.",
                prev
            ));
        }
    }
    (prompt, STEADINESS_TEMPERATURE)
}

// ---------------------------------------------------------------------------
// Frame steadiness analysis — NEW, INTERPRETIVE, NOT PORTED.
// The Python patch does steadiness ONLY via the prompt anchor + lower
// temperature; it computes no numeric frame metric. The functions below
// are a small, clearly-labelled helper so a feed can be measured at all
// in this program; they are not claimed to be Python behavior.
// ---------------------------------------------------------------------------

/// Mean absolute per-pixel difference between two same-size frames
/// (0.0 = identical, 255.0 = maximally different). None if sizes differ.
pub fn frame_delta(a: &Frame, b: &Frame) -> Option<f64> {
    if a.width != b.width || a.height != b.height || a.gray.len() != b.gray.len() {
        return None;
    }
    if a.gray.is_empty() {
        return Some(0.0);
    }
    let sum: f64 = a
        .gray
        .iter()
        .zip(b.gray.iter())
        .map(|(&x, &y)| (x as f64 - y as f64).abs())
        .sum();
    Some(sum / a.gray.len() as f64)
}

/// Run the steadiness analysis over a whole source and print a
/// per-frame table: brightness + delta vs the previous frame.
/// Returns (frames_seen, mean_delta).
pub fn analyse_source(source: &mut dyn FrameSource) -> (usize, f64) {
    println!("vision source: {}", source.name());
    println!("frame | brightness | delta vs previous");
    let mut prev: Option<Frame> = None;
    let mut count = 0usize;
    let mut deltas: Vec<f64> = Vec::new();
    loop {
        match source.next_frame() {
            Ok(frame) => {
                let delta = match &prev {
                    Some(p) => frame_delta(p, &frame).unwrap_or(f64::NAN),
                    None => f64::NAN,
                };
                if delta.is_finite() {
                    deltas.push(delta);
                }
                println!(
                    "{:>5} | {:>10.2} | {}",
                    count,
                    frame.mean_brightness(),
                    if delta.is_finite() {
                        format!("{:.2}", delta)
                    } else {
                        "-".to_string()
                    }
                );
                prev = Some(frame);
                count += 1;
            }
            Err(FrameError::EndOfFrames) => break,
            Err(e) => {
                println!("vision source stopped: {}", e);
                break;
            }
        }
    }
    let mean_delta = if deltas.is_empty() {
        0.0
    } else {
        deltas.iter().sum::<f64>() / deltas.len() as f64
    };
    println!("frames: {}, mean frame delta: {:.2}", count, mean_delta);
    (count, mean_delta)
}

/// Demo: synthetic frames through the analyser + both prompt variants.
pub fn demo() {
    let mut src = SyntheticFrameSource::new(4);
    analyse_source(&mut src);
    let mut store = VisionStore::new(VisionStore::default_file());
    println!(
        "latest vision text before save: {:?} (expect None unless latest_vision.txt exists)",
        store.get()
    );
    let (prompt, temp) = steadiness_vision_prompt(None);
    println!("steadiness prompt (no previous), temperature {}:\n{}", temp, prompt);
    store.save("A person sitting at a desk in a dim room.");
    let (prompt2, temp2) = steadiness_vision_prompt(store.get().as_deref());
    println!("steadiness prompt (with previous), temperature {}:\n{}", temp2, prompt2);
    let (base, base_temp) = base_vision_prompt();
    println!("base endpoint prompt, temperature {:?}:\n{}", base_temp, base);
    let mut cam = WebcamCapture;
    println!("webcam attempt: {:?}", cam.next_frame().unwrap_err());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pgm_roundtrip() {
        // Minimal 2x1 PGM: bytes 0x00, 0xFF.
        let bytes = b"P5\n2 1\n255\n\x00\xff";
        let f = parse_pgm(bytes).unwrap();
        assert_eq!((f.width, f.height), (2, 1));
        assert_eq!(f.gray, vec![0u8, 255]);
        assert!((f.mean_brightness() - 127.5).abs() < 1e-9);
    }

    #[test]
    fn pgm_rejects_bad_magic_and_maxval() {
        assert!(parse_pgm(b"P6\n1 1\n255\n\x00").is_none());
        assert!(parse_pgm(b"P5\n1 1\n65535\n\x00\x00").is_none());
        assert!(parse_pgm(b"P5\n2 2\n255\n\x00").is_none());
    }

    #[test]
    fn steadiness_prompt_anchors_previous_and_sets_temp() {
        let (p, t) = steadiness_vision_prompt(Some("brown shirt, desk"));
        assert_eq!(t, 0.2);
        assert!(p.contains("Previous description of this same scene: brown shirt, desk"));
        let (p2, _) = steadiness_vision_prompt(None);
        assert!(!p2.contains("Previous description"));
        let (_, base_t) = base_vision_prompt();
        assert_eq!(base_t, None);
    }

    #[test]
    fn frame_delta_known_values() {
        let a = Frame::new(2, 1, vec![0, 0]).unwrap();
        let b = Frame::new(2, 1, vec![10, 20]).unwrap();
        assert!((frame_delta(&a, &b).unwrap() - 15.0).abs() < 1e-9);
        assert!((frame_delta(&a, &a).unwrap()).abs() < 1e-9);
        let c = Frame::new(1, 1, vec![0]).unwrap();
        assert_eq!(frame_delta(&a, &c), None);
    }

    #[test]
    fn webcam_is_explicitly_not_implemented() {
        let mut cam = WebcamCapture;
        assert!(matches!(
            cam.next_frame(),
            Err(FrameError::WebcamNotImplemented(_))
        ));
    }

    #[test]
    fn vision_store_roundtrip_in_tmp() {
        let dir = std::env::temp_dir().join("krimoxous-vision-test.txt");
        let _ = fs::remove_file(&dir);
        let mut store = VisionStore::new(dir.clone());
        assert_eq!(store.get(), None);
        store.save("test description");
        assert_eq!(store.get().as_deref(), Some("test description"));
        let _ = fs::remove_file(&dir);
    }
}
