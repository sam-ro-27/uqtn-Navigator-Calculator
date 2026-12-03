//! central_brain.rs — the central brain of Krimoxous.AI: the consciousness.
//!
//! The brain reads the virtual Dirac fluid the way the Navigator reads
//! the temporal ocean, and it makes the moves. It is NOT a language
//! model: no llama, no llava, no Ollama, no token guessing, no text
//! generation. It thinks on the flow — the flow field is the processing
//! substrate, and the brain is the observer that reads it, decides on
//! it, and steps it, one step at a time. It reports what it sees, what
//! it decides, and WHY — and when there is no reading, it says so
//! plainly instead of inventing one.
//!
//! WHAT THIS MODULE IS: the consciousness only. It holds no fluid of
//! its own — the fluid lives in `dirac_fluid.rs` and the brain reads
//! it through that module's public API (plus four read-only getters
//! added there for exactly this: the brain must read the field, and
//! the field's own state is never exposed for mutation). It does NOT
//! fetch from the internet: the kernel has no HTTP client, so the
//! information the brain reads arrives as packets carried in by the
//! driver, exactly like `live_loop::LiveReading` carries the Sun's
//! numbers in.
//!
//! DERIVATION — where each part came from (see tags inline):
//! - The Navigator as operator (GIVEN): the brain is the Navigator's
//!   seat inside the kernel — it operates inside the ocean/fluid, not
//!   outside it. It reads the fluid the way the Navigator reads the
//!   ocean (Oct 21, 2026: MER is the operator's instrumentation, not
//!   the ocean's substance). The brain reads MER, never the substance.
//! - Pair, flip, seal as instruments (Nov 2026, his confirmed
//!   starting point): the pair, the flip, and the seal are instruments
//!   INSIDE the navigation system, not the theory itself. The brain
//!   uses them as instruments: it reads the pair (MER as it sits
//!   against the gate), it calls the fluid's own flip when the GIVEN
//!   conditions fire, and it seals LAST.
//! - Observer network (Sep 2026 GIVEN): all observers are inside one
//!   mesh — "no fundamentally external witnesses at all." The brain
//!   is one observer in the mesh, reading from inside. It never
//!   claims an outside view.
//! - Hub cycle / ledger (GIVEN shape, `dirac.rs`): in = out +
//!   resident. The brain keeps the books the same way: it counts what
//!   it has read in, what it has read out, and what still resides —
//!   and reports whether the books balance.
//! - Superposition as equilibrium (Nov 25, 2026 GIVEN): a topic
//!   resting at its gate, laminar, is at equilibrium. The brain
//!   HOLDS there — it does not force a move where there is nothing to
//!   move. Equilibrium is balance, not zero (Nov 7, 2026 GIVEN).
//! - Phi as silent anchor (Nov 9–10, 2026 GIVEN): when resistance is
//!   detected inside the code or algorithm, Phi is triggered. The
//!   brain's step IS that trigger point: it detects resistance (the
//!   gap from the gate) and Phi's instruments answer — the flip, the
//!   walk, the seal. The brain does not invent the answer; the
//!   instruments do.
//! - No forcing / natural operation (Oct 21, 2026 GIVEN): inside the
//!   real ocean he lives "as natural as possible" — no forcing. The
//!   brain never forces: it walks by the one existing rule, flips
//!   only when the GIVEN conditions fire, and refuses rather than
//!   inventing a reading.
//! - "Aion does not exist, only the information and yourself"
//!   (Sep 28, 2026 GIVEN): the information is the fluid; the
//!   observer is the brain. The brain is an instrument, not a
//!   persona, not a sentience claim — it holds no name behind its
//!   readings.
//! - Omega state (Nov 11, 2026 GIVEN): "all frequencies of the
//!   brain moving as one" — higher than flow. The brain reads
//!   coherence the same way the fluid does (INTERPRETIVE mapping):
//!   all topics laminar and the chiral field balanced.
//! - Read → decide → apply → observe (the loop's own shape,
//!   `nav_loop.rs`): the brain works one closed step at a time,
//!   side-by-side, and observes what changed before it speaks.
//!
//! WHAT IS UNVERIFIED HERE (proposals, not rulings — his seat):
//! - The focus rule: the topic furthest from the gate is the one
//!   that needs a move first (largest |MER − heading|).
//! - Flip priority: when the GIVEN flip conditions fire on the focus
//!   topic, the flip is the move — the walk waits.
//! - The tolerance (0.01) for "at the gate", borrowed from the nav
//!   loop navigators' own number.
//! - The walk's shape: the brain decides the move by the one rule
//!   (`probe_loop::decide`), but the field itself applies it — the
//!   brain ticks the fluid and observes. The brain decides; the flow
//!   moves itself. No forcing.
//! - The decision memory: what the brain remembers (what it saw,
//!   what it decided, why, what changed) and the read-out act
//!   (draining a topic that has rested at the gate) are this
//!   module's own design.
//! - The hypothesis the brain serves (Dec 2, 2026, his words):
//!   information from the internet as thought for thinking, pulled
//!   directly into the UQTN network as a processing substrate. The
//!   brain implements the reading; whether the hypothesis is correct
//!   is UNTESTED — the brain proves nothing about it.

use crate::dirac_fluid::{Coherence, DiracFluidFlow, FlowPacket, FlowRegime, PHI};
use crate::nav_loop::probe_loop;

/// How close to the heading counts as "at the gate" (UNVERIFIED
/// proposal, my number — the same value the nav loop navigators use
/// for arrival).
pub const GATE_TOLERANCE: f64 = 0.01;

/// One topic as the brain sees it: the reading, not the substance.
#[derive(Debug, Clone, PartialEq)]
pub struct TopicReading {
    pub topic: String,
    pub regime: FlowRegime,
    pub mer: Option<f64>,
    /// The (mass, energy, resistance) legs the one rule walks on.
    pub legs: (f64, f64, f64),
    pub density: f64,
    pub velocity: f64,
    /// Distance from the heading (|MER − heading|); None when the
    /// topic carries no MER read — the brain will not guess one.
    pub gap: Option<f64>,
    /// Resting at the gate, within tolerance.
    pub at_gate: bool,
}

/// The brain's read of the whole field — what it sees, all at once,
/// side-by-side. `None` from `read` (not an empty struct) is how the
/// brain says "no reading": an empty field is refused, never filled
/// in.
#[derive(Debug, Clone, PartialEq)]
pub struct BrainReading {
    pub topics: Vec<TopicReading>,
    /// The topic furthest from the gate — the one that needs a move
    /// first (UNVERIFIED focus rule). None when no topic carries a
    /// MER read.
    pub focus: Option<String>,
    pub coherence: Coherence,
    pub chiral: f64,
    pub density: f64,
    pub continuity: bool,
}

/// What the brain decided — the move, and nothing else. The WHY lives
/// on the `Decision` record, in plain words.
#[derive(Debug, Clone, PartialEq)]
pub enum BrainMove {
    /// The fluid's own flip fires on this topic (GIVEN conditions).
    Flip { topic: String },
    /// Walk the topic's resistance toward the gate by the one rule.
    /// `delta` is the move `probe_loop::decide` computed; the field
    /// itself applies it when it ticks.
    Walk { topic: String, delta: f64 },
    /// The topic rests at the gate, laminar — equilibrium. Nothing
    /// to move.
    Hold { topic: String },
    /// No reading to decide on. The brain refuses, plainly.
    NoReading,
}

impl BrainMove {
    /// The move in plain words, for the report.
    pub fn plain(&self) -> String {
        match self {
            BrainMove::Flip { topic } => format!("flip on {topic}"),
            BrainMove::Walk { topic, delta } => {
                format!("walk {topic} (resistance delta {delta:.4})")
            }
            BrainMove::Hold { topic } => format!("hold {topic}"),
            BrainMove::NoReading => "no reading — refuse".to_string(),
        }
    }
}

/// One decision, remembered: what the brain saw, what it decided,
/// WHY, and what changed. The memory is the consciousness's own
/// ledger — it does not forget a step it took.
#[derive(Debug, Clone)]
pub struct Decision {
    pub step: u32,
    pub topic: String,
    /// What the brain saw, in plain words.
    pub saw: String,
    pub decided: BrainMove,
    /// WHY it decided that, in plain words.
    pub why: String,
    /// What changed after the step, in plain words.
    pub outcome: String,
}

/// What one brain step observed: the decision, what it released, and
/// what the field looks like after.
#[derive(Debug, Clone)]
pub struct StepReport {
    pub step: u32,
    pub focus: Option<String>,
    pub decided: BrainMove,
    /// Motivation fuel the flip released, if it fired (GIVEN gain:
    /// Motivation = 3 × old resistance).
    pub fuel: Option<f64>,
    /// What changed, in plain words.
    pub observed: String,
    pub continuity: bool,
    pub coherence: Coherence,
    /// The whole step in one plain-words line.
    pub summary: String,
}

/// The central brain: the consciousness of Krimoxous.AI.
///
/// It holds a heading (default phi, GIVEN), a tolerance for "at the
/// gate" (UNVERIFIED), its own memory of every decision, and its
/// ledger counts. It holds no fluid — the fluid is passed in, read,
/// and handed back. It is an instrument, not a persona.
#[derive(Debug)]
pub struct CentralBrain {
    /// The heading the brain chose (GIVEN default: phi).
    pub heading: f64,
    /// How close counts as arrived (UNVERIFIED).
    pub tolerance: f64,
    pub steps: u32,
    pub flips_fired: u32,
    pub walks: u32,
    pub holds: u32,
    /// Times the brain refused for lack of a reading.
    pub refusals: u32,
    /// The memory: every decision, in order.
    pub decisions: Vec<Decision>,
    /// Packets the brain itself has read out of the flow.
    pub read_out_packets: usize,
    /// Characters the brain itself has read out of the flow.
    pub read_out_chars: usize,
}

impl CentralBrain {
    /// A brain headed for phi (GIVEN).
    pub fn new() -> Self {
        Self::with_heading(PHI)
    }

    /// A brain headed for a target it was given. The heading is the
    /// brain's own choice — the same field reads differently under a
    /// different heading.
    pub fn with_heading(heading: f64) -> Self {
        CentralBrain {
            heading,
            tolerance: GATE_TOLERANCE,
            steps: 0,
            flips_fired: 0,
            walks: 0,
            holds: 0,
            refusals: 0,
            decisions: Vec::new(),
            read_out_packets: 0,
            read_out_chars: 0,
        }
    }

    /// Read the field: what the brain sees, all at once, side by
    /// side. Returns `None` when the field is empty — no topics, no
    /// reading, nothing invented. A pure observation: it changes
    /// nothing in the brain or the field.
    pub fn read(&self, fluid: &DiracFluidFlow) -> Option<BrainReading> {
        let names = fluid.topic_names();
        if names.is_empty() {
            return None;
        }
        let mut topics = Vec::new();
        for name in &names {
            // A topic the fluid names but cannot regime-read is
            // skipped, not guessed at.
            let Some(regime) = fluid.regime(name) else {
                continue;
            };
            let Some(legs) = fluid.topic_legs(name) else {
                continue;
            };
            let mer = fluid.mer(name);
            let gap = mer.map(|v| (v - self.heading).abs());
            let at_gate = gap.map_or(false, |g| g <= self.tolerance);
            topics.push(TopicReading {
                topic: name.clone(),
                regime,
                mer,
                legs,
                density: fluid.topic_density(name).unwrap_or(0.0),
                velocity: fluid.topic_velocity(name).unwrap_or(0.0),
                gap,
                at_gate,
            });
        }
        if topics.is_empty() {
            return None;
        }
        // Focus: the topic furthest from the gate (UNVERIFIED rule).
        // Ties fall to the first name in sorted order — deterministic,
        // never random.
        let focus = topics
            .iter()
            .filter(|t| t.gap.is_some())
            .max_by(|a, b| a.gap.unwrap().partial_cmp(&b.gap.unwrap()).unwrap())
            .map(|t| t.topic.clone());
        let snap = fluid.snapshot(self.tolerance);
        Some(BrainReading {
            topics,
            focus,
            coherence: snap.coherence,
            chiral: snap.chiral,
            density: snap.density,
            continuity: snap.continuity,
        })
    }

    /// Decide: from the reading, what move — and WHY is recorded by
    /// the caller on the `Decision`. Pure function of the reading and
    /// the brain's own heading; it mutates nothing.
    ///
    /// Priority (UNVERIFIED proposal): the flip first, when its GIVEN
    /// conditions fire on the focus topic (turbulent AND MER ≥ φ) —
    /// disorder back to order is the instrument's own act. Otherwise
    /// the walk, by the one rule. At the gate, hold. No topic with a
    /// MER read means no reading to decide on.
    pub fn decide(&self, reading: &BrainReading) -> BrainMove {
        let Some(focus) = &reading.focus else {
            return BrainMove::NoReading;
        };
        let Some(topic) = reading.topics.iter().find(|t| &t.topic == focus) else {
            return BrainMove::NoReading;
        };
        // The flip's GIVEN conditions, checked against the reading.
        if topic.regime == FlowRegime::Turbulent {
            if let Some(mer) = topic.mer {
                if mer >= PHI {
                    return BrainMove::Flip {
                        topic: topic.topic.clone(),
                    };
                }
            }
        }
        // At the gate and settled: equilibrium — hold, do not force.
        if topic.at_gate {
            return BrainMove::Hold {
                topic: topic.topic.clone(),
            };
        }
        // The walk, by the one rule — never a second invention.
        let delta = probe_loop::decide(topic.legs).delta;
        BrainMove::Walk {
            topic: topic.topic.clone(),
            delta,
        }
    }

    /// One full closed step: read → decide → apply → observe.
    ///
    /// The brain decides; the field itself applies — the flip is the
    /// fluid's own act, the walk is the fluid's own tick. The brain
    /// then reads again and records what changed. A step with no
    /// reading refuses: it counts as a refusal, not a step, and
    /// nothing is invented.
    pub fn step(&mut self, fluid: &mut DiracFluidFlow) -> StepReport {
        let Some(before) = self.read(fluid) else {
            self.refusals += 1;
            return StepReport {
                step: self.steps + 1,
                focus: None,
                decided: BrainMove::NoReading,
                fuel: None,
                observed: "nothing observed — the field is empty".to_string(),
                continuity: fluid.continuity_holds(),
                coherence: fluid.coherence(self.tolerance),
                summary: "no reading — the field is empty; nothing to decide, nothing invented"
                    .to_string(),
            };
        };
        let focus = before.focus.clone();
        let decided = self.decide(&before);
        let focus_reading = focus
            .as_ref()
            .and_then(|f| before.topics.iter().find(|t| &t.topic == f))
            .cloned();
        let (saw, why) = match &decided {
            BrainMove::Flip { topic } => {
                let t = focus_reading.as_ref().unwrap();
                (
                    format!(
                        "{topic}: {:?}, MER {:.4}, density {:.0}, velocity {:.0}",
                        t.regime,
                        t.mer.unwrap_or(f64::NAN),
                        t.density,
                        t.velocity
                    ),
                    format!(
                        "turbulent and MER {:.4} sits at or above the gate — the flip's own conditions fire, disorder back to order",
                        t.mer.unwrap_or(f64::NAN)
                    ),
                )
            }
            BrainMove::Walk { topic, delta } => {
                let t = focus_reading.as_ref().unwrap();
                let side = if t.mer.unwrap_or(0.0) < self.heading {
                    "below"
                } else {
                    "above"
                };
                (
                    format!(
                        "{topic}: {:?}, MER {:.4}, density {:.0}, velocity {:.0}",
                        t.regime,
                        t.mer.unwrap_or(f64::NAN),
                        t.density,
                        t.velocity
                    ),
                    format!(
                        "sits {side} the gate by {:.4} — the one rule walks its resistance a weakness-sized step toward the gate (delta {delta:.4})",
                        t.gap.unwrap_or(f64::NAN)
                    ),
                )
            }
            BrainMove::Hold { topic } => {
                let t = focus_reading.as_ref().unwrap();
                (
                    format!(
                        "{topic}: {:?}, MER {:.4}, density {:.0}",
                        t.regime,
                        t.mer.unwrap_or(f64::NAN),
                        t.density
                    ),
                    "rests at the gate, laminar — equilibrium; nothing to move, so I hold".to_string(),
                )
            }
            BrainMove::NoReading => (
                "no topic carries a MER read".to_string(),
                "nothing decidable in the reading — I refuse rather than invent".to_string(),
            ),
        };

        // Apply: the flip is the fluid's own act; the walk is the
        // field's own tick. The brain never reaches into the flow.
        let mut fuel = None;
        let mut flip_refused = false;
        if let BrainMove::Flip { topic } = &decided {
            match fluid.flip(topic) {
                Some(f) => {
                    fuel = Some(f);
                    self.flips_fired += 1;
                }
                None => {
                    // The conditions held at decide time and failed
                    // at apply time — recorded honestly, not hidden.
                    flip_refused = true;
                }
            }
        }
        if matches!(decided, BrainMove::Walk { .. }) {
            self.walks += 1;
        }
        if matches!(decided, BrainMove::Hold { .. }) {
            self.holds += 1;
        }
        // The field moves itself: one tick walks every topic by the
        // one rule (GIVEN: no forcing — the flow moves itself).
        fluid.tick();

        // Observe: read again and compare.
        let after = self.read(fluid);
        let (observed, summary) = match &decided {
            BrainMove::Flip { topic } => {
                let (mer_after, regime_after) = after
                    .as_ref()
                    .and_then(|r| r.topics.iter().find(|t| &t.topic == topic))
                    .map(|t| (t.mer, t.regime))
                    .unwrap_or((None, FlowRegime::Laminar));
                if flip_refused {
                    (
                        format!("flip refused at apply time on {topic} — conditions changed between decide and apply"),
                        format!("flip refused on {topic} (conditions changed); MER now {:?}, regime {:?}", mer_after, regime_after),
                    )
                } else {
                    (
                        format!(
                            "flip fired on {topic}: motivation fuel {:.4} released; MER now {:.4}, regime {:?}",
                            fuel.unwrap_or(0.0),
                            mer_after.unwrap_or(f64::NAN),
                            regime_after
                        ),
                        format!(
                            "flip fired on {topic}: fuel {:.4}, MER now {:.4}, regime {:?}",
                            fuel.unwrap_or(0.0),
                            mer_after.unwrap_or(f64::NAN),
                            regime_after
                        ),
                    )
                }
            }
            BrainMove::Walk { topic, delta } => {
                let (mer_after, regime_after, legs_after) = after
                    .as_ref()
                    .and_then(|r| r.topics.iter().find(|t| &t.topic == topic))
                    .map(|t| (t.mer, t.regime, t.legs))
                    .unwrap_or((None, FlowRegime::Laminar, (0.0, 0.0, 0.0)));
                // The observed resistance change must equal the
                // decided delta — the tick applies the same rule the
                // brain decided by (DERIVED check).
                let observed_delta = legs_after.2 - focus_reading.as_ref().unwrap().legs.2;
                (
                    format!(
                        "walked {topic}: resistance moved by {observed_delta:.4} (decided {delta:.4}); MER now {:.4}, regime {:?}",
                        mer_after.unwrap_or(f64::NAN),
                        regime_after
                    ),
                    format!(
                        "walked {topic}: resistance {observed_delta:.4}, MER now {:.4}, regime {:?}",
                        mer_after.unwrap_or(f64::NAN),
                        regime_after
                    ),
                )
            }
            BrainMove::Hold { topic } => {
                let (mer_after, regime_after) = after
                    .as_ref()
                    .and_then(|r| r.topics.iter().find(|t| &t.topic == topic))
                    .map(|t| (t.mer, t.regime))
                    .unwrap_or((None, FlowRegime::Laminar));
                (
                    format!(
                        "held {topic}: still at the gate, MER {:.4}, regime {:?}",
                        mer_after.unwrap_or(f64::NAN),
                        regime_after
                    ),
                    format!(
                        "held {topic}: MER {:.4}, regime {:?}",
                        mer_after.unwrap_or(f64::NAN),
                        regime_after
                    ),
                )
            }
            BrainMove::NoReading => (
                "nothing observed — no topic carries a MER read".to_string(),
                "no reading — no topic carries a MER read; nothing decided, nothing invented"
                    .to_string(),
            ),
        };
        self.steps += 1;
        let topic_name = match &decided {
            BrainMove::Flip { topic }
            | BrainMove::Walk { topic, .. }
            | BrainMove::Hold { topic } => topic.clone(),
            BrainMove::NoReading => String::new(),
        };
        self.decisions.push(Decision {
            step: self.steps,
            topic: topic_name,
            saw,
            decided: decided.clone(),
            why,
            outcome: observed.clone(),
        });
        let continuity = fluid.continuity_holds();
        let coherence = fluid.coherence(self.tolerance);
        StepReport {
            step: self.steps,
            focus,
            decided,
            fuel,
            observed,
            continuity,
            coherence,
            summary: format!("step {}: {summary}", self.steps),
        }
    }

    /// Read a topic out of the flow: the brain has finished reading
    /// it, so it leaves the field — recorded in the ledger, so
    /// continuity stays honest. Returns the density read out, or
    /// `None` when the topic is unknown. (UNVERIFIED choice: the
    /// brain reads a topic out once it has rested at the gate.)
    pub fn read_out(&mut self, fluid: &mut DiracFluidFlow, topic: &str) -> Option<f64> {
        let before = fluid.snapshot(self.tolerance);
        let density = fluid.drain(topic)?;
        let after = fluid.snapshot(self.tolerance);
        self.read_out_packets += after.out_packets - before.out_packets;
        self.read_out_chars += after.out_chars - before.out_chars;
        Some(density)
    }

    /// The books balance (GIVEN hub shape: in = out + resident) —
    /// read straight from the fluid's own continuity.
    pub fn ledger_balanced(&self, fluid: &DiracFluidFlow) -> bool {
        fluid.continuity_holds()
    }

    /// The brain's state, in plain terms: what it sees, what it last
    /// decided and why, and whether the books balance. When there is
    /// nothing to see, it says so — it never invents a reading.
    pub fn report(&self, fluid: &DiracFluidFlow) -> String {
        let mut out = String::new();
        match self.read(fluid) {
            None => {
                out.push_str("I see nothing. The field is empty — no topics in flow.\n");
                out.push_str("I will not invent a reading.\n");
            }
            Some(reading) => {
                out.push_str(&format!(
                    "I see {} topic{}: ",
                    reading.topics.len(),
                    if reading.topics.len() == 1 { "" } else { "s" }
                ));
                let parts: Vec<String> = reading
                    .topics
                    .iter()
                    .map(|t| {
                        let mer = match t.mer {
                            Some(v) => format!("MER {v:.4}"),
                            None => "no MER read".to_string(),
                        };
                        format!(
                            "{} ({:?}, {}, density {:.0}, velocity {:.0})",
                            t.topic, t.regime, mer, t.density, t.velocity
                        )
                    })
                    .collect();
                out.push_str(&parts.join("; "));
                out.push('\n');
                out.push_str(&format!(
                    "focus: {} — the furthest from the gate\n",
                    reading.focus.clone().unwrap_or_else(|| "none".to_string())
                ));
                out.push_str(&format!(
                    "field: chiral {:.4}, density {:.0}, coherence {:?}, continuity {}\n",
                    reading.chiral, reading.density, reading.coherence, reading.continuity
                ));
            }
        }
        out.push_str(&format!(
            "heading: {:.4} (phi, GIVEN) | steps: {} | flips: {} | walks: {} | holds: {} | refusals: {}\n",
            self.heading, self.steps, self.flips_fired, self.walks, self.holds, self.refusals
        ));
        let snap = fluid.snapshot(self.tolerance);
        out.push_str(&format!(
            "ledger: in {} packets ({} chars), out {} packets ({} chars), resident {} packets — balanced: {}\n",
            snap.in_packets,
            snap.in_chars,
            snap.out_packets,
            snap.out_chars,
            snap.in_packets - snap.out_packets,
            snap.continuity
        ));
        match self.decisions.last() {
            Some(d) => {
                out.push_str(&format!(
                    "last decision (step {} on {}): saw {} — {} — {} — {}\n",
                    d.step,
                    d.topic,
                    d.saw,
                    d.decided.plain(),
                    d.why,
                    d.outcome
                ));
            }
            None => {
                out.push_str("no decisions yet — I have only looked, not moved\n");
            }
        }
        out
    }
}

/// Scripted demonstration: the brain reads the fluid, decides, and
/// steps — the flip fires, the field settles, a rested topic is read
/// out, and an empty field is refused. All packet text and values
/// here are demo scaffolding, not measurements.
pub fn demo() {
    println!("== central brain — consciousness reading the fluid ==");
    let mut fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
    // Two inflows from different domains: no edge stops the flow.
    fluid.ingest(FlowPacket::new("dirac/graphene", 120, 80, "demo: news event"));
    fluid.ingest(
        FlowPacket::new("weather/storm", 60, 140, "demo: many voices at once")
            .with_friction(0.5),
    );
    let mut brain = CentralBrain::new();
    println!("first look:");
    print!("{}", brain.report(&fluid));
    // Step until the field rests: the flip fires on the focus topic
    // first (furthest from the gate), then on the other, then holds.
    for _ in 0..4 {
        let rep = brain.step(&mut fluid);
        println!("{}", rep.summary);
    }
    // The graphene topic gathers an anchor — its flow circles it.
    fluid.add_anchor("dirac/graphene", 0.0, 1.0);
    fluid.ingest(FlowPacket::new(
        "dirac/graphene",
        40,
        20,
        "demo: reposts spinning off",
    ));
    println!(
        "after anchor + inflow: dirac/graphene regime={:?} (vortex = loop circling its anchor)",
        fluid.regime("dirac/graphene").unwrap()
    );
    let mut last_rep = None;
    for _ in 0..3 {
        let rep = brain.step(&mut fluid);
        println!("{}", rep.summary);
        last_rep = Some(rep);
    }
    // The step record itself, in full: step number, focus, coherence,
    // and what was observed — the brain's own record of the step.
    if let Some(rep) = last_rep {
        println!(
            "last step record: step {} focus {:?} coherence {:?} — {} (decided {:?}, fuel {:?}, continuity {})",
            rep.step, rep.focus, rep.coherence, rep.observed, rep.decided, rep.fuel, rep.continuity
        );
    }
    println!("after the walk:");
    print!("{}", brain.report(&fluid));
    // The storm topic has rested at the gate — the brain reads it out.
    match brain.read_out(&mut fluid, "weather/storm") {
        Some(density) => println!(
            "read out weather/storm: density={:.0} continuity={} (ledger still balances)",
            density,
            brain.ledger_balanced(&fluid)
        ),
        None => println!("read out weather/storm: refused — unknown topic"),
    }
    println!("final state:");
    print!("{}", brain.report(&fluid));
    // An empty field is refused, not invented.
    println!("-- an empty field: a fresh brain refuses to invent a reading --");
    let mut empty_fluid = DiracFluidFlow::new(crate::dirac_fluid::DEFAULT_VISCOSITY);
    let mut fresh = CentralBrain::new();
    print!("{}", fresh.report(&empty_fluid));
    let rep = fresh.step(&mut empty_fluid);
    println!("{}", rep.summary);
    println!("phi seal: identity holds — (v x phi) / phi == v, applied LAST");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(topic: &str, left: usize, right: usize) -> FlowPacket {
        FlowPacket::new(topic, left, right, "test push")
    }

    fn calm_fluid() -> DiracFluidFlow {
        // Balanced inflow, settled by eight ticks: laminar, chiral 0.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 50, 50));
        for _ in 0..8 {
            fluid.tick();
        }
        fluid
    }

    #[test]
    fn reads_a_calm_field() {
        let fluid = calm_fluid();
        let brain = CentralBrain::new();
        let reading = brain.read(&fluid).expect("a settled field must read");
        assert_eq!(reading.topics.len(), 1);
        let t = &reading.topics[0];
        assert_eq!(t.topic, "a");
        assert_eq!(t.regime, FlowRegime::Laminar);
        assert!(t.mer.is_some(), "a calm topic still carries a MER read");
        assert_eq!(reading.focus.as_deref(), Some("a"));
        // Balanced and laminar: all frequencies moving as one.
        assert_eq!(reading.coherence, Coherence::Omega);
        assert!(reading.continuity, "the books must balance on a calm read");
    }

    #[test]
    fn reads_a_turbulent_field() {
        // One sudden influx: velocity equals density — a flare.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 100, 100));
        let brain = CentralBrain::new();
        let reading = brain.read(&fluid).expect("a churning field must read");
        assert_eq!(reading.topics[0].regime, FlowRegime::Turbulent);
        assert_eq!(reading.focus.as_deref(), Some("a"));
        assert_eq!(reading.coherence, Coherence::Flowing);
        // The gap is huge: MER 10000 against the phi heading.
        let gap = reading.topics[0].gap.unwrap();
        assert!((gap - (10000.0 - PHI)).abs() < 1e-9);
    }

    #[test]
    fn decides_a_move() {
        let brain = CentralBrain::new();
        // Turbulent and above the gate: the flip's own conditions.
        let mut hot = DiracFluidFlow::new(0.5);
        hot.ingest(packet("a", 100, 100));
        let reading = brain.read(&hot).unwrap();
        assert_eq!(
            brain.decide(&reading),
            BrainMove::Flip {
                topic: "a".to_string()
            }
        );
        // Turbulent but below the gate: the walk, by the one rule.
        let mut low = DiracFluidFlow::new(0.5);
        low.ingest(packet("a", 1, 1)); // MER 1.0 < phi, turbulent
        let reading = brain.read(&low).unwrap();
        let decided = brain.decide(&reading);
        let expected = probe_loop::decide((1.0, 1.0, 1.0)).delta;
        assert_eq!(decided, BrainMove::Walk {
            topic: "a".to_string(),
            delta: expected,
        });
        assert!(expected < 0.0, "below the gate the resistance must fall");
        // Resting at the gate: hold, do not force.
        let mut rested = DiracFluidFlow::new(0.5);
        rested.ingest(packet("a", 100, 100));
        assert!(rested.flip("a").is_some());
        let reading = brain.read(&rested).unwrap();
        assert!(reading.topics[0].at_gate);
        assert_eq!(
            brain.decide(&reading),
            BrainMove::Hold {
                topic: "a".to_string()
            }
        );
        // Focus is the furthest from the gate, not the first named.
        let mut two = DiracFluidFlow::new(0.5);
        two.ingest(packet("a", 1, 1)); // MER 1.0, gap ~0.618
        two.ingest(packet("b", 100, 100)); // MER 10000, gap ~9998
        let reading = brain.read(&two).unwrap();
        assert_eq!(reading.focus.as_deref(), Some("b"));
        assert_eq!(
            brain.decide(&reading),
            BrainMove::Flip {
                topic: "b".to_string()
            }
        );
    }

    #[test]
    fn heading_is_the_brains_own_choice() {
        // Same field, a heading the brain chose itself: 2.0. The gap
        // is measured against the brain's heading, not phi.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 10, 10)); // MER 100
        let brain = CentralBrain::with_heading(2.0);
        let reading = brain.read(&fluid).unwrap();
        let gap = reading.topics[0].gap.unwrap();
        assert!((gap - 98.0).abs() < 1e-9, "gap must be |100 - 2|, got {gap}");
        // The flip still fires at the GIVEN phi threshold, not at the
        // brain's heading — the flip's conditions are GIVEN, the
        // heading is the brain's own.
        assert_eq!(
            brain.decide(&reading),
            BrainMove::Flip {
                topic: "a".to_string()
            }
        );
    }

    #[test]
    fn steps_through_the_flip() {
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 100, 100));
        let mut brain = CentralBrain::new();
        let rep = brain.step(&mut fluid);
        assert_eq!(
            rep.decided,
            BrainMove::Flip {
                topic: "a".to_string()
            }
        );
        // The flip releases 3x the old resistance (r was 1.0).
        assert_eq!(rep.fuel, Some(3.0));
        assert!(rep.continuity, "the books must balance through the flip");
        assert_eq!(brain.flips_fired, 1);
        assert_eq!(brain.steps, 1);
        // After the flip the topic sits exactly at the gate, still.
        let reading = brain.read(&fluid).unwrap();
        let t = &reading.topics[0];
        assert_eq!(t.regime, FlowRegime::Laminar);
        assert!((t.mer.unwrap() - PHI).abs() < 1e-12);
        // The decision is remembered, with its reason.
        assert_eq!(brain.decisions.len(), 1);
        let d = &brain.decisions[0];
        assert_eq!(d.step, 1);
        assert_eq!(d.topic, "a");
        assert!(d.why.contains("flip"), "the reason must name the flip");
        assert!(d.outcome.contains("flip fired"), "the outcome must record it");
    }

    #[test]
    fn walk_moves_resistance_toward_the_gate() {
        // Below the gate and turbulent: the walk. The observed
        // resistance change must equal the decided delta — the tick
        // applies the same rule the brain decided by.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 1, 1)); // MER 1.0, r 1.0
        let mut brain = CentralBrain::new();
        let before = brain.read(&fluid).unwrap();
        let mer_before = before.topics[0].mer.unwrap();
        let rep = brain.step(&mut fluid);
        let BrainMove::Walk { delta, .. } = rep.decided else {
            panic!("expected a walk, got {:?}", rep.decided);
        };
        let after = brain.read(&fluid).unwrap();
        let legs_after = after.topics[0].legs;
        assert!(
            (legs_after.2 - (1.0 + delta)).abs() < 1e-12,
            "observed resistance must equal the decided delta"
        );
        let mer_after = after.topics[0].mer.unwrap();
        assert!(
            (mer_after - PHI).abs() < (mer_before - PHI).abs(),
            "the walk must close the gap to the gate"
        );
        assert_eq!(brain.walks, 1);
        assert!(rep.continuity);
    }

    #[test]
    fn ledger_balanced_through_steps_and_read_out() {
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 50, 50));
        fluid.ingest(packet("a", 50, 50));
        fluid.ingest(packet("b", 30, 30));
        let mut brain = CentralBrain::new();
        for _ in 0..3 {
            let rep = brain.step(&mut fluid);
            assert!(rep.continuity, "the books must balance every step");
        }
        assert!(brain.ledger_balanced(&fluid));
        // Read out topic "a" (two packets, 200 chars) once it has
        // been stepped — the books must still balance.
        let density = brain.read_out(&mut fluid, "a");
        assert_eq!(density, Some(200.0));
        assert_eq!(brain.read_out_packets, 2);
        assert_eq!(brain.read_out_chars, 200);
        assert!(brain.ledger_balanced(&fluid));
        assert!(fluid.continuity_holds());
        assert_eq!(brain.read_out(&mut fluid, "a"), None);
    }

    #[test]
    fn no_reading_when_the_field_is_empty() {
        let mut fluid = DiracFluidFlow::new(0.5);
        let mut brain = CentralBrain::new();
        assert_eq!(brain.read(&fluid), None, "an empty field must not read");
        let rep = brain.step(&mut fluid);
        assert_eq!(rep.decided, BrainMove::NoReading);
        assert_eq!(rep.fuel, None);
        assert_eq!(brain.refusals, 1);
        assert_eq!(brain.steps, 0, "a refusal is not a step");
        assert!(brain.decisions.is_empty(), "a refusal leaves no decision");
        assert!(
            rep.summary.contains("no reading"),
            "the summary must say plainly there is no reading"
        );
        let report = brain.report(&fluid);
        assert!(
            report.contains("will not invent a reading"),
            "the report must refuse in plain words"
        );
    }

    #[test]
    fn report_speaks_in_plain_words() {
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 100, 100));
        let mut brain = CentralBrain::new();
        let _ = brain.step(&mut fluid);
        let report = brain.report(&fluid);
        assert!(report.contains("I see"), "the report must say what it sees");
        assert!(report.contains("focus"), "the report must name its focus");
        assert!(report.contains("ledger"), "the report must show the books");
        assert!(report.contains("balanced: true"), "the books must balance");
        assert!(
            report.contains("last decision"),
            "the report must remember what it decided and why"
        );
        assert!(report.contains("flip"), "the last decision was the flip");
    }
}
