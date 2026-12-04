//! Seeded simulation: canary and baseline judge scores drawn in sessions with
//! intra-session correlation rho. Compares an i.i.d.-variance z gate with a
//! design-effect-adjusted z gate (rho known) on false-block rate at zero true
//! drop and on power at a stated true drop.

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
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.unit(), self.unit());
        (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct ClusterPowerReport {
    pub releases: u32,
    pub requests_per_arm: u32,
    pub session_size: u32,
    pub z_critical: f64,
    pub true_drop: f64,
    pub rhos: Vec<f64>,
    pub naive_false_block_rate_by_rho: BTreeMap<String, f64>,
    pub adjusted_false_block_rate_by_rho: BTreeMap<String, f64>,
    pub naive_power_by_rho: BTreeMap<String, f64>,
    pub adjusted_power_by_rho: BTreeMap<String, f64>,
}

pub fn rho_key(r: f64) -> String {
    format!("{r}")
}

fn arm_mean(rng: &mut SplitMix, n: u32, m: u32, rho: f64, shift: f64) -> f64 {
    let (sb, sw) = (rho.sqrt(), (1.0 - rho).sqrt());
    let mut sum = 0.0;
    let mut left = n;
    while left > 0 {
        let k = left.min(m.max(1));
        let eff = sb * rng.normal();
        for _ in 0..k {
            sum += shift + eff + sw * rng.normal();
        }
        left -= k;
    }
    sum / n.max(1) as f64
}

pub fn cluster_power_sim(
    releases: u32,
    seed: u64,
    rhos: &[f64],
    n: u32,
    m: u32,
    true_drop: f64,
    z_crit: f64,
) -> ClusterPowerReport {
    let (mut nf, mut af, mut np, mut ap) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    for &rho in rhos {
        let mut rng = SplitMix(seed ^ rho.to_bits().rotate_left(13));
        let se_iid = (2.0 / n as f64).sqrt();
        let deff = 1.0 + (m as f64 - 1.0) * rho;
        let se_adj = se_iid * deff.sqrt();
        let (mut a, mut b, mut c, mut d) = (0u32, 0u32, 0u32, 0u32);
        for _ in 0..releases {
            // null release: no drop
            let diff = arm_mean(&mut rng, n, m, rho, 0.0) - arm_mean(&mut rng, n, m, rho, 0.0);
            a += (diff / se_iid > z_crit) as u32;
            b += (diff / se_adj > z_crit) as u32;
            // true drop release
            let diff = arm_mean(&mut rng, n, m, rho, 0.0) - arm_mean(&mut rng, n, m, rho, -true_drop);
            c += (diff / se_iid > z_crit) as u32;
            d += (diff / se_adj > z_crit) as u32;
        }
        let r = releases.max(1) as f64;
        nf.insert(rho_key(rho), a as f64 / r);
        af.insert(rho_key(rho), b as f64 / r);
        np.insert(rho_key(rho), c as f64 / r);
        ap.insert(rho_key(rho), d as f64 / r);
    }
    ClusterPowerReport {
        releases,
        requests_per_arm: n,
        session_size: m,
        z_critical: z_crit,
        true_drop,
        rhos: rhos.to_vec(),
        naive_false_block_rate_by_rho: nf,
        adjusted_false_block_rate_by_rho: af,
        naive_power_by_rho: np,
        adjusted_power_by_rho: ap,
    }
}
