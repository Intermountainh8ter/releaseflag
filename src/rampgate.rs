//! Seeded simulation: a staged canary ramp (1%/5%/25%/100% of traffic) with a
//! per-stage one-sided failure-rate z gate against a known baseline,
//! Bonferroni-split over the stages. Reports, per true regression size, the
//! share caught before 25% exposure and the mean cumulative exposure at
//! detection.

use serde::Serialize;
use std::collections::BTreeMap;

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
}

pub const STAGES: [f64; 4] = [0.01, 0.05, 0.25, 1.0];

#[derive(Debug, Serialize, PartialEq)]
pub struct RampGateReport {
    pub releases: u32,
    pub requests_at_full_traffic: u32,
    pub baseline_rate: f64,
    pub z_critical: f64,
    pub deltas: Vec<f64>,
    /// delta key -> stage index (1-based) -> share first blocked at that stage
    pub first_block_share_by_stage: BTreeMap<String, BTreeMap<String, f64>>,
    pub summary: BTreeMap<String, f64>,
}

pub fn delta_key(d: f64) -> String {
    format!("{d:.2}")
}

/// One-sided normal critical value for tail probability `a` (Acklam-free bisection on erfc).
pub fn z_for_tail(a: f64) -> f64 {
    let (mut lo, mut hi) = (0.0f64, 10.0f64);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if 0.5 * erfc(mid / std::f64::consts::SQRT_2) > a {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn erfc(x: f64) -> f64 {
    // Numerical Recipes erfcc, |error| < 1.2e-7
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let r = t
        * (-z * z - 1.265_512_23
            + t * (1.000_023_68
                + t * (0.374_091_96
                    + t * (0.096_784_18
                        + t * (-0.186_288_06
                            + t * (0.278_868_07
                                + t * (-1.135_203_98
                                    + t * (1.488_515_87
                                        + t * (-0.822_152_23 + t * 0.170_872_77)))))))))
            .exp();
    if x >= 0.0 {
        r
    } else {
        2.0 - r
    }
}

pub fn ramp_gate_sim(releases: u32, seed: u64, deltas: &[f64], n_full: u32, p0: f64) -> RampGateReport {
    let z_crit = z_for_tail(0.05 / STAGES.len() as f64);
    let mut first = BTreeMap::new();
    let mut summary = BTreeMap::new();
    for &d in deltas {
        let mut rng = SplitMix(seed ^ d.to_bits().rotate_left(13));
        let mut counts = [0u32; 4];
        let mut exposure_sum = 0.0;
        for _ in 0..releases {
            let mut cum = 0.0;
            for (i, &f) in STAGES.iter().enumerate() {
                let n = (f * n_full as f64).round() as u32;
                cum += f;
                let p = p0 + d;
                let mut fails = 0u32;
                for _ in 0..n {
                    fails += (rng.unit() < p) as u32;
                }
                let z = (fails as f64 / n as f64 - p0) / (p0 * (1.0 - p0) / n as f64).sqrt();
                if z > z_crit {
                    counts[i] += 1;
                    exposure_sum += cum;
                    break;
                }
            }
        }
        let r = releases.max(1) as f64;
        let k = delta_key(d);
        let mut m = BTreeMap::new();
        for (i, c) in counts.iter().enumerate() {
            m.insert((i + 1).to_string(), *c as f64 / r);
        }
        first.insert(k.clone(), m);
        let caught: u32 = counts.iter().sum();
        let before25 = (counts[0] + counts[1]) as f64 / r;
        summary.insert(format!("share_caught_before_25pct_exposure_delta_{k}"), before25);
        summary.insert(format!("share_caught_any_stage_delta_{k}"), caught as f64 / r);
        summary.insert(
            format!("mean_cumulative_exposure_at_detection_delta_{k}"),
            if caught > 0 { exposure_sum / caught as f64 } else { 0.0 },
        );
    }
    RampGateReport {
        releases,
        requests_at_full_traffic: n_full,
        baseline_rate: p0,
        z_critical: z_crit,
        deltas: deltas.to_vec(),
        first_block_share_by_stage: first,
        summary,
    }
}
