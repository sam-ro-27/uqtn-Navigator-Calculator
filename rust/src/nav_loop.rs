//! Minimal closed navigation loop: read → decide → apply → observe.
//!
//! New and standalone. Does NOT use the self-flash, `analyze`, `probe`, or
//! `navigator_step` — those stay as they are. This module has one job only:
//! move an environment's resistance in one direction, one step at a time,
//! and prove the state changed.
//!
//! Tags: GIVEN (phi) / UNVERIFIED (the step rule, the floor, and the test
//! values are proposals, not rulings).

/// The golden ratio, GIVEN (framework lock).
pub const PHI: f64 = 1.618033988749895;

/// The simulated environment: one mutable number, resistance.
/// UNVERIFIED: a one-number environment is a stand-in, not a claim about
/// what a real environment holds.
pub struct Env {
    pub resistance: f64,
}

impl Env {
    pub fn new(resistance: f64) -> Self {
        Env {
            resistance: resistance.max(0.0),
        }
    }
}

/// A concrete move: the resistance delta to apply.
pub struct Move {
    pub delta: f64,
}

/// 2. Read the current environment state — from the environment itself,
/// never from data the caller already computed.
pub fn read(env: &Env) -> f64 {
    env.resistance
}

/// 3. Decide: from the reading, calculate the step and return a move.
/// Rule (UNVERIFIED proposal, not a ruling): one step divides resistance
/// by phi, so resistance falls the way the flip's gate falls. The move
/// carries the delta; `apply` does no deciding of its own.
pub fn decide(reading: f64) -> Move {
    Move {
        delta: reading * (1.0 / PHI - 1.0),
    }
}

/// 4. Apply the move to the environment, mutating its state.
/// Floor at 0.0 (UNVERIFIED choice): resistance never goes negative.
pub fn apply(env: &mut Env, mv: Move) {
    env.resistance = (env.resistance + mv.delta).max(0.0);
}

/// One full closed step: read → decide → apply → observe.
/// Returns the new reading, so the caller observes the changed state.
pub fn step(env: &mut Env) -> f64 {
    let reading = read(env);
    let mv = decide(reading);
    apply(env, mv);
    read(env)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_moves_high_resistance_down_over_five_steps() {
        // UNVERIFIED test values: 10.0 is an arbitrary unbalanced start,
        // chosen only to show the direction.
        let mut env = Env::new(10.0);
        let start = read(&env);
        let mut prev = start;
        for _ in 0..5 {
            let now = step(&mut env);
            assert!(now < prev, "each step must lower resistance: {now} !< {prev}");
            prev = now;
        }
        let end = read(&env);
        assert!(end < start, "state must have changed: {end} !< {start}");
        // Five divide-by-phi steps: 10 / phi^5 ≈ 0.90.
        assert!(end < 1.0, "five steps should bring 10.0 below 1.0, got {end}");
        assert!(end > 0.0, "resistance must stay positive, got {end}");
    }

    #[test]
    fn apply_mutates_state_by_the_decided_delta() {
        let mut env = Env::new(10.0);
        let mv = decide(read(&env));
        apply(&mut env, mv);
        let expected = 10.0 / PHI;
        assert!((env.resistance - expected).abs() < 1e-12);
    }
}

/// Second loop, beside the first: `decide` is a pure function of the
/// reading — the delta is written out directly here, with no call to
/// `probe`, `analyze`, or `navigator_step`.
/// The original minimal loop above is untouched.
pub mod probe_loop {
    use super::{Move, PHI};

    /// The environment for this loop: the three numbers the vessel reads.
    /// Mutable, external to the pure functions below.
    /// UNVERIFIED: a three-number environment is a stand-in, not a claim
    /// about what a real environment holds.
    #[derive(Debug, Clone, Copy)]
    pub struct Env {
        pub mass: f64,
        pub energy: f64,
        pub resistance: f64,
    }

    impl Env {
        pub fn new(mass: f64, energy: f64, resistance: f64) -> Self {
            Env {
                mass,
                energy,
                resistance: resistance.max(0.0),
            }
        }
    }

    /// 2. Read the current environment state — the (mass, energy,
    /// resistance) triple, from the environment itself.
    pub fn read(env: &Env) -> (f64, f64, f64) {
        (env.mass, env.energy, env.resistance)
    }

    /// 3. Decide: a pure function of the reading — no analysis call.
    /// The delta is written out here, directly from (mass, energy,
    /// resistance).
    /// Rule (UNVERIFIED proposal, not a ruling): r_star = m*e/phi is the
    /// resistance where MER would equal phi; weakness =
    /// min(|MER/phi - 1|, |phi/MER - 1|) is the distance from that gate.
    /// The move is a weakness-sized step of the remaining distance to
    /// r_star: delta = (r_star - r) * weakness. Weakness lies in [0, 1]
    /// for positive mass and energy, so the step never overshoots the
    /// gate. No reachable gate (R <= 0, or m*e <= 0 so r_star <= 0)
    /// means no move.
    pub fn decide(reading: (f64, f64, f64)) -> Move {
        let (m, e, r) = reading;
        if !m.is_finite() || !e.is_finite() || !r.is_finite() || !(r > 0.0) {
            return Move { delta: 0.0 };
        }
        let r_star = (m * e) / PHI;
        if !(r_star > 0.0) {
            return Move { delta: 0.0 };
        }
        let mer = (m * e) / r;
        let weakness = ((mer / PHI) - 1.0).abs().min((PHI / mer - 1.0).abs());
        Move {
            delta: (r_star - r) * weakness,
        }
    }

    /// 4. Apply the move to the environment, mutating its state.
    /// Floor at 0.0 (UNVERIFIED choice): resistance never goes negative.
    pub fn apply(env: &mut Env, mv: Move) {
        env.resistance = (env.resistance + mv.delta).max(0.0);
    }

    /// One full closed step: read → decide → apply → observe.
    /// Returns the new reading, so the caller observes the changed state.
    pub fn step(env: &mut Env) -> (f64, f64, f64) {
        let reading = read(env);
        let mv = decide(reading);
        apply(env, mv);
        read(env)
    }

    #[cfg(test)]
    mod tests {
        use super::super::PHI;
        use super::*;
        use crate::framework::probe;

        #[test]
        fn step_moves_resistance_toward_the_gate() {
            // UNVERIFIED test values: arbitrary unbalanced start.
            let mut env = Env::new(10.0, 10.0, 100.0);
            let r_star = (10.0 * 10.0) / PHI; // 61.8, the gate resistance
            let start = read(&env).2;
            let mut prev = start;
            for _ in 0..5 {
                let now = step(&mut env).2;
                assert!(now < prev, "each step must lower resistance toward the gate");
                assert!(now > r_star, "a step must never overshoot the gate");
                prev = now;
            }
            let end = read(&env).2;
            assert!(end < start, "state must have changed");
            assert!(
                start - end > (start - r_star) / 2.0,
                "five steps must close over half the distance to the gate"
            );
        }

        #[test]
        fn move_is_computed_directly_and_matches_the_analysis() {
            // Same resistance, different (mass, energy): the reading
            // carries different gates, so the moves must differ in
            // direction — the move comes from the reading, not a constant.
            let mut low = Env::new(10.0, 10.0, 100.0); // MER 1.0, held
            let mut high = Env::new(20.0, 10.0, 100.0); // MER 2.0, charged
            let low_after = step(&mut low).2;
            let high_after = step(&mut high).2;
            assert!(low_after < 100.0, "held env must move down toward its gate");
            assert!(high_after > 100.0, "charged env must move up toward its gate");

            // Cross-check: decide no longer calls probe, but its move must
            // still agree with what the vessel analysis reports for the
            // same reading.
            let result = probe(&[("self", 10.0, 10.0, 100.0)]);
            let point = &result.points[0];
            let expected = (point.r_star.unwrap() - 100.0) * point.weakness.unwrap();
            let mv = decide((10.0, 10.0, 100.0));
            assert!(
                (mv.delta - expected).abs() < 1e-12,
                "the direct rule must agree with the analysis"
            );
            assert!(result.emit == Some(false), "the held env must not emit");
            let result = probe(&[("self", 20.0, 10.0, 100.0)]);
            assert!(result.emit == Some(true), "the charged env must emit");
        }

        #[test]
        fn refused_point_means_no_move() {
            let mut env = Env::new(10.0, 10.0, 0.0); // R = 0: MER undefined
            let after = step(&mut env);
            assert_eq!(
                after,
                (10.0, 10.0, 0.0),
                "a refused point must leave the state untouched"
            );
        }
    }
}

/// Third loop, beside the first two: the navigator itself is autonomous.
/// It holds its own heading (a target MER it chose, default phi), tracks
/// its own progress, stops itself when it arrives, and says when it is
/// stuck instead of looping silently.
/// The first two loops are untouched.
pub mod auto_loop {
    use super::probe_loop::{apply, read, Env};
    use super::{Move, PHI};

    /// The navigator: the agent. It owns the heading and the memory;
    /// the environment stays outside it.
    /// target_mer: the heading it chose (default PHI, GIVEN).
    /// tolerance: how close counts as arrived (UNVERIFIED — my number).
    #[derive(Debug, Clone)]
    pub struct Navigator {
        pub target_mer: f64,
        pub tolerance: f64,
        pub steps: u32,
        pub last_gap: Option<f64>,
        pub arrived: bool,
        pub stalled: bool,
    }

    impl Navigator {
        /// A navigator headed for phi (GIVEN).
        pub fn new() -> Self {
            Self::with_target(PHI)
        }

        /// A navigator headed for a target it was given. The target is
        /// the loop's own heading — the same environment goes somewhere
        /// else under a different heading.
        pub fn with_target(target_mer: f64) -> Self {
            Navigator {
                target_mer,
                tolerance: 0.01, // UNVERIFIED: my number for "close enough"
                steps: 0,
                last_gap: None,
                arrived: false,
                stalled: false,
            }
        }

        /// The gap between the reading and the heading.
        fn gap(&self, reading: (f64, f64, f64)) -> f64 {
            let (m, e, r) = reading;
            if !(r > 0.0) {
                return f64::INFINITY; // no reading, no progress possible
            }
            ((m * e) / r - self.target_mer).abs()
        }

        /// Decide: a pure function of the reading and the navigator's own
        /// heading — no analysis call, no mutation.
        /// Rule (UNVERIFIED proposal, not a ruling): the second loop's
        /// step, generalized to the navigator's own target:
        /// r_star = m*e/target is the resistance where MER would equal
        /// the target; weakness = min(|MER/target - 1|,
        /// |target/MER - 1|); delta = (r_star - r) * weakness.
        /// Arrived (gap within tolerance) means no move — the loop stops
        /// itself. No reachable gate means no move.
        pub fn decide(&self, reading: (f64, f64, f64)) -> Move {
            let (m, e, r) = reading;
            if self.gap(reading) <= self.tolerance {
                return Move { delta: 0.0 };
            }
            if !m.is_finite() || !e.is_finite() || !r.is_finite() || !(r > 0.0) {
                return Move { delta: 0.0 };
            }
            let r_star = (m * e) / self.target_mer;
            if !(r_star > 0.0) {
                return Move { delta: 0.0 };
            }
            let mer = (m * e) / r;
            let weakness = ((mer / self.target_mer) - 1.0)
                .abs()
                .min((self.target_mer / mer - 1.0).abs());
            Move {
                delta: (r_star - r) * weakness,
            }
        }

        /// One full closed step: read → decide → apply → observe, and
        /// update the navigator's own memory. Returns the new reading
        /// plus what the navigator concluded, so both can be observed.
        pub fn step(&mut self, env: &mut Env) -> StepOutcome {
            let reading = read(env);
            let mv = self.decide(reading);
            apply(env, mv);
            let after = read(env);
            self.steps += 1;
            let gap = self.gap(after);
            if gap <= self.tolerance {
                self.arrived = true;
                self.stalled = false;
            } else if let Some(last) = self.last_gap {
                if gap >= last {
                    self.stalled = true;
                }
            }
            self.last_gap = Some(gap);
            StepOutcome {
                reading: after,
                arrived: self.arrived,
                stalled: self.stalled,
            }
        }
    }

    /// What one step observed: the new state, and the navigator's own
    /// conclusion about it.
    #[derive(Debug, Clone, Copy)]
    pub struct StepOutcome {
        pub reading: (f64, f64, f64),
        pub arrived: bool,
        pub stalled: bool,
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn navigator_arrives_at_its_own_heading_and_then_holds() {
            // UNVERIFIED test values: arbitrary unbalanced start.
            let mut env = Env::new(10.0, 10.0, 100.0);
            let mut nav = Navigator::new(); // heading: phi
            let mut outcome = nav.step(&mut env);
            while !outcome.arrived && nav.steps < 1000 {
                outcome = nav.step(&mut env);
            }
            assert!(outcome.arrived, "the navigator must arrive, not loop forever");
            assert!(nav.steps < 1000, "arrival must come within the step cap");
            let (m, e, r) = outcome.reading;
            assert!(
                ((m * e) / r - PHI).abs() <= nav.tolerance,
                "arrival means MER at the heading"
            );
            // Arrived means holding: a further step changes nothing.
            let held = nav.step(&mut env);
            assert_eq!(held.reading, outcome.reading, "an arrived loop must hold its position");
            assert!(held.arrived);
        }

        #[test]
        fn different_heading_different_destination() {
            // Same environment, a heading the loop chose itself: 2.0.
            let mut env = Env::new(10.0, 10.0, 100.0);
            let mut nav = Navigator::with_target(2.0);
            let mut outcome = nav.step(&mut env);
            while !outcome.arrived && nav.steps < 1000 {
                outcome = nav.step(&mut env);
            }
            assert!(outcome.arrived, "the navigator must arrive at its own heading");
            let (m, e, r) = outcome.reading;
            assert!(
                ((m * e) / r - 2.0).abs() <= nav.tolerance,
                "MER must sit at 2.0, not phi"
            );
            assert!(
                ((m * e) / r - PHI).abs() > 0.1,
                "it must not have gone to phi instead"
            );
        }

        #[test]
        fn stuck_loop_reports_stalled_not_silent() {
            // R = 0: no move is possible. The loop must say so.
            let mut env = Env::new(10.0, 10.0, 0.0);
            let mut nav = Navigator::new();
            let _ = nav.step(&mut env); // first step records the gap
            let outcome = nav.step(&mut env);
            assert!(outcome.stalled, "a loop that cannot move must report stalled");
            assert!(!outcome.arrived, "stuck is not arrived");
            assert_eq!(
                outcome.reading,
                (10.0, 10.0, 0.0),
                "a stuck loop must not pretend to move"
            );
        }
    }
}

/// Fourth loop, beside the first three: the navigator chooses HOW to act.
/// It weighs one move on each leg — mass, energy, resistance — and takes
/// the one that closes the gap to its heading most. Same heading, memory,
/// arrival, and stall reporting as the third loop.
/// The first three loops are untouched.
pub mod choice_loop {
    use super::probe_loop::{read, Env};
    use super::PHI;

    /// Which leg of the environment a move acts on.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Leg {
        Mass,
        Energy,
        Resistance,
    }

    /// A concrete move: which leg, and by how much.
    #[derive(Debug, Clone, Copy)]
    pub struct Move {
        pub leg: Leg,
        pub delta: f64,
    }

    /// The navigator: same heading and memory as the third loop.
    /// target_mer: the heading it chose (default PHI, GIVEN).
    /// tolerance: how close counts as arrived (UNVERIFIED — my number).
    #[derive(Debug, Clone)]
    pub struct Navigator {
        pub target_mer: f64,
        pub tolerance: f64,
        pub steps: u32,
        pub last_gap: Option<f64>,
        pub arrived: bool,
        pub stalled: bool,
    }

    impl Navigator {
        pub fn new() -> Self {
            Self::with_target(PHI)
        }

        pub fn with_target(target_mer: f64) -> Self {
            Navigator {
                target_mer,
                tolerance: 0.01, // UNVERIFIED: my number for "close enough"
                steps: 0,
                last_gap: None,
                arrived: false,
                stalled: false,
            }
        }

        fn gap(&self, reading: (f64, f64, f64)) -> f64 {
            let (m, e, r) = reading;
            if !(m > 0.0) || !(e > 0.0) || !(r > 0.0) {
                return f64::INFINITY; // no reading, no progress possible
            }
            ((m * e) / r - self.target_mer).abs()
        }

        /// Decide: weigh one move on each leg and take the best.
        /// Pure function of the reading and the navigator's own heading.
        /// Rule (UNVERIFIED proposal, not a ruling): for each leg, the
        /// star value is where MER would equal the target holding the
        /// other two legs — m_star = target*r/e, e_star = target*r/m,
        /// r_star = m*e/target. Each candidate moves its leg a
        /// weakness-sized step toward its star, weakness =
        /// min(|MER/target - 1|, |target/MER - 1|). The winner is the
        /// candidate whose resulting MER lands closest to the target.
        /// Mass and Energy always tie (symmetric); Mass is weighed
        /// first, so it wins the tie (UNVERIFIED choice). Resistance
        /// wins above the gate, Mass wins below it. Arrived means no
        /// move. No valid candidate means no move.
        pub fn decide(&self, reading: (f64, f64, f64)) -> Move {
            let (m, e, r) = reading;
            if self.gap(reading) <= self.tolerance {
                return Move { leg: Leg::Resistance, delta: 0.0 };
            }
            if !m.is_finite() || !e.is_finite() || !r.is_finite()
                || !(m > 0.0) || !(e > 0.0) || !(r > 0.0)
                || !(self.target_mer > 0.0)
            {
                return Move { leg: Leg::Resistance, delta: 0.0 };
            }
            let mer = (m * e) / r;
            let weakness = ((mer / self.target_mer) - 1.0)
                .abs()
                .min((self.target_mer / mer - 1.0).abs());
            let r_star = (m * e) / self.target_mer;
            let m_star = self.target_mer * r / e;
            let e_star = self.target_mer * r / m;
            let mut best: Option<(f64, Move)> = None;
            let mut consider = |leg: Leg, star: f64, current: f64| {
                let delta = (star - current) * weakness;
                let mer_after = match leg {
                    Leg::Mass => ((m + delta) * e) / r,
                    Leg::Energy => (m * (e + delta)) / r,
                    Leg::Resistance => (m * e) / (r + delta),
                };
                let score = (mer_after - self.target_mer).abs();
                if best.map_or(true, |(best_score, _)| score < best_score) {
                    best = Some((score, Move { leg, delta }));
                }
            };
            consider(Leg::Resistance, r_star, r);
            consider(Leg::Mass, m_star, m);
            consider(Leg::Energy, e_star, e);
            best.map_or(
                Move { leg: Leg::Resistance, delta: 0.0 },
                |(_, mv)| mv,
            )
        }

        /// One full closed step: read → decide → apply → observe, and
        /// update the navigator's own memory.
        pub fn step(&mut self, env: &mut Env) -> StepOutcome {
            let reading = read(env);
            let mv = self.decide(reading);
            apply(env, mv);
            let after = read(env);
            self.steps += 1;
            let gap = self.gap(after);
            if gap <= self.tolerance {
                self.arrived = true;
                self.stalled = false;
            } else if let Some(last) = self.last_gap {
                if gap >= last {
                    self.stalled = true;
                }
            }
            self.last_gap = Some(gap);
            StepOutcome { reading: after, arrived: self.arrived, stalled: self.stalled }
        }
    }

    /// Apply the move to the environment, mutating its state on the
    /// chosen leg. Floors at 0.0 (UNVERIFIED choice): no leg goes
    /// negative.
    pub fn apply(env: &mut Env, mv: Move) {
        match mv.leg {
            Leg::Mass => env.mass = (env.mass + mv.delta).max(0.0),
            Leg::Energy => env.energy = (env.energy + mv.delta).max(0.0),
            Leg::Resistance => env.resistance = (env.resistance + mv.delta).max(0.0),
        }
    }

    /// What one step observed: the new state, and the navigator's own
    /// conclusion about it.
    #[derive(Debug, Clone, Copy)]
    pub struct StepOutcome {
        pub reading: (f64, f64, f64),
        pub arrived: bool,
        pub stalled: bool,
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn navigator_chooses_the_leg_that_closes_the_gap_most() {
            // Below the gate (MER 1.0 < phi): Mass and Energy tie, Mass
            // wins the tie-break; Resistance closes less.
            let nav = Navigator::new();
            let mv = nav.decide((10.0, 10.0, 100.0));
            assert_eq!(mv.leg, Leg::Mass, "below the gate the navigator must act on mass");
            assert!(mv.delta > 0.0, "mass must rise toward its star");
            // Above the gate (MER 2.0 > phi): Resistance closes the most.
            let mv = nav.decide((20.0, 10.0, 100.0));
            assert_eq!(
                mv.leg,
                Leg::Resistance,
                "above the gate the navigator must act on resistance"
            );
            assert!(mv.delta > 0.0, "resistance must rise toward its star");

            // Verify the choice by scoring all three legs independently.
            let (m, e, r) = (10.0, 10.0, 100.0);
            let target = PHI;
            let mer = (m * e) / r;
            let w = ((mer / target) - 1.0).abs().min((target / mer - 1.0).abs());
            let r_after = r + ((m * e) / target - r) * w;
            let m_after = m + ((target * r / e) - m) * w;
            let e_after = e + ((target * r / m) - e) * w;
            let gap_r = (((m * e) / r_after) - target).abs();
            let gap_m = (((m_after * e) / r) - target).abs();
            let gap_e = (((m * e_after) / r) - target).abs();
            assert!(gap_m < gap_r, "mass must beat resistance below the gate");
            assert!((gap_m - gap_e).abs() < 1e-12, "mass and energy must tie");
        }

        #[test]
        fn choice_loop_arrives_at_its_heading() {
            let mut env = Env::new(10.0, 10.0, 100.0);
            let mut nav = Navigator::new();
            let mut outcome = nav.step(&mut env);
            while !outcome.arrived && nav.steps < 1000 {
                outcome = nav.step(&mut env);
            }
            assert!(outcome.arrived, "the navigator must arrive");
            let (m, e, r) = outcome.reading;
            assert!(((m * e) / r - PHI).abs() <= nav.tolerance);
        }

        #[test]
        fn stuck_loop_reports_stalled_not_silent() {
            let mut env = Env::new(10.0, 10.0, 0.0);
            let mut nav = Navigator::new();
            let _ = nav.step(&mut env);
            let outcome = nav.step(&mut env);
            assert!(outcome.stalled, "a loop that cannot move must report stalled");
            assert!(!outcome.arrived);
            assert_eq!(outcome.reading, (10.0, 10.0, 0.0));
        }
    }
}

/// Fifth loop: no forcing, all natural.
/// Two things the earlier loops forced are gone:
/// - Mass vs Energy was a false choice. MER depends on them only
///   through their product, so the loop acts on the product as one
///   thing, split evenly between the two legs. No tie-break by fiat.
/// - The path was re-weighed every step — second-guessing. The loop
///   reads the environment once, chooses, and walks that choice to the
///   gate. The first answer stands.
/// The heading, memory, arrival, and stall reporting stay as they were;
/// the tolerance stays too — exact arrival never comes in floating
/// point, so "close enough" is the loop's own call, not a forced end.
pub mod natural_loop {
    use super::probe_loop::{read, Env};
    use super::PHI;

    /// What the loop chose to act on: the product (mass and energy
    /// together) or the resistance. Only two real choices — the math
    /// makes no distinction inside the product.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Path {
        Product,
        Resistance,
    }

    /// A concrete move: the change to each leg. A product move touches
    /// mass and energy together; a resistance move touches resistance
    /// alone. Untouched legs get zero.
    #[derive(Debug, Clone, Copy)]
    pub struct Move {
        pub dm: f64,
        pub de: f64,
        pub dr: f64,
    }

    impl Move {
        pub fn zero() -> Self {
            Move { dm: 0.0, de: 0.0, dr: 0.0 }
        }
    }

    /// The navigator: same heading and memory as before, plus the path
    /// it committed to on its first reading.
    #[derive(Debug, Clone)]
    pub struct Navigator {
        pub target_mer: f64,
        pub tolerance: f64, // UNVERIFIED — my number for "close enough"
        pub path: Option<Path>,
        pub steps: u32,
        pub last_gap: Option<f64>,
        pub arrived: bool,
        pub stalled: bool,
    }

    impl Navigator {
        pub fn new() -> Self {
            Self::with_target(PHI)
        }

        pub fn with_target(target_mer: f64) -> Self {
            Navigator {
                target_mer,
                tolerance: 0.01,
                path: None,
                steps: 0,
                last_gap: None,
                arrived: false,
                stalled: false,
            }
        }

        fn gap(&self, reading: (f64, f64, f64)) -> f64 {
            let (m, e, r) = reading;
            if !(m > 0.0) || !(e > 0.0) || !(r > 0.0) {
                return f64::INFINITY;
            }
            ((m * e) / r - self.target_mer).abs()
        }

        /// Weigh the two real paths once, from the reading.
        /// Pure function. Below the gate the product closes more;
        /// above it, resistance does. They tie only at the gate
        /// itself, where there is nothing left to move.
        fn choose(reading: (f64, f64, f64), target: f64) -> Path {
            let (m, e, r) = reading;
            let mer = (m * e) / r;
            let w = ((mer / target) - 1.0).abs().min((target / mer - 1.0).abs());
            let mer_product = mer + (target - mer) * w;
            let r_star = (m * e) / target;
            let mer_resistance = (m * e) / (r + (r_star - r) * w);
            if (mer_product - target).abs() <= (mer_resistance - target).abs() {
                Path::Product
            } else {
                Path::Resistance
            }
        }

        /// Decide: the move for the committed path. Chooses once, on
        /// the first call, and stands by it — the first answer stands.
        /// Rule (UNVERIFIED proposal, not a ruling): the product move
        /// scales mass and energy each by sqrt(s), where s is the
        /// factor that would bring MER a weakness-sized step toward
        /// the target; the resistance move is the same weakness-sized
        /// step toward r_star. Arrived means no move. No valid move
        /// means no move.
        pub fn decide(&mut self, reading: (f64, f64, f64)) -> Move {
            if self.gap(reading) <= self.tolerance {
                return Move::zero();
            }
            let (m, e, r) = reading;
            if !m.is_finite() || !e.is_finite() || !r.is_finite()
                || !(m > 0.0) || !(e > 0.0) || !(r > 0.0)
                || !(self.target_mer > 0.0)
            {
                return Move::zero();
            }
            if self.path.is_none() {
                self.path = Some(Self::choose(reading, self.target_mer));
            }
            let path = self.path.unwrap();
            let mer = (m * e) / r;
            let weakness = ((mer / self.target_mer) - 1.0)
                .abs()
                .min((self.target_mer / mer - 1.0).abs());
            match path {
                Path::Product => {
                    let mer_next = mer + (self.target_mer - mer) * weakness;
                    let root = (mer_next / mer).sqrt();
                    Move {
                        dm: m * (root - 1.0),
                        de: e * (root - 1.0),
                        dr: 0.0,
                    }
                }
                Path::Resistance => {
                    let r_star = (m * e) / self.target_mer;
                    Move {
                        dm: 0.0,
                        de: 0.0,
                        dr: (r_star - r) * weakness,
                    }
                }
            }
        }

        /// One full closed step: read → decide → apply → observe, and
        /// update the navigator's own memory.
        pub fn step(&mut self, env: &mut Env) -> StepOutcome {
            let reading = read(env);
            let mv = self.decide(reading);
            apply(env, mv);
            let after = read(env);
            self.steps += 1;
            let gap = self.gap(after);
            if gap <= self.tolerance {
                self.arrived = true;
                self.stalled = false;
            } else if let Some(last) = self.last_gap {
                if gap >= last {
                    self.stalled = true;
                }
            }
            self.last_gap = Some(gap);
            StepOutcome { reading: after, arrived: self.arrived, stalled: self.stalled }
        }
    }

    /// Apply the move to the environment, mutating its state.
    /// Floors at 0.0 (UNVERIFIED choice): no leg goes negative.
    pub fn apply(env: &mut Env, mv: Move) {
        env.mass = (env.mass + mv.dm).max(0.0);
        env.energy = (env.energy + mv.de).max(0.0);
        env.resistance = (env.resistance + mv.dr).max(0.0);
    }

    /// What one step observed: the new state, and the navigator's own
    /// conclusion about it.
    #[derive(Debug, Clone, Copy)]
    pub struct StepOutcome {
        pub reading: (f64, f64, f64),
        pub arrived: bool,
        pub stalled: bool,
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn product_move_splits_evenly_and_path_stays_put() {
            // (5, 10, 100): MER 0.5, below the gate — the product path.
            let mut env = Env::new(5.0, 10.0, 100.0);
            let mut nav = Navigator::new();
            let mut outcome = nav.step(&mut env);
            assert_eq!(nav.path, Some(Path::Product));
            let (m, e, _) = outcome.reading;
            assert!(
                ((m / 5.0) - (e / 10.0)).abs() < 1e-12,
                "mass and energy must scale by the same factor"
            );
            // The path chosen on the first reading is the path walked
            // to the gate — no re-weighing, no second-guessing.
            while !outcome.arrived && nav.steps < 1000 {
                outcome = nav.step(&mut env);
            }
            assert!(outcome.arrived, "the navigator must arrive");
            assert_eq!(nav.path, Some(Path::Product), "the path must not change mid-walk");
            let (m, e, r) = outcome.reading;
            assert!(((m * e) / r - PHI).abs() <= nav.tolerance);
        }

        #[test]
        fn above_the_gate_it_walks_resistance() {
            // (20, 10, 100): MER 2.0, above the gate — resistance path.
            let mut env = Env::new(20.0, 10.0, 100.0);
            let mut nav = Navigator::new();
            let mut outcome = nav.step(&mut env);
            assert_eq!(nav.path, Some(Path::Resistance));
            while !outcome.arrived && nav.steps < 1000 {
                outcome = nav.step(&mut env);
            }
            assert!(outcome.arrived, "the navigator must arrive");
            assert_eq!(nav.path, Some(Path::Resistance));
        }

        #[test]
        fn stuck_loop_reports_stalled_not_silent() {
            let mut env = Env::new(10.0, 10.0, 0.0);
            let mut nav = Navigator::new();
            let _ = nav.step(&mut env);
            let outcome = nav.step(&mut env);
            assert!(outcome.stalled, "a loop that cannot move must report stalled");
            assert!(!outcome.arrived);
            assert_eq!(outcome.reading, (10.0, 10.0, 0.0));
        }

        #[test]
        fn walk_prints_its_own_path() {
            // Demonstration, not a forced endpoint: run the loop and
            // watch it walk. Shown with --nocapture.
            let mut env = Env::new(10.0, 10.0, 100.0);
            let mut nav = Navigator::new();
            let mut outcome = nav.step(&mut env);
            eprintln!(
                "step {:>3}  m={:.4} e={:.4} r={:.4}  gap={:.4}  path={:?}",
                nav.steps,
                outcome.reading.0,
                outcome.reading.1,
                outcome.reading.2,
                nav.last_gap.unwrap(),
                nav.path.unwrap()
            );
            while !outcome.arrived && nav.steps < 1000 {
                outcome = nav.step(&mut env);
                if nav.steps % 20 == 0 || outcome.arrived {
                    eprintln!(
                        "step {:>3}  m={:.4} e={:.4} r={:.4}  gap={:.4}  path={:?}",
                        nav.steps,
                        outcome.reading.0,
                        outcome.reading.1,
                        outcome.reading.2,
                        nav.last_gap.unwrap(),
                        nav.path.unwrap()
                    );
                }
            }
            assert!(outcome.arrived);
            eprintln!("arrived in {} steps", nav.steps);
        }
    }
}

/// Sixth loop: the loop generates the prediction.
/// The earlier loops walked abstract environments. This one reads the
/// live Sun: the driver fetches the GOES 0.1–0.8nm flux from SWPC
/// (the kernel has no HTTP; the driver carries numbers, the loop
/// decides), the loop maps the reading onto its own legs, walks to
/// the gate, and issues a dated space-weather claim in the same shape
/// as the old series — HOLD (quiet) or EMIT (flare expected) — scored
/// by the same rule (M-class line 1.0e-05, 72h window).
pub mod live_loop {
    use super::natural_loop::Navigator;
    use super::natural_loop::Path;
    use super::probe_loop::Env;
    use super::PHI;

    /// M-class line, GIVEN from the claim series (space_navigator.py).
    pub const M_FLARE: f64 = 1.0e-05;

    /// A live reading of the Sun, carried in by the driver.
    #[derive(Debug, Clone, Copy)]
    pub struct LiveReading {
        pub flux_now: f64,
        pub flux_peak_24h: f64,
    }

    /// The mapping from a live reading onto the loop's legs
    /// (UNVERIFIED proposal, mine, not a ruling):
    /// - mass = flux_peak_24h / M_FLARE: how charged the Sun has been.
    /// - energy = flux_now / flux_peak_24h: rising toward 1, falling below.
    /// - resistance = 1/phi: set so the loop's phi-gate lands exactly on
    ///   the M-class line — the loop calls quiet only while the live flux
    ///   sits below the line, and calls a flare once it crosses.
    /// The product mass*energy is the live flux over the line; the split
    /// is the loop's own bookkeeping (v5: the product is one thing).
    /// MER then equals phi * (flux_now / M_FLARE), so MER < phi exactly
    /// when the live flux is below the M line.
    pub fn reading_to_env(reading: &LiveReading) -> Option<Env> {
        let (now, peak) = (reading.flux_now, reading.flux_peak_24h);
        if !now.is_finite() || !peak.is_finite() || !(now > 0.0) || !(peak > 0.0) {
            return None;
        }
        Some(Env::new(peak / M_FLARE, now / peak, 1.0 / PHI))
    }

    /// The gate the loop issues: HOLD (quiet, no M-class+ in 72h) or
    /// EMIT (flare expected in 72h). Same gate names as the scorer.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Gate {
        Hold,
        Emit,
    }

    /// The claim the loop issued, with the walk that produced it.
    #[derive(Debug, Clone)]
    pub struct LoopClaim {
        pub gate: Gate,
        pub claim_text: String,
        pub run_ts: String,
        pub window_close: String,
        pub flux_now: f64,
        pub flux_peak_24h: f64,
        pub mer_at_read: f64,
        pub path: Option<Path>,
        pub steps: u32,
        pub arrived: bool,
        pub stalled: bool,
    }

    /// Issue a claim from a live reading. The loop reads the Sun,
    /// decides which side of the gate it sits on, walks the model to
    /// the gate as its own navigation, and the claim records the
    /// decision plus the walk. A refused reading issues no claim.
    /// Claim text matches the old series word for word (HOLD) and its
    /// mirror (EMIT).
    pub fn issue_claim(
        nav: &mut Navigator,
        reading: &LiveReading,
        run_ts: &str,
        window_close: &str,
    ) -> Option<LoopClaim> {
        let mut env = reading_to_env(reading)?;
        let mer = (env.mass * env.energy) / env.resistance;
        let gate = if mer < PHI { Gate::Hold } else { Gate::Emit };
        let claim_text = match gate {
            Gate::Hold => "Quiet: no M-class+ flare (GOES X-ray 0.1-0.8nm peak flux >= 1.0e-5 W/m^2) within the next 72h",
            Gate::Emit => "Active: M-class+ flare (GOES X-ray 0.1-0.8nm peak flux >= 1.0e-5 W/m^2) within the next 72h",
        };
        let mut outcome = nav.step(&mut env);
        while !outcome.arrived && !outcome.stalled && nav.steps < 1000 {
            outcome = nav.step(&mut env);
        }
        Some(LoopClaim {
            gate,
            claim_text: claim_text.to_string(),
            run_ts: run_ts.to_string(),
            window_close: window_close.to_string(),
            flux_now: reading.flux_now,
            flux_peak_24h: reading.flux_peak_24h,
            mer_at_read: mer,
            path: nav.path,
            steps: nav.steps,
            arrived: outcome.arrived,
            stalled: outcome.stalled,
        })
    }

    /// Score a loop claim by the same rule as the old series
    /// (claim_scorer.py verdict_space): HOLD hits iff the 72h peak
    /// stays below the M line; EMIT hits iff it reaches the line.
    /// No peak recorded means UNVERIFIABLE, never a guess.
    pub fn score_claim(gate: Gate, max_flux_72h: Option<f64>) -> &'static str {
        let peak = match max_flux_72h {
            Some(p) => p,
            None => return "UNVERIFIABLE",
        };
        let hit = peak >= M_FLARE;
        match gate {
            Gate::Emit => {
                if hit {
                    "HIT"
                } else {
                    "MISS"
                }
            }
            Gate::Hold => {
                if hit {
                    "MISS"
                } else {
                    "HIT"
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn calm() -> LiveReading {
            LiveReading { flux_now: 5.0e-06, flux_peak_24h: 1.0e-05 }
        }

        fn charged() -> LiveReading {
            LiveReading { flux_now: 2.0e-05, flux_peak_24h: 2.5e-05 }
        }

        #[test]
        fn gate_sits_on_the_m_line() {
            // MER = phi * (flux_now / M_FLARE): below the line reads
            // quiet, above it reads a flare. The gate is the line.
            let below = LiveReading { flux_now: 0.9e-05, flux_peak_24h: 2.0e-05 };
            let above = LiveReading { flux_now: 1.1e-05, flux_peak_24h: 2.0e-05 };
            let mut nav = Navigator::new();
            let c1 = issue_claim(&mut nav, &below, "t0", "t0+72h").unwrap();
            assert_eq!(c1.gate, Gate::Hold);
            let mut nav = Navigator::new();
            let c2 = issue_claim(&mut nav, &above, "t0", "t0+72h").unwrap();
            assert_eq!(c2.gate, Gate::Emit);
        }

        #[test]
        fn mer_at_read_is_phi_times_flux_over_line() {
            let env = reading_to_env(&calm()).unwrap();
            let mer = (env.mass * env.energy) / env.resistance;
            assert!((mer - PHI * 0.5).abs() < 1e-12);
        }

        #[test]
        fn quiet_claim_scores_by_the_old_rule() {
            let mut nav = Navigator::new();
            let c = issue_claim(&mut nav, &calm(), "t0", "t0+72h").unwrap();
            assert_eq!(c.gate, Gate::Hold);
            assert_eq!(score_claim(c.gate, Some(5.0e-06)), "HIT");
            assert_eq!(score_claim(c.gate, Some(2.0e-05)), "MISS");
            assert_eq!(score_claim(c.gate, None), "UNVERIFIABLE");
        }

        #[test]
        fn emit_claim_scores_by_the_old_rule() {
            let mut nav = Navigator::new();
            let c = issue_claim(&mut nav, &charged(), "t0", "t0+72h").unwrap();
            assert_eq!(c.gate, Gate::Emit);
            assert_eq!(score_claim(c.gate, Some(2.0e-05)), "HIT");
            assert_eq!(score_claim(c.gate, Some(5.0e-06)), "MISS");
            assert_eq!(score_claim(c.gate, None), "UNVERIFIABLE");
        }

        #[test]
        fn bad_reading_issues_no_claim() {
            for r in [
                LiveReading { flux_now: 0.0, flux_peak_24h: 1.0e-05 },
                LiveReading { flux_now: -1.0e-06, flux_peak_24h: 1.0e-05 },
                LiveReading { flux_now: f64::NAN, flux_peak_24h: 1.0e-05 },
                LiveReading { flux_now: 5.0e-06, flux_peak_24h: 0.0 },
            ] {
                let mut nav = Navigator::new();
                assert!(issue_claim(&mut nav, &r, "t0", "t0+72h").is_none());
            }
        }

        #[test]
        fn walk_runs_and_is_recorded_on_the_claim() {
            let mut nav = Navigator::new();
            let c = issue_claim(&mut nav, &calm(), "t0", "t0+72h").unwrap();
            assert!(c.arrived, "the loop must walk to the gate");
            assert!(!c.stalled);
            assert_eq!(c.path, Some(Path::Product));
            assert!(c.steps > 0);
            assert!(c.mer_at_read < PHI);

            let mut nav = Navigator::new();
            let c = issue_claim(&mut nav, &charged(), "t0", "t0+72h").unwrap();
            assert!(c.arrived);
            assert_eq!(c.path, Some(Path::Resistance));
            assert!(c.mer_at_read >= PHI);
        }
    }
}
