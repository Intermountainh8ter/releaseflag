//! Seeded simulation: compound false-block rate of an any-block merge vs a
//! strict-majority-block merge over N independent noisy upstream sources.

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
pub struct MergeArm {
    pub false_block_rate: BTreeMap<String, f64>,
    pub analytic_false_block_rate: BTreeMap<String, f64>,
    /// Flattened copy keyed for pre-registered JSON pointers.
    pub false_block_rate_at_n_sources_8: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct MergeReport {
    pub runs: u32,
    pub p_false_block: f64,
    pub source_counts: Vec<u32>,
    pub any_block: MergeArm,
    pub majority: MergeArm,
}

fn binom_pmf(n: u32, p: f64, k: u32) -> f64 {
    let mut c = 1.0f64;
    for i in 0..k {
        c = c * (n - i) as f64 / (i + 1) as f64;
    }
    c * p.powi(k as i32) * (1.0 - p).powi((n - k) as i32)
}

/// Analytic P(any of n blocks) = 1 - (1-p)^n.
pub fn analytic_any(n: u32, p: f64) -> f64 {
    1.0 - (1.0 - p).powi(n as i32)
}

/// Analytic P(strictly more than n/2 block).
pub fn analytic_majority(n: u32, p: f64) -> f64 {
    (0..=n)
        .filter(|k| 2 * k > n)
        .map(|k| binom_pmf(n, p, k))
        .sum()
}

pub fn merge_sim(runs: u32, seed: u64, counts: &[u32], p: f64) -> MergeReport {
    let mut rng = SplitMix(seed);
    let (mut any_r, mut maj_r) = (BTreeMap::new(), BTreeMap::new());
    let (mut any_a, mut maj_a) = (BTreeMap::new(), BTreeMap::new());
    for &n in counts {
        let (mut na, mut nm) = (0u32, 0u32);
        for _ in 0..runs {
            let k = (0..n).filter(|_| rng.unit() < p).count() as u32;
            na += (k >= 1) as u32;
            nm += (2 * k > n) as u32;
        }
        let key = format!("n_sources_{n}");
        any_r.insert(key.clone(), na as f64 / runs as f64);
        maj_r.insert(key.clone(), nm as f64 / runs as f64);
        any_a.insert(key.clone(), analytic_any(n, p));
        maj_a.insert(key, analytic_majority(n, p));
    }
    let at8 = |m: &BTreeMap<String, f64>| m.get("n_sources_8").copied().unwrap_or(f64::NAN);
    MergeReport {
        runs,
        p_false_block: p,
        source_counts: counts.to_vec(),
        any_block: MergeArm {
            false_block_rate_at_n_sources_8: at8(&any_r),
            false_block_rate: any_r,
            analytic_false_block_rate: any_a,
        },
        majority: MergeArm {
            false_block_rate_at_n_sources_8: at8(&maj_r),
            false_block_rate: maj_r,
            analytic_false_block_rate: maj_a,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analytic_values() {
        assert!((analytic_any(8, 0.1) - 0.5695).abs() < 1e-3);
        assert!((analytic_any(1, 0.1) - 0.1).abs() < 1e-12);
        assert!((analytic_majority(1, 0.1) - 0.1).abs() < 1e-12);
        assert!(analytic_majority(8, 0.1) < 0.01);
    }

    #[test]
    fn deterministic_and_ordered() {
        let a = merge_sim(500, 7, &[1, 4, 8], 0.1);
        let b = merge_sim(500, 7, &[1, 4, 8], 0.1);
        assert_eq!(a, b);
        assert!(
            a.any_block.false_block_rate_at_n_sources_8
                >= a.majority.false_block_rate_at_n_sources_8
        );
    }

    #[test]
    fn extremes() {
        let z = merge_sim(100, 1, &[8], 0.0);
        assert_eq!(z.any_block.false_block_rate_at_n_sources_8, 0.0);
        let o = merge_sim(100, 1, &[8], 1.0);
        assert_eq!(o.majority.false_block_rate_at_n_sources_8, 1.0);
    }
}
