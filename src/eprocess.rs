//! Seeded simulation: a Bernoulli likelihood-ratio e-process gate (block when
//! the running e-value reaches 1/alpha at any look) against the fixed-horizon
//! z gate, under a true null and under a true regression.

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
pub struct EprocessReport {
    pub releases: u32,
    pub obs_per_release: u32,
    pub baseline_rate: f64,
    pub alternative_rate: f64,
    pub regression_rate: f64,
    pub block_threshold: f64,
    pub look_counts: Vec<u32>,
    pub false_block_rate: BTreeMap<String, f64>,
    /// Flattened copy keyed for the pre-registered JSON pointer.
    pub false_block_rate_at_looks_5: f64,
    pub detection_rate: BTreeMap<String, f64>,
    pub detection_rate_at_looks_5: f64,
    pub fixed_z_detection_rate_at_looks_5: f64,
}

/// Log e-value after the first `n` observations with `fails` failures.
fn log_e(fails: u32, n: u32, p: f64, q: f64) -> f64 {
    fails as f64 * (q / p).ln() + (n - fails) as f64 * ((1.0 - q) / (1.0 - p)).ln()
}

fn z_at(fails: u32, n: u32, p: f64) -> f64 {
    let nf = n as f64;
    (fails as f64 - nf * p) / (nf * p * (1.0 - p)).sqrt()
}

/// Per look count: fraction of releases blocked by the e-process, and (for the
/// fixed z gate) by any-look rejection at the same looks.
fn run(
    releases: u32,
    rng: &mut SplitMix,
    counts: &[u32],
    obs: u32,
    true_rate: f64,
    p: f64,
    q: f64,
    alpha: f64,
) -> (Vec<f64>, Vec<f64>) {
    let thr = (1.0 / alpha).ln();
    let zc = crate::peeking::crit_z(alpha);
    let mut e_hits = vec![0u32; counts.len()];
    let mut z_hits = vec![0u32; counts.len()];
    for _ in 0..releases {
        let mut prefix = Vec::with_capacity(obs as usize + 1);
        prefix.push(0u32);
        for i in 0..obs as usize {
            let f = (rng.unit() < true_rate) as u32;
            prefix.push(prefix[i] + f);
        }
        for (ci, &k) in counts.iter().enumerate() {
            let (mut he, mut hz) = (false, false);
            for j in 1..=k {
                let n = obs * j / k;
                let f = prefix[n as usize];
                he |= log_e(f, n, p, q) >= thr;
                hz |= z_at(f, n, p) > zc;
            }
            e_hits[ci] += he as u32;
            z_hits[ci] += hz as u32;
        }
    }
    let d = releases.max(1) as f64;
    (
        e_hits.iter().map(|&c| c as f64 / d).collect(),
        z_hits.iter().map(|&c| c as f64 / d).collect(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn eprocess_gate_sim(
    releases: u32,
    seed: u64,
    counts: &[u32],
    obs: u32,
    p: f64,
    q: f64,
    regression: f64,
    alpha: f64,
) -> EprocessReport {
    let mut rng = SplitMix(seed);
    let (null_e, _) = run(releases, &mut rng, counts, obs, p, p, q, alpha);
    let (alt_e, alt_z) = run(releases, &mut rng, counts, obs, regression, p, q, alpha);
    let keyed = |v: &[f64]| -> BTreeMap<String, f64> {
        counts
            .iter()
            .zip(v)
            .map(|(k, r)| (format!("looks_{k}"), *r))
            .collect()
    };
    let false_block_rate = keyed(&null_e);
    let detection_rate = keyed(&alt_e);
    let at5 = |m: &BTreeMap<String, f64>| m.get("looks_5").copied().unwrap_or(f64::NAN);
    let z5 = keyed(&alt_z);
    EprocessReport {
        releases,
        obs_per_release: obs,
        baseline_rate: p,
        alternative_rate: q,
        regression_rate: regression,
        block_threshold: 1.0 / alpha,
        look_counts: counts.to_vec(),
        false_block_rate_at_looks_5: at5(&false_block_rate),
        detection_rate_at_looks_5: at5(&detection_rate),
        fixed_z_detection_rate_at_looks_5: at5(&z5),
        false_block_rate,
        detection_rate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(
            eprocess_gate_sim(100, 7, &[1, 5], 200, 0.1, 0.15, 0.13, 0.05),
            eprocess_gate_sim(100, 7, &[1, 5], 200, 0.1, 0.15, 0.13, 0.05)
        );
    }

    #[test]
    fn log_e_zero_at_start() {
        assert_eq!(log_e(0, 0, 0.1, 0.15), 0.0);
    }

    #[test]
    fn more_looks_never_block_less() {
        let r = eprocess_gate_sim(300, 3, &[1, 20], 400, 0.1, 0.15, 0.2, 0.05);
        assert!(r.detection_rate["looks_20"] >= r.detection_rate["looks_1"]);
    }

    #[test]
    fn zero_rate_never_blocks() {
        let r = eprocess_gate_sim(50, 1, &[5], 100, 1e-9, 0.15, 1e-9, 0.05);
        assert_eq!(r.false_block_rate["looks_5"], 0.0);
    }
}
