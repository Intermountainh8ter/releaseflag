//! Seeded simulation: per-run judge offset added to the observed failure rate.
//! Compares a cross-day pooled z gate (baseline and candidate judged in
//! different runs) with a same-run gate (baseline re-scored in the candidate's run).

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
    fn normal(&mut self) -> f64 {
        let u1 = self.unit().max(1e-300);
        let u2 = self.unit();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Rates {
    pub cross_day_z: f64,
    pub same_run_z: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct JudgeDriftReport {
    pub releases: u32,
    pub obs_per_arm: u32,
    pub true_rate: f64,
    pub alpha: f64,
    pub offset_sds: Vec<f64>,
    pub false_block_rate_by_offset_sd: BTreeMap<String, Rates>,
}

pub fn sd_key(sd: f64) -> String {
    format!("sd_{sd}")
}

fn observe_arm(rng: &mut SplitMix, n: u32, rate: f64) -> u32 {
    let r = rate.clamp(0.0, 1.0);
    (0..n).filter(|_| rng.unit() < r).count() as u32
}

fn z_stat(cand: u32, base: u32, n: u32) -> f64 {
    let nf = n as f64;
    let pool = (cand + base) as f64 / (2.0 * nf);
    let se = (pool * (1.0 - pool) * 2.0 / nf).sqrt();
    if se == 0.0 {
        0.0
    } else {
        (cand as f64 - base as f64) / nf / se
    }
}

pub fn judge_drift_sim(
    releases: u32,
    seed: u64,
    sds: &[f64],
    obs: u32,
    p: f64,
    alpha: f64,
) -> JudgeDriftReport {
    let zc = crate::peeking::crit_z(alpha);
    let mut out = BTreeMap::new();
    for &sd in sds {
        let mut rng = SplitMix(seed ^ sd.to_bits().rotate_left(23));
        let (mut cross, mut same) = (0u32, 0u32);
        for _ in 0..releases {
            // Cross-day: baseline judged in an earlier run, candidate in a later one.
            let ob = sd * rng.normal();
            let oc = sd * rng.normal();
            let base = observe_arm(&mut rng, obs, p + ob);
            let cand = observe_arm(&mut rng, obs, p + oc);
            cross += (z_stat(cand, base, obs) > zc) as u32;
            // Same-run: one shared offset for both arms.
            let o = sd * rng.normal();
            let base = observe_arm(&mut rng, obs, p + o);
            let cand = observe_arm(&mut rng, obs, p + o);
            same += (z_stat(cand, base, obs) > zc) as u32;
        }
        let d = releases.max(1) as f64;
        out.insert(
            sd_key(sd),
            Rates {
                cross_day_z: cross as f64 / d,
                same_run_z: same as f64 / d,
            },
        );
    }
    JudgeDriftReport {
        releases,
        obs_per_arm: obs,
        true_rate: p,
        alpha,
        offset_sds: sds.to_vec(),
        false_block_rate_by_offset_sd: out,
    }
}
