//! Seeded simulation: a canary gate on the raw judge-flagged rate vs a
//! Rogan-Gladen corrected gate, for a judge with stated TPR and FPR, at a true
//! failure rate equal to the limit (type-I error), swept over calibration size.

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
        ((self.next_u64() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
    fn binom(&mut self, n: u32, p: f64) -> u32 {
        (0..n).filter(|_| self.unit() < p).count() as u32
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct JudgeCorrectReport {
    pub releases: u32,
    pub canary_requests: u32,
    pub true_rate: f64,
    pub limit: f64,
    pub tpr: f64,
    pub fpr: f64,
    pub z_critical: f64,
    pub calibration_items: u32,
    pub raw_gate_type1_error: f64,
    pub corrected_gate_type1_error: f64,
    pub corrected_type1_by_calibration_items: BTreeMap<String, f64>,
}

/// Type-I error of (raw, corrected) gates at the given calibration size.
fn run(releases: u32, seed: u64, n: u32, q: f64, limit: f64, tpr: f64, fpr: f64, z_crit: f64, cal: u32) -> (f64, f64) {
    let mut rng = SplitMix(seed ^ (cal as u64).rotate_left(21));
    let (n1, n0) = (cal / 2, cal - cal / 2);
    let (mut raw, mut cor) = (0u32, 0u32);
    let nf = n as f64;
    for _ in 0..releases {
        let truth = rng.binom(n, q);
        let flagged = rng.binom(truth, tpr) + rng.binom(n - truth, fpr);
        let p = flagged as f64 / nf;
        let se_raw = (limit * (1.0 - limit) / nf).sqrt();
        raw += ((p - limit) / se_raw > z_crit) as u32;
        let t = rng.binom(n1, tpr) as f64 / n1.max(1) as f64;
        let f = rng.binom(n0, fpr) as f64 / n0.max(1) as f64;
        let j = t - f;
        if j <= 1e-9 {
            continue; // uninformative judge: gate cannot block
        }
        let qh = ((p - f) / j).clamp(0.0, 1.0);
        let var = (p * (1.0 - p) / nf
            + qh * qh * t * (1.0 - t) / n1.max(1) as f64
            + (1.0 - qh) * (1.0 - qh) * f * (1.0 - f) / n0.max(1) as f64)
            / (j * j);
        let se = var.sqrt().max(1e-12);
        cor += ((qh - limit) / se > z_crit) as u32;
    }
    let r = releases.max(1) as f64;
    (raw as f64 / r, cor as f64 / r)
}

pub fn judge_correct_sim(releases: u32, seed: u64, n: u32, limit: f64, tpr: f64, fpr: f64, z_crit: f64, cal: u32, sweep: &[u32]) -> JudgeCorrectReport {
    let (raw, cor) = run(releases, seed, n, limit, limit, tpr, fpr, z_crit, cal);
    let by = sweep
        .iter()
        .map(|&c| (c.to_string(), run(releases, seed, n, limit, limit, tpr, fpr, z_crit, c).1))
        .collect();
    JudgeCorrectReport {
        releases,
        canary_requests: n,
        true_rate: limit,
        limit,
        tpr,
        fpr,
        z_critical: z_crit,
        calibration_items: cal,
        raw_gate_type1_error: raw,
        corrected_gate_type1_error: cor,
        corrected_type1_by_calibration_items: by,
    }
}
