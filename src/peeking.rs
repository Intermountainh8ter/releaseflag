//! Seeded simulation: false-block rate of a fixed-horizon one-sided
//! failure-rate z gate checked at k equally spaced interim looks under a
//! true null, with a Bonferroni-split arm.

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
pub struct PeekingArm {
    pub false_block_rate: BTreeMap<String, f64>,
    /// Flattened copy keyed for the pre-registered JSON pointer.
    pub false_block_rate_at_looks_5: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct PeekingReport {
    pub releases: u32,
    pub obs_per_release: u32,
    pub baseline_rate: f64,
    pub look_counts: Vec<u32>,
    pub fixed_gate: PeekingArm,
    pub bonferroni_gate: PeekingArm,
}

/// One-sided normal critical value for level alpha (the levels used here).
pub fn crit_z(alpha: f64) -> f64 {
    const TABLE: [(f64, f64); 5] = [
        (0.05, 1.645),
        (0.025, 1.960),
        (0.01, 2.326),
        (0.005, 2.576),
        (0.0025, 2.807),
    ];
    TABLE
        .iter()
        .min_by(|a, b| (a.0 - alpha).abs().total_cmp(&(b.0 - alpha).abs()))
        .map(|t| t.1)
        .unwrap_or(1.645)
}

fn z_at(fails: u32, n: u32, p: f64) -> f64 {
    let nf = n as f64;
    (fails as f64 - nf * p) / (nf * p * (1.0 - p)).sqrt()
}

/// Every release truly has failure rate `p`. A gate blocks if the z statistic
/// exceeds its critical value at any of `k` equally spaced looks.
pub fn peeking_gate_sim(
    releases: u32,
    seed: u64,
    counts: &[u32],
    obs: u32,
    p: f64,
    alpha: f64,
) -> PeekingReport {
    let mut rng = SplitMix(seed);
    let mut fixed = vec![0u32; counts.len()];
    let mut bonf = vec![0u32; counts.len()];
    for _ in 0..releases {
        let mut prefix = Vec::with_capacity(obs as usize + 1);
        prefix.push(0u32);
        for i in 0..obs as usize {
            let f = (rng.unit() < p) as u32;
            prefix.push(prefix[i] + f);
        }
        for (ci, &k) in counts.iter().enumerate() {
            let zc = crit_z(alpha);
            let zb = crit_z(alpha / k as f64);
            let (mut hit_f, mut hit_b) = (false, false);
            for j in 1..=k {
                let n = obs * j / k;
                let z = z_at(prefix[n as usize], n, p);
                hit_f |= z > zc;
                hit_b |= z > zb;
            }
            fixed[ci] += hit_f as u32;
            bonf[ci] += hit_b as u32;
        }
    }
    let arm = |v: &[u32]| {
        let m: BTreeMap<String, f64> = counts
            .iter()
            .zip(v)
            .map(|(k, c)| (format!("looks_{k}"), *c as f64 / releases.max(1) as f64))
            .collect();
        let at = m.get("looks_5").copied().unwrap_or(f64::NAN);
        PeekingArm {
            false_block_rate: m,
            false_block_rate_at_looks_5: at,
        }
    };
    PeekingReport {
        releases,
        obs_per_release: obs,
        baseline_rate: p,
        look_counts: counts.to_vec(),
        fixed_gate: arm(&fixed),
        bonferroni_gate: arm(&bonf),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(
            peeking_gate_sim(100, 7, &[1, 5], 200, 0.1, 0.05),
            peeking_gate_sim(100, 7, &[1, 5], 200, 0.1, 0.05)
        );
    }

    #[test]
    fn crit_values() {
        assert_eq!(crit_z(0.05), 1.645);
        assert_eq!(crit_z(0.01), 2.326);
    }

    #[test]
    fn more_looks_never_block_less() {
        let r = peeking_gate_sim(300, 3, &[1, 5], 400, 0.1, 0.05);
        let m = &r.fixed_gate.false_block_rate;
        assert!(m["looks_5"] >= m["looks_1"]);
    }

    #[test]
    fn zero_rate_never_blocks() {
        let r = peeking_gate_sim(50, 1, &[5], 100, 1e-9, 0.05);
        assert_eq!(r.fixed_gate.false_block_rate["looks_5"], 0.0);
    }
}
