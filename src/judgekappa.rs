//! Seeded simulation: a symmetric judge whose agreement with the true verdict
//! is swept by Cohen's kappa, feeding a one-sided two-proportion z gate on
//! judge flags, beside the same gate on true labels (oracle). A real
//! regression exists in every release; a false pass is "not blocked".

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
pub struct JudgeKappaReport {
    pub releases: u32,
    pub requests_per_arm: u32,
    pub baseline_rate: f64,
    pub candidate_rate: f64,
    pub z_critical: f64,
    pub kappas: Vec<f64>,
    pub accuracy_by_kappa: BTreeMap<String, f64>,
    pub false_pass_rate_by_kappa: BTreeMap<String, BTreeMap<String, f64>>,
}

pub fn kappa_key(k: f64) -> String {
    format!("{k:.2}")
}

/// Cohen's kappa of a symmetric judge (TPR = TNR = acc) against true labels at prevalence `prev`.
pub fn kappa_of(acc: f64, prev: f64) -> f64 {
    let q = prev * acc + (1.0 - prev) * (1.0 - acc);
    let pe = prev * q + (1.0 - prev) * (1.0 - q);
    (acc - pe) / (1.0 - pe)
}

/// Accuracy in [0.5, 1] giving the target kappa (bisection; kappa is monotone in acc).
pub fn accuracy_for_kappa(kappa: f64, prev: f64) -> f64 {
    let (mut lo, mut hi) = (0.5, 1.0);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if kappa_of(mid, prev) < kappa {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn blocks(a: u32, b: u32, n: u32, z_crit: f64) -> bool {
    let (pa, pb) = (a as f64 / n as f64, b as f64 / n as f64);
    let pool = (a + b) as f64 / (2 * n) as f64;
    let se = (pool * (1.0 - pool) * 2.0 / n as f64).sqrt();
    if se == 0.0 {
        return false;
    }
    (pb - pa) / se > z_crit
}

pub fn judge_kappa_sim(
    releases: u32,
    seed: u64,
    kappas: &[f64],
    n: u32,
    p0: f64,
    p1: f64,
) -> JudgeKappaReport {
    let z_crit = 1.645;
    let prev = 0.5 * (p0 + p1);
    let mut accs = BTreeMap::new();
    let mut fp = BTreeMap::new();
    for &k in kappas {
        let acc = accuracy_for_kappa(k, prev);
        let mut rng = SplitMix(seed ^ k.to_bits().rotate_left(17));
        let (mut jp, mut op) = (0u32, 0u32);
        for _ in 0..releases {
            let arm = |p: f64, rng: &mut SplitMix| {
                let (mut t, mut j) = (0u32, 0u32);
                for _ in 0..n {
                    let truth = rng.unit() < p;
                    let correct = rng.unit() < acc;
                    t += truth as u32;
                    j += (truth == correct) as u32;
                }
                (t, j)
            };
            let (t0, j0) = arm(p0, &mut rng);
            let (t1, j1) = arm(p1, &mut rng);
            jp += !blocks(j0, j1, n, z_crit) as u32;
            op += !blocks(t0, t1, n, z_crit) as u32;
        }
        let d = releases.max(1) as f64;
        let mut m = BTreeMap::new();
        m.insert("judge_paired".to_string(), jp as f64 / d);
        m.insert("oracle".to_string(), op as f64 / d);
        fp.insert(kappa_key(k), m);
        accs.insert(kappa_key(k), acc);
    }
    JudgeKappaReport {
        releases,
        requests_per_arm: n,
        baseline_rate: p0,
        candidate_rate: p1,
        z_critical: z_crit,
        kappas: kappas.to_vec(),
        accuracy_by_kappa: accs,
        false_pass_rate_by_kappa: fp,
    }
}
