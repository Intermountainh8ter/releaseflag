//! Seeded simulation: false-pass rate of a retry-until-pass rule over k
//! reruns of a test that fails each run with marginal probability q, when with
//! probability rho all reruns share one failure draw and otherwise are
//! independent.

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
pub struct RetryArm {
    pub false_pass_rate: BTreeMap<String, f64>,
    pub analytic_false_pass_rate: BTreeMap<String, f64>,
    /// Independent-runs formula 1-q^k at the same k, keyed like the rates.
    pub independent_formula: BTreeMap<String, f64>,
    /// Flattened copy keyed for the pre-registered JSON pointer.
    pub false_pass_rate_at_k_4_rho_0_5: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct RetryReport {
    pub runs: u32,
    pub fail_prob: f64,
    pub rerun_counts: Vec<u32>,
    pub correlations: Vec<f64>,
    pub single_run_pass_rate: f64,
    pub any_pass: RetryArm,
}

/// Analytic false-pass rate: 1-(rho*q+(1-rho)*q^k).
pub fn analytic_false_pass(k: u32, rho: f64, q: f64) -> f64 {
    1.0 - (rho * q + (1.0 - rho) * q.powi(k as i32))
}

fn key(k: u32, rho: f64) -> String {
    format!("k_{k}_rho_{}", format!("{rho}").replace('.', "_"))
}

pub fn retry_gate_sim(runs: u32, seed: u64, counts: &[u32], rhos: &[f64], q: f64) -> RetryReport {
    let mut rng = SplitMix(seed);
    let (mut sim, mut ana, mut ind) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    for &rho in rhos {
        for &k in counts {
            let mut passed = 0u32;
            for _ in 0..runs {
                let shared = rng.unit() < rho;
                let pass = if shared {
                    rng.unit() >= q
                } else {
                    (0..k).any(|_| rng.unit() >= q)
                };
                passed += pass as u32;
            }
            let kk = key(k, rho);
            sim.insert(kk.clone(), passed as f64 / runs as f64);
            ana.insert(kk.clone(), analytic_false_pass(k, rho, q));
            ind.insert(kk, analytic_false_pass(k, 0.0, q));
        }
    }
    let at = sim.get("k_4_rho_0_5").copied().unwrap_or(f64::NAN);
    RetryReport {
        runs,
        fail_prob: q,
        rerun_counts: counts.to_vec(),
        correlations: rhos.to_vec(),
        single_run_pass_rate: 1.0 - q,
        any_pass: RetryArm {
            false_pass_rate_at_k_4_rho_0_5: at,
            false_pass_rate: sim,
            analytic_false_pass_rate: ana,
            independent_formula: ind,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analytic_values() {
        assert!((analytic_false_pass(4, 0.5, 0.3) - 0.84595).abs() < 1e-9);
        assert!((analytic_false_pass(4, 0.0, 0.3) - 0.9919).abs() < 1e-9);
        assert!((analytic_false_pass(1, 0.7, 0.3) - 0.7).abs() < 1e-12);
    }

    #[test]
    fn deterministic_and_ordered() {
        let a = retry_gate_sim(500, 7, &[1, 4], &[0.0, 0.5], 0.3);
        let b = retry_gate_sim(500, 7, &[1, 4], &[0.0, 0.5], 0.3);
        assert_eq!(a, b);
        assert!(
            a.any_pass.false_pass_rate["k_4_rho_0"] > a.any_pass.false_pass_rate_at_k_4_rho_0_5
        );
    }

    #[test]
    fn extremes() {
        let r = retry_gate_sim(100, 1, &[4], &[0.0, 1.0], 0.0);
        assert_eq!(r.any_pass.false_pass_rate["k_4_rho_1"], 1.0);
        let r = retry_gate_sim(100, 1, &[4], &[0.5], 1.0);
        assert_eq!(r.any_pass.false_pass_rate["k_4_rho_0_5"], 0.0);
    }
}
