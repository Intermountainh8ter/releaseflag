//! Seeded simulation: minimum detectable drop of a paired canary gated by a
//! one-sided exact McNemar test. For each (slice size, discordant share) cell,
//! scans planted old-pass/new-fail drops on a fixed grid and reports the first
//! drop rejected in at least `target` of the replicates.

use crate::canaryhold::critical_b;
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
}

#[derive(Debug, Serialize, PartialEq)]
pub struct MdeCell {
    pub n: u32,
    pub discordant_share: f64,
    /// Smallest grid drop with rejection rate >= target; null when none up to the discordant share.
    pub min_detectable_drop: Option<f64>,
    /// Rejection rate at that drop.
    pub rejection_rate: Option<f64>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct CanaryMdeReport {
    pub replicates: u32,
    pub alpha: f64,
    pub target_power: f64,
    pub drop_step: f64,
    pub grid: Vec<MdeCell>,
}

/// Rejection rate of the exact one-sided McNemar gate at one planted drop.
pub fn rejection_rate(
    rng_seed: u64,
    n: u32,
    disc: f64,
    drop: f64,
    replicates: u32,
    crit: &[usize],
) -> f64 {
    let pb = 0.5 + drop / (2.0 * disc);
    let mut rng = SplitMix(rng_seed);
    let mut rejected = 0u32;
    for _ in 0..replicates {
        let (mut m, mut b) = (0usize, 0usize);
        for _ in 0..n {
            if rng.unit() < disc {
                m += 1;
                if rng.unit() < pb {
                    b += 1;
                }
            }
        }
        if b >= crit[m] {
            rejected += 1;
        }
    }
    rejected as f64 / replicates.max(1) as f64
}

pub fn canary_mde(
    replicates: u32,
    seed: u64,
    cells: &[(u32, f64)],
    step: f64,
    alpha: f64,
    target: f64,
) -> CanaryMdeReport {
    let mut grid = Vec::new();
    for &(n, disc) in cells {
        let crit: Vec<usize> = (0..=n as usize).map(|m| critical_b(m, alpha)).collect();
        let cell_seed = seed ^ (n as u64).rotate_left(23) ^ disc.to_bits().rotate_left(7);
        let mut found = (None, None);
        let mut k = 1u32;
        loop {
            let drop = (k as f64 * step * 1e6).round() / 1e6;
            if drop > disc + 1e-12 {
                break;
            }
            let r = rejection_rate(cell_seed, n, disc, drop, replicates, &crit);
            if r >= target {
                found = (Some(drop), Some(r));
                break;
            }
            k += 1;
        }
        grid.push(MdeCell {
            n,
            discordant_share: disc,
            min_detectable_drop: found.0,
            rejection_rate: found.1,
        });
    }
    CanaryMdeReport {
        replicates,
        alpha,
        target_power: target,
        drop_step: step,
        grid,
    }
}
