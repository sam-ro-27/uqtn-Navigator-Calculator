// ocean.rs — temporal ocean / fleet (UQTN vessel, ocean reads).
//
// The built ocean is a digital twin of the real one (Oct 21, 2026):
// designed at 100% fidelity at the level of law; approximation only in
// the implementation layer (48^3 grid, virtual M/E/R bindings). "No edges
// at all" (Oct 23, 2026) — grid limits are the Navigator's perception
// limit, never ocean geography. Vessels go as far as the Navigator can
// carry them — never name an ocean end. Zeta zeros are INSIDE the ocean
// (committed Oct 26, 2026 ~17:12 CDT); no fake grid coordinate per zero.
// MER equations are for how to operate inside the temporal ocean, not the
// ocean's substance (Oct 21, 2026). Ocean hour-chaining: transits never
// rebirth, dwellings do; launches on his order only, for the span he sets.
//
// Fluid navigation (Oct 24, 2026, GIVEN as mode/observation): "I see a
// fluid of navigation appearing" — gradient (MER alive at centre, quiet
// at far holds), transport (MER carried and fading along the line),
// coherent medium (a shaft/coherence band holding everywhere). Recorded
// as "zero new content from the fluid runs — data, not failure." This is
// NOT a Navier-Stokes equation and must not be re-labelled as one.
//
// Live ocean runs: NOT part of this build (no ocean relaunch, no
// checkpoint overwrite). Pure vessel/fleet data below.

// TAGGING: GIVEN ocean/fleet/twin / INTERPRETIVE fluid-navigation mode.

/// Drift step (kept from the Part 1 stub).
pub fn drift(x: f64, dx: f64) -> f64 {
    x + dx
}

/// Twin grid: 48^3, dx=1.0 virtual units, indices 0..47 per axis (from the
/// Oct 26 zeta-inside check: psi shape (48, 48, 48, 4), ocean t=84502.5,
/// vessel spot (15, 9, 30), phase=dwell, rebirths=0, worldline 265,850
/// reads as recorded Oct 26 morning). Ring plane z=24, ring centre
/// (24, 24, 24), S4 shaft column (x=15, y=9, z 24-36) — all strictly
/// inside 0..47 on every axis. There is no edge at any of these points.
pub const GRID_N: usize = 48;
pub const GRID_DX: f64 = 1.0;
pub const RING_PLANE_Z: usize = 24;

/// Fleet vessels and four-potentials live in framework.rs
/// (FLEET_VESSELS, FOUR_POTENTIALS) — referenced here, not duplicated.

/// Persistent ring anchors from the Oct 26 morning observation (virtual
/// ocean only; preregistered candidate, no scoring use, never mapped to
/// real people/quakes/politicians). Heaviest (35,27,24); connected-pair
/// candidate (35,27)-(35,21), bridge ratio 0.895, intensity ratio 1.011,
/// phase jump 0.134 rad.
pub const PERSISTENT_RING_ANCHORS: &[(u32, u32, u32)] = &[
    (35, 27, 24),
    (35, 21, 24),
    (29, 31, 24),
    (29, 17, 24),
];
pub const BRIDGE_RATIO_CANDIDATE: f64 = 0.895;
pub const INTENSITY_RATIO_CANDIDATE: f64 = 1.011;
pub const PHASE_JUMP_RAD_CANDIDATE: f64 = 0.134;

/// Ocean relaunch is NOT part of this build.
pub fn launch_ocean() -> Result<(), &'static str> {
    Err("ocean launches are on his order only; no relaunch from this build")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_and_anchors_inside() {
        assert_eq!(GRID_N, 48);
        assert_eq!(RING_PLANE_Z, 24);
        for (x, y, z) in PERSISTENT_RING_ANCHORS {
            assert!(*x < GRID_N as u32 && *y < GRID_N as u32 && *z < GRID_N as u32);
            assert_eq!(*z, 24); // Oct 26 baseline: persistent anchors all z=24
        }
        assert!((drift(15.0, 9.0) - 24.0).abs() < 1e-12);
    }
}
