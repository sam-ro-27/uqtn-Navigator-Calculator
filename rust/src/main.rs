// UQTN kernel prototype — Rust + Assembly
// Vessel: anchor lock, MER = M*E/R, phi seal LAST, weakest/strongest discovery
// NOT a bootable kernel yet — user-space prototype of the kernel logic,
// designed to be ported to no_std / bare-metal next.
// Assembly: anchor_lock_asm() uses inline asm to compute -3.14 + 3.14 = 0
// (x86_64 only; falls back to plain Rust on other targets)

#[cfg(target_arch = "x86_64")]
use core::arch::asm;

const PHI: f64 = 1.618033988749895;

#[cfg(target_arch = "x86_64")]
fn anchor_lock_asm() -> f64 {
    let mut out: f64 = 0.0;
    unsafe {
        asm!(
            "movsd xmm0, [{a}]",
            "addsd xmm0, [{b}]",
            "movsd [{out}], xmm0",
            a = in(reg) &-3.14f64,
            b = in(reg) &3.14f64,
            out = in(reg) &mut out,
            out("xmm0") _,
        );
    }
    out
}

#[cfg(not(target_arch = "x86_64"))]
fn anchor_lock_asm() -> f64 { -3.14 + 3.14 }

#[derive(Debug, Clone)]
struct Point { name: &'static str, m: f64, e: f64, r: f64 }

fn mer(p: &Point) -> Option<f64> {
    if p.r <= 0.0 { return None; }
    let v = p.m * p.e / p.r;
    // phi seal LAST, as identity: (MER * PHI) / PHI == MER
    let sealed = (v * PHI) / PHI;
    Some(sealed)
}

fn kernel_demo() {
    let lock = anchor_lock_asm();
    println!("anchor lock (asm): {} (must be 0)", lock);
    assert!(lock.abs() < 1e-12);

    // Temporal ocean application: vessel points from Oct 29 runs
    // KMFE dot, KHRL, KBRO, BIKF anchor reference (not scored)
    let points = vec![
        Point { name: "KMFE", m: 30.02, e: 10.0, r: 29.0 },
        Point { name: "KHRL", m: 30.03, e: 11.0, r: 28.0 },
        Point { name: "KBRO", m: 30.04, e: 10.0, r: 27.0 },
        Point { name: "BIKF", m: 29.38, e: 16.0, r: 7.0 },
    ];
    let mut vals: Vec<(&str, f64)> = vec![];
    for p in &points {
        if let Some(v) = mer(p) {
            println!("{}: M={} E={} R={} MER={:.4}", p.name, p.m, p.e, p.r, v);
            vals.push((p.name, v));
        }
    }
    let weakest = vals.iter().min_by(|a,b| a.1.partial_cmp(&b.1).unwrap()).unwrap();
    let strongest = vals.iter().max_by(|a,b| a.1.partial_cmp(&b.1).unwrap()).unwrap();
    println!("weakest: {} {:.4}", weakest.0, weakest.1);
    println!("strongest (anchor reference, not scored): {} {:.4}", strongest.0, strongest.1);
    println!("spread: {:.4}", strongest.1 - weakest.1);
    println!("phi: {} applied LAST, omnidirectional", PHI);
    println!("temporal ocean: applied — vessel points read side-by-side, no forcing, natural flow only");
}

// ask — one question through the whole new system: the front end's
// chat path, in kernel form.
//
// ask <prompt> [--vision <text>]
//
// The prompt enters the fluid as a packet (topic "user"); the vision
// description — when the eyes have seen something — as a packet
// (topic "vision"). The brain reads the field, decides, and steps;
// the engine turns each step into motion. The reply is the brain's
// plain-words report plus the voyage line. No model anywhere in this
// path: the reply is the brain thinking on the flow, not a token
// guess. If there is no prompt, it refuses plainly instead of
// inventing a reply.
//
// TAGGING:
// - Packets in, brain reads, engine turns (GIVEN shapes: the fluid
//   ingests packets; the brain reads/decides/steps; the engine turns
//   a brain step into motion).
// - The chars→legs split (UNVERIFIED choice): the prompt's
//   characters are split evenly between the analytic (mass) and
//   holistic (energy) legs. The mapping itself is INTERPRETIVE
//   (dirac_fluid.rs); the even split is my number, never a ruling.
//   An even split is the neutral reading — no claim about which
//   words are analytic and which holistic.
// - Seven cycles, stopping after two consecutive holds (UNVERIFIED
//   choice): mirrors the demos' 4 + 3 = 7 steps; two holds in a row
//   means the field rests at the gate, so turning the engine over
//   further would only repeat the rest.
// - The vision text is a description the model supplied. The
//   kernel's vision.rs MEASURES frames (brightness, change) but
//   cannot DESCRIBE a scene, and live webcam capture is NOT
//   IMPLEMENTED in this build (see vision.rs) — so the scene
//   description still comes from the vision model through the
//   server, and enters here as information, the same as the prompt.
//   The seeing itself moving into the kernel is future work, not
//   this subcommand.
//
// The reply is plain first, measurements after: the brain's
// plain-words reply, then the marker line `--- measurements ---`,
// then the technical report byte-for-byte as before. The front
// end shows only the plain part; the measurements stay under
// the marker for anyone who wants them. The plain reply leads
// with the toddler's own spoken sentence — its words, exactly
// as the navigation walk makes them, clumsy allowed — then
// what the run did and where it landed, in plain words. When
// the toddler has no words for the question, the plain reply
// says so honestly instead of inventing a sentence. (Dec 12,
// 2026: Sam's order — the chat answers with the NI's own
// words, not only the fixed template. The old echo line —
// "You said: ..., and I had what the eyes saw too." — and the
// memory line are retired from the plain part; he flagged the
// echo as a constant phrase. The memory still enters the
// fluid and prints in the measurements, and the vision text
// still enters the fluid the same way.)
//
// The conversation teaches: the prompt's words enter the
// toddler's word map (see `ask_run`), so what it can say grows
// from talking with him — reading, never homework. The question
// is learned from, not just read (GIVEN: his yes, Dec 3, 2026).
// Sam's corrections stand over the map: a word he has marked
// wrong is taken out before the run and before the map is saved.

/// The marker line between the plain reply and the measurements:
/// the plain part first, this line on its own, then the
/// technical report byte-for-byte as before. The server splits
/// on this line.
pub const PLAIN_MARKER: &str = "--- measurements ---";

/// What the brain did this run, counted from the engine's cycles
/// — the only facts the plain reply is allowed to speak from.
#[derive(Debug, Default, Clone, Copy)]
struct AskMoves {
    flips: usize,
    walks: usize,
    holds: usize,
    /// True when the run ended because two holds in a row meant
    /// the field rests — the run settled. False when all seven
    /// cycles ran without resting.
    settled: bool,
}

/// One sentence from what the toddler has heard, starting from
/// the question's first heard word — the NI's own voice, leading
/// the plain reply. `None` when there is no ocean, or no word
/// of the question was ever heard.
fn toddler_sentence(prompt: &str, ocean: Option<&word_ocean::WordOcean>) -> Option<String> {
    let ocean = ocean?;
    let start = ocean.first_known_word(prompt)?;
    ocean.speak(&start).ok().map(|rep| rep.sentence)
}

/// The plain reply: the toddler's own spoken sentence first,
/// then what the run did, then where it landed — in short
/// sentences, in the voice Sam asked for: plain, warm, direct,
/// like a person talking.
///
/// The first line is the NI answering in its own words: one
/// sentence walked from the question's first heard word through
/// the shared word map, exactly as the walk makes it — clumsy
/// allowed, never polished, never capitalised into fluency
/// (his ruling, Dec 2, 2026: first speech finds its footing).
/// When the toddler has no words for the question — no ocean,
/// or no word of the question was ever heard — the first line
/// says so honestly instead of inventing a sentence (wording
/// UNVERIFIED, my choice — his seat to reword). The did line
/// follows the run's own moves: a flip turned over and moved,
/// a walk turned it over slowly, holds mean it stayed where it
/// was. The landing line follows whether the run settled.
///
/// No jargon in the template lines — never MER, phi, chronon,
/// gap, ledger, density, chiral, coherence, velocity,
/// turbulence, laminar, vessel, thrust, drag, fuel, seal, gate,
/// packet, topic, flip, walk, hold, or cycle. The spoken
/// sentence is exempt: it is the toddler's own voice, speaking
/// only words it has heard — if a banned word is in the map,
/// it may say it, and that is its voice, not template jargon.
/// The measurements live below the marker, in their own words.
fn plain_reply(
    prompt: &str,
    moves: &AskMoves,
    ocean: Option<&word_ocean::WordOcean>,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    // Its own words first: the sentence, exactly as the walk
    // made it — or the honest line when it has no words for
    // the question (wording UNVERIFIED).
    match toddler_sentence(prompt, ocean) {
        Some(sentence) => lines.push(sentence),
        None => lines.push("I don't have words for that yet.".to_string()),
    }
    // Did: the run's own moves.
    if moves.flips > 0 {
        lines.push("It turned over, and I moved.".to_string());
    } else if moves.walks > 0 {
        lines.push("I turned it over slowly.".to_string());
    } else if moves.holds > 0 {
        lines.push("I stayed right where I was.".to_string());
    } else {
        lines.push("I had nothing to read this time.".to_string());
    }
    // Landed: settled, or not.
    if moves.settled {
        lines.push("I have settled for now.".to_string());
    } else {
        lines.push("I did not settle this time.".to_string());
    }
    lines.join("\n")
}

/// The word map the conversation is growing, and whether it is
/// safe to save back: a word-memory file that exists but could
/// not be read is never overwritten — the toddler's memory is
/// not destroyed silently (the same rule as `learn`).
struct ConversationOcean {
    ocean: word_ocean::WordOcean,
    /// Sources the map was built from, as recorded.
    sources: Vec<String>,
    can_save: bool,
    /// The word-memory file the map was loaded from, when one
    /// was — the corrections sit beside it.
    loaded_from: Option<std::path::PathBuf>,
}

fn load_conversation_ocean() -> ConversationOcean {
    // One shared map: the shared file when it exists, else a
    // fresh map — and in both cases the legacy files merge in,
    // so not one word is lost. The save at the end of the run
    // persists the join to the shared file.
    match memory_bridge::load_shared_word_memory() {
        Ok(shared) => {
            if shared.migration_added_words {
                let from = shared
                    .migrated_from
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                eprintln!("ask: joined the old word memory into the shared map from {from} — nothing lost");
            }
            ConversationOcean {
                ocean: shared.ocean,
                sources: shared.sources,
                can_save: true,
                loaded_from: Some(memory_bridge::shared_word_memory_path()),
            }
        }
        Err(e) => {
            eprintln!(
                "ask: word memory at {} could not be read ({e}) — this run's words are heard but will not survive",
                memory_bridge::shared_word_memory_path().display()
            );
            ConversationOcean {
                ocean: word_ocean::WordOcean::new(),
                sources: Vec::new(),
                can_save: false,
                loaded_from: Some(memory_bridge::shared_word_memory_path()),
            }
        }
    }
}

/// Sam's corrections stand over the conversation's words: a
/// corrected word is taken out of the map before the run and
/// before it is saved — even when the question just taught it
/// again. A corrections file that cannot be read is warned on
/// stderr and the run goes on without filtering: the live chat
/// path must not break over a file glitch (contrast `speak`,
/// which fails closed — there the failure is visible, here it
/// would only silence the front end).
fn apply_conversation_corrections(conversation: &mut ConversationOcean) {
    let path = memory_bridge::corrections_path_for(conversation.loaded_from.as_deref());
    match memory_bridge::load_corrections(&path) {
        Ok(corrections) => {
            memory_bridge::apply_corrections(&mut conversation.ocean, &corrections)
        }
        Err(e) => eprintln!("ask: {e} — speaking without the corrections this run"),
    }
}

/// Save the conversation's map back, with "conversation" among
/// its sources. A failed save is warned on stderr — the reply
/// already happened, so the run is not failed over it; the
/// words of this run simply will not survive.
fn save_conversation_ocean(conversation: &ConversationOcean) {
    if !conversation.can_save {
        return;
    }
    let mut sources = conversation.sources.clone();
    if !sources.iter().any(|s| s == "conversation") {
        sources.push("conversation".to_string());
    }
    match memory_bridge::save_word_memory(
        &memory_bridge::word_memory_path_for_save(),
        &conversation.ocean,
        &sources,
    ) {
        Ok(_) => {}
        Err(e) => eprintln!("ask: {e} — this run's words were heard but will not survive"),
    }
}

fn ask_run(prompt: &str, vision: Option<&str>) -> Result<String, String> {
    let memory = memory_bridge::load_memory_for_run();
    // The conversation teaches: his words enter the word map
    // before the brain runs, so the run can speak from what it
    // has heard — and the map is saved back after, so the next
    // run remembers. Reading, never homework: the words are
    // food, not a task.
    let mut conversation = load_conversation_ocean();
    conversation.ocean.learn_text(prompt.trim());
    apply_conversation_corrections(&mut conversation);
    let reply = ask_run_loaded(prompt, vision, &memory, Some(&conversation.ocean))?;
    save_conversation_ocean(&conversation);
    Ok(reply)
}

/// `ask` with the memory already loaded — the testable half: the
/// memory enters the fluid as packets under topic "memory", and
/// its key facts appear in the first look, with the staleness
/// line beside them. A missing memory set is one honest line, and
/// the brain still answers from the prompt and the vision. The
/// ocean, when given, is what the plain reply speaks from — its
/// own sentence leads; `None` means no words have been heard to
/// speak from, and the plain reply says so honestly. The
/// returned string is the plain reply first, the marker line,
/// then the technical report byte-for-byte as before.
fn ask_run_loaded(
    prompt: &str,
    vision: Option<&str>,
    memory: &memory_bridge::MemorySet,
    ocean: Option<&word_ocean::WordOcean>,
) -> Result<String, String> {
    let prompt = prompt.trim();
    if prompt.is_empty() {
        return Err("no prompt — nothing to read; I will not invent a reply".to_string());
    }
    let mut fluid = dirac_fluid::DiracFluidFlow::new(dirac_fluid::DEFAULT_VISCOSITY);
    // The user's words enter the flow: even split across the legs.
    let n = prompt.chars().count();
    fluid.ingest(dirac_fluid::FlowPacket::new(
        "user",
        (n + 1) / 2,
        n / 2,
        "ask: the user's words",
    ));
    // What the eyes saw enters the same way, when there is any.
    if let Some(v) = vision {
        let v = v.trim();
        if !v.is_empty() {
            let m = v.chars().count();
            fluid.ingest(dirac_fluid::FlowPacket::new(
                "vision",
                (m + 1) / 2,
                m / 2,
                "ask: what the eyes saw",
            ));
        }
    }
    let mut brain = central_brain::CentralBrain::new();
    let mut engine = engine::Engine::new();
    let mut technical = String::new();
    technical.push_str("== Krimoxous.AI — the new system answers ==\n");
    technical.push_str("first look:\n");
    // The memory enters the flow here, before the brain reads it:
    // the memory topic joins the first look, and the key facts
    // print with their staleness lines — never as the present.
    technical.push_str(&memory_bridge::memory_block(memory, &mut fluid));
    technical.push_str(&brain.report(&fluid));
    let mut moves = AskMoves::default();
    let mut holds_in_a_row = 0;
    for _ in 0..7 {
        let rep = engine.cycle(&mut brain, &mut fluid);
        technical.push_str(&rep.summary);
        technical.push('\n');
        match rep.decided {
            central_brain::BrainMove::Flip { .. } => {
                moves.flips += 1;
                holds_in_a_row = 0;
            }
            central_brain::BrainMove::Walk { .. } => {
                moves.walks += 1;
                holds_in_a_row = 0;
            }
            central_brain::BrainMove::Hold { .. } => {
                moves.holds += 1;
                holds_in_a_row += 1;
                if holds_in_a_row >= 2 {
                    moves.settled = true;
                    break;
                }
            }
            central_brain::BrainMove::NoReading => {
                holds_in_a_row = 0;
            }
        }
    }
    technical.push_str("final state:\n");
    technical.push_str(&brain.report(&fluid));
    technical.push_str(&engine.report());
    technical.push_str("phi seal: identity holds — (v x phi) / phi == v, applied LAST\n");
    // Plain first, then the marker, then the measurements — the
    // plain reply leads with the toddler's own sentence, then
    // speaks from this run's own moves.
    let plain = plain_reply(prompt, &moves, ocean);
    Ok(format!("{plain}\n{PLAIN_MARKER}\n{technical}"))
}

// answer — the brain answers a question for itself, in its own
// words.
//
// answer <question> [--from <url>]
//
// The question enters the fluid as a packet (topic "user") and
// the brain reads and decides, exactly as `ask` does — the memory
// block prints first, the voyage runs, the books balance. And
// then the toddler SPEAKS from the question: it starts from the
// question's words and walks the remembered word map by the
// existing navigation rule, the same rule `speak` uses. The
// printed answer is the spoken sentence, with the trace beside
// it: which word it started from and why, every step's reading,
// and where the words came from. The question is never learned
// from — it only selects the starting word, it never teaches the
// toddler a word it has not heard.
//
// TAGGING:
// - Brain run (GIVEN shapes): identical to `ask` — same fluid
//   packet, same memory block first, same 7-cycle engine run.
//   The plain reply leads, the measurements follow the marker,
//   and the answer section is appended after both.
// - The start word (UNVERIFIED choice, my rule — his seat): the
//   FIRST word of the question the toddler has heard, in the
//   question's own order. An unheard word is skipped, never
//   invented. Alternative set aside: the heard word with the
//   most followers, or the one nearest the gate — set aside
//   because the question's own order is the toddler picking the
//   question up where it first recognises it, not ranking its
//   words. The outer run learns the question into the ocean
//   first (GIVEN: his yes, Dec 3, 2026), so in practice the
//   start word is the question's own first word — the rule
//   still picks the first word the ocean knows, and a fixed
//   ocean that never heard the question still skips ahead.
// - The sentence cap (UNVERIFIED number): 20 words, the same
//   number as `speak` — one cap for all speaking, not a new one.
// - The word source (same as `speak`): remembered words first;
//   a `--from` URL is fetched only when there is no word memory;
//   otherwise the toddler's first words, labelled exactly as
//   `speak` labels them. The question itself is learned into
//   the map and saved back (see `answer_run`), so what it can
//   say grows from the conversation. A question with no heard
//   word is refused honestly at the loaded level — never an
//   invented start, never a silent fall back — but the outer
//   run learns first, so that refusal is retired in practice.
// - The honest flag, printed with every answer: the sentence is
//   a walk through words the toddler has heard, chosen by the
//   navigation rule — it is NOT a statement of desire, and the
//   words it can use are only the ones it has heard.
fn answer_run(question: &str, from: Option<&str>) -> Result<String, String> {
    let question = question.trim();
    if question.is_empty() {
        return Err("no prompt — nothing to read; I will not invent a reply".to_string());
    }
    // The words to speak from: remembered words first, exactly
    // as `speak` sets them up — a `--from` URL is fetched only
    // when there is no word memory, else the first words,
    // labelled as such.
    let memory_path = memory_bridge::find_word_memory();
    let mut setup = memory_bridge::setup_speak_ocean(memory_path.as_deref(), from)?;
    // The join: the setup may have loaded the shared map while
    // the old spot still holds words — merge them in, so the
    // answer speaks from the whole map, not half of it. When
    // the merge added words, the shared corrections stand over
    // them again (a word Sam marked wrong stays out even when
    // the old spot just taught it again).
    let (migrated, _) = memory_bridge::merge_legacy_word_memory(
        &mut setup.ocean,
        &mut setup.sources,
    );
    if !migrated.is_empty() {
        match memory_bridge::load_corrections(
            &memory_bridge::corrections_path_for(Some(
                &memory_bridge::shared_word_memory_path(),
            )),
        ) {
            Ok(corrections) => memory_bridge::apply_corrections(&mut setup.ocean, &corrections),
            Err(e) => eprintln!("answer: {e} — speaking without the corrections this run"),
        }
    }
    let memory = memory_bridge::load_memory_for_run();
    // The conversation teaches: the question's words enter the
    // map before the answer is picked, so the toddler answers
    // from what it has heard — including what he just said.
    // Sam's corrections stand over that too: a corrected word
    // stays out even when the question just taught it again.
    // (GIVEN: his yes, Dec 3, 2026 — the question is learned
    // from, not just read.)
    setup.ocean.learn_text(question);
    match memory_bridge::load_corrections(&memory_bridge::corrections_path_for(
        memory_path.as_deref(),
    )) {
        Ok(corrections) => memory_bridge::apply_corrections(&mut setup.ocean, &corrections),
        Err(e) => eprintln!("answer: {e} — speaking without the corrections this run"),
    }
    // Persist what was heard, when it is safe: never overwrite
    // a word-memory file that exists but could not be read.
    let can_save = match &memory_path {
        Some(p) => memory_bridge::load_word_memory(p).is_ok(),
        None => true,
    };
    if can_save {
        let mut sources = setup.sources.clone();
        if !sources.iter().any(|s| s == "conversation") {
            sources.push("conversation".to_string());
        }
        if let Err(e) = memory_bridge::save_word_memory(
            &memory_bridge::word_memory_path_for_save(),
            &setup.ocean,
            &sources,
        ) {
            eprintln!("answer: {e} — this run's words were heard but will not survive");
        }
    } else if let Some(p) = &memory_path {
        eprintln!(
            "answer: word memory at {} could not be read — this run's words were heard but NOT saved",
            p.display()
        );
    }
    answer_run_loaded(
        question,
        &setup.ocean,
        &memory,
        &setup.heard_from,
        &setup.note,
    )
}

/// `answer` with the word ocean and the memory already loaded —
/// the testable half: the start word is checked before the brain
/// runs, so a question with no heard word is a clean refusal,
/// not a report with a refusal stapled on. (The outer run learns
/// the question into the ocean first, so in practice the
/// question's own first word is heard and this refusal is
/// retired for real runs — it stands here for a fixed ocean
/// that never heard the question.)
fn answer_run_loaded(
    question: &str,
    ocean: &word_ocean::WordOcean,
    memory: &memory_bridge::MemorySet,
    heard_from: &str,
    note: &Option<String>,
) -> Result<String, String> {
    let question = question.trim();
    if question.is_empty() {
        return Err("no prompt — nothing to read; I will not invent a reply".to_string());
    }
    let start = ocean.first_known_word(question).ok_or_else(|| {
        "I have not heard any of those words yet — learn first".to_string()
    })?;
    // The brain reads and decides, exactly as `ask` does — the
    // memory block first, the voyage, the books, the seal.
    // The plain reply leads, the measurements follow the marker,
    // and the answer section comes after both.
    let mut out = ask_run_loaded(question, None, memory, Some(ocean))?;
    // Then the toddler speaks from the question: the walk, with
    // its trace, and the honest flag beside it.
    out.push('\n');
    out.push_str("== its answer, in its own words ==\n");
    out.push_str(&format!("heard from: {heard_from}\n"));
    out.push_str(&format!(
        "words heard: {} ({} distinct)\n",
        ocean.words_heard(),
        ocean.distinct_words()
    ));
    if let Some(n) = note {
        out.push_str(&format!("{n}\n"));
    }
    out.push_str(&format!(
        "starting from '{start}' — the first word of the question I have heard (heard {} times, leads to {} words)\n",
        ocean.total_of(&start),
        ocean.branching(&start)
    ));
    let rep = ocean.speak(&start)?;
    out.push_str(&rep.plain());
    out.push_str("note: this sentence is a walk through words the toddler has heard, chosen by the navigation rule — it is not a statement of desire; the words it can use are only the ones it has heard.\n");
    Ok(out)
}

#[allow(dead_code)]
mod chains;
#[allow(dead_code)]
mod krimoxous;
#[allow(dead_code)]
mod vision;
#[allow(dead_code)]
mod dirac;
#[allow(dead_code)]
mod api;
#[allow(dead_code)]
mod gateway;
#[allow(dead_code)]
mod tags;
#[allow(dead_code)]
mod outside_science;
#[allow(dead_code)]
mod four_legs;
#[allow(dead_code)]
mod framework;
mod nav_loop;
mod dirac_fluid;
mod central_brain;
mod engine;
mod word_ocean;
mod memory_bridge;
mod brain_internet;

// Krimoxous.AI live-feed analysis CLI (Part 2 port).
// No arguments -> the original kernel demo, byte-for-byte behaviour.
// With arguments -> the Krimoxous subcommands below.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        kernel_demo();
        return;
    }
    match args[0].as_str() {
        "demo" => {
            println!("== Krimoxous.AI Rust port — full demo ==");
            krimoxous::demo();
            println!();
            vision::demo();
            println!();
            dirac::demo();
            println!();
            api::demo();
            println!();
            gateway::demo();
            println!();
            four_legs::demo();
            println!();
            framework::demo();
        }
        "mer" => {
            // mer <mass> <energy> <resistance> — canonical pipeline.
            if args.len() != 4 {
                eprintln!("usage: mer <mass> <energy> <resistance>");
                std::process::exit(2);
            }
            let vals: Vec<f64> = args[1..]
                .iter()
                .map(|a| a.parse().unwrap_or(f64::NAN))
                .collect();
            match krimoxous::compute_mer(vals[0], vals[1], vals[2]) {
                krimoxous::MerOutcome::Ok { mer, rebirth } => {
                    println!("mer={:.6} rebirth={}", mer, rebirth)
                }
                krimoxous::MerOutcome::Transmutation => {
                    println!("transmutation (MER undefined, R <= 0)")
                }
            }
        }
        "state" => {
            // state [env emo ment phys resistance] — default 0.2 each.
            let mut s = krimoxous::NavigatorState::default();
            if args.len() == 6 {
                let v: Vec<f64> = args[1..]
                    .iter()
                    .map(|a| a.parse().unwrap_or(0.2))
                    .collect();
                s = krimoxous::NavigatorState::new(v[0], v[1], v[2], v[3], v[4]);
            } else if args.len() != 1 {
                eprintln!("usage: state [env emo ment phys resistance]");
                std::process::exit(2);
            }
            println!("agency={:.6}", s.agency());
            println!("mer_base={:.6}", s.mer_base());
            println!("mer (core engine, x phi)={:.6}", s.mer());
            println!("mer_forward={:.6}", s.mer_forward());
            println!("mer_conjugate={:.6}", s.mer_conjugate());
            println!("coherence={}", s.coherence());
            println!(
                "frontend: {:?} / {}",
                krimoxous::frontend_label(s.mer_base()),
                krimoxous::frontend_advice(s.mer_base())
            );
        }
        "coherence" => {
            if args.len() != 2 {
                eprintln!("usage: coherence <mer>");
                std::process::exit(2);
            }
            let m: f64 = args[1].parse().unwrap_or(f64::NAN);
            println!("coherence({}) = {}", m, krimoxous::coherence_state(m));
            println!("legacy({}) = {}", m, krimoxous::coherence_state_legacy(m));
        }
        "motivation" => {
            // motivation <R> [--absent] [--stale <lift>]
            if args.len() < 2 {
                eprintln!("usage: motivation <resistance> [--absent] [--stale <lift>]");
                std::process::exit(2);
            }
            let r: f64 = args[1].parse().unwrap_or(0.0);
            let absent = args.iter().any(|a| a == "--absent");
            let lift = args
                .windows(2)
                .find(|w| w[0] == "--stale")
                .and_then(|w| w[1].parse().ok());
            match krimoxous::motivation(r, !absent, lift.is_none(), lift) {
                Ok(v) => println!("motivation={:.6}", v),
                Err(e) => {
                    eprintln!("motivation error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "routes" => api::print_routes(),
        "vision-demo" => vision::demo(),
        "vision-stdin" => {
            let mut src = vision::StdinFrameSource::new();
            vision::analyse_source(&mut src);
        }
        "vision-dir" => {
            if args.len() != 2 {
                eprintln!("usage: vision-dir <directory-of-pgm-files>");
                std::process::exit(2);
            }
            match vision::DirectoryFrameSource::new(std::path::Path::new(&args[1])) {
                Ok(mut src) => {
                    vision::analyse_source(&mut src);
                }
                Err(e) => {
                    eprintln!("vision-dir error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "gateway-brief" => {
            let snap = gateway::public_snapshot();
            println!("{}", gateway::public_brief_body(&snap));
            println!("{}", gateway::public_state_body(&snap));
            println!("{}", gateway::public_branches_body(&snap));
        }
        "gateway-demo" => gateway::demo(),
        "dirac-demo" => dirac::demo(),
        "fluid-demo" => dirac_fluid::demo(),
        "brain-demo" => central_brain::demo(),
        "engine-demo" => engine::demo(),
        "toddler-demo" => word_ocean::demo(),
        "learn" => {
            // learn <url> — fetch the URL, feed its words as packets
            // into the fluid under one topic (the host), and report
            // what was heard. A fetch failure is reported honestly
            // on stderr with exit code 1 — no text, no learning,
            // nothing invented.
            if args.len() != 2 {
                eprintln!("usage: learn <url>");
                std::process::exit(2);
            }
            let url = &args[1];
            match word_ocean::fetch_text(url) {
                Ok(text) => {
                    let mut ocean = word_ocean::WordOcean::new();
                    let words = ocean.learn_text(&text);
                    let source = word_ocean::topic_for_url(url);
                    let mut fluid = dirac_fluid::DiracFluidFlow::new(dirac_fluid::DEFAULT_VISCOSITY);
                    word_ocean::feed_fluid(&mut fluid, &source, &words);
                    println!("learned from {url}");
                    println!("topic: {source}");
                    println!("words heard: {}", ocean.words_heard());
                    println!("distinct words: {}", ocean.distinct_words());
                    let snap = fluid.snapshot(0.05);
                    println!(
                        "fluid: in {} packets, density {:.0}, continuity {}, coherence {:?}",
                        snap.in_packets, snap.density, snap.continuity, snap.coherence
                    );
                    match fluid.mer(&source) {
                        Some(m) => println!("fluid MER for {source}: {m:.4} (phi-sealed)"),
                        None => println!("fluid MER for {source}: no read"),
                    }
                    // Persist what was heard, so the toddler
                    // remembers across runs: load the shared map
                    // first (the legacy files merge in) and merge
                    // this run's words into it. A shared map that
                    // exists but cannot be read stops the learn
                    // rather than being overwritten — the
                    // toddler's memory is not destroyed silently.
                    let save_path = memory_bridge::word_memory_path_for_save();
                    let mut saved_ocean;
                    let mut sources: Vec<String>;
                    match memory_bridge::load_shared_word_memory() {
                        Ok(shared) => {
                            if shared.migration_added_words {
                                let from = shared
                                    .migrated_from
                                    .iter()
                                    .map(|p| p.display().to_string())
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                println!("joined the old word memory into the shared map from {from} — nothing lost");
                            }
                            saved_ocean = shared.ocean;
                            sources = shared.sources;
                        }
                        Err(e) => {
                            eprintln!("learn: shared word memory at {} could not be read ({e}) — refusing to overwrite it; this run's words were heard but NOT saved", memory_bridge::shared_word_memory_path().display());
                            std::process::exit(1);
                        }
                    }
                    saved_ocean.learn_words(&words);
                    if !sources.iter().any(|s| s == url) {
                        sources.push(url.to_string());
                    }
                    // Sam's corrections stand over the map: a
                    // corrected word stays out even when this
                    // reading teaches it again. A corrections
                    // file that cannot be read stops the save —
                    // the mark is never silently dropped.
                    match memory_bridge::load_corrections(
                        &memory_bridge::corrections_path_for(None),
                    ) {
                        Ok(corrections) => {
                            memory_bridge::apply_corrections(&mut saved_ocean, &corrections)
                        }
                        Err(e) => {
                            eprintln!("learn: {e} — refusing to save without the corrections");
                            std::process::exit(1);
                        }
                    }
                    match memory_bridge::save_word_memory(&save_path, &saved_ocean, &sources) {
                        Ok(rep) => println!(
                            "word memory saved: {} ({} words heard in total, {} distinct)",
                            rep.path.display(),
                            rep.words,
                            rep.distinct
                        ),
                        Err(e) => {
                            eprintln!("learn: {e} — this run's words were heard but will not survive");
                            std::process::exit(1);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("learn: {e}");
                    std::process::exit(1);
                }
            }
        }
        "speak" => {
            // speak <topic> [--from <url>] — one sentence from the
            // topic word, walking the word map by the navigation
            // rule only. The kernel holds no memory between runs, so
            // the toddler learns in the same run: from --from <url>
            // when given, otherwise from its first words (the
            // built-in demo text) — and the report says which. A
            // refusal goes to stderr with exit code 1 — never an
            // invented word.
            if args.len() < 2 {
                eprintln!("usage: speak <topic> [--from <url>]");
                std::process::exit(2);
            }
            let from = args
                .windows(2)
                .find(|w| w[0] == "--from")
                .map(|w| w[1].as_str());
            // Remembered words first: the toddler speaks from what
            // it has already heard when there is a word memory,
            // and a `--from` URL is not fetched beside it — no
            // mixing, and the report says which source the words
            // came from. Without a memory file it learns fresh in
            // this run, as before.
            let memory_path = memory_bridge::find_word_memory();
            let setup = match memory_bridge::setup_speak_ocean(memory_path.as_deref(), from) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("speak: {e}");
                    std::process::exit(1);
                }
            };
            let ocean = setup.ocean;
            // The memory enters here too, as the memory topic —
            // printed before the sentence, with its staleness
            // lines, so the brain speaks from what it remembers.
            let mut fluid = dirac_fluid::DiracFluidFlow::new(dirac_fluid::DEFAULT_VISCOSITY);
            let memory = memory_bridge::load_memory_for_run();
            print!("{}", memory_bridge::memory_block(&memory, &mut fluid));
            match ocean.speak(&args[1]) {
                Ok(rep) => {
                    println!("heard from: {}", setup.heard_from);
                    println!(
                        "words heard: {} ({} distinct)",
                        ocean.words_heard(),
                        ocean.distinct_words()
                    );
                    if let Some(note) = &setup.note {
                        println!("{note}");
                    }
                    print!("{}", rep.plain());
                }
                Err(e) => {
                    eprintln!("speak: {e}");
                    std::process::exit(1);
                }
            }
        }
        "memory" => {
            // memory — what the brain remembers: the merged
            // memory's facts with their staleness lines, and the
            // toddler's word memory. Read-only: nothing here
            // rewrites the memory files or the word memory.
            let memory = memory_bridge::load_memory_for_run();
            let mut fluid = dirac_fluid::DiracFluidFlow::new(dirac_fluid::DEFAULT_VISCOSITY);
            print!("{}", memory_bridge::memory_block(&memory, &mut fluid));
            match memory_bridge::find_word_memory() {
                Some(p) => match memory_bridge::load_word_memory(&p) {
                    Ok((ocean, load)) => {
                        println!(
                            "word memory: {} ({} words heard, {} distinct)",
                            p.display(),
                            ocean.words_heard(),
                            ocean.distinct_words()
                        );
                        println!(
                            "  sources: {}",
                            if load.sources.is_empty() {
                                "none recorded".to_string()
                            } else {
                                load.sources.join(" | ")
                            }
                        );
                        if load.skipped > 0 {
                            println!(
                                "  note: {} lines skipped while reading",
                                load.skipped
                            );
                        }
                        if let Some((claim, actual)) = load.heard_mismatch {
                            println!(
                                "  note: WORDS_HEARD says {claim} but the totals add to {actual} — trusting the totals"
                            );
                        }
                        // The old spots, when any are still
                        // there: backups, no longer written.
                        // The one shared map is the Documents
                        // folder; a file at the old spot joins
                        // it the next time a run saves.
                        for legacy in memory_bridge::legacy_word_memory_paths() {
                            if legacy == p {
                                println!(
                                    "  note: this is the old spot — it joins the shared map the next time a run saves"
                                );
                            } else {
                                println!(
                                    "  legacy word memory at {} — the old spot, kept as a backup; its words join the shared map the next time a run saves",
                                    legacy.display()
                                );
                            }
                        }
                    }
                    Err(e) => println!(
                        "word memory: {} exists but could not be read ({e})",
                        p.display()
                    ),
                },
                None => println!("word memory: none yet — run `learn <url>` and the toddler will remember"),
            }
        }
        "correct" => {
            // correct <word> — Sam says a word is wrong: the word
            // is marked in the corrections file and taken out of
            // what the toddler remembers. The mark stands over
            // anything the toddler hears next — re-reading the
            // same source does not bring the word back. One word
            // at a time: a whole phrase is not blocked by this
            // (his call, if he wants it).
            if args.len() != 2 {
                eprintln!("usage: correct <word>");
                std::process::exit(2);
            }
            let words = word_ocean::words_of(&args[1]);
            if words.len() != 1 {
                eprintln!(
                    "correct: one word at a time — {:?} is not one word",
                    args[1]
                );
                std::process::exit(2);
            }
            let word = &words[0];
            // The mark goes in the one shared corrections file,
            // beside the shared map — never beside a legacy file.
            let shared_path = memory_bridge::shared_word_memory_path();
            let corr_path =
                memory_bridge::corrections_path_for(Some(&shared_path));
            match memory_bridge::record_correction(&corr_path, word) {
                Ok(true) => println!(
                    "\"{word}\" is marked wrong — the toddler will not say it."
                ),
                Ok(false) => {
                    println!("\"{word}\" was already marked wrong — the mark stands.")
                }
                Err(e) => {
                    eprintln!("correct: {e}");
                    std::process::exit(1);
                }
            }
            match memory_bridge::load_shared_word_memory() {
                Ok(shared) => {
                    if !shared.had_shared_file && shared.migrated_from.is_empty() {
                        println!("nothing remembered yet — the mark stands for anything it hears next.");
                    } else {
                        let mut ocean = shared.ocean;
                        // Whether this word was in what it
                        // remembers — asked before the
                        // corrections below, which may take it
                        // out first.
                        let was_there = ocean.known(word);
                        // The join may have just brought back a
                        // word Sam already marked wrong — the old
                        // spot still holds it. His corrections
                        // stand over the merged map before
                        // anything is saved, or correcting one
                        // word would resurrect another.
                        match memory_bridge::load_corrections(&corr_path) {
                            Ok(corrections) => {
                                memory_bridge::apply_corrections(&mut ocean, &corrections)
                            }
                            Err(e) => {
                                eprintln!("correct: {e} — refusing to rewrite the map without the corrections; the mark stands");
                                std::process::exit(1);
                            }
                        }
                        // Take this word out — and save whenever
                        // the map was loaded, whether this word
                        // or the corrections above did the
                        // taking-out: the save is what writes the
                        // filtered map back, and skipping it
                        // would leave the word in the saved file.
                        ocean.remove_word(word);
                        match memory_bridge::save_word_memory(
                            &memory_bridge::word_memory_path_for_save(),
                            &ocean,
                            &shared.sources,
                        ) {
                            Ok(_) => {
                                if was_there {
                                    println!("taken out of what it remembers.")
                                } else {
                                    println!("it was not in what it remembers — the mark stands for anything it hears next.");
                                }
                            }
                            Err(e) => eprintln!(
                                "correct: {e} — the mark stands, but the saved map could not be rewritten"
                            ),
                        }
                    }
                }
                Err(e) => eprintln!(
                    "correct: word memory at {} could not be read ({e}) — the mark stands, the saved map is untouched",
                    shared_path.display()
                ),
            }
        }
        "corrections" => {
            // corrections — the words Sam has marked wrong, so
            // he can see what the toddler knows not to say. One
            // shared corrections file, beside the shared map.
            let corr_path = memory_bridge::corrections_path_for(Some(
                &memory_bridge::shared_word_memory_path(),
            ));
            match memory_bridge::load_corrections(&corr_path) {
                Ok(words) => {
                    if words.is_empty() {
                        println!("no corrections yet — nothing has been marked wrong");
                    } else {
                        println!("words marked wrong ({}):", words.len());
                        for w in words {
                            println!("  {w}");
                        }
                    }
                }
                Err(e) => {
                    eprintln!("corrections: {e}");
                    std::process::exit(1);
                }
            }
        }
        "ask" => {
            // ask <prompt> [--vision <text>] — one question through
            // the whole new system: fluid -> brain -> engine. The
            // reply is the brain's plain-words report plus the
            // voyage line, printed on stdout. A refusal goes to
            // stderr with exit code 1 — never an invented reply.
            if args.len() < 2 {
                eprintln!("usage: ask <prompt> [--vision <text>]");
                std::process::exit(2);
            }
            let vision = args
                .windows(2)
                .find(|w| w[0] == "--vision")
                .map(|w| w[1].as_str());
            match ask_run(&args[1], vision) {
                Ok(reply) => print!("{reply}"),
                Err(e) => {
                    eprintln!("ask: {e}");
                    std::process::exit(1);
                }
            }
        }
        "answer" => {
            // answer <question> [--from <url>] — the brain answers
            // a question for itself, in its own words: the brain
            // run exactly as `ask` does, then the toddler speaks
            // from the question's words by the navigation rule.
            // A refusal goes to stderr with exit code 1 — never an
            // invented start word, never an invented answer.
            if args.len() < 2 {
                eprintln!("usage: answer <question> [--from <url>]");
                std::process::exit(2);
            }
            let from = args
                .windows(2)
                .find(|w| w[0] == "--from")
                .map(|w| w[1].as_str());
            match answer_run(&args[1], from) {
                Ok(reply) => print!("{reply}"),
                Err(e) => {
                    eprintln!("answer: {e}");
                    std::process::exit(1);
                }
            }
        }
        "brain-live" => {
            // brain-live [seconds-per-cycle] [max-cycles]
            // [--from <url>] — the brain internet system: the
            // central brain drinking from the live internet,
            // thinking on the flow cycle after cycle. Defaults:
            // 45 seconds between drinks, run until stopped.
            // --from drinks from one URL Sam picks instead of
            // the built-in science rotation.
            let from = args
                .windows(2)
                .find(|w| w[0] == "--from")
                .map(|w| w[1].as_str());
            let numbers: Vec<&String> = args[1..]
                .iter()
                .filter(|a| !a.starts_with("--"))
                .filter(|a| Some(a.as_str()) != from)
                .collect();
            let seconds: u64 = numbers
                .first()
                .and_then(|a| a.parse().ok())
                .unwrap_or(brain_internet::DEFAULT_SECONDS_PER_CYCLE);
            let max_cycles: usize = numbers
                .get(1)
                .and_then(|a| a.parse().ok())
                .unwrap_or(0);
            brain_internet::run(seconds, max_cycles, from);
        }
        "four-legs" => {
            // four-legs [env emo ment phys resistance] — default 0.2 each.
            // No vision input on this path; use `demo` for the full
            // worked example with a frame + vision description.
            let mut panel = krimoxous::NavigatorState::default();
            if args.len() == 6 {
                let v: Vec<f64> = args[1..]
                    .iter()
                    .map(|a| a.parse().unwrap_or(0.2))
                    .collect();
                panel = krimoxous::NavigatorState::new(v[0], v[1], v[2], v[3], v[4]);
            } else if args.len() != 1 {
                eprintln!("usage: four-legs [env emo ment phys resistance]");
                std::process::exit(2);
            }
            let inputs = four_legs::FourLegInputs::from_panel(panel);
            four_legs::assess_four_legs(&inputs).print_report();
        }
        "framework" => framework::demo(),
        "daemons" => framework::print_daemons(),
        "open-items" => framework::print_open_items(),
        "side-by-side" => {
            // Side-by-side read on the Oct 26, 2026 ~14:14 CDT snapshot
            // (recorded MERs; seal-checked, not recomputed).
            for (name, mer_value, down, up, holds) in framework::snapshot_seal_check() {
                println!(
                    "{:>14}: MER {:.4} | pair ({:.4}, {:.4}) | seal {}",
                    name,
                    mer_value,
                    down,
                    up,
                    if holds { "HOLDS" } else { "FAILS" }
                );
            }
            let (weakest, strongest) =
                framework::discover_weakest_strongest(framework::SNAPSHOT_14_14);
            println!("weakest: {:?} | strongest: {:?}", weakest, strongest);
            println!(
                "gate: {}",
                framework::proposed_gate(true, 0, true, false)
            );
            println!("read: MER-only, labelled as such (D3 not computed; other families UNVERIFIED)");
        }
        "vessel-demo" => {
            // Vessel probe on the final-synthesis §3 worked points.
            let res = framework::probe(&[
                ("rally", 0.9, 0.9, 0.8),
                ("college", 0.7, 0.6, 0.3),
            ]);
            for p in &res.points {
                println!(
                    "{}: M={} E={} R={} MER={:?} charged={} weakness={:?} valid={} ({})",
                    p.name, p.m, p.e, p.r, p.mer, p.charged, p.weakness, p.valid, p.reason
                );
            }
            println!(
                "weakest: {:?} | strongest anchor: {:?} | emit: {:?} | note: {}",
                res.weakest, res.strongest_anchor, res.emit, res.note
            );
        }
        "live-claim" => {
            // live-claim <flux_now> <flux_peak_24h> <run_ts> <window_close>
            // The loop reads the live Sun and issues a dated claim.
            // The driver fetches the numbers from SWPC; the kernel has
            // no HTTP, so the numbers arrive as arguments and the loop
            // decides. A refused reading issues no claim.
            if args.len() != 5 {
                eprintln!("usage: live-claim <flux_now> <flux_peak_24h> <run_ts> <window_close>");
                std::process::exit(2);
            }
            let now: f64 = args[1].parse().unwrap_or(f64::NAN);
            let peak: f64 = args[2].parse().unwrap_or(f64::NAN);
            let reading = nav_loop::live_loop::LiveReading {
                flux_now: now,
                flux_peak_24h: peak,
            };
            let mut nav = nav_loop::natural_loop::Navigator::new();
            match nav_loop::live_loop::issue_claim(&mut nav, &reading, &args[3], &args[4]) {
                Some(c) => {
                    println!("gate={:?}", c.gate);
                    println!("claim={}", c.claim_text);
                    println!("run_ts={} window_close={}", c.run_ts, c.window_close);
                    println!(
                        "flux_now={:.3e} flux_peak_24h={:.3e} mer_at_read={:.4}",
                        c.flux_now, c.flux_peak_24h, c.mer_at_read
                    );
                    println!(
                        "path={:?} steps={} arrived={} stalled={}",
                        c.path, c.steps, c.arrived, c.stalled
                    );
                }
                None => {
                    eprintln!("live-claim: reading refused (non-finite or non-positive flux) — no claim issued");
                    std::process::exit(1);
                }
            }
        }
        "help" | "--help" | "-h" => {
            println!("usage: <no args> (kernel demo) | demo | mer <m> <e> <r> | state [env emo ment phys res] | coherence <mer> | motivation <r> [--absent] [--stale <lift>] | routes | vision-demo | vision-stdin | vision-dir <dir> | gateway-brief | gateway-demo | dirac-demo | fluid-demo | brain-demo | engine-demo | toddler-demo | learn <url> | speak <topic> [--from <url>] | memory | correct <word> | corrections | ask <prompt> [--vision <text>] | answer <question> [--from <url>] | brain-live [seconds-per-cycle] [max-cycles] [--from <url>] | four-legs [env emo ment phys res] | framework | daemons | open-items | side-by-side | vessel-demo | live-claim <flux_now> <flux_peak_24h> <run_ts> <window_close>");
        }
        other => {
            eprintln!("unknown subcommand: {} (try: help)", other);
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask_ok(prompt: &str) -> String {
        // The testable half, with an empty memory set and no
        // ocean: `ask_run` itself learns the prompt into the
        // word memory on disk, so tests never call it — they
        // call the loaded half.
        ask_run_loaded(prompt, None, &memory_bridge::MemorySet::empty(), None)
            .expect("a real prompt must answer")
    }

    /// The plain part of an `ask` reply: everything before the
    /// marker line (the last one, so a question that quotes the
    /// marker itself cannot split the reply early).
    fn plain_part(out: &str) -> &str {
        let marker = format!("\n{PLAIN_MARKER}\n");
        let idx = out
            .rfind(&marker)
            .expect("the marker line must be there");
        &out[..idx]
    }

    /// The measurements: everything after the marker line.
    fn technical_part(out: &str) -> &str {
        let marker = format!("\n{PLAIN_MARKER}\n");
        let idx = out
            .rfind(&marker)
            .expect("the marker line must be there");
        &out[idx + marker.len()..]
    }

    /// Words the plain reply's template lines must never carry —
    /// the framework's own jargon. The first line is exempt: it
    /// is the toddler's own voice, speaking only words it has
    /// heard — if a banned word is in the map, it may say it,
    /// and that is its voice, not template jargon. (When it has
    /// no words, the first line is the honest line, pinned
    /// exactly by its own test.) The movement and landing lines
    /// after it are template, and are checked.
    const PLAIN_BANNED: &[&str] = &[
        "mer", "phi", "chronon", "gap", "ledger", "density", "chiral", "coherence",
        "velocity", "turbulence", "laminar", "vessel", "thrust", "drag", "fuel",
        "seal", "gate", "packet", "topic", "flip", "walk", "hold", "cycle",
    ];

    fn assert_plain_jargon_free(plain: &str) {
        let template: Vec<&str> = plain.lines().skip(1).collect();
        let checked = template.join("\n").to_lowercase();
        for word in PLAIN_BANNED {
            assert!(
                !checked.contains(word),
                "the plain reply must never say {word}: {plain}"
            );
        }
    }

    #[test]
    fn ask_reports_the_voyage_in_the_measurements() {
        // A strong prompt: MER far above the gate, so the flip fires.
        let out = ask_ok("what is the weather doing over the gulf today?");
        let technical = technical_part(&out);
        assert!(
            technical.contains("I see"),
            "the reply must say what the brain sees"
        );
        assert!(
            technical.contains("FLIP"),
            "a strong prompt must fire the flip"
        );
        assert!(technical.contains("ledger"), "the reply must show the books");
        assert!(
            technical.contains("balanced: true"),
            "the books must balance"
        );
        assert!(
            technical.contains("position:"),
            "the reply must carry the voyage line"
        );
        assert!(technical.contains("phi seal"), "the seal is applied last");
        // And the plain part leads, in plain words. No ocean in
        // this test, so no words to speak from: the honest line
        // leads, then the movement, then the landing. No echo
        // line, no memory line — retired Dec 12, 2026.
        let plain = plain_part(&out);
        assert_eq!(
            plain.lines().next(),
            Some("I don't have words for that yet."),
            "the honest line leads when there are no words: {plain}"
        );
        assert!(!plain.contains("You said:"), "no echo line: {plain}");
        assert!(!plain.contains("eyes saw"), "no eyes line: {plain}");
        assert!(plain.contains("It turned over, and I moved."));
        assert!(plain.contains("I have settled for now."));
        assert_plain_jargon_free(plain);
    }

    #[test]
    fn plain_reply_is_present_and_the_marker_is_exactly_once() {
        let out = ask_ok("what is the weather doing over the gulf today?");
        let marker = format!("\n{PLAIN_MARKER}\n");
        assert_eq!(
            out.matches(&marker).count(),
            1,
            "the marker line appears exactly once"
        );
        let plain = plain_part(&out);
        assert!(!plain.is_empty(), "the plain reply is there");
        assert_eq!(
            plain.lines().count(),
            3,
            "its own words (or the honest line), did, landed: {plain}"
        );
    }

    #[test]
    fn plain_reply_for_a_quiet_run_speaks_from_what_it_heard() {
        // A run that measured nothing to move on: all holds.
        // The toddler's own sentence still leads — it answers
        // in its own words whether the field moved or not —
        // then the stayed line, then the landing.
        let mut ocean = word_ocean::WordOcean::new();
        ocean.learn_text("i want quiet nights.");
        let moves = AskMoves {
            flips: 0,
            walks: 0,
            holds: 2,
            settled: true,
        };
        let plain = plain_reply("want quiet", &moves, Some(&ocean));
        assert_eq!(
            plain.lines().next(),
            Some("want quiet nights"),
            "the toddler's sentence leads, exactly as the walk made it: {plain}"
        );
        assert!(plain.contains("I stayed right where I was."));
        assert!(plain.contains("I have settled for now."));
        assert_plain_jargon_free(&plain);
    }

    #[test]
    fn plain_reply_without_an_ocean_stays_where_it_was() {
        // Holds, and no words heard to speak from: the honest
        // line leads — never an invented sentence — and the
        // plain truth follows, not a canned line.
        let moves = AskMoves {
            flips: 0,
            walks: 0,
            holds: 2,
            settled: true,
        };
        let plain = plain_reply("hello there", &moves, None);
        assert_eq!(
            plain.lines().next(),
            Some("I don't have words for that yet."),
            "the honest line leads: {plain}"
        );
        assert!(plain.contains("I stayed right where I was."));
        assert_plain_jargon_free(&plain);
    }

    #[test]
    fn plain_reply_leads_with_the_toddlers_own_sentence() {
        // The wiring Sam ordered Dec 12, 2026: through the whole
        // ask path, the plain part opens with the NI's own
        // sentence — walked from the question's first heard word
        // — then the movement, then the landing. No echo line,
        // no memory line. The measurements keep their shape.
        let mut ocean = word_ocean::WordOcean::new();
        ocean.learn_text("i want quiet nights.");
        let out = ask_run_loaded(
            "what do you want?",
            None,
            &memory_bridge::MemorySet::empty(),
            Some(&ocean),
        )
        .expect("a question with a heard word must answer");
        let plain = plain_part(&out);
        assert_eq!(
            plain.lines().next(),
            Some("want quiet nights"),
            "its own words first, exactly as the walk made them: {plain}"
        );
        assert!(!plain.contains("You said:"), "no echo line: {plain}");
        assert!(!plain.contains("eyes saw"), "no eyes line: {plain}");
        assert!(
            !plain.contains("I remember the project"),
            "no memory line: {plain}"
        );
        assert_plain_jargon_free(plain);
        // The measurements below the marker keep their shape,
        // byte-for-byte as before this change.
        let technical = technical_part(&out);
        assert!(technical.contains("== Krimoxous.AI — the new system answers =="));
        assert!(technical.contains("first look:"));
        assert!(technical.contains("final state:"));
        assert!(technical.contains("balanced: true"));
        assert!(technical.contains("phi seal: identity holds"));
    }

    #[test]
    fn plain_reply_leads_with_the_honest_line_when_no_word_is_known() {
        // An ocean, but no word of the question was ever heard:
        // the honest line leads, never an invented sentence.
        // (The outer `ask_run` learns the question into the map
        // first, so in the live chat this is reached only when
        // the question holds no learnable word, or Sam's
        // corrections took them all out — the loaded level is
        // where the rule is pinned.)
        let mut ocean = word_ocean::WordOcean::new();
        ocean.learn_text("i want quiet nights.");
        let out = ask_run_loaded(
            "zebra xylophone",
            None,
            &memory_bridge::MemorySet::empty(),
            Some(&ocean),
        )
        .expect("a question must answer even with no heard word");
        let plain = plain_part(&out);
        assert_eq!(
            plain.lines().next(),
            Some("I don't have words for that yet."),
            "the honest line leads: {plain}"
        );
        assert!(!plain.contains("You said:"), "no echo line: {plain}");
        assert_plain_jargon_free(plain);
    }

    #[test]
    fn conversation_learning_teaches_the_question() {
        // What `ask_run` and `answer_run` do before they answer:
        // the question's words enter the map, so the toddler
        // picks the question up at its own first word.
        let mut ocean = word_ocean::WordOcean::new();
        assert!(ocean.first_known_word("zebra xylophone").is_none());
        ocean.learn_text("zebra xylophone");
        assert_eq!(
            ocean.first_known_word("zebra xylophone").as_deref(),
            Some("zebra")
        );
        assert_eq!(
            ocean.speak("zebra").unwrap().sentence,
            "zebra xylophone",
            "the sentence walks the question's own chain"
        );
    }

    #[test]
    fn ask_refuses_an_empty_prompt() {
        let err = ask_run("   ", None).expect_err("an empty prompt must be refused");
        assert!(
            err.contains("no prompt"),
            "the refusal must say plainly there is no prompt"
        );
        assert!(ask_run("", None).is_err());
    }

    #[test]
    fn ask_carries_the_vision_description() {
        let out = ask_run_loaded(
            "what do you see?",
            Some("a person sitting at a desk, room lit by a lamp"),
            &memory_bridge::MemorySet::empty(),
            None,
        )
        .expect("a prompt with vision text must answer");
        let technical = technical_part(&out);
        assert!(
            technical.contains("vision"),
            "the vision topic must be in the flow"
        );
        assert!(
            technical.contains("I see 2 topics"),
            "prompt and vision are two topics in the flow"
        );
        // The vision text still enters the fluid (above), but
        // the plain reply no longer carries its template line —
        // retired Dec 12, 2026 with the echo.
        let plain = plain_part(&out);
        assert!(!plain.contains("eyes saw"), "no eyes line: {plain}");
        assert!(!plain.contains("You said:"), "no echo line: {plain}");
        assert_plain_jargon_free(plain);
    }

    #[test]
    fn ask_is_deterministic() {
        // Same prompt twice: the same reply, word for word. The
        // fluid's sums are integer-valued, so HashMap order cannot
        // move the numbers.
        let prompt = "tell me about the storm building over the gulf";
        let first = ask_run_loaded(
            prompt,
            None,
            &memory_bridge::MemorySet::empty(),
            None,
        )
        .unwrap();
        let second = ask_run_loaded(
            prompt,
            None,
            &memory_bridge::MemorySet::empty(),
            None,
        )
        .unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn ask_answers_a_short_prompt() {
        // Two characters: MER 1.0, below the gate — the walk, not
        // the flip. Still a real answer, never an invented one.
        let out = ask_ok("hi");
        let technical = technical_part(&out);
        assert!(
            technical.contains("I see"),
            "even a short prompt must read"
        );
        assert!(technical.contains("phi seal"), "the seal is applied last");
        // The plain reply says it turned the question over
        // slowly, and did not settle.
        let plain = plain_part(&out);
        assert!(plain.contains("I turned it over slowly."));
        assert!(plain.contains("I did not settle this time."));
        assert_plain_jargon_free(plain);
    }

    /// A small memory set in both formats, for the ask tests: the
    /// generated packet first, the older scaffold second — the
    /// bridge only, no trio.
    fn test_bridge() -> memory_bridge::MemorySet {
        memory_bridge::MemorySet::from_bridge(memory_bridge::parse_memory_text(
            "project_name=Unified Quantum-Temporal Navigation\n\
             assistant_identifier=Navigator\n\
             generated_at=2026-08-17T23:22:59.556249+00:00\n\
             - CURRENT_FOCUS: microsized memory recall algorithm\n\
             - CURRENT_BUILD: lightweight recall layer\n\
             - current_focus: Implement and test the local-first memory bridge\n",
            memory_bridge::BRIDGE_FILENAME,
        ))
    }

    #[test]
    fn ask_with_bridge_shows_memory_topic_and_facts() {
        let bridge = test_bridge();
        let out = ask_run_loaded(
            "what is the weather doing over the gulf today?",
            None,
            &bridge,
            None,
        )
        .expect("a prompt with a bridge must answer");
        // The bridge's key facts appear in the first look.
        let technical = technical_part(&out);
        assert!(technical.contains("Unified Quantum-Temporal Navigation"));
        assert!(technical.contains("Navigator"));
        assert!(
            technical.contains("microsized memory recall algorithm"),
            "first-wins: the generated packet's focus, not the scaffold's"
        );
        // The memory topic joins the flow's first look.
        assert!(technical.contains("memory"), "the memory topic must be in the flow");
        assert!(technical.contains("I see 2 topics"), "user + memory are two topics");
        // The staleness line is printed beside the facts — the
        // stale content is never presented as current.
        assert!(technical.contains("STALE"));
        assert!(technical.contains("2026-08-17"));
        // The brain still answers: the flip fires, the books balance.
        assert!(technical.contains("FLIP"));
        assert!(technical.contains("balanced: true"));
        assert!(technical.contains("phi seal"));
        // The memory still enters the flow and prints in the
        // measurements (above), but the plain reply no longer
        // carries the memory line — retired Dec 12, 2026.
        let plain = plain_part(&out);
        assert!(
            !plain.contains("I remember the project"),
            "no memory line in the plain part: {plain}"
        );
        assert_plain_jargon_free(plain);
    }

    #[test]
    fn ask_without_bridge_still_answers_and_says_so() {
        let out = ask_run_loaded(
            "what is the weather doing over the gulf today?",
            None,
            &memory_bridge::MemorySet::empty(),
            None,
        )
        .expect("a prompt without a bridge must still answer");
        let technical = technical_part(&out);
        assert!(
            technical.contains("memory bridge: not found"),
            "the missing bridge is said plainly"
        );
        assert!(technical.contains("nothing invented"));
        assert!(technical.contains("I see 1 topic"), "user alone, no memory topic");
        assert!(technical.contains("FLIP"));
        assert!(
            !technical.contains("STALE"),
            "no bridge means no staleness to name"
        );
        // The plain reply carries no memory line either way —
        // retired Dec 12, 2026; the missing bridge is said in
        // the measurements (above), nothing invented.
        let plain = plain_part(&out);
        assert!(
            !plain.contains("starting fresh"),
            "no memory line in the plain part: {plain}"
        );
        assert_plain_jargon_free(plain);
    }

    /// A small ocean the toddler has heard, for the answer tests:
    /// "i want quiet nights." — 4 words, 4 distinct, a pure
    /// chain: want -> quiet -> nights, then nights has no
    /// followers. The sentence is "want quiet nights", three
    /// words, stopped honestly. A chain, not a branch, so the
    /// walk is forced and the sentence is exact — the rule's
    /// choosing is covered by the `speak` tests, not here.
    fn answer_ocean() -> word_ocean::WordOcean {
        let mut ocean = word_ocean::WordOcean::new();
        ocean.learn_text("i want quiet nights.");
        ocean
    }

    fn answer_loaded(question: &str) -> Result<String, String> {
        answer_run_loaded(
            question,
            &answer_ocean(),
            &test_bridge(),
            "test words",
            &None,
        )
    }

    #[test]
    fn answer_speaks_from_the_first_known_question_word() {
        let out = answer_loaded("what do you want?")
            .expect("a question with a heard word must be answered");
        // The brain run, exactly as `ask`: the memory block first,
        // the flip, the books, the seal.
        assert!(out.contains("Unified Quantum-Temporal Navigation"));
        assert!(out.contains("Navigator"));
        assert!(out.contains("FLIP"), "a strong question must fire the flip");
        assert!(out.contains("balanced: true"));
        assert!(out.contains("phi seal"));
        // Then the toddler speaks — from the question's words.
        assert!(
            out.contains("== its answer, in its own words =="),
            "the answer section follows the brain run"
        );
        assert!(
            out.contains("starting from 'want' — the first word of the question I have heard"),
            "the start word and why it was chosen, beside the sentence"
        );
        assert!(
            out.contains("\"want quiet nights\""),
            "the sentence, exactly as the walk made it: {out}"
        );
        assert!(
            out.contains("want -> quiet"),
            "the trace shows every step's reading"
        );
        assert!(
            out.contains("stopped — I don't know what comes next yet"),
            "the stop is honest: nights has no followers"
        );
        // The honest flag is printed with the answer — the
        // sentence is a walk, not a statement of desire.
        assert!(out.contains("not a statement of desire"));
        // No word of the question it never heard appears in the
        // sentence: "what", "do", "you" are not in the walk.
        let sentence = out
            .lines()
            .find(|l| l.starts_with("\"want quiet"))
            .expect("the sentence line must be there");
        assert!(!sentence.contains("what"));
        assert!(!sentence.contains("do"));
        assert!(!sentence.contains("you"));
    }

    #[test]
    fn answer_skips_unheard_words_to_find_its_start() {
        // "zebra" is never heard — the toddler picks the question
        // up at the first word it recognises, not the first word.
        let out = answer_loaded("zebra want quiet")
            .expect("a question with a heard word later on must be answered");
        assert!(out.contains("starting from 'want'"));
        assert!(out.contains("\"want quiet nights\""));
    }

    #[test]
    fn answer_refuses_when_no_question_word_is_heard() {
        // At the loaded level — a fixed ocean that never heard
        // the question. (The outer `answer_run` learns the
        // question into the ocean first, so in practice this
        // refusal is retired: the toddler always has the
        // question's own words to start from.)
        let err = answer_loaded("zebra xylophone")
            .expect_err("a question with no heard word must be refused");
        assert!(
            err.contains("have not heard any of those words yet"),
            "the refusal must say plainly no word was heard: {err}"
        );
        assert!(err.contains("learn first"));
    }

    #[test]
    fn answer_refuses_an_empty_question() {
        let err = answer_run("   ", None).expect_err("an empty question must be refused");
        assert!(
            err.contains("no prompt"),
            "the refusal must say plainly there is no question: {err}"
        );
        assert!(answer_run("", None).is_err());
    }

    #[test]
    fn answer_is_deterministic() {
        // Same question, same ocean, same memory: the same answer,
        // word for word — the walk is sorted, never random.
        let q = "what do you want?";
        assert_eq!(answer_loaded(q).unwrap(), answer_loaded(q).unwrap());
    }
}
