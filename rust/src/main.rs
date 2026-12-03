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
fn ask_run(prompt: &str, vision: Option<&str>) -> Result<String, String> {
    ask_run_loaded(prompt, vision, &memory_bridge::load_bridge_for_run())
}

/// `ask` with the bridge already loaded — the testable half: the
/// bridge enters the fluid as packets under topic "memory", and
/// its key facts appear in the first look, with the staleness
/// line beside them. A missing bridge is one honest line, and the
/// brain still answers from the prompt and the vision.
fn ask_run_loaded(
    prompt: &str,
    vision: Option<&str>,
    bridge: &memory_bridge::BridgeLoad,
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
    let mut out = String::new();
    out.push_str("== Krimoxous.AI — the new system answers ==\n");
    out.push_str("first look:\n");
    // The bridge enters the flow here, before the brain reads it:
    // the memory topic joins the first look, and the key facts
    // print with their staleness line — never as the present.
    out.push_str(&memory_bridge::memory_block(bridge, &mut fluid));
    out.push_str(&brain.report(&fluid));
    let mut holds_in_a_row = 0;
    for _ in 0..7 {
        let rep = engine.cycle(&mut brain, &mut fluid);
        out.push_str(&rep.summary);
        out.push('\n');
        if matches!(rep.decided, central_brain::BrainMove::Hold { .. }) {
            holds_in_a_row += 1;
            if holds_in_a_row >= 2 {
                break;
            }
        } else {
            holds_in_a_row = 0;
        }
    }
    out.push_str("final state:\n");
    out.push_str(&brain.report(&fluid));
    out.push_str(&engine.report());
    out.push_str("phi seal: identity holds — (v x phi) / phi == v, applied LAST\n");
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
                    // remembers across runs: load the saved map
                    // first and merge this run's words into it. A
                    // saved map that exists but cannot be read
                    // stops the learn rather than being overwritten
                    // — the toddler's memory is not destroyed
                    // silently.
                    let save_path = memory_bridge::word_memory_path_for_save();
                    let mut saved_ocean;
                    let mut sources: Vec<String>;
                    match memory_bridge::find_word_memory() {
                        Some(existing) => {
                            match memory_bridge::load_word_memory(&existing) {
                                Ok((o, load)) => {
                                    saved_ocean = o;
                                    sources = load.sources;
                                }
                                Err(e) => {
                                    eprintln!("learn: existing word memory at {} could not be read ({e}) — refusing to overwrite it; this run's words were heard but NOT saved", existing.display());
                                    std::process::exit(1);
                                }
                            }
                        }
                        None => {
                            saved_ocean = word_ocean::WordOcean::new();
                            sources = Vec::new();
                        }
                    }
                    saved_ocean.learn_words(&words);
                    if !sources.iter().any(|s| s == url) {
                        sources.push(url.to_string());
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
            // The bridge enters here too, as the memory topic —
            // printed before the sentence, with its staleness
            // line, so the brain speaks from what it remembers.
            let mut fluid = dirac_fluid::DiracFluidFlow::new(dirac_fluid::DEFAULT_VISCOSITY);
            let bridge = memory_bridge::load_bridge_for_run();
            print!("{}", memory_bridge::memory_block(&bridge, &mut fluid));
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
            // memory — what the brain remembers: the bridge facts
            // with their staleness line, and the toddler's word
            // memory. Read-only: nothing here rewrites the bridge
            // or the word memory.
            let bridge = memory_bridge::load_bridge_for_run();
            let mut fluid = dirac_fluid::DiracFluidFlow::new(dirac_fluid::DEFAULT_VISCOSITY);
            print!("{}", memory_bridge::memory_block(&bridge, &mut fluid));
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
                    }
                    Err(e) => println!(
                        "word memory: {} exists but could not be read ({e})",
                        p.display()
                    ),
                },
                None => println!("word memory: none yet — run `learn <url>` and the toddler will remember"),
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
            println!("usage: <no args> (kernel demo) | demo | mer <m> <e> <r> | state [env emo ment phys res] | coherence <mer> | motivation <r> [--absent] [--stale <lift>] | routes | vision-demo | vision-stdin | vision-dir <dir> | gateway-brief | gateway-demo | dirac-demo | fluid-demo | brain-demo | engine-demo | toddler-demo | learn <url> | speak <topic> [--from <url>] | memory | ask <prompt> [--vision <text>] | four-legs [env emo ment phys res] | framework | daemons | open-items | side-by-side | vessel-demo | live-claim <flux_now> <flux_peak_24h> <run_ts> <window_close>");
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
        ask_run(prompt, None).expect("a real prompt must answer")
    }

    #[test]
    fn ask_answers_in_plain_words() {
        // A strong prompt: MER far above the gate, so the flip fires.
        let out = ask_ok("what is the weather doing over the gulf today?");
        assert!(out.contains("I see"), "the reply must say what the brain sees");
        assert!(out.contains("FLIP"), "a strong prompt must fire the flip");
        assert!(out.contains("ledger"), "the reply must show the books");
        assert!(
            out.contains("balanced: true"),
            "the books must balance"
        );
        assert!(
            out.contains("position:"),
            "the reply must carry the voyage line"
        );
        assert!(out.contains("phi seal"), "the seal is applied last");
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
        let out = ask_run(
            "what do you see?",
            Some("a person sitting at a desk, room lit by a lamp"),
        )
        .expect("a prompt with vision text must answer");
        assert!(
            out.contains("vision"),
            "the vision topic must be in the flow"
        );
        assert!(
            out.contains("I see 2 topics"),
            "prompt and vision are two topics in the flow"
        );
    }

    #[test]
    fn ask_is_deterministic() {
        // Same prompt twice: the same reply, word for word. The
        // fluid's sums are integer-valued, so HashMap order cannot
        // move the numbers.
        let prompt = "tell me about the storm building over the gulf";
        assert_eq!(
            ask_run(prompt, None).unwrap(),
            ask_run(prompt, None).unwrap()
        );
    }

    #[test]
    fn ask_answers_a_short_prompt() {
        // Two characters: MER 1.0, below the gate — the walk, not
        // the flip. Still a real answer, never an invented one.
        let out = ask_ok("hi");
        assert!(out.contains("I see"), "even a short prompt must read");
        assert!(out.contains("phi seal"), "the seal is applied last");
    }

    /// A small bridge in both formats, for the ask tests: the
    /// generated packet first, the older scaffold second.
    fn test_bridge() -> memory_bridge::MemoryBridge {
        memory_bridge::parse_bridge_text(
            "project_name=Unified Quantum-Temporal Navigation\n\
             assistant_identifier=Navigator\n\
             generated_at=2026-08-17T23:22:59.556249+00:00\n\
             - CURRENT_FOCUS: microsized memory recall algorithm\n\
             - CURRENT_BUILD: lightweight recall layer\n\
             - current_focus: Implement and test the local-first memory bridge\n",
        )
    }

    #[test]
    fn ask_with_bridge_shows_memory_topic_and_facts() {
        let bridge = memory_bridge::BridgeLoad::Found(test_bridge());
        let out = ask_run_loaded("what is the weather doing over the gulf today?", None, &bridge)
            .expect("a prompt with a bridge must answer");
        // The bridge's key facts appear in the first look.
        assert!(out.contains("Unified Quantum-Temporal Navigation"));
        assert!(out.contains("Navigator"));
        assert!(
            out.contains("microsized memory recall algorithm"),
            "first-wins: the generated packet's focus, not the scaffold's"
        );
        // The memory topic joins the flow's first look.
        assert!(out.contains("memory"), "the memory topic must be in the flow");
        assert!(out.contains("I see 2 topics"), "user + memory are two topics");
        // The staleness line is printed beside the facts — the
        // stale content is never presented as current.
        assert!(out.contains("STALE"));
        assert!(out.contains("2026-08-17"));
        // The brain still answers: the flip fires, the books balance.
        assert!(out.contains("FLIP"));
        assert!(out.contains("balanced: true"));
        assert!(out.contains("phi seal"));
    }

    #[test]
    fn ask_without_bridge_still_answers_and_says_so() {
        let out = ask_run_loaded(
            "what is the weather doing over the gulf today?",
            None,
            &memory_bridge::BridgeLoad::NotFound,
        )
        .expect("a prompt without a bridge must still answer");
        assert!(
            out.contains("memory bridge: not found"),
            "the missing bridge is said plainly"
        );
        assert!(out.contains("nothing invented"));
        assert!(out.contains("I see 1 topic"), "user alone, no memory topic");
        assert!(out.contains("FLIP"));
        assert!(!out.contains("STALE"), "no bridge means no staleness to name");
    }
}
