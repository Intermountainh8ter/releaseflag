//! Seeded simulation: any-block false-block rate over N gates whose marginal
//! false-fail rate is fixed at p, with a shared-shock correlation rho.
//! With probability rho all gates share one Bernoulli(p) draw, else each
//! gate draws independently, so every gate's marginal stays p.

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
pub struct CorrArm {
    pub false_block_rate: BTreeMap<String, f64>,
    pub analytic_false_block_rate: BTreeMap<String, f64>,
    /// Flattened copies keyed for pre-registered JSON pointers.
    pub false_block_rate_at_n_gates_8_rho_0_5: f64,
    pub false_block_rate_at_n_gates_8_rho_0: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct CorrReport {
    pub runs: u32,
    pub p_false_block: f64,
    pub gate_counts: Vec<u32>,
    pub rhos: Vec<f64>,
    pub any_block: CorrArm,
}

/// Analytic any-block rate: rho*p + (1-rho)*(1-(1-p)^n).
pub fn analytic_corr_any(n: u32, rho: f64, p: f64) -> f64 {
    rho * p + (1.0 - rho) * (1.0 - (1.0 - p).powi(n as i32))
}

fn key(n: u32, rho: f64) -> String {
    format!("n_gates_{n}_rho_{}", format!("{rho}").replace('.', "_"))
}

pub fn corr_gate_sim(runs: u32, seed: u64, counts: &[u32], rhos: &[f64], p: f64) -> CorrReport {
    let mut rng = SplitMix(seed);
    let (mut rates, mut analytic) = (BTreeMap::new(), BTreeMap::new());
    for &rho in rhos {
        for &n in counts {
            let mut blocked = 0u32;
            for _ in 0..runs {
                let any = if rng.unit() < rho {
                    rng.unit() < p
                } else {
                    (0..n).fold(false, |acc, _| (rng.unit() < p) | acc)
                };
                blocked += any as u32;
            }
            rates.insert(key(n, rho), blocked as f64 / runs as f64);
            analytic.insert(key(n, rho), analytic_corr_any(n, rho, p));
        }
    }
    let get = |k: &str| rates.get(k).copied().unwrap_or(f64::NAN);
    CorrReport {
        runs,
        p_false_block: p,
        gate_counts: counts.to_vec(),
        rhos: rhos.to_vec(),
        any_block: CorrArm {
            false_block_rate_at_n_gates_8_rho_0_5: get("n_gates_8_rho_0_5"),
            false_block_rate_at_n_gates_8_rho_0: get("n_gates_8_rho_0"),
            false_block_rate: rates,
            analytic_false_block_rate: analytic,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analytic_values() {
        assert!((analytic_corr_any(8, 0.5, 0.1) - 0.3348).abs() < 1e-3);
        assert!((analytic_corr_any(8, 0.0, 0.1) - 0.5695).abs() < 1e-3);
        assert!((analytic_corr_any(8, 1.0, 0.1) - 0.1).abs() < 1e-12);
    }

    #[test]
    fn deterministic_and_ordered() {
        let a = corr_gate_sim(500, 7, &[1, 8], &[0.0, 0.5, 1.0], 0.1);
        let b = corr_gate_sim(500, 7, &[1, 8], &[0.0, 0.5, 1.0], 0.1);
        assert_eq!(a, b);
        assert!(
            a.any_block.false_block_rate_at_n_gates_8_rho_0
                > a.any_block.false_block_rate_at_n_gates_8_rho_0_5
        );
    }

    #[test]
    fn extremes() {
        let z = corr_gate_sim(100, 1, &[8], &[0.0, 0.5], 0.0);
        assert_eq!(z.any_block.false_block_rate_at_n_gates_8_rho_0_5, 0.0);
        let o = corr_gate_sim(100, 1, &[8], &[0.0, 0.5], 1.0);
        assert_eq!(o.any_block.false_block_rate_at_n_gates_8_rho_0_5, 1.0);
    }
}
