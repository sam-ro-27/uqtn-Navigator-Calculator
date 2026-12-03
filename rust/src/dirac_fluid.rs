//! dirac_fluid.rs — the virtual Dirac fluid: the internet as flow.
//!
//! The internet is not a set of boxes to open one at a time, and not a
//! straight pipe from A to B. It is a fluid the Navigator enters and
//! follows: navigation as flow, not stations (Oct 30, 2026, his words
//! as corrected — "Dirac, not direct"). The central brain reads this
//! fluid the way a brain moves information: the inflow is
//! thought-material, the flow field is the processing substrate, and
//! the brain thinks on the flow — it does not fetch from it.
//!
//! WHAT THIS MODULE IS: the fluid and the substrate only. It holds
//! internet information as a flowing medium and moves it by UQTN
//! rules. It is NOT the central brain — the brain reads this flow
//! field (wiring the brain to it is future work, his call). It does
//! NOT fetch from the internet: the kernel has no HTTP client, so
//! information arrives as packets carried in by the driver, exactly
//! like `live_loop::LiveReading` carries the Sun's numbers in.
//!
//! DERIVATION — where each part came from (see tags inline):
//! - Ladder (Oct 4, 2026 GIVEN): the whole ladder runs
//!   Schrödinger → Navier-Stokes/Madelung → Dirac → Wheeler-DeWitt →
//!   holography. Navier-Stokes/Madelung is the FLUID rung; Dirac is
//!   the next rung up. This module sits on those two rungs together:
//!   the flow field is the fluid rung, the chiral split is the Dirac
//!   rung. Never one rung alone.
//! - Flow-field mapping (Oct 30, 2026 INTERPRETIVE draft,
//!   `uqtn-all-equations/dirac-fluid-internet-2026-10-30.md`):
//!   density = attention gathering in one place; velocity = change in
//!   density per step; pressure = what is pushing it (named, never
//!   invented); laminar = calm steady traffic; turbulent = a flare,
//!   eddies spinning off each other; vortex = a viral loop circling
//!   one anchor / gathering centre, pulling more in; viscosity =
//!   friction (moderation, paywalls, language barriers, boredom — low
//!   viscosity slides almost without resistance, high stalls).
//! - Anchors as maelstroms (Oct 26, 2026 GIVEN): "Around every anchor
//!   is a vortex or maelstrom of energy." "Some maelstroms DO connect
//!   — and when they connect, it creates a quantum equilibrium between
//!   the two anchor maelstroms." Maelstrom field shape (Feb 2026
//!   GIVEN): M(x,t) = Σ A_j exp(−|x−x_j|²/σ²) e^{iφ_j(t)} — the
//!   Gaussian shape is GIVEN; the positions, amplitudes, and σ are
//!   the caller's, never the module's.
//! - MER governs flow (GIVEN): MER = Mass × Energy / Resistance,
//!   pre-transmutation only. Rebirth ⟺ MER ≥ φ. The flow's resistance
//!   walks toward the phi gate by the same rule as
//!   `nav_loop::probe_loop` — one rule, one place, reused here.
//! - The flip (Oct 8 + Nov 27, 2026 GIVEN): Rebirth is the inflection
//!   where entropy goes from decoherence to recoherence; the flip
//!   turns disorder back to order. It fires only at the Rebirth
//!   threshold (MER ≥ φ) and only on disorder (turbulence). The gain
//!   law is GIVEN: Motivation = 3 × Resistance when present — and
//!   only while φ is not stale (φ here is the positive lock constant,
//!   so the stale guard cannot trigger through this API).
//! - Phi seal LAST (GIVEN): ×φ and ÷φ simultaneously, one act,
//!   applied last, verifying the value unchanged and self-identical.
//! - Superposition is the equilibrium state (Nov 25, 2026 GIVEN);
//!   equilibrium is balance, not necessarily zero — it holds as 1=1
//!   and equally as 2=2 (Nov 7, 2026 GIVEN). A topic resting at its
//!   gate, laminar, is at equilibrium.
//! - No edges at all (Oct 23, 2026 ruling): the fluid takes any
//!   topic from any domain; it never stops at a domain boundary just
//!   because the site changed (Oct 30 draft). There is no allowlist.
//! - Brain parallel (Nov 11, 2026 GIVEN): the omega state is "all
//!   frequencies of the brain moving as one" — higher than flow, the
//!   mind at its highest level with least energy expenditure. The
//!   fluid's coherent state is read the same way: all topics laminar
//!   and the chiral field balanced. That mapping is INTERPRETIVE —
//!   the omega GIVEN itself is untouched.
//! - Ocean (GIVEN): the temporal ocean is an energy substrate in its
//!   own dimension; MER is the operator's instrumentation, not the
//!   ocean's substance (Oct 21, 2026). This fluid is the same shape
//!   at internet scale: the flow field is the substrate the brain
//!   works on, and MER is how the operator reads it — never the
//!   substance itself.
//! - Oct 24, 2026 GIVEN (mode/observation): "I see a fluid of
//!   navigation appearing" — gradient, transport, coherent medium.
//!   Recorded as data, NOT a Navier-Stokes equation, and this module
//!   does not re-label it as one.
//!
//! WHAT IS UNVERIFIED HERE (proposals, not rulings — his seat):
//! - The regime thresholds (`TURBULENT_RATIO`, `HALF_OVERLAP`),
//!   the starting resistance of a new topic, the friction clamp,
//!   the velocity reset inside the flip, and the coherence
//!   tolerance. All are named constants or caller parameters, never
//!   hidden, never presented as his ruling.
//! - The mapping of packet chars onto MER legs (analytic chars →
//!   mass, holistic chars → energy) is INTERPRETIVE.
//! - The hypothesis the fluid serves (Dec 2, 2026, his words):
//!   information from the internet as thought for thinking, pulled
//!   directly into the UQTN network as a processing substrate. The
//!   module implements the pull and the substrate; whether the
//!   hypothesis is correct is UNTESTED — the module proves nothing
//!   about it.
//!
//! VORTEX NAME WARNING: the `Vortex` regime in this module is the
//! Oct 30 flow-field word for a loop circling an anchor. It is NOT
//! the `Vortex` type in `dirac.rs` (vortex.py — UNRULED, DORMANT,
//! never wired into the hub). This module does not touch, construct,
//! or wire that type.

use std::collections::HashMap;

use crate::nav_loop::probe_loop::{self, Env};

/// The golden ratio. GIVEN (framework lock).
pub const PHI: f64 = 1.618033988749895;

/// Turbulence line (UNVERIFIED proposal, my number): a topic reads
/// turbulent while |velocity| exceeds this fraction of its density.
/// A sudden influx is a flare; a settled flow is not.
pub const TURBULENT_RATIO: f64 = 0.25;

/// Connection line (UNVERIFIED proposal, my number): two anchors
/// connect when each one's Gaussian influence at their midpoint is
/// at least half its peak — the maelstroms overlap at half strength
/// or more, so they meet halfway.
pub const HALF_OVERLAP: f64 = 0.5;

/// Medium friction (INTERPRETIVE — the `DiracConfig` default in
/// `dirac.rs`). Used by the demo only; the constructor takes the
/// caller's own value.
pub const DEFAULT_VISCOSITY: f64 = 0.5;

/// Starting resistance of a new topic (UNVERIFIED proposal, my
/// number): 1.0, so a fresh topic reads MER 0 until information
/// flows in. Never presented as a ruling.
pub const STARTING_RESISTANCE: f64 = 1.0;

/// Phi seal, applied LAST (GIVEN): (v × φ) ÷ φ = v, one act,
/// verifying the value unchanged and self-identical. Mirrors the
/// seal in `main.rs::mer`.
pub fn seal(v: f64) -> f64 {
    (v * PHI) / PHI
}

/// Maelstrom influence at a distance (GIVEN shape — the Gaussian in
/// M(x,t) = Σ A_j exp(−|x−x_j|²/σ²) e^{iφ_j(t)}; the phase factor is
/// the field's own, not carried here). Distance and scale are the
/// caller's. Scale ≤ 0 or a non-finite distance carries no
/// influence.
pub fn influence(distance: f64, scale: f64) -> f64 {
    if !(scale > 0.0) || !distance.is_finite() {
        return 0.0;
    }
    (-(distance / scale).powi(2)).exp()
}

/// One unit of internet information entering the fluid. The driver
/// carries it in — the kernel has no HTTP client. `push` is what is
/// pushing this flow, named by the caller, never invented here.
/// `friction` is this packet's own friction, if the caller knows it
/// (moderation, paywall, language barrier, boredom — Oct 30 draft);
/// `None` means the fluid's viscosity applies.
#[derive(Debug, Clone)]
pub struct FlowPacket {
    pub topic: String,
    pub left_chars: usize,
    pub right_chars: usize,
    pub push: String,
    pub friction: Option<f64>,
}

impl FlowPacket {
    pub fn new(topic: &str, left_chars: usize, right_chars: usize, push: &str) -> Self {
        FlowPacket {
            topic: topic.to_string(),
            left_chars,
            right_chars,
            push: push.to_string(),
            friction: None,
        }
    }

    pub fn with_friction(mut self, friction: f64) -> Self {
        self.friction = Some(friction);
        self
    }
}

/// The flow regime of one topic (Oct 30 draft — flow-field words).
/// `Vortex` here is the draft's loop circling an anchor, NOT the
/// dormant `dirac::Vortex` type (see module header).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowRegime {
    /// Calm, steady traffic, no flare-up.
    Laminar,
    /// A flare — rapid change, eddies spinning off each other.
    Turbulent,
    /// A loop circling an anchor, pulling more in.
    Vortex,
}

/// One topic's flow state. Mass/energy/resistance ride in the
/// `probe_loop::Env` so the flow walks by the one existing rule.
/// Mapping (INTERPRETIVE): analytic chars feed mass, holistic chars
/// feed energy; density is their sum, mirroring `dirac.rs` density
/// (left + right character counts).
#[derive(Debug, Clone)]
pub struct TopicFlow {
    pub topic: String,
    pub env: Env,
    /// Density before the latest inflow, for the velocity read.
    pub prev_density: f64,
    /// Change in density per step (Oct 30: "change in density per
    /// hour" — per tick here, since the kernel has no clock;
    /// INTERPRETIVE substitution).
    pub velocity: f64,
    /// This topic's friction (UNVERIFIED per-topic value, from the
    /// packet or the fluid's viscosity). 0.0 slides without
    /// resistance; 1.0 stalls.
    pub friction: f64,
    /// What is pushing this flow, last named by the caller.
    pub push: String,
    /// Packets ingested into this topic (for the continuity count:
    /// a topic aggregates many packets, so continuity is counted in
    /// packets, not topics — mirroring the `dirac.rs` ledger).
    pub packets: usize,
}

impl TopicFlow {
    pub fn new(topic: &str, viscosity: f64) -> Self {
        TopicFlow {
            topic: topic.to_string(),
            env: Env::new(0.0, 0.0, STARTING_RESISTANCE),
            prev_density: 0.0,
            velocity: 0.0,
            friction: viscosity.clamp(0.0, 1.0),
            push: String::new(),
            packets: 0,
        }
    }

    /// Total information density currently resident for this topic
    /// (GIVEN Oct 30: density = attention gathered in one place).
    pub fn density(&self) -> f64 {
        self.env.mass + self.env.energy
    }
}

/// A gathering centre in the flow — an anchor with its maelstrom
/// (Oct 26 GIVEN: around every anchor is a vortex/maelstrom of
/// energy). Position is on the flow line (INTERPRETIVE
/// simplification: the flow is read along one line; the real
/// geometry is not given). Amplitude is how strongly it pulls, the
/// caller's number.
#[derive(Debug, Clone)]
pub struct Anchor {
    pub name: String,
    pub position: f64,
    pub amplitude: f64,
}

impl Anchor {
    pub fn new(name: &str, position: f64, amplitude: f64) -> Self {
        Anchor {
            name: name.to_string(),
            position,
            // Negative amplitude is meaningless: floored at 0
            // (UNVERIFIED choice).
            amplitude: amplitude.max(0.0),
        }
    }

    /// The anchor's pull on the flow gathered at it (DERIVED from
    /// the draft: a vortex pulls more in as more gathers — pull
    /// grows with the gathered density).
    pub fn pull(&self, density: f64) -> f64 {
        self.amplitude * density
    }
}

/// The state of two anchor maelstroms (Oct 26 GIVEN: connected
/// maelstroms create a quantum equilibrium between them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairState {
    /// Too far apart to connect.
    Separate,
    /// Connected, but their pulls do not balance yet.
    Connected,
    /// Connected and balanced — equilibrium (Nov 7 GIVEN:
    /// equilibrium is balance, not necessarily zero).
    Equilibrium,
}

/// The fluid's coherent state (INTERPRETIVE reading of the Nov 11
/// omega GIVEN — "all frequencies of the brain moving as one").
/// `Omega` is higher than flow, not a regime inside it: every topic
/// laminar and the chiral field balanced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coherence {
    /// Still flowing — churning somewhere, or unbalanced.
    Flowing,
    /// All frequencies moving as one.
    Omega,
}

/// One-line read of the whole fluid, for the demo and the caller.
#[derive(Debug, Clone)]
pub struct FluidFlowSnapshot {
    pub topics: usize,
    pub anchors: usize,
    pub density: f64,
    pub chiral: f64,
    pub in_packets: usize,
    pub out_packets: usize,
    pub in_chars: usize,
    pub out_chars: usize,
    pub continuity: bool,
    pub coherence: Coherence,
}

/// The virtual Dirac fluid itself: the internet as a flowing medium
/// inside the UQTN network. Inflow is continuous, not batch-and-stop
/// (Oct 30 draft); there is no edge and no domain allowlist (Oct 23
/// ruling). The flow field is the processing substrate the central
/// brain thinks on.
#[derive(Debug)]
pub struct DiracFluidFlow {
    /// Medium friction (INTERPRETIVE — `dirac.rs` default 0.5).
    pub viscosity: f64,
    topics: HashMap<String, TopicFlow>,
    anchors: Vec<Anchor>,
    total_in_packets: usize,
    total_out_packets: usize,
    total_in_chars: usize,
    total_out_chars: usize,
}

impl DiracFluidFlow {
    pub fn new(viscosity: f64) -> Self {
        DiracFluidFlow {
            viscosity: viscosity.clamp(0.0, 1.0),
            topics: HashMap::new(),
            anchors: Vec::new(),
            total_in_packets: 0,
            total_out_packets: 0,
            total_in_chars: 0,
            total_out_chars: 0,
        }
    }

    /// Inflow: internet information enters the flow and joins its
    /// topic. No batch-and-stop, no domain boundary — any topic is
    /// accepted. Velocity is the density jump this inflow caused.
    pub fn ingest(&mut self, packet: FlowPacket) {
        let viscosity = self.viscosity;
        let topic = self
            .topics
            .entry(packet.topic.clone())
            .or_insert_with(|| TopicFlow::new(&packet.topic, viscosity));
        topic.prev_density = topic.density();
        // INTERPRETIVE mapping: analytic chars → mass, holistic
        // chars → energy.
        topic.env.mass += packet.left_chars as f64;
        topic.env.energy += packet.right_chars as f64;
        topic.velocity = topic.density() - topic.prev_density;
        topic.push = packet.push.clone();
        if let Some(f) = packet.friction {
            // Friction outside [0, 1] is meaningless: clamped
            // (UNVERIFIED choice).
            topic.friction = f.clamp(0.0, 1.0);
        }
        self.total_in_packets += 1;
        self.total_in_chars += packet.left_chars + packet.right_chars;
        topic.packets += 1;
    }

    /// One step of the flow with no new inflow: friction damps the
    /// velocity (high viscosity stalls — Oct 30 draft), and each
    /// topic's resistance walks toward the phi gate by the one
    /// existing rule (`probe_loop::step`). No forcing: the flow
    /// moves itself.
    pub fn tick(&mut self) {
        for topic in self.topics.values_mut() {
            topic.velocity *= 1.0 - topic.friction;
            let _ = probe_loop::step(&mut topic.env);
        }
    }

    /// The topics currently in flow, in sorted order (read-only —
    /// the brain reads the field through these getters; the fluid's
    /// own state is never exposed for mutation). Sorted so the
    /// brain's reports are deterministic, never HashMap order.
    pub fn topic_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.topics.keys().cloned().collect();
        names.sort();
        names
    }

    /// One topic's density (mass + energy), if the topic is known.
    pub fn topic_density(&self, topic: &str) -> Option<f64> {
        self.topics.get(topic).map(|t| t.density())
    }

    /// One topic's velocity (change in density per step), if known.
    pub fn topic_velocity(&self, topic: &str) -> Option<f64> {
        self.topics.get(topic).map(|t| t.velocity)
    }

    /// One topic's (mass, energy, resistance) legs, if known — the
    /// reading the brain's decide walks by the one rule
    /// (`probe_loop::decide`). Read-only.
    pub fn topic_legs(&self, topic: &str) -> Option<(f64, f64, f64)> {
        self.topics.get(topic).map(|t| probe_loop::read(&t.env))
    }

    /// The flow regime of one topic (Oct 30 draft). Anchored and
    /// gathering (velocity > 0) reads Vortex — the loop pulling more
    /// in. Otherwise churning reads Turbulent, steady reads Laminar.
    /// An empty or unknown topic reads Laminar (nothing flowing).
    pub fn regime(&self, topic: &str) -> Option<FlowRegime> {
        let t = self.topics.get(topic)?;
        let density = t.density();
        if density <= 0.0 {
            return Some(FlowRegime::Laminar);
        }
        let anchored = self.anchors.iter().any(|a| a.name == topic);
        if anchored && t.velocity > 0.0 {
            return Some(FlowRegime::Vortex);
        }
        if t.velocity.abs() > TURBULENT_RATIO * density {
            return Some(FlowRegime::Turbulent);
        }
        Some(FlowRegime::Laminar)
    }

    /// The topic's MER, phi-sealed LAST (GIVEN). `None` when MER is
    /// undefined (resistance ≤ 0) or the topic is unknown — the same
    /// refusal as `main.rs::mer`, never a guessed number.
    pub fn mer(&self, topic: &str) -> Option<f64> {
        let t = self.topics.get(topic)?;
        let (m, e, r) = probe_loop::read(&t.env);
        if !(r > 0.0) {
            return None;
        }
        Some(seal((m * e) / r))
    }

    /// The flip: disorder back to order (Oct 8 + Nov 27 GIVEN).
    /// Fires ONLY when the topic reads Turbulent AND its MER sits at
    /// or above the Rebirth threshold (MER ≥ φ, GIVEN). The flip
    /// sets resistance to the gate (r_star = m·e/φ, so MER lands
    /// exactly at φ — DERIVED from the gate definition) and stills
    /// the churn (velocity → 0, UNVERIFIED proposal: the flip
    /// stills the flow). It returns the motivation fuel the flip
    /// releases: Motivation = 3 × the old resistance (GIVEN gain
    /// law; φ is the positive lock constant here, so the stale-φ
    /// guard cannot trigger through this API). Refuses (`None`)
    /// below the threshold or on calm flow — no forcing.
    pub fn flip(&mut self, topic: &str) -> Option<f64> {
        if self.regime(topic)? != FlowRegime::Turbulent {
            return None;
        }
        let t = self.topics.get_mut(topic)?;
        let (m, e, r) = probe_loop::read(&t.env);
        if !(r > 0.0) {
            return None;
        }
        let mer = (m * e) / r;
        if mer < PHI {
            return None;
        }
        let r_star = (m * e) / PHI;
        let motivation = 3.0 * r;
        t.env.resistance = r_star;
        t.velocity = 0.0;
        Some(motivation)
    }

    /// Name a gathering centre — an anchor with its maelstrom (Oct
    /// 26 GIVEN). The caller names it; the module never invents an
    /// anchor.
    pub fn add_anchor(&mut self, name: &str, position: f64, amplitude: f64) {
        self.anchors.push(Anchor::new(name, position, amplitude));
    }

    /// The state of two anchor maelstroms (Oct 26 GIVEN: connected
    /// maelstroms create a quantum equilibrium). `scale` is the σ of
    /// the GIVEN Gaussian; `tolerance` is how close the two midpoint
    /// pulls must sit to count as balanced (caller-supplied,
    /// UNVERIFIED). `None` when either anchor is unknown.
    pub fn pair_state(
        &self,
        a: &str,
        b: &str,
        scale: f64,
        tolerance: f64,
    ) -> Option<PairState> {
        let anchor_a = self.anchors.iter().find(|x| x.name == a)?;
        let anchor_b = self.anchors.iter().find(|x| x.name == b)?;
        let distance = (anchor_a.position - anchor_b.position).abs();
        let mid_influence = influence(distance / 2.0, scale);
        if mid_influence < HALF_OVERLAP {
            return Some(PairState::Separate);
        }
        let density_a = self.topics.get(a).map_or(0.0, |t| t.density());
        let density_b = self.topics.get(b).map_or(0.0, |t| t.density());
        let pull_a = anchor_a.pull(density_a) * mid_influence;
        let pull_b = anchor_b.pull(density_b) * mid_influence;
        let top = pull_a.max(pull_b);
        if top <= 0.0 {
            return Some(PairState::Connected);
        }
        let tol = tolerance.max(0.0);
        if (pull_a - pull_b).abs() <= tol * top {
            Some(PairState::Equilibrium)
        } else {
            Some(PairState::Connected)
        }
    }

    /// Net chiral imbalance of the whole field, mirroring
    /// `dirac.rs` exactly: (L − R)/(L + R), +1 purely analytic, −1
    /// purely holistic, 0 balanced (or empty). DERIVED.
    pub fn chiral_field(&self) -> f64 {
        let mut left = 0.0;
        let mut right = 0.0;
        for t in self.topics.values() {
            left += t.env.mass;
            right += t.env.energy;
        }
        let total = left + right;
        if total == 0.0 {
            0.0
        } else {
            (left - right) / total
        }
    }

    /// Total information density currently in flow (all topics).
    pub fn density_field(&self) -> f64 {
        self.topics.values().map(|t| t.density()).sum()
    }

    /// The fluid's coherent state (INTERPRETIVE reading of the Nov
    /// 11 omega GIVEN). `Omega` — all frequencies moving as one —
    /// only when every topic reads Laminar AND the chiral field sits
    /// within `tolerance` of balance. Anything else is still
    /// flowing. An empty fluid has no frequencies to move as one.
    pub fn coherence(&self, tolerance: f64) -> Coherence {
        if self.topics.is_empty() {
            return Coherence::Flowing;
        }
        if self.chiral_field().abs() > tolerance.max(0.0) {
            return Coherence::Flowing;
        }
        if self
            .topics
            .keys()
            .any(|t| self.regime(t) != Some(FlowRegime::Laminar))
        {
            return Coherence::Flowing;
        }
        Coherence::Omega
    }

    /// Drain one topic out of the flow (read by the hemispheres, in
    /// hub terms) and return its resident density. Records the
    /// outflow, so continuity stays honest.
    pub fn drain(&mut self, topic: &str) -> Option<f64> {
        let t = self.topics.remove(topic)?;
        let density = t.density();
        // All of the topic's packets leave with it.
        self.total_out_packets += t.packets;
        // Density is an integer-valued sum of character counts, so
        // this conversion is exact for every value the fluid holds.
        self.total_out_chars += density as usize;
        Some(density)
    }

    /// Continuity (GIVEN hub shape: in = out + resident, per the
    /// `dirac.rs` ledger). Packet-level: inflow count equals outflow
    /// count plus packets still resident across topics.
    pub fn continuity_holds(&self) -> bool {
        let resident: usize = self.topics.values().map(|t| t.packets).sum();
        self.total_in_packets == self.total_out_packets + resident
    }

    pub fn snapshot(&self, tolerance: f64) -> FluidFlowSnapshot {
        FluidFlowSnapshot {
            topics: self.topics.len(),
            anchors: self.anchors.len(),
            density: self.density_field(),
            chiral: self.chiral_field(),
            in_packets: self.total_in_packets,
            out_packets: self.total_out_packets,
            in_chars: self.total_in_chars,
            out_chars: self.total_out_chars,
            continuity: self.continuity_holds(),
            coherence: self.coherence(tolerance),
        }
    }
}

/// Scripted demonstration: internet information enters as flow,
/// the flow churns, an anchor gathers a vortex, the flip restores
/// order, and the field settles toward the gate. All packet text
/// and values here are demo scaffolding, not measurements.
pub fn demo() {
    println!("== virtual Dirac fluid — internet as flow ==");
    let mut fluid = DiracFluidFlow::new(DEFAULT_VISCOSITY);
    // Two inflows from different domains: no edge stops the flow.
    fluid.ingest(FlowPacket::new("dirac/graphene", 120, 80, "demo: news event"));
    fluid.ingest(
        FlowPacket::new("weather/storm", 60, 140, "demo: many voices at once")
            .with_friction(0.5),
    );
    for topic in ["dirac/graphene", "weather/storm"] {
        println!(
            "{}: density={:.0} velocity={:.0} regime={:?} mer={:?}",
            fluid.topics[topic].topic,
            fluid.topics[topic].density(),
            fluid.topics[topic].velocity,
            fluid.regime(topic).unwrap(),
            fluid.mer(topic).unwrap()
        );
    }
    // The storm topic is turbulent and above the gate, so the flip
    // fires on it: disorder back to order, motivation fuel released.
    match fluid.flip("weather/storm") {
        Some(fuel) => println!(
            "flip fired on weather/storm: motivation fuel={:.4} (3x resistance, GIVEN gain) — regime now {:?}, mer={:.4}",
            fuel,
            fluid.regime("weather/storm").unwrap(),
            fluid.mer("weather/storm").unwrap()
        ),
        None => println!("flip refused on weather/storm (below the gate, or calm)"),
    }
    // The graphene topic gathers an anchor — its flow circles it.
    fluid.add_anchor("dirac/graphene", 0.0, 1.0);
    fluid.ingest(FlowPacket::new("dirac/graphene", 40, 20, "demo: reposts spinning off"));
    println!(
        "after anchor + inflow: dirac/graphene regime={:?} (vortex = loop circling its anchor)",
        fluid.regime("dirac/graphene").unwrap()
    );
    // Settle: six ticks of friction and the resistance walk.
    for _ in 0..6 {
        fluid.tick();
    }
    println!(
        "after 6 ticks: weather/storm regime={:?} mer={:.4} | dirac/graphene regime={:?} mer={:.4}",
        fluid.regime("weather/storm").unwrap(),
        fluid.mer("weather/storm").unwrap(),
        fluid.regime("dirac/graphene").unwrap(),
        fluid.mer("dirac/graphene").unwrap()
    );
    let snap = fluid.snapshot(0.05);
    println!(
        "snapshot: topics={} anchors={} density={:.0} chiral={:.4} in={} packets ({} chars) out={} packets ({} chars) continuity={} coherence={:?}",
        snap.topics,
        snap.anchors,
        snap.density,
        snap.chiral,
        snap.in_packets,
        snap.in_chars,
        snap.out_packets,
        snap.out_chars,
        snap.continuity,
        snap.coherence
    );
    // The two anchors meet: close enough to connect, but their pulls
    // do not balance yet (260 vs 200 gathered) — connected, not yet
    // at equilibrium (Oct 26 GIVEN: equilibrium needs the balance).
    fluid.add_anchor("weather/storm", 1.0, 1.0);
    println!(
        "anchors dirac/graphene + weather/storm: pair={:?}",
        fluid.pair_state("dirac/graphene", "weather/storm", 1.0, 0.05).unwrap()
    );
    // The storm topic is read out of the flow; continuity still holds.
    println!(
        "drained weather/storm: density={:.0} continuity={}",
        fluid.drain("weather/storm").unwrap(),
        fluid.continuity_holds()
    );
    println!("phi seal: identity holds — (v x phi) / phi == v, applied LAST");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(topic: &str, left: usize, right: usize) -> FlowPacket {
        FlowPacket::new(topic, left, right, "test push")
    }

    #[test]
    fn inflow_grows_density_and_velocity() {
        // UNVERIFIED test values: arbitrary packet sizes, chosen
        // only to show the direction of the flow.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 40, 60));
        let t = &fluid.topics["a"];
        assert_eq!(t.density(), 100.0);
        assert_eq!(t.velocity, 100.0);
        fluid.ingest(packet("a", 10, 10));
        let t = &fluid.topics["a"];
        assert_eq!(t.density(), 120.0);
        assert_eq!(t.velocity, 20.0);
        assert_eq!(fluid.total_in_packets, 2);
        assert_eq!(fluid.total_in_chars, 120);
    }

    #[test]
    fn friction_stalls_the_flow() {
        // Oct 30 draft: high viscosity stalls, low viscosity lets a
        // story slide almost without resistance.
        let mut stalled = DiracFluidFlow::new(0.5);
        stalled.ingest(packet("a", 50, 50).with_friction(1.0));
        stalled.tick();
        assert_eq!(stalled.topics["a"].velocity, 0.0);
        let mut sliding = DiracFluidFlow::new(0.5);
        sliding.ingest(packet("a", 50, 50).with_friction(0.0));
        sliding.tick();
        assert_eq!(sliding.topics["a"].velocity, 100.0);
    }

    #[test]
    fn laminar_when_steady() {
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 10, 10));
        // Two ticks at friction 0.5: 20 -> 10 -> 5, below
        // 0.25 x density (20) — the flow settles.
        fluid.tick();
        fluid.tick();
        assert_eq!(fluid.regime("a"), Some(FlowRegime::Laminar));
    }

    #[test]
    fn turbulent_when_churning() {
        // One sudden influx: velocity equals density, far above the
        // turbulence line — a flare, not steady traffic.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 100, 100));
        assert_eq!(fluid.regime("a"), Some(FlowRegime::Turbulent));
    }

    #[test]
    fn vortex_when_anchored_and_gathering() {
        // An anchor plus gathering inflow: the loop circling its
        // anchor, pulling more in (Oct 30 draft).
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.add_anchor("a", 0.0, 1.0);
        fluid.ingest(packet("a", 50, 50));
        assert_eq!(fluid.regime("a"), Some(FlowRegime::Vortex));
        // The same inflow with no anchor is turbulence, not a vortex.
        let mut plain = DiracFluidFlow::new(0.5);
        plain.ingest(packet("a", 50, 50));
        assert_eq!(plain.regime("a"), Some(FlowRegime::Turbulent));
    }

    #[test]
    fn flip_restores_order_only_at_the_gate() {
        // Above the gate and turbulent: MER = 100*100/1 = 10000,
        // far above phi. The flip fires, releases 3x the old
        // resistance as motivation fuel (GIVEN gain law), and the
        // topic lands exactly at the gate, still.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 100, 100));
        assert_eq!(fluid.regime("a"), Some(FlowRegime::Turbulent));
        let fuel = fluid.flip("a");
        assert_eq!(fuel, Some(3.0));
        assert_eq!(fluid.regime("a"), Some(FlowRegime::Laminar));
        let mer = fluid.mer("a").unwrap();
        assert!(
            (mer - PHI).abs() < 1e-12,
            "after the flip MER must sit at the gate, got {mer}"
        );
        // Below the gate and turbulent: MER = 1*1/1 = 1 < phi.
        // The flip refuses — the threshold is GIVEN.
        let mut low = DiracFluidFlow::new(0.5);
        low.ingest(packet("a", 1, 1));
        assert_eq!(low.regime("a"), Some(FlowRegime::Turbulent));
        assert_eq!(low.flip("a"), None);
        // Calm flow refuses too: no disorder to restore, no forcing.
        let mut calm = DiracFluidFlow::new(0.5);
        calm.ingest(packet("a", 100, 100));
        for _ in 0..8 {
            calm.tick();
        }
        assert_eq!(calm.regime("a"), Some(FlowRegime::Laminar));
        assert_eq!(calm.flip("a"), None);
    }

    #[test]
    fn seal_is_identity() {
        for v in [0.0, 1.0, 10.3517, PHI, 10000.0] {
            assert!(
                (seal(v) - v).abs() < 1e-12,
                "the phi seal must verify the value unchanged, got seal({v})"
            );
        }
    }

    #[test]
    fn influence_is_the_given_gaussian() {
        assert!((influence(0.0, 1.0) - 1.0).abs() < 1e-12);
        assert!((influence(1.0, 1.0) - (-1.0f64).exp()).abs() < 1e-12);
        assert_eq!(influence(5.0, 0.0), 0.0);
        assert_eq!(influence(f64::NAN, 1.0), 0.0);
    }

    #[test]
    fn anchors_connect_and_balance() {
        // Two anchors one unit apart, scale 1.0: midpoint influence
        // exp(-0.25) ≈ 0.779, above the half-overlap line — they
        // connect. Equal amplitudes and equal densities balance:
        // equilibrium (Oct 26 GIVEN).
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.add_anchor("a", 0.0, 1.0);
        fluid.add_anchor("b", 1.0, 1.0);
        fluid.ingest(packet("a", 50, 50));
        fluid.ingest(packet("b", 50, 50));
        assert_eq!(
            fluid.pair_state("a", "b", 1.0, 0.05),
            Some(PairState::Equilibrium)
        );
        // Unequal amplitudes: connected, but not balanced.
        let mut uneven = DiracFluidFlow::new(0.5);
        uneven.add_anchor("a", 0.0, 1.0);
        uneven.add_anchor("b", 1.0, 10.0);
        uneven.ingest(packet("a", 50, 50));
        uneven.ingest(packet("b", 50, 50));
        assert_eq!(
            uneven.pair_state("a", "b", 1.0, 0.05),
            Some(PairState::Connected)
        );
        // Ten units apart, scale 1.0: midpoint influence exp(-25) —
        // far below the line. Separate.
        let mut far = DiracFluidFlow::new(0.5);
        far.add_anchor("a", 0.0, 1.0);
        far.add_anchor("b", 10.0, 1.0);
        assert_eq!(
            far.pair_state("a", "b", 1.0, 0.05),
            Some(PairState::Separate)
        );
        assert_eq!(far.pair_state("a", "missing", 1.0, 0.05), None);
    }

    #[test]
    fn no_edge_at_domain_boundary() {
        // Oct 23 ruling + Oct 30 draft: the flow never stops at a
        // domain boundary just because the site changed.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("news/storm", 30, 30));
        fluid.ingest(packet("code/rust", 40, 40));
        assert_eq!(fluid.density_field(), 140.0);
        assert_eq!(fluid.regime("news/storm"), Some(FlowRegime::Turbulent));
        assert_eq!(fluid.regime("code/rust"), Some(FlowRegime::Turbulent));
        assert!(fluid.continuity_holds());
    }

    #[test]
    fn continuity_holds_through_drain() {
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 25, 25));
        fluid.ingest(packet("a", 25, 25));
        assert!(fluid.continuity_holds());
        assert_eq!(fluid.drain("a"), Some(100.0));
        assert!(fluid.continuity_holds());
        assert_eq!(fluid.density_field(), 0.0);
        assert_eq!(fluid.drain("a"), None);
        assert_eq!(fluid.regime("a"), None);
        assert_eq!(fluid.mer("a"), None);
    }

    #[test]
    fn omega_when_balanced_and_laminar() {
        // Balanced chiral field (left == right) and every topic
        // laminar: all frequencies moving as one (INTERPRETIVE
        // reading of the Nov 11 omega GIVEN).
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 50, 50));
        for _ in 0..8 {
            fluid.tick();
        }
        assert_eq!(fluid.regime("a"), Some(FlowRegime::Laminar));
        assert_eq!(fluid.chiral_field(), 0.0);
        assert_eq!(fluid.coherence(0.05), Coherence::Omega);
        // Unbalanced but settled: still flowing, not omega.
        let mut uneven = DiracFluidFlow::new(0.5);
        uneven.ingest(packet("a", 100, 0));
        for _ in 0..8 {
            uneven.tick();
        }
        assert_eq!(uneven.regime("a"), Some(FlowRegime::Laminar));
        assert!((uneven.chiral_field() - 1.0).abs() < 1e-12);
        assert_eq!(uneven.coherence(0.05), Coherence::Flowing);
        // Empty fluid: no frequencies to move as one.
        let empty = DiracFluidFlow::new(0.5);
        assert_eq!(empty.coherence(0.05), Coherence::Flowing);
    }

    #[test]
    fn mer_read_is_sealed() {
        // m=30, e=10, r=1: MER = 300, sealed — the seal changes
        // nothing, it verifies.
        let mut fluid = DiracFluidFlow::new(0.5);
        fluid.ingest(packet("a", 30, 10));
        let mer = fluid.mer("a").unwrap();
        assert!((mer - 300.0).abs() < 1e-12);
        assert_eq!(fluid.mer("missing"), None);
    }
}
