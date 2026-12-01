//! Seeded simulation: chance floor of an any-block aggregate over gates that
//! ignore the release and emit Block with a fixed probability.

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
pub struct ObliviousArm {
    pub catch_rate: BTreeMap<String, f64>,
    pub false_block_rate: BTreeMap<String, f64>,
    pub youden_j: BTreeMap<String, f64>,
    pub analytic_block_rate: BTreeMap<String, f64>,
    /// Flattened copy keyed for the pre-registered JSON pointer.
    pub youden_j_at_n_gates_8: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct ObliviousReport {
    pub releases: u32,
    pub block_prob: f64,
    pub gate_counts: Vec<u32>,
    pub any_block: ObliviousArm,
}

/// Analytic block rate of n oblivious gates: 1-(1-p)^n.
pub fn analytic_block(n: u32, p: f64) -> f64 {
    1.0 - (1.0 - p).powi(n as i32)
}

/// Half of the releases are bad, half healthy; gates never look at which.
pub fn oblivious_gate_sim(releases: u32, seed: u64, counts: &[u32], p: f64) -> ObliviousReport {
    let mut rng = SplitMix(seed);
    let (mut catch, mut fb, mut j, mut ana) = (
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    let bad_n = releases / 2;
    let good_n = releases - bad_n;
    for &n in counts {
        let tally = |m: u32, rng: &mut SplitMix| -> f64 {
            let blocked = (0..m).filter(|_| (0..n).any(|_| rng.unit() < p)).count();
            blocked as f64 / m.max(1) as f64
        };
        let c = tally(bad_n, &mut rng);
        let f = tally(good_n, &mut rng);
        let k = format!("n_gates_{n}");
        catch.insert(k.clone(), c);
        fb.insert(k.clone(), f);
        j.insert(k.clone(), c - f);
        ana.insert(k, analytic_block(n, p));
    }
    let at = j.get("n_gates_8").copied().unwrap_or(f64::NAN);
    ObliviousReport {
        releases,
        block_prob: p,
        gate_counts: counts.to_vec(),
        any_block: ObliviousArm {
            catch_rate: catch,
            false_block_rate: fb,
            youden_j: j,
            analytic_block_rate: ana,
            youden_j_at_n_gates_8: at,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analytic_values() {
        assert!((analytic_block(8, 0.1) - 0.569_532_79).abs() < 1e-6);
        assert_eq!(analytic_block(3, 0.0), 0.0);
    }

    #[test]
    fn deterministic() {
        assert_eq!(
            oblivious_gate_sim(400, 7, &[1, 8], 0.1),
            oblivious_gate_sim(400, 7, &[1, 8], 0.1)
        );
    }

    #[test]
    fn extremes() {
        let r = oblivious_gate_sim(100, 1, &[8], 1.0);
        assert_eq!(r.any_block.catch_rate["n_gates_8"], 1.0);
        assert_eq!(r.any_block.youden_j["n_gates_8"], 0.0);
        let r = oblivious_gate_sim(100, 1, &[8], 0.0);
        assert_eq!(r.any_block.false_block_rate["n_gates_8"], 0.0);
    }
}
