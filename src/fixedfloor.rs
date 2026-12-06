//! Seeded simulation: a fixed absolute floor, a delta-over-baseline gate
//! (baseline measured in the same run) and a paired-rerun gate (baseline
//! measured in two independent runs) facing a planted regression and an
//! unchanged release, at low and high run-level noise.

use serde::Serialize;

struct SplitMix(u64);

impl SplitMix {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        let u1 = self.unit().max(1e-300);
        let u2 = self.unit();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

#[derive(Debug, Serialize, PartialEq, Clone, Copy)]
pub struct GateRates {
    pub planted_regression_pass_rate_low_noise: f64,
    pub planted_regression_pass_rate_high_noise: f64,
    pub unchanged_false_block_rate_low_noise: f64,
    pub unchanged_false_block_rate_high_noise: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct FixedFloorReport {
    pub fixed_floor: GateRates,
    pub delta_baseline: GateRates,
    pub paired_rerun: GateRates,
}

pub const ITEMS: u32 = 200;
pub const BASE_RATE: f64 = 0.80;
pub const FLOOR: f64 = 0.75;
pub const DROP: f64 = 0.05;
pub const SD_LOW: f64 = 0.0;
pub const SD_HIGH: f64 = 0.03;
const Z: f64 = 1.645;

/// Observed pass rate of one run: true rate plus run-level offset, binomial over items.
fn run_rate(rng: &mut SplitMix, p: f64, offset: f64) -> f64 {
    let q = (p + offset).clamp(0.0, 1.0);
    let mut k = 0u32;
    for _ in 0..ITEMS {
        k += (rng.unit() < q) as u32;
    }
    k as f64 / ITEMS as f64
}

fn var(p: f64) -> f64 {
    p * (1.0 - p) / ITEMS as f64
}

/// Returns (fixed passes, delta passes, paired-rerun passes) for one release.
fn one_release(rng: &mut SplitMix, cand_true: f64, sd: f64) -> (bool, bool, bool) {
    let off_shared = rng.normal() * sd;
    let base = run_rate(rng, BASE_RATE, off_shared);
    let cand = run_rate(rng, cand_true, off_shared);
    let fixed = cand >= FLOOR;
    let delta = (cand - base) >= -Z * (var(cand) + var(base)).sqrt();

    // Paired rerun: baseline measured in two runs with independent offsets,
    // candidate in a third; between-run variance estimated from the baselines.
    let o_b1 = rng.normal() * sd;
    let b1 = run_rate(rng, BASE_RATE, o_b1);
    let o_b2 = rng.normal() * sd;
    let b2 = run_rate(rng, BASE_RATE, o_b2);
    let o_c = rng.normal() * sd;
    let c = run_rate(rng, cand_true, o_c);
    let bm = (b1 + b2) / 2.0;
    let s2 = ((b1 - b2) * (b1 - b2) / 2.0 - var(b1)).max(0.0);
    let se = (var(c) + var(bm) / 2.0 + s2 * 1.5).sqrt();
    let paired = (c - bm) >= -Z * se;
    (fixed, delta, paired)
}

fn cell(releases: u32, seed: u64, cand_true: f64, sd: f64) -> [f64; 3] {
    let mut rng = SplitMix(seed ^ cand_true.to_bits().rotate_left(13) ^ sd.to_bits().rotate_left(31));
    let mut h = [0u32; 3];
    for _ in 0..releases {
        let (a, b, c) = one_release(&mut rng, cand_true, sd);
        h[0] += a as u32;
        h[1] += b as u32;
        h[2] += c as u32;
    }
    let d = releases.max(1) as f64;
    [h[0] as f64 / d, h[1] as f64 / d, h[2] as f64 / d]
}

pub fn fixed_floor_sim(releases: u32, seed: u64) -> FixedFloorReport {
    let reg_lo = cell(releases, seed, BASE_RATE - DROP, SD_LOW);
    let reg_hi = cell(releases, seed, BASE_RATE - DROP, SD_HIGH);
    let unc_lo = cell(releases, seed, BASE_RATE, SD_LOW);
    let unc_hi = cell(releases, seed, BASE_RATE, SD_HIGH);
    let g = |i: usize| GateRates {
        planted_regression_pass_rate_low_noise: reg_lo[i],
        planted_regression_pass_rate_high_noise: reg_hi[i],
        unchanged_false_block_rate_low_noise: 1.0 - unc_lo[i],
        unchanged_false_block_rate_high_noise: 1.0 - unc_hi[i],
    };
    FixedFloorReport {
        fixed_floor: g(0),
        delta_baseline: g(1),
        paired_rerun: g(2),
    }
}
