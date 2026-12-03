# pyright: reportMissingImports=false
from fastapi import FastAPI, UploadFile
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
import httpx
import os
import ollama
from pathlib import Path
import json
import sys
import asyncio
import shutil
import subprocess
import tempfile
BASE_DIR = Path(__file__).resolve().parent

# ----------------------------------------------------------------------
# Dirac Internet Central — merged hub (user: "just merge them")
# Tries, in order: (1) dirac_internet_central/ package beside this file,
# (2) the 15 modules as flat .py files beside this file (his layout),
# (3) graceful degradation when neither is present.
# NOTE: in the flat layout, hemisphere_py.bin must be renamed to
# hemisphere.py for the relative imports to resolve.
# ----------------------------------------------------------------------
def _load_dirac():
    # (1) Proper package layout.
    try:
        from dirac_internet_central import (
            DiracInternetCentral,
            fluid_state_snapshot,
        )
        try:
            from dirac_internet_central import dirac_router as _router
        except Exception:
            _router = None
        return DiracInternetCentral, fluid_state_snapshot, _router, "package"
    except ImportError:
        pass

    # (2) Flat layout: synthesize the package from loose modules so the
    # relative imports inside them (from .config import ...) resolve.
    try:
        import types
        pkg = types.ModuleType("dirac_internet_central")
        pkg.__path__ = [str(BASE_DIR)]
        sys.modules["dirac_internet_central"] = pkg
        from dirac_internet_central.central import DiracInternetCentral
        from dirac_internet_central.state import fluid_state_snapshot
        try:
            from dirac_internet_central.api import router as _router
        except Exception:
            _router = None
        # Verify the key modules actually resolved (hemisphere.py!).
        from dirac_internet_central import hemisphere as _hem_check
        if _hem_check is None:
            raise ImportError("dirac_internet_central.hemisphere did not resolve")
        return DiracInternetCentral, fluid_state_snapshot, _router, "flat"
    except Exception:
        sys.modules.pop("dirac_internet_central", None)
        return None, None, None, "missing"


DiracInternetCentral, fluid_state_snapshot, _dirac_router, _dirac_layout = _load_dirac()
_HAVE_DIRAC = DiracInternetCentral is not None


app = FastAPI(title="Krimoxous.AI Backend")


app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Dirac hub: one shared instance for the merged server.
dirac_hub = DiracInternetCentral() if _HAVE_DIRAC else None
if _dirac_router is not None and dirac_hub is not None:
    try:
        _dirac_router.hub = dirac_hub
        app.include_router(_dirac_router)
    except Exception:
        pass


OLLAMA_URL = "http://127.0.0.1:11434/api/generate"
MODEL_NAME = os.getenv("KRIMOXOUS_MODEL", "llama3.2:latest")
VISION_MODEL_NAME = os.getenv("KRIMOXOUS_VISION_MODEL", "llava")

latest_vision_description = {"text": None}
VISION_TEXT_FILE = Path(tempfile.gettempdir()) / "latest_vision.txt"  # OUT of the project folder: the old path made Live Server reload the page on every vision frame


def save_vision_text(text):
    latest_vision_description["text"] = text
    try:
        VISION_TEXT_FILE.write_text(text or "", encoding="utf-8")
    except Exception:
        pass


def get_vision_text():
    text = latest_vision_description.get("text")
    if text:
        return text
    try:
        if VISION_TEXT_FILE.exists():
            return VISION_TEXT_FILE.read_text(encoding="utf-8").strip() or None
    except Exception:
        pass
    return None

# NOTE: memory_bridge.txt already aggregates core_memory.txt,
# active_state.txt and session_delta.txt -- listing them separately
# duplicated ~half the prompt on every request. Keep it to the bridge.
PROMPT_FILES = [
    "memory_bridge.txt",
    "uqtn_math.txt",
]


STATE_FILES = [
    "project.json",
    "navigator_history.json",
]


CODE_MODULES = [
    "offline_navigator.py",
    "uqtn_core.py",
    "uqtn_math.py",
    "zeta_lattice.py",
    "uqtn_simultaneous_engine.py",
    "uqtn_calculator.py",
    "memory.py",
    "rotor_sim.py",
    "main.py",
]


SYSTEM_PROMPT = """
You are Krimoxous.AI, a local offline navigator for UQTN work sessions and state guidance.
Use the provided UQTN context as authoritative project meaning.
Prefer plain English unless the user asks for technical detail.
If a term exists in loaded context, use that meaning.
If a runtime calculation is available, use it instead of guessing.
If visual analysis is unavailable for a request, say so clearly.
The "Available local runtime modules" list below only means these files exist on disk.
It does NOT mean they are imported, running, tested, or integrated in any way.
Never claim a module is "integrated," "active," or "tested" unless the user's
message itself states that as fact. Never claim to enable, monitor, or watch
the file system, since you have no such capability.
"""


class ChatRequest(BaseModel):
    prompt: str


class ChatResponse(BaseModel):
    response: str


class DiracChatRequest(BaseModel):
    prompt: str
    image: str = ""


class DiracChatResponse(BaseModel):
    response: str
    fused: dict = {}
    continuity_holds: bool = True


def read_text_file(name):
    path = BASE_DIR / name
    if not path.exists():
        return ""
    try:
        return path.read_text(encoding="utf-8", errors="ignore").strip()
    except:
        return ""


def read_json_file(name):
    path = BASE_DIR / name
    if not path.exists():
        return {}
    try:
        return json.loads(path.read_text(encoding="utf-8", errors="ignore"))
    except:
        return {}


def load_prompt_context():
    parts = [SYSTEM_PROMPT.strip()]
    for name in PROMPT_FILES:
        text = read_text_file(name)
        if text:
            parts.append(f"[{name}]\n{text}")
    return "\n\n".join(parts)


def load_state_context():
    state = {}
    for name in STATE_FILES:
        state[name] = read_json_file(name)
    return state


def build_runtime_summary():
    available = []
    for name in CODE_MODULES:
        if (BASE_DIR / name).exists():
            available.append(name)
    return "Files present on disk (not necessarily imported or running): " + ", ".join(available)


@app.get("/")
def root():
    return {
        "status": "ok",
        "service": "Krimoxous.AI backend",
        "model": MODEL_NAME,
        "vision_patch": "v2",
        "dirac": (_dirac_layout if dirac_hub is not None else "missing"),
    }


@app.get("/api/warmup")
async def warmup():
    """Force-load the Ollama model now so the first real chat is fast.
    Called once by the frontend on page load (fire-and-forget)."""
    try:
        async with httpx.AsyncClient(timeout=120.0) as client:
            resp = await client.post(OLLAMA_URL, json={
                "model": MODEL_NAME,
                "prompt": "ok",
                "stream": False,
                "keep_alive": "30m",
            })
            warmed = resp.status_code == 200
    except Exception:
        warmed = False
    return {"warmed": warmed, "model": MODEL_NAME}


# ----------------------------------------------------------------------
# Rust kernel bridge — the new system answers chat.
#
# /api/chat no longer calls the model. It calls the kernel binary
# (uqtn-kernel.exe) as a subprocess: `ask <prompt> [--vision <text>]`.
# The kernel has no HTTP server (std-only Rust), so a subprocess is
# the bridge — the same pattern the kernel itself uses for live
# readings (live-claim carries numbers in as arguments).
# The prompt enters the fluid as a packet; the saved vision
# description — what the eyes saw, described by the vision model
# (the kernel's vision.rs MEASURES frames but cannot DESCRIBE a
# scene, and live webcam capture is NOT IMPLEMENTED in this build)
# — enters as a packet too. No silent fallback to the model: if
# the kernel is missing or errors, the reply says so plainly.
# ----------------------------------------------------------------------
KERNEL_TIMEOUT_SECS = 30


def _resolve_kernel_exe():
    """Find the kernel binary: UQTN_KERNEL_EXE first, then
    rust/target/release/uqtn-kernel.exe beside this file, then PATH."""
    env = os.getenv("UQTN_KERNEL_EXE")
    if env:
        return env
    local = BASE_DIR / "rust" / "target" / "release" / "uqtn-kernel.exe"
    if local.exists():
        return str(local)
    for name in ("uqtn-kernel.exe", "uqtn-kernel"):
        found = shutil.which(name)
        if found:
            return found
    return None


PLAIN_MARKER = "--- measurements ---"


def _plain_part(output):
    """The kernel's reply is plain words first, then the marker
    line, then the technical measurements. The front end gets
    only the plain part. Without the marker (an old kernel, or
    unexpected output), the whole output comes back as-is —
    never a blank reply, never an invented one. The last
    marker line wins: the plain part quotes his own words,
    and the quote could hold the marker text itself."""
    lines = output.splitlines()
    for i in range(len(lines) - 1, -1, -1):
        if lines[i].strip() == PLAIN_MARKER:
            plain = "\n".join(lines[:i]).strip()
            return plain if plain else output
    return output


def _windows_known_documents_dir():
    """Documents via the Windows shell itself (SHGetKnownFolderPath,
    FOLDERID_Documents) — the folder as Windows knows it, OneDrive
    redirection included. Returns None when it cannot be asked
    (not Windows, or the call fails); the caller falls through
    to the env-var chain. Never raises."""
    try:
        import ctypes
        from ctypes import wintypes

        # FOLDERID_Documents {FDD39AD0-238F-46AF-ADB4-6C85480369C6}
        class _Guid(ctypes.Structure):
            _fields_ = [
                ("Data1", wintypes.DWORD),
                ("Data2", wintypes.WORD),
                ("Data3", wintypes.WORD),
                ("Data4", wintypes.BYTE * 8),
            ]

        fid = _Guid(
            0xFDD39AD0,
            0x238F,
            0x46AF,
            (wintypes.BYTE * 8)(0xAD, 0xB4, 0x6C, 0x85, 0x48, 0x03, 0x69, 0xC6),
        )
        path = wintypes.LPWSTR()
        hr = ctypes.windll.shell32.SHGetKnownFolderPath(
            ctypes.byref(fid), 0, None, ctypes.byref(path)
        )
        if hr != 0 or not path:
            return None
        try:
            result = path.value
        finally:
            ctypes.windll.ole32.CoTaskMemFree(path)
        return Path(result) if result else None
    except Exception:
        return None


def _documents_dir():
    """The real Documents folder on this machine — resolved
    properly, never a guessed username or path. The shell
    folder first (OneDrive redirection included), then the
    OneDrive folder as the system states it, then the default
    OneDrive location, then plain Documents, then the home
    folder's Documents. No Documents anywhere: the temp
    folder, so the server never fails to start the kernel
    over a missing folder. The word memory lives here — one
    shared map, durable, outside the project folder."""
    if os.name == "nt":
        known = _windows_known_documents_dir()
        if known is not None and known.is_dir():
            return known
    onedrive = os.environ.get("OneDrive") or os.environ.get("OneDriveConsumer")
    if onedrive:
        p = Path(onedrive) / "Documents"
        if p.is_dir():
            return p
    profile = os.environ.get("USERPROFILE")
    if profile:
        p = Path(profile) / "OneDrive" / "Documents"
        if p.is_dir():
            return p
        p = Path(profile) / "Documents"
        if p.is_dir():
            return p
    p = Path.home() / "Documents"
    if p.is_dir():
        return p
    return Path(tempfile.gettempdir())

def run_kernel_ask(prompt, vision_text=None):
    """One question through the kernel. Returns (reply, None) on
    success, or (None, honest-error-message) — never a model reply."""
    exe = _resolve_kernel_exe()
    if not exe:
        return None, (
            "The kernel is missing: no uqtn-kernel.exe found. "
            "Set UQTN_KERNEL_EXE to its path, or build it with "
            "cargo build --release in the rust folder."
        )
    args = [exe, "ask", prompt]
    if vision_text:
        args += ["--vision", vision_text]
    # The kernel learns the question into its word memory as
    # it talks. That file must NOT land in the project folder:
    # Live Server reloads the page on any file change there
    # (the same reason the vision text lives in the temp
    # folder). So the one shared word memory lives in
    # Documents — durable, outside the project — the same file
    # the command line uses. The server passes the explicit
    # path so both sides agree.
    env = dict(os.environ)
    env["UQTN_WORD_MEMORY"] = str(_documents_dir() / "krimoxous_word_memory.txt")
    try:
        proc = subprocess.run(
           args, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=KERNEL_TIMEOUT_SECS, env=env
        )
    except subprocess.TimeoutExpired:
        return None, (
            "The kernel took too long to answer (over 30 seconds) "
            "— no reply, nothing invented."
        )
    except Exception as exc:
        return None, f"The kernel could not be run: {exc}"
    if proc.returncode != 0:
        detail = (proc.stderr or "").strip()
        if detail:
            return None, f"The kernel refused to answer: {detail}"
        return None, "The kernel refused to answer (no detail given)."
    out = (proc.stdout or "").strip()
    if not out:
        return None, "The kernel answered with nothing — no reply, nothing invented."
    return _plain_part(out), None


@app.post("/api/chat", response_model=ChatResponse)
async def chat(req: ChatRequest):
    """Chat through the new system: the prompt goes to the Rust
    kernel (`ask`), and the brain's plain-words report plus the
    voyage line comes back as the reply. The vision description
    the eyes last saved goes in as a packet too. No model call
    anywhere on this path — if the kernel is missing or errors,
    the reply says so plainly instead of falling back."""
    vision_text = get_vision_text()
    # run_kernel_ask is blocking; run it off the event loop so a
    # slow kernel cannot stall warmup/vision while it thinks.
    answer, error = await asyncio.to_thread(
        run_kernel_ask, req.prompt, vision_text
    )
    if error is not None:
        return ChatResponse(response=error)
    if answer is None:
        return ChatResponse(response="The kernel returned no reply — no reply, nothing invented.")
    return ChatResponse(response=answer)


@app.post("/api/dirac/chat", response_model=DiracChatResponse)
def dirac_chat(req: DiracChatRequest):
    """Chat through the Dirac hub: prompt -> chiral split -> hemispheres
    -> corpus callosum fusion -> composed reply. Merged from dirac_server."""
    if dirac_hub is None:
        return DiracChatResponse(
            response="Dirac hub not loaded: dirac_internet_central/ folder missing.",
            continuity_holds=False,
        )
    try:
        result = dirac_hub.cycle({"text": req.prompt, "image": req.image})
        fused = result["fused"]
        return DiracChatResponse(
            response=_compose_dirac_reply(fused),
            fused=fused,
            continuity_holds=result["continuity_holds"],
        )
    except Exception as exc:
        return DiracChatResponse(
            response=f"Dirac hub error: {exc}",
            continuity_holds=False,
        )


@app.post("/api/dirac/ingest")
def dirac_ingest(payload: dict):
    """Raw internet information -> one hub cycle."""
    if dirac_hub is None:
        return {"error": "Dirac hub not loaded"}
    try:
        return dirac_hub.cycle(payload)
    except Exception as exc:
        return {"error": str(exc)}


@app.get("/api/dirac/state")
def dirac_state():
    """Fluid snapshot: density, current, continuity, throughput."""
    if dirac_hub is None or fluid_state_snapshot is None:
        return {"error": "Dirac hub not loaded"}
    return fluid_state_snapshot(dirac_hub)


def _compose_dirac_reply(fused):
    """INTERPRETIVE: fuse the two hemisphere readings into prose."""
    analytic = (fused.get("analytic") or {})
    holistic = (fused.get("holistic") or {})
    parts = []
    analysis = analytic.get("analysis", {})
    if analysis:
        parts.append(
            "Left reading (analytic): "
            f"{analysis.get('words', 0)} words, "
            f"{len(analytic.get('terms', []))} salient terms."
        )
    impression = holistic.get("impression", {})
    if impression:
        parts.append(
            "Right reading (holistic): "
            f"{impression.get('count', 0)} elements present."
        )
    parts.append(fused.get("fused_note", ""))
    return " ".join(p for p in parts if p)

@app.post("/api/vision")
async def vision_endpoint(image: UploadFile):
    image_bytes = await image.read()
    try:
        response = ollama.chat(
            model=VISION_MODEL_NAME,
            messages=[{
                "role": "user",
                "content": (
                    "Describe this webcam scene in one short sentence. "
                    "Note posture, apparent focus or fatigue, lighting, and room "
                    "environment if visible. Do not invent details you cannot see."
                ),
                "images": [image_bytes]
            }]
        )
        description = response["message"]["content"]
        save_vision_text(description)
    except Exception as exc:
        return {"description": None, "error": str(exc)}

    return {"description": description}


if __name__ == "__main__":
    import uvicorn
    HOST = os.getenv("KRIMOXOUS_HOST", "0.0.0.0")
    PORT = int(os.getenv("KRIMOXOUS_PORT", "8000"))
    # 0.0.0.0 = internet-reachable (his requirement, token-free).
    # Set KRIMOXOUS_HOST=127.0.0.1 to go back to local-only.
    uvicorn.run(app, host=HOST, port=PORT)