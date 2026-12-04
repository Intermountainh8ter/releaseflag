//! Seeded simulation: symmetric label flipping (judge error) on every trial of
//! an unchanged release, and the resulting false-block rate of the e-process
//! gate (any of 5 looks) and the fixed-horizon z gate (final look only).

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
    pub eprocess: f64,
    pub fixed_z: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct NoisyGateReport {
    pub releases: u32,
    pub obs_per_release: u32,
    pub looks: u32,
    pub baseline_rate: f64,
    pub alternative_rate: f64,
    pub alpha: f64,
    pub flip_probabilities: Vec<f64>,
    pub false_block_rate_by_flip: BTreeMap<String, Rates>,
}

fn log_e(fails: u32, n: u32, p: f64, q: f64) -> f64 {
    fails as f64 * (q / p).ln() + (n - fails) as f64 * ((1.0 - q) / (1.0 - p)).ln()
}

fn z_at(fails: u32, n: u32, p: f64) -> f64 {
    let nf = n as f64;
    (fails as f64 - nf * p) / (nf * p * (1.0 - p)).sqrt()
}

/// Key used in the results JSON for a flip probability, e.g. `e_0.05`.
pub fn flip_key(e: f64) -> String {
    format!("e_{e}")
}

pub fn noisy_gate_sim(
    releases: u32,
    seed: u64,
    flips: &[f64],
    obs: u32,
    looks: u32,
    p: f64,
    q: f64,
    alpha: f64,
) -> NoisyGateReport {
    let thr = (1.0 / alpha).ln();
    let zc = crate::peeking::crit_z(alpha);
    let mut out = BTreeMap::new();
    for &e in flips {
        // Independent stream per flip level so levels do not shift each other.
        let mut rng = SplitMix(seed ^ e.to_bits().rotate_left(17));
        let (mut e_hits, mut z_hits) = (0u32, 0u32);
        for _ in 0..releases {
            let mut prefix = Vec::with_capacity(obs as usize + 1);
            prefix.push(0u32);
            for i in 0..obs as usize {
                let truth = rng.unit() < p;
                let observed = if rng.unit() < e { !truth } else { truth };
                prefix.push(prefix[i] + observed as u32);
            }
            let mut he = false;
            for j in 1..=looks {
                let n = obs * j / looks;
                he |= log_e(prefix[n as usize], n, p, q) >= thr;
            }
            e_hits += he as u32;
            z_hits += (z_at(prefix[obs as usize], obs, p) > zc) as u32;
        }
        let d = releases.max(1) as f64;
        out.insert(
            flip_key(e),
            Rates {
                eprocess: e_hits as f64 / d,
                fixed_z: z_hits as f64 / d,
            },
        );
    }
    NoisyGateReport {
        releases,
        obs_per_release: obs,
        looks,
        baseline_rate: p,
        alternative_rate: q,
        alpha,
        flip_probabilities: flips.to_vec(),
        false_block_rate_by_flip: out,
    }
}
