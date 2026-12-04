//! Seeded simulation: the same symmetric label flipping applied to a
//! re-measured baseline arm and the candidate arm of an unchanged release.
//! Compares a paired two-proportion z gate with a fixed-baseline z gate.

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

#[derive(Debug, Serialize, PartialEq)]
pub struct Rates {
    pub paired_z: f64,
    pub fixed_z: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct PairedNoiseReport {
    pub releases: u32,
    pub obs_per_arm: u32,
    pub true_rate: f64,
    pub alpha: f64,
    pub flip_probabilities: Vec<f64>,
    pub false_block_rate_by_flip: BTreeMap<String, Rates>,
}

pub fn flip_key(e: f64) -> String {
    format!("e_{e}")
}

fn observe_arm(rng: &mut SplitMix, n: u32, p: f64, e: f64) -> u32 {
    let mut fails = 0;
    for _ in 0..n {
        let truth = rng.unit() < p;
        let observed = if rng.unit() < e { !truth } else { truth };
        fails += observed as u32;
    }
    fails
}

/// Pooled two-proportion z for candidate minus baseline; 0 when degenerate.
fn paired_z_stat(cand: u32, base: u32, n: u32) -> f64 {
    let nf = n as f64;
    let pool = (cand + base) as f64 / (2.0 * nf);
    let se = (pool * (1.0 - pool) * 2.0 / nf).sqrt();
    if se == 0.0 {
        0.0
    } else {
        (cand as f64 - base as f64) / nf / se
    }
}

pub fn paired_noise_sim(
    releases: u32,
    seed: u64,
    flips: &[f64],
    obs: u32,
    p: f64,
    alpha: f64,
) -> PairedNoiseReport {
    let zc = crate::peeking::crit_z(alpha);
    let nf = obs as f64;
    let mut out = BTreeMap::new();
    for &e in flips {
        let mut rng = SplitMix(seed ^ e.to_bits().rotate_left(17));
        let (mut paired_hits, mut fixed_hits) = (0u32, 0u32);
        for _ in 0..releases {
            let base = observe_arm(&mut rng, obs, p, e);
            let cand = observe_arm(&mut rng, obs, p, e);
            paired_hits += (paired_z_stat(cand, base, obs) > zc) as u32;
            let z = (cand as f64 - nf * p) / (nf * p * (1.0 - p)).sqrt();
            fixed_hits += (z > zc) as u32;
        }
        let d = releases.max(1) as f64;
        out.insert(
            flip_key(e),
            Rates {
                paired_z: paired_hits as f64 / d,
                fixed_z: fixed_hits as f64 / d,
            },
        );
    }
    PairedNoiseReport {
        releases,
        obs_per_arm: obs,
        true_rate: p,
        alpha,
        flip_probabilities: flips.to_vec(),
        false_block_rate_by_flip: out,
    }
}
