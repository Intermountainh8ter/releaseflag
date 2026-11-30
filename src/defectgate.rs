//! Seeded simulation: false-block rate of an any-fail gate and a
//! strict-majority-fail gate over k tests on a healthy release, when each test
//! is independently defective (always fails) with probability d and otherwise
//! flakes with probability f.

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
pub struct DefectArm {
    pub false_block_rate: BTreeMap<String, f64>,
    pub analytic_false_block_rate: BTreeMap<String, f64>,
    /// Flattened copy keyed for the pre-registered JSON pointer.
    pub false_block_rate_at_k_8_defect_0_2: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct DefectReport {
    pub runs: u32,
    pub flake_rate: f64,
    pub test_counts: Vec<u32>,
    pub defect_fractions: Vec<f64>,
    pub any_fail: DefectArm,
    pub majority_fail: DefectArm,
}

/// Per-test fail probability on a healthy release: d + (1-d)*f.
pub fn fail_prob(d: f64, f: f64) -> f64 {
    d + (1.0 - d) * f
}

/// Analytic any-fail rate: 1-(1-q)^k.
pub fn analytic_any(k: u32, d: f64, f: f64) -> f64 {
    1.0 - (1.0 - fail_prob(d, f)).powi(k as i32)
}

/// Analytic strict-majority rate: P(Binomial(k,q) > k/2).
pub fn analytic_majority(k: u32, d: f64, f: f64) -> f64 {
    let q = fail_prob(d, f);
    let mut c = 1.0f64;
    let mut total = 0.0;
    for i in 0..=k {
        if i > 0 {
            c = c * (k - i + 1) as f64 / i as f64;
        }
        if 2 * i > k {
            total += c * q.powi(i as i32) * (1.0 - q).powi((k - i) as i32);
        }
    }
    total
}

fn key(k: u32, d: f64) -> String {
    format!("k_{k}_defect_{}", format!("{d}").replace('.', "_"))
}

pub fn defect_gate_sim(
    runs: u32,
    seed: u64,
    counts: &[u32],
    defects: &[f64],
    f: f64,
) -> DefectReport {
    let mut rng = SplitMix(seed);
    let (mut any_r, mut any_a) = (BTreeMap::new(), BTreeMap::new());
    let (mut maj_r, mut maj_a) = (BTreeMap::new(), BTreeMap::new());
    for &d in defects {
        for &k in counts {
            let (mut any_b, mut maj_b) = (0u32, 0u32);
            for _ in 0..runs {
                let fails = (0..k)
                    .filter(|_| {
                        let defective = rng.unit() < d;
                        let flake = rng.unit() < f;
                        defective || flake
                    })
                    .count() as u32;
                any_b += (fails > 0) as u32;
                maj_b += (2 * fails > k) as u32;
            }
            let kk = key(k, d);
            any_r.insert(kk.clone(), any_b as f64 / runs as f64);
            any_a.insert(kk.clone(), analytic_any(k, d, f));
            maj_r.insert(kk.clone(), maj_b as f64 / runs as f64);
            maj_a.insert(kk, analytic_majority(k, d, f));
        }
    }
    let get = |m: &BTreeMap<String, f64>| m.get("k_8_defect_0_2").copied().unwrap_or(f64::NAN);
    DefectReport {
        runs,
        flake_rate: f,
        test_counts: counts.to_vec(),
        defect_fractions: defects.to_vec(),
        any_fail: DefectArm {
            false_block_rate_at_k_8_defect_0_2: get(&any_r),
            false_block_rate: any_r,
            analytic_false_block_rate: any_a,
        },
        majority_fail: DefectArm {
            false_block_rate_at_k_8_defect_0_2: get(&maj_r),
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
        assert!((analytic_any(8, 0.2, 0.05) - 0.8886).abs() < 1e-3);
        assert!((analytic_any(1, 0.0, 0.05) - 0.05).abs() < 1e-12);
        assert!((analytic_majority(1, 0.0, 0.5) - 0.5).abs() < 1e-12);
        assert!(analytic_majority(8, 0.2, 0.05) < analytic_any(8, 0.2, 0.05));
    }

    #[test]
    fn deterministic_and_ordered() {
        let a = defect_gate_sim(500, 7, &[1, 8], &[0.0, 0.2], 0.05);
        let b = defect_gate_sim(500, 7, &[1, 8], &[0.0, 0.2], 0.05);
        assert_eq!(a, b);
        assert!(
            a.any_fail.false_block_rate_at_k_8_defect_0_2
                > a.majority_fail.false_block_rate_at_k_8_defect_0_2
        );
    }

    #[test]
    fn extremes() {
        let z = defect_gate_sim(100, 1, &[8], &[0.0, 0.2], 0.0);
        assert_eq!(z.any_fail.false_block_rate["k_8_defect_0"], 0.0);
        let o = defect_gate_sim(100, 1, &[8], &[1.0, 0.2], 0.0);
        assert_eq!(o.majority_fail.false_block_rate["k_8_defect_1"], 1.0);
    }
}
