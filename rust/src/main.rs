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
            println!("usage: <no args> (kernel demo) | demo | mer <m> <e> <r> | state [env emo ment phys res] | coherence <mer> | motivation <r> [--absent] [--stale <lift>] | routes | vision-demo | vision-stdin | vision-dir <dir> | gateway-brief | gateway-demo | dirac-demo | fluid-demo | brain-demo | engine-demo | four-legs [env emo ment phys res] | framework | daemons | open-items | side-by-side | vessel-demo | live-claim <flux_now> <flux_peak_24h> <run_ts> <window_close>");
        }
        other => {
            eprintln!("unknown subcommand: {} (try: help)", other);
            std::process::exit(2);
        }
    }
}
